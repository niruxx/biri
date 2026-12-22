use super::*;

#[test]
fn virtual_output_custom_mode_does_not_accumulate_modes() {
    let mut f = Fixture::new();

    let name = {
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 1920, 1080, 60, Some("sunshine".to_owned()))
            .unwrap()
    };

    let output = f
        .niri()
        .global_space
        .outputs()
        .find(|o| o.name() == name)
        .unwrap()
        .clone();

    // Sanity: single initial mode.
    {
        let modes = output.modes();
        assert_eq!(modes.len(), 1);
        assert_eq!(modes[0].size.w, 1920);
        assert_eq!(modes[0].size.h, 1080);
    }

    // 1080p -> 3200x1800
    {
        let state = f.niri_state();
        state.apply_transient_output_config(
            &name,
            niri_ipc::OutputAction::CustomMode {
                mode: niri_ipc::ConfiguredMode {
                    width: 3200,
                    height: 1800,
                    refresh: Some(60.0),
                },
            },
        );
    }

    {
        let modes = output.modes();
        assert_eq!(modes.len(), 1);
        assert_eq!(modes[0].size.w, 3200);
        assert_eq!(modes[0].size.h, 1800);
    }

    // 3200x1800 -> 1080p
    {
        let state = f.niri_state();
        state.apply_transient_output_config(
            &name,
            niri_ipc::OutputAction::CustomMode {
                mode: niri_ipc::ConfiguredMode {
                    width: 1920,
                    height: 1080,
                    refresh: Some(60.0),
                },
            },
        );
    }

    {
        let modes = output.modes();
        assert_eq!(modes.len(), 1);
        assert_eq!(modes[0].size.w, 1920);
        assert_eq!(modes[0].size.h, 1080);
    }
}

#[test]
fn removing_off_virtual_output_does_not_panic() {
    let mut f = Fixture::new();

    let name = {
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 1920, 1080, 60, Some("virt".to_owned()))
            .unwrap()
    };

    {
        let state = f.niri_state();
        state.modify_output_config(&name, |config| {
            config.off = true;
        });
    }

    {
        let state = f.niri_state();
        state
            .backend
            .remove_virtual_output(&mut state.niri, &name)
            .unwrap();
    }
}

#[test]
fn config_remove_virtual_output_fails_while_configured() {
    let mut f = Fixture::new();
    let name = "virt";

    {
        let state = f.niri_state();
        state.modify_output_config(name, |config| {
            config.create_virtual = true;
        });
    }

    let result = {
        let state = f.niri_state();
        state.backend.remove_virtual_output(&mut state.niri, name)
    };

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("is configured"));
}

#[test]
fn unnamed_virtual_outputs_do_not_advance_counter_for_named_outputs() {
    let mut f = Fixture::new();

    {
        let state = f.niri_state();
        state.modify_output_config("virt", |_| {});
    }

    let headless_1 = {
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 1920, 1080, 60, None)
            .unwrap()
    };

    assert_eq!(headless_1, "HEADLESS-1");

    let headless_2 = {
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 1920, 1080, 60, None)
            .unwrap()
    };

    assert_eq!(headless_2, "HEADLESS-2");
}

#[test]
fn touch_input_targets_virtual_output_when_focused() {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));

    let name = {
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 1920, 1080, 60, Some("virt".to_owned()))
            .unwrap()
    };

    let virt = f
        .niri()
        .global_space
        .outputs()
        .find(|o| o.name() == name)
        .unwrap()
        .clone();

    f.niri().layout.focus_output(&virt);

    // With no explicit `input.touch.map-to-output` configured,
    // touch should follow the active output (which may be virtual).
    let touch_output = f.niri().output_for_touch().unwrap().clone();
    assert_eq!(touch_output, virt);
}

#[test]
fn virtual_output_coalesces_damage_and_rearms_on_mode_change() {
    use std::time::Duration;
    let mut f = Fixture::new();
    let state = f.niri_state();
    let name = state
        .backend
        .create_virtual_output(&mut state.niri, 2560, 1440, 144, None)
        .unwrap();
    let output = f.niri_output(1);
    assert_eq!(output.current_mode().unwrap().refresh, 144_000);
    let state = f.niri_state();
    for _ in 0..10 {
        state.niri.queue_redraw(&output);
        state.niri.redraw_queued_outputs(&mut state.backend);
    }
    assert_eq!(state.niri.output_state[&output].virtual_sequence, 1);
    state.apply_transient_output_config(
        &name,
        niri_ipc::OutputAction::CustomMode {
            mode: niri_ipc::ConfiguredMode {
                width: 2560,
                height: 1440,
                refresh: Some(119.88),
            },
        },
    );
    state.niri.redraw_queued_outputs(&mut state.backend);
    let clock = &state.niri.output_state[&output];
    assert_eq!(clock.virtual_sequence, 2);
    assert_eq!(output.current_mode().unwrap().refresh, 119_880);
    assert_eq!(
        clock.frame_clock.refresh_interval(),
        Some(Duration::from_nanos(8_341_675))
    );
}

#[test]
#[ignore = "wall-clock diagnostic for the host event loop"]
fn virtual_output_pacing_probe() {
    use std::time::{Duration, Instant};
    for hz in [60, 120, 144, 165, 240] {
        let mut f = Fixture::new();
        let state = f.niri_state();
        state
            .backend
            .create_virtual_output(&mut state.niri, 2560, 1440, hz, None)
            .unwrap();
        let output = f.niri_output(1);
        let server = &mut f.state.server;
        let state = &mut server.state;
        let mut times = Vec::new();
        let start = Instant::now();
        let mut seq = 0;
        while times.len() <= 300 {
            state.niri.queue_redraw(&output);
            state.niri.redraw_queued_outputs(&mut state.backend);
            let current = state.niri.output_state[&output].virtual_sequence;
            if current != seq {
                times.push(Instant::now());
                seq = current;
            }
            // Model damage queued by a client before the timer fires.
            state.niri.queue_redraw(&output);
            assert!(start.elapsed() < Duration::from_secs(15));
            server
                .event_loop
                .dispatch(Duration::from_millis(50), state)
                .unwrap();
        }
        let mut errors: Vec<_> = times
            .windows(2)
            .map(|pair| ((pair[1] - pair[0]).as_secs_f64() * 1000. - 1000. / hz as f64).abs())
            .collect();
        errors.sort_by(f64::total_cmp);
        eprintln!(
            "{hz} Hz: {:.2} fps, p99 absolute interval error {:.3} ms, {} skipped slots",
            300. / (times[300] - times[0]).as_secs_f64(),
            errors[296],
            seq - 301
        );
    }
}

#[test]
fn virtual_output_presents_client_frames() {
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::client::SyncData;

    let mut f = Fixture::new();
    let state = f.niri_state();
    state
        .backend
        .create_virtual_output(&mut state.niri, 2560, 1440, 144, None)
        .unwrap();
    let id = f.add_client();
    let window = f.client(id).create_window();
    let surface = window.surface.clone();
    window.commit();
    f.double_roundtrip(id);
    let window = f.client(id).window(&surface);
    window.set_size(400, 400);
    window.ack_last();
    for i in 1..=3 {
        let client = f.client(id);
        let callback = Arc::new(SyncData::default());
        surface.frame(&client.qh, callback.clone());
        client
            .state
            .presentation
            .as_ref()
            .unwrap()
            .feedback(&surface, &client.qh, ());
        let window = client.window(&surface);
        window.attach_color_buffer([u32::MAX, 0, 0, u32::MAX]);
        window.commit();
        client.connection.flush().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while f.client(id).state.presented.len() < i || !callback.done.load(Ordering::Relaxed) {
            assert!(
                Instant::now() < deadline,
                "missing feedback or callback for frame {i}"
            );
            // The fixture nests the server loop by fd. Its software timers
            // also need dispatch when no clients are sending requests.
            f.state.server.dispatch();
            f.event_loop
                .dispatch(Duration::from_millis(2), &mut f.state)
                .unwrap();
        }
    }
    let frames = &f.client(id).state.presented;
    assert_eq!(frames.len(), 3);
    for &(time, refresh, seq) in frames {
        assert!(!time.is_zero());
        assert_eq!(refresh, 6_944_444);
        assert!(seq > 0);
    }
    for pair in frames.windows(2) {
        assert!(pair[0].0 < pair[1].0 && pair[0].2 < pair[1].2);
    }
}
