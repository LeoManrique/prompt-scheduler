use std::io::Write;
use std::process::{Command, Stdio};

/// Simulates typing the given prompt and then pressing the enter key on macOS.
///
/// To ensure 100% reliability across all keyboard layouts, prevent dead-key issues,
/// and avoid dropped characters, this copies the prompt to the system clipboard
/// via `pbcopy` and simulates a `Cmd + V` (paste) followed by a `Return` keystroke.
///
/// # Errors
///
/// Returns an error if writing to `pbcopy` or running `osascript` fails.
pub fn simulate_typing(prompt: &str) -> std::io::Result<()> {
    // 1. Copy the prompt to the macOS clipboard using `pbcopy`
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes())?;
    }

    let status = child.wait()?;
    if !status.success() {
        return Err(std::io::Error::other("pbcopy failed to set clipboard"));
    }

    // 2. Trigger Cmd+V (Paste) and Return (Key Code 36) using AppleScript
    let script = r#"tell application "System Events"
        keystroke "v" using command down
        key code 36
    end tell"#;

    let status = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .status()?;

    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other("osascript paste execution failed"))
    }
}
