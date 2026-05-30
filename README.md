# prompt-scheduler

A minimal Rust CLI utility designed to programmatically type a prompt and press enter at a scheduled time. This is useful for automating inputs in AI coding assistants sessions (like Claude Code or Codex), or other CLI tools on macOS.

## Quick Start

### Build
Ensure you have Rust installed (Rust 1.96+ and the 2024 edition).

```bash
cargo build --release
```

### Usage
```bash
./prompt-scheduler --prompt "keep going" --time 06:00 --date today
```

## Tips & Troubleshooting

### Exclamation Marks (`!`) and `zsh` History Expansion
If you get a shell error like `zsh: event not found` when running commands containing exclamation marks, it is because your shell (`zsh`) attempts to perform history expansion on the `!` character inside double quotes.

**Use Single Quotes**: Wrap your inner prompt string with single quotes (e.g., `'echo "Automatic typing works!"'`) to prevent the shell from parsing the `!` character.

For detailed specifications, see:
- [DESIGN.md](file:///Users/leo/Dev/LeoManrique/CLI/prompt-scheduler/DESIGN.md) - User interface and functional behavior.
- [TECHNICAL.md](file:///Users/leo/Dev/LeoManrique/CLI/prompt-scheduler/TECHNICAL.md) - Technical architecture, dependencies, and implementation details.
- [ROADMAP.md](file:///Users/leo/Dev/LeoManrique/CLI/prompt-scheduler/ROADMAP.md) - Future features and enhancements.
