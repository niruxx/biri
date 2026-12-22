use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use niri_config::{Config, OutputName};
use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};
use smithay::utils::Size;

use super::{IpcOutputMap, OutputId, VirtualOutputMarker};
use crate::frame_clock::FrameClock;
use crate::niri::{Niri, RedrawState};
use crate::utils::logical_output;

pub(super) struct BuiltVirtualOutput {
    pub name: String,
    pub output: Output,
    pub output_id: OutputId,
    pub refresh_interval: Duration,
    pub ipc_output: niri_ipc::Output,
}

pub(super) fn refresh_interval_from_millihz(refresh_millihz: u64) -> Duration {
    let mhz = u64::from(normalize_refresh(refresh_millihz));
    Duration::from_nanos((1_000_000_000_000 + mhz / 2) / mhz)
}

// FrameClock requires sub-second intervals. Keep advertised and paced
// refresh identical on creation, reconfiguration and reconnect.
fn normalize_refresh(mhz: u64) -> u32 {
    if mhz <= 1000 {
        60_000
    } else {
        mhz.min(i32::MAX as u64) as u32
    }
}

fn set_virtual_output_mode_single(output: &Output, mode: Mode) {
    // Virtual outputs represent a single synthetic mode.
    //
    // Smithay's `Output` stores a monotonically-growing list of modes. That'd be correct for real
    // monitors, but for virtual outputs it confuses some clients (e.g. Sunshine/Moonlight) after
    // multiple custom-mode cycles. Prune the mode list back down to only the active mode so new
    // wl_output bindings don't see stale historical modes.
    //
    // Also, set the preferred mode before changing the current mode so the emitted wl_output
    // `mode` event includes both CURRENT and PREFERRED flags.
    output.set_preferred(mode);
    output.change_current_state(Some(mode), None, None, None);

    for other in output.modes() {
        if other != mode {
            output.delete_mode(other);
        }
    }
}

pub(super) fn build_headless_virtual_output(
    counter: &mut u32,
    width: u16,
    height: u16,
    refresh_millihz: u32,
    name: Option<String>,
) -> BuiltVirtualOutput {
    let refresh_millihz = normalize_refresh(refresh_millihz.into()) as i32;

    let is_unnamed = name.is_none();
    let n = if is_unnamed {
        *counter += 1;
        *counter
    } else {
        *counter
    };

    let serial = n.to_string();
    let connector = name.unwrap_or_else(|| format!("HEADLESS-{n}"));
    let model = connector.clone();
    let make = "niri".to_string();

    let output = Output::new(
        connector.clone(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: make.clone(),
            model: model.clone(),
            serial_number: serial.clone(),
        },
    );

    let mode = Mode {
        size: Size::from((i32::from(width), i32::from(height))),
        refresh: refresh_millihz,
    };
    set_virtual_output_mode_single(&output, mode);

    output.user_data().insert_if_missing(|| OutputName {
        connector: connector.clone(),
        make: Some(make),
        model: Some(model),
        serial: Some(serial),
    });

    output
        .user_data()
        .insert_if_missing(VirtualOutputMarker::default);

    let output_id = OutputId::next();

    let physical_properties = output.physical_properties();
    let ipc_output = niri_ipc::Output {
        name: output.name(),
        make: physical_properties.make,
        model: physical_properties.model,
        serial: None,
        physical_size: None,
        modes: vec![niri_ipc::Mode {
            width,
            height,
            refresh_rate: refresh_millihz as u32,
            is_preferred: true,
        }],
        current_mode: Some(0),
        is_custom_mode: true,
        vrr_supported: false,
        vrr_enabled: false,
        logical: Some(logical_output(&output)),
        max_bpc: None,
        hdr_supported: false,
        hdr_active: false,
    };

    let refresh_interval = refresh_interval_from_millihz(u64::from(refresh_millihz as u32));

    BuiltVirtualOutput {
        name: connector,
        output,
        output_id,
        refresh_interval,
        ipc_output,
    }
}

pub(super) fn remove_virtual_output_from_map(
    niri: &mut Niri,
    ipc_outputs: &Arc<Mutex<IpcOutputMap>>,
    outputs: &mut HashMap<String, (Output, OutputId)>,
    name: &str,
    kind: &str,
) -> Result<(), String> {
    let lookup_name = OutputName {
        connector: name.to_string(),
        make: None,
        model: None,
        serial: None,
    };

    if niri
        .config
        .borrow()
        .outputs
        .find(&lookup_name)
        .is_some_and(|output| output.create_virtual)
    {
        return Err(format!(
            "output '{name}' is configured; remove it from the config or disable it there instead"
        ));
    }

    let (output, output_id) = outputs
        .remove(name)
        .ok_or_else(|| format!("{kind} '{name}' not found"))?;

    ipc_outputs.lock().unwrap().remove(&output_id);

    if niri.output_exists(&output) {
        niri.remove_output(&output);
    }

    Ok(())
}

pub(super) fn apply_config_to_managed_virtual_outputs(
    niri: &mut Niri,
    outputs: &mut HashMap<String, (Output, OutputId)>,
    ipc_outputs: Option<&Arc<Mutex<IpcOutputMap>>>,
    config: &Rc<RefCell<Config>>,
) {
    let config = config.borrow();
    let mut resized_outputs = Vec::new();

    // Apply config to all managed virtual outputs, even if currently disconnected (off).
    // This allows `off`/`on` to work without losing internal state or IPC entries.
    for (output_name, (output, output_id)) in outputs.iter_mut() {
        let name = output.user_data().get::<OutputName>().unwrap();
        let output_config = config.outputs.find(name);

        let is_off = output_config.is_some_and(|c| c.off);
        let new_mode = output_config.and_then(|config| {
            config.mode.as_ref().map(|mode_config| {
                let refresh_hz = mode_config.mode.refresh.unwrap_or(60.0);
                let refresh_millihz =
                    (refresh_hz * 1000.0).round().clamp(1.0, i32::MAX as f64) as i32;
                Mode {
                    size: Size::from((
                        i32::from(mode_config.mode.width),
                        i32::from(mode_config.mode.height),
                    )),
                    refresh: normalize_refresh(refresh_millihz as u64) as i32,
                }
            })
        });

        // Apply mode changes even when off so the mode is ready when re-enabled.
        let mut mode_changed = false;
        if let Some(new_mode) = new_mode {
            if output.current_mode() != Some(new_mode) {
                set_virtual_output_mode_single(output, new_mode);
                mode_changed = true;

                if let Some(ipc_outputs) = ipc_outputs {
                    if let Some(ipc_output) = ipc_outputs.lock().unwrap().get_mut(output_id) {
                        ipc_output.modes = vec![niri_ipc::Mode {
                            width: new_mode.size.w as u16,
                            height: new_mode.size.h as u16,
                            refresh_rate: new_mode.refresh as u32,
                            is_preferred: true,
                        }];
                        ipc_output.current_mode = Some(0);
                        ipc_output.is_custom_mode = true;
                    }
                }
            }
        }

        let was_connected = niri
            .global_space
            .outputs()
            .any(|o| o.name() == *output_name);

        // Handle off/on by removing/adding the output from/to the space.
        match (is_off, was_connected) {
            (true, true) => {
                niri.remove_output(output);
                niri.ipc_outputs_changed = true;
            }
            (false, false) => {
                let refresh_millihz = output
                    .current_mode()
                    .map(|m| m.refresh.max(1) as u64)
                    .unwrap_or(60_000);
                let refresh_interval = refresh_interval_from_millihz(refresh_millihz);
                niri.add_output(output.clone(), Some(refresh_interval), false);
                niri.ipc_outputs_changed = true;
                resized_outputs.push(output.clone());
            }
            _ => {}
        }

        let is_connected = niri
            .global_space
            .outputs()
            .any(|o| o.name() == *output_name);

        if mode_changed && !is_off && is_connected {
            if let Some(new_mode) = output.current_mode() {
                // Keep refresh pacing in sync with the new mode when connected.
                if let Some(output_state) = niri.output_state.get_mut(output) {
                    let refresh_millihz = new_mode.refresh.max(1) as u64;
                    let refresh_interval = refresh_interval_from_millihz(refresh_millihz);
                    output_state.virtual_tick = None;
                    // Don't gate the new mode on a pending deadline from the old one.
                    if let RedrawState::WaitingForEstimatedVBlank(token)
                    | RedrawState::WaitingForEstimatedVBlankAndQueued(token) =
                        output_state.redraw_state
                    {
                        niri.event_loop.remove(token);
                        output_state.redraw_state = RedrawState::Queued;
                    }
                    output_state.frame_clock = FrameClock::new(Some(refresh_interval), false);
                }
            }

            resized_outputs.push(output.clone());
        }

        if let Some(ipc_outputs) = ipc_outputs {
            if let Some(ipc_output) = ipc_outputs.lock().unwrap().get_mut(output_id) {
                ipc_output.logical = is_connected.then(|| logical_output(output));
            }
        }
    }

    if !resized_outputs.is_empty() {
        niri.ipc_outputs_changed = true;
        for output in resized_outputs {
            if niri.output_state.contains_key(&output) {
                niri.output_resized(&output);
                niri.queue_redraw(&output);
            }
        }
    }
}

// Virtual presentation is the compositor's latch point. Capture consumers render
// independently below Niri::redraw and signal their own completion fences.
pub(super) fn render(niri: &mut Niri, output: &Output, now: Duration) -> super::RenderResult {
    use smithay::backend::renderer::element::RenderElementStates;
    use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback;
    use smithay::wayland::presentation::Refresh;

    let state = niri.output_state.get_mut(output).unwrap();
    let interval = state.frame_clock.refresh_interval();
    // Only synthetic test outputs have no configured frame interval.
    let period = interval.unwrap_or(Duration::from_micros(16_667));
    let (tick, elapsed) = virtual_tick(state.virtual_tick, now, period);
    state.virtual_tick = Some(tick);
    state.virtual_sequence = state.virtual_sequence.wrapping_add(elapsed);
    let sequence = state.virtual_sequence;
    state.frame_clock.presented(tick);
    debug!(target: "biri_virtual", output = %output.name(), sequence, time_ns = now.as_nanos() as u64,
        late_ns = (now - tick).as_nanos() as u64, period_ns = period.as_nanos() as u64,
        "virtual presentation");

    niri.queue_estimated_vblank_timer(output.clone(), tick + period);
    niri.take_presentation_feedbacks(output, &RenderElementStates::default())
        .presented::<_, smithay::utils::Monotonic>(
            now,
            interval.map_or(Refresh::Unknown, Refresh::Fixed),
            sequence,
            wp_presentation_feedback::Kind::empty(),
        );
    super::RenderResult::Submitted
}

// Keep the phase across late wakes and skip missed slots without replaying them.
fn virtual_tick(previous: Option<Duration>, now: Duration, period: Duration) -> (Duration, u64) {
    let Some(previous) = previous else {
        return (now, 1);
    };
    let delta = now.saturating_sub(previous).as_nanos();
    let ns = period.as_nanos();
    (
        now - Duration::from_nanos((delta % ns) as u64),
        (delta / ns) as u64,
    )
}

#[test]
fn virtual_output_deadlines_keep_phase() {
    for (mhz, ns) in [
        (60_000, 16_666_667),
        (120_000, 8_333_333),
        (144_000, 6_944_444),
        (165_000, 6_060_606),
        (240_000, 4_166_667),
        (59_940, 16_683_350),
    ] {
        let period = refresh_interval_from_millihz(mhz);
        assert_eq!(period, Duration::from_nanos(ns));
        let start = Duration::from_secs(123);
        let mut tick = start;
        for i in 1..=1000 {
            let late = Duration::from_micros((i % 13 * 100) as u64);
            let (next, elapsed) = virtual_tick(Some(tick), tick + period + late, period);
            assert_eq!(elapsed, 1);
            assert_eq!(next, start + i * period);
            tick = next;
        }
        assert_eq!(
            virtual_tick(Some(tick), tick + period * 4 + period / 2, period),
            (tick + period * 4, 4)
        );
    }
}
