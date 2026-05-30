# Technical Design

This document details the software architecture, library choices, and coding guidelines for the `prompt-scheduler` implementation.

## Tech Stack & Standards

* **Language Version**: Rust 1.96 conventions & Rust 2024 Edition.
* **Linting**: Strict adherence to `#![warn(clippy::pedantic)]`.
* **Platform**: Designed specifically for macOS.

## Core Dependencies

* **`clap` (v4 with `derive` feature)**: Standard declarative command-line argument parser.
* **`chrono`**: To handle system timezone, local times, and date calculations.

## Simulation Mechanism

To ensure 100% reliability across all keyboard layouts, avoid dead-key mapping errors (like unclosed quotes), and prevent dropped characters, simulating keystrokes is performed via the macOS system pasteboard and AppleScript:

1. **Clipboard Copy**: Use `pbcopy` via piped stdin in Rust `std::process::Command` to place the raw prompt string directly into the clipboard.
2. **Keyboard Paste Simulation**: Trigger the `Cmd + V` paste keyboard event and virtual key code `36` (Return/Enter) using AppleScript:
   ```applescript
   tell application "System Events"
       keystroke "v" using command down
       key code 36
   end tell
   ```

*Note: This avoids external native library compilation errors, is extremely fast, and hooks seamlessly into the macOS window server.*

## Code Architecture

```
src/
├── main.rs         # Execution entrypoint, scheduling loop, and main orchestrator
├── args.rs         # Clap argument definition and command-line options
└── keyboard.rs     # macOS clipboard and AppleScript paste simulation logic
```
