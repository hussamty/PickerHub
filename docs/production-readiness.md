# Desktop release verification

Run the workspace tests, strict Clippy, Svelte checks and production frontend build for the candidate. The Linux workflow exercises X11 capture and the real WebView in isolated libraries. The portal fixtures exercise PickColor, ScreenCast/PipeWire and shortcut activation using generated frames and a private session bus.

Before publishing, validate the candidate installers on Windows, macOS and Linux. Check mixed-DPI and multiple monitors, compositor consent, tray behavior after suspend, screen reader navigation, and a signed update from the preceding release. Record startup, input-to-paint latency, idle CPU and memory on representative hardware with its display driver enabled. Follow `docs/beta-checklist.md` and `docs/release.md` for the release procedure.
