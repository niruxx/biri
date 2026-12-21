# Biri fork changelog

## 2026-12-21 · ICC and HDR preview 1

This preview combines experimental color management changes in [niruxx/biri](https://github.com/niruxx/biri). We hope to contribute these changes to the [main Biri project](https://github.com/barrulus/biri) in focused pull requests after testing and review. Upstream maintainers will decide which changes to accept and when.

### Changes since the upstream base at [cafbe209](https://github.com/barrulus/biri/commit/cafbe209)

- **SDR display calibration.** Assign an ICC profile per output, select a rendering intent, and reload profiles without restarting. If a replacement file is invalid, Biri keeps the last working transform.
- **Automatic profile selection.** With `icc-profile "auto"`, Biri checks monitor and connector overrides, then the active colord assignment, then an EDID-matched file. Disabling a device in colord or inhibiting calibration suppresses the EDID fallback.
- **Color-managed rendering.** Biri supports ICC v2 and v4 Wayland surface profiles and linear FP16 compositing on supported hardware. Managed XWayland sessions advertise sRGB when no root profile is set.
- **HDR calibration and highlights.** HDR can use a separate full-range PQ display profile. Optional tone mapping uses the display's reported peak luminance or a configured limit. SDR calibration resumes when the output returns to SDR.
- **HDR screenshots.** Enable `screenshots` inside the output's `hdr` block to save whole-output captures as BT.2020 PQ PNGs. Biri falls back to SDR if PQ capture fails. Window and region captures and screencasts remain SDR.
- **Rendering fixes.** Surface color changes trigger repainting, scoped shaders preserve HDR highlights, and periodic renderer cleanup clears unused cache entries.

Mixed-output automatic HDR switching and reporting of the last presented signal are already part of the upstream base. This preview exercises those paths with the added calibration features.

### Before installing

These unsigned x86-64 packages replace the installed niri compositor and retain its commands and configuration paths. Back up your configuration and keep a known working package available for rollback. HDR calibration and highlight compression require FP16 support. Use a profile measured in HDR mode for PQ calibration. Physical panel accuracy has not been measured.

See the [output configuration guide](https://github.com/niruxx/biri/blob/icc-hdr-2026.12.21-rc1/docs/wiki/Configuration%3A-Outputs.md) for examples. Please report preview issues on [the fork](https://github.com/niruxx/biri) with your distribution, GPU, output configuration and steps to reproduce.
