#![warn(clippy::pedantic)]

mod args;
mod keyboard;

use args::Args;
use chrono::{Local, NaiveDate, NaiveTime, TimeZone};
use clap::Parser;

fn main() {
    let args = Args::parse();

    // 1. Parse target time (try HH:MM:SS first, then HH:MM)
    let target_time = NaiveTime::parse_from_str(&args.time, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(&args.time, "%H:%M"))
        .unwrap_or_else(|_| {
            eprintln!(
                "Error: Invalid time format. Please use HH:MM or HH:MM:SS (e.g. 06:00 or 18:30:15)."
            );
            std::process::exit(1);
        });

    // Get current local date and time
    let local_now = Local::now();
    let current_date = local_now.date_naive();
    let current_time = local_now.time();

    // 2. Parse target date
    let target_date = match args.date.as_deref() {
        Some("today") => current_date,
        Some("tomorrow") => current_date + chrono::Duration::days(1),
        Some(date_str) => {
            let Ok(d) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") else {
                eprintln!(
                    "Error: Invalid date format. Please use 'today', 'tomorrow', or 'YYYY-MM-DD'."
                );
                std::process::exit(1);
            };
            d
        }
        None => {
            if target_time >= current_time {
                current_date
            } else {
                current_date + chrono::Duration::days(1)
            }
        }
    };

    // 3. Combine date and time
    let target_naive = target_date.and_time(target_time);

    // 4. Resolve local timezone datetime
    let target_local = match local_now.timezone().from_local_datetime(&target_naive) {
        chrono::offset::LocalResult::Single(dt) => dt,
        chrono::offset::LocalResult::Ambiguous(dt1, _) => dt1,
        chrono::offset::LocalResult::None => {
            eprintln!(
                "Error: Target date/time is invalid or does not exist in local timezone."
            );
            std::process::exit(1);
        }
    };

    // 5. Calculate sleep duration
    let duration = target_local.signed_duration_since(local_now);
    let millis = duration.num_milliseconds();

    if millis > 0 {
        let left_str = format_duration_left(millis);
        println!(
            "Scheduling prompt to run at: {}{}\nPrompt: \"{}\"\nWaiting...",
            target_local.format("%Y-%m-%d %H:%M:%S"),
            left_str,
            args.prompt
        );

        if let Ok(millis_u64) = u64::try_from(millis) {
            let wait_duration = std::time::Duration::from_millis(millis_u64);
            std::thread::sleep(wait_duration);
        }
    } else {
        println!(
            "Target time {} is in the past. Executing immediately...",
            target_local.format("%Y-%m-%d %H:%M:%S")
        );
    }

    // 6. Simulate keystrokes
    if let Err(e) = keyboard::simulate_typing(&args.prompt) {
        eprintln!("Error simulating typing: {e}");
        std::process::exit(1);
    }

    println!("Prompt typed successfully.");
}

fn format_duration_left(millis: i64) -> String {
    let mut total_secs = millis / 1000;
    if total_secs <= 0 {
        return String::new();
    }

    let days = total_secs / 86_400;
    total_secs %= 86_400;

    let hours = total_secs / 3600;
    total_secs %= 3600;

    let minutes = total_secs / 60;
    let seconds = total_secs % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes}m"));
    }
    if seconds > 0 {
        parts.push(format!("{seconds}s"));
    }

    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({} left)", parts.join(" "))
    }
}
