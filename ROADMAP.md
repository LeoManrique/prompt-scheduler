# Product Roadmap

A roadmap detailing completed work and future development goals for `prompt-scheduler` in a clear, actionable checklist format.

## Phase 1: Core Scheduling & Keystroke Simulation (Completed)
- [x] **Command-Line Arguments**: Parse `--prompt`, `--time`, and `--date` using `clap`.
- [x] **Date Resolution**: Handle same-day execution and automatic tomorrow-defaulting for past times.
- [x] **AppleScript Keystroke Sim**: Target macOS "System Events" to programmatically write prompt strings.
- [x] **Submission Injection**: Automatically append a `Return` key code to execute typed lines.
- [x] **Sleep-Based Wait**: Sleep the thread for calculated local timezone millisecond durations.

## Phase 2: Robust Typing Features
- [ ] **Typing Speed & Delay**: Add a `--delay-ms` option to pace the keystroke typing speed, preventing buffer overruns in highly loaded terminal apps.
- [ ] **Advanced Escaping**: Enhance AppleScript string sanitization to escape complex sequences, double-quotes, and control characters safely.
- [ ] **Standard Input Support**: Support piping a prompt directly from standard input (`stdin`) rather than specifying it solely via `--prompt`.

## Phase 3: Daemonization & Focused Activation
- [ ] **Daemon / Background Mode**: Support running in the background (`--daemon`) to free up the active shell session while waiting.
- [ ] **Target Application Focus**: Allow bringing specific applications (e.g., "Terminal", "VS Code") to the foreground before starting keystrokes.
- [ ] **Launchd Service Generation**: Provide helper commands to generate standard macOS `launchd` plist configurations for persistent background jobs.
