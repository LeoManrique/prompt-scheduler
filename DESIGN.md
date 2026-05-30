# Functional Design

This document details the user interface, argument specifications, and behavioral logic of `prompt-scheduler`.

## Prerequisites

* **System Awake State**: The application does **not** manage system power states, prevent sleep, or wake the computer. It relies on the system remaining awake (via tools like Amphetamine, the built-in `caffeinate` utility, or macOS settings) to trigger on time.
* **macOS Permissions**: Since pasting is simulated, macOS requires Accessibility / UI Automation permissions to be granted to the application executing the binary. Performing a test in advance is recommended.

## Command-Line Interface (CLI)

The CLI is invoked as follows:

```bash
./prompt-scheduler --prompt <PROMPT> --time <HH:MM or HH:MM:SS> [--date <DATE>]
```

### Arguments

| Option | Short | Type | Description |
| :--- | :--- | :--- | :--- |
| `--prompt` | `-p` | String | **Required.** The text content to be typed/pasted. |
| `--time` | `-t` | String | **Required.** Target time in `HH:MM` or `HH:MM:SS` format (24-hour clock). |
| `--date` | `-d` | String | **Optional.** Scheduled date. Supports `today`, `tomorrow`, or `YYYY-MM-DD`. |

## Behavioral Logic

### 1. Date Defaults and Resolution
When `--date` is omitted, the application resolves the target date as follows:
* Compare the requested `--time` with the current system local time.
* If the requested `--time` is **later than or equal to** the current system local time, the target date defaults to **today**.
* If the requested `--time` is **earlier than** the current system local time, the target date defaults to **tomorrow**.

### 2. Execution Flow
1. **Validation**: Parse the CLI arguments, ensuring formats for time (`HH:MM` or `HH:MM:SS`) and date are correct.
2. **Scheduling**: Calculate target date-time and print remaining time countdown.
3. **Sleep**: Block execution/sleep until the target date-time is reached.
4. **Input Simulation**: 
   * Copy the prompt string directly to the macOS clipboard using `pbcopy` (preventing character drops and layout translation bugs).
   * Trigger the macOS `Cmd + V` paste keyboard event via AppleScript.
   * Simulate a keystroke of the `Return` (Enter) key.
   * Exit the program.
