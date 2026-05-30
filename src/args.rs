use clap::Parser;

/// Command line arguments for the scheduler.
#[derive(Parser, Debug)]
#[command(
    version,
    about = "Schedules and types a prompt programmatically on macOS",
    long_about = None
)]
pub struct Args {
    /// The text prompt to type when the scheduled time arrives
    #[arg(short, long)]
    pub prompt: String,

    /// Target execution time in HH:MM format (24-hour clock, e.g. 14:30)
    #[arg(short, long)]
    pub time: String,

    /// Target execution date (today, tomorrow, or YYYY-MM-DD)
    #[arg(short, long)]
    pub date: Option<String>,
}
