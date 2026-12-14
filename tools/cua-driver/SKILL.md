---
name: cua-driver
description: "Drive native macOS desktop apps and logged-in browser tabs that need GUI interaction with the Cua Driver CLI (windows, accessibility tree, input, and screenshots)."
---

# Computer use

Prefer the Cua Driver CLI for desktop and logged-in browser tasks that need GUI interaction. Use `cua-driver call <tool> '<JSON arguments>'`. For tool schemas, run `cua-driver describe <tool>`. Read the installed driver's guidance with `cua-driver call --text get_guide '{"topic":"overview"}'`.

- Use one session label per task and keep it on the CLI throughout. Find the exact app window with `list_windows` and inspect it with a targeted `get_window_state`.
- Use a fresh `element_token` for input when available. Use screenshot coordinates only when the control is absent from the accessibility tree. Prefer background input and get authorization before taking foreground control.
- Use `run_steps` with `observe: {}` to group known actions and see what changed. Use `since: "latest"` for follow-up reads. A GUI action can fail without an error, so read the window state to confirm the requested outcome before you finish, and before you retry an uncertain action. Close the task session with `end_session`.
