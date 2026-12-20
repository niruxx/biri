# Biri compositor roadmap

This roadmap tracks proposed compositor work, open pull requests and hardware verification. Unchecked items include extensions to existing features. Check current behavior before starting a new implementation.

## In progress

- [ ] **HDR10 output** — [PR #66](https://github.com/barrulus/biri/pull/66) is open. Review PQ signalling, color conversion and driver compatibility.
- [ ] **Automatic HDR/SDR switching** — changes in `2507156d` on `feature/hdr-auto-mixed` have passed headless tests. Verify fullscreen entry and exit, HDR-to-SDR playback without leaving fullscreen, and recovery after a rejected modeset on hardware.
- [ ] **Mixed HDR/SDR monitors** — a mixed pair worked in initial hardware testing. Verify the latest changes by moving playback between displays, changing keyboard focus and replacing an HDR sink with an SDR sink. Compare `hdr_supported` and `hdr_active` in `niri msg --json outputs` with the monitor's signal information. See [output configuration](docs/wiki/Configuration:-Outputs.md#hdr).
- [ ] **Buffer lifetime** — [PR #67](https://github.com/barrulus/biri/pull/67) releases stale unmap snapshots.
- [ ] **Invisible-window suspension** — [PR #68](https://github.com/barrulus/biri/pull/68) signals suspension and reduces redundant frame callbacks. Check video playback, overview and screencasting.
- [ ] **Smithay update** — [PR #69](https://github.com/barrulus/biri/pull/69) covers cursor memory and DRM lease fixes. Reconcile the dependency revision with the vendored HDR changes.
- [ ] **Optional instant workspace switching** — [PR #70](https://github.com/barrulus/biri/pull/70).
- [ ] **Screenshot notification controls** — [PR #71](https://github.com/barrulus/biri/pull/71).
- [ ] **Global shortcut validation** — [PR #72](https://github.com/barrulus/biri/pull/72).

## Suggested next steps

1. Finish hardware validation for automatic HDR and mixed displays.
2. Expose frame timing and direct scanout diagnostics so latency and rendering changes can be measured.
3. Extend existing shader chains with runtime control over uniforms.
4. Prototype native monitor mirroring and scratchpad overlays as independent changes.

## HDR and color management

- [ ] Extend per-window tone mapping with configurable highlight handling.
- [ ] Add ICC color profile support and per-monitor calibration.
- [ ] Support 3D lookup tables for color correction.
- [ ] Extend wide-gamut rendering beyond the HDR10 path.
- [ ] Add configurable output dithering, including 8-bit fallback.
- [ ] Verify and expand HDR direct scanout for matching encodings. Preserve shader conversion when content and output encodings differ.
- [ ] Validate per-output SDR reference white across mixed displays and live configuration changes. The HDR branch already provides `reference-luminance`.
- [ ] Preserve HDR in screenshots and screencasts when the capture client supports it. Retain SDR conversion for other clients.

## Gaming and presentation latency

- [ ] Implement the Wayland tearing-control protocol.
- [ ] Support asynchronous DRM page flips with a synchronized fallback.
- [ ] Make frame scheduling and render-ahead timing configurable per output.
- [ ] Improve VRR frame pacing and measure latency at fluctuating frame rates.
- [ ] Report direct scanout eligibility and reasons for falling back to composition.
- [ ] Reduce fullscreen presentation latency and unnecessary compositing.
- [ ] Add per-application presentation policies and automatic bypass of optional fullscreen effects.
- [ ] Expose frame timing and presentation statistics through IPC.
- [ ] Add configurable compositor frame-rate limits independent of shader animation limits.

## GPU rendering and shaders

Biri already supports [multi-pass chains, previous-frame sampling, window shaders and output shaders](docs/wiki/Configuration:-Global-Shader.md). Build on these capabilities.

- [ ] Expose shader uniforms through IPC without recompiling the shader.
- [ ] Allow runtime reordering of passes in global, per-window and per-output chains.
- [ ] Extend temporal shader controls to reset history on demand and after output changes.
- [ ] Improve damage tracking for shader chains, including effects that sample neighboring pixels.
- [ ] Add adaptive blur quality with a configurable frame-time budget.
- [ ] Support background refraction and glass distortion across window boundaries.
- [ ] Add window displacement shaders and geometry transforms with matching input coordinates.
- [ ] Cache compiled shader programs and move compilation off the rendering path.
- [ ] Offer selectable texture filtering and upscaling algorithms.

## Spatial window management

- [ ] Prototype an infinite two-dimensional canvas with independent horizontal and vertical scrolling.
- [ ] Support mixed-axis tiling within one workspace.
- [ ] Add workspace groups and nested workspaces.
- [ ] Extend continuous navigation across workspaces and monitors.
- [ ] Add configurable workspace wrapping outside the carousel.
- [ ] Expand interactive 3D workspace transformations and hit testing in the carousel.
- [ ] Make scrolling momentum and deceleration configurable.
- [ ] Add scratchpad overlays that preserve the underlying workspace and restore focus on dismissal.
- [ ] Preserve window positions and focus during animated layout transitions.

## Tiling algorithms

- [ ] Select a layout per workspace and switch layouts at runtime.
- [ ] Add monocle mode.
- [ ] Add master-stack tiling with configurable master width.
- [ ] Add binary space partitioning and a Dwindle-style split policy.
- [ ] Add grid and spiral layouts.
- [ ] Support nested tiling containers and mixed floating and tiled groups.
- [ ] Make window insertion strategies configurable.

## Multi-monitor management

- [ ] Mirror a physical output natively and select which outputs participate.
- [ ] Scale mirrored content independently for different resolutions and aspect ratios.
- [ ] Separate rendering resolution from physical output resolution.
- [ ] Add output supersampling and downsampling.
- [ ] Allow fullscreen windows to span selected monitors.
- [ ] Configure cursor barriers at monitor boundaries.
- [ ] Set rendering quality independently for each output.
- [ ] Improve scheduling for mixed refresh rates.
- [ ] Reduce cross-GPU copies and support explicit GPU selection per output where hardware allows.
- [ ] Investigate GPU switching without restarting the session.

## Performance and resource management

- [ ] Improve occlusion culling and damage tracking for partially covered windows.
- [ ] Reclaim GPU memory from inactive resources and pool reusable render targets.
- [ ] Adapt rendering quality to measured GPU load.
- [ ] Reduce texture copies and expand zero-copy rendering paths.
- [ ] Reduce idle GPU power consumption and unnecessary redraws.
- [ ] Add compositor frame-time profiling and per-output GPU telemetry.

## Input and device management

- [ ] List connected input devices and stable identifiers through IPC.
- [ ] Add named mouse and touchpad configurations, including individual enable and disable controls.
- [ ] Support per-device keybindings, mouse button bindings and acceleration curves.
- [ ] Make touchpad gesture finger counts, directions, thresholds and actions configurable.
- [ ] Add configurable touchscreen gesture recognition.
- [ ] Support per-output cursor settings.
- [ ] Add per-window cursor confinement rules and configurable pointer barriers.
- [ ] Support multiple seats and per-device input routing.

## Window management primitives

- [ ] Add dynamic window tags and runtime window rule overrides.
- [ ] Support per-window animation overrides and runtime opacity changes.
- [ ] Add configurable stacking layers.
- [ ] Support whole-window input passthrough and click-through regions.
- [ ] Allow independent window rendering scales.
- [ ] Add live window cloning and cropping.
- [ ] Expose window transformation matrices with consistent pointer mapping.
- [ ] Persist window placement across sessions.
- [ ] Group windows across workspaces.

## Capture and privacy

- [ ] Extend per-window capture exclusion and capture-only redaction across capture protocols.
- [ ] Separate capture rendering from display rendering and support capture-specific shaders.
- [ ] Improve hardware-accelerated capture and reduce buffer copies.
- [ ] Capture a selected workspace independently of the active display.
- [ ] Expose compositor capture streams suitable for virtual camera integration.
- [ ] Support independent frame-rate limits for capture streams.
