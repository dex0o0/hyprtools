use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone};
use clap::{Parser, Subcommand};

use remind::{
    reminder::Reminder,
    storage::{load_reminders, remove_reminder_by_identifier, save_reminders},
};

fn parse_datetime(input: &str) -> anyhow::Result<DateTime<Local>> {
    let naive = NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M")?;

    Local
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| anyhow::anyhow!("Invalid or ambiguous local datetime"))
}

fn parse_relative_datetime(input: &str) -> anyhow::Result<DateTime<Local>> {
    let split_at = input
        .find(|c: char| !c.is_ascii_digit())
        .ok_or_else(|| anyhow::anyhow!("Invalid duration"))?;

    let (amount, unit) = input.split_at(split_at);

    let amount: i64 = amount.parse()?;

    if amount <= 0 {
        anyhow::bail!("Duration must be greater than zero");
    }

    let duration = match unit {
        "s" | "sec" => Duration::seconds(amount),
        "m" | "min" => Duration::minutes(amount),
        "h" | "hr" => Duration::hours(amount),
        "d" | "day" | "days" => Duration::days(amount),
        "w" | "week" | "weeks" => Duration::weeks(amount),
        _ => anyhow::bail!("Unsupported duration unit: {unit}"),
    };

    Ok(Local::now() + duration)
}

//<===============clap============>
#[derive(Parser)]
#[command(name = "remind", about = "A simple reminder manager")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(name = "add", about = "add new reminder")]
    Add {
        #[arg(help = "Message for reminder")]
        msg: String,

        #[arg(
            short = 'i',
            long = "in",
            value_name = "DURATION",
            conflicts_with = "at",
            required_unless_present = "at"
        )]
        after: Option<String>,

        #[arg(
            long = "at",
            value_name = "DATETIME",
            conflicts_with = "after",
            required_unless_present = "after"
        )]
        at: Option<String>,
    },
    #[command(name = "ls", about = "list all reminder")]
    List {
        #[arg(long)]
        json: bool,
    },
    #[command(name = "rm", about = "remove a reminder")]
    Remove { identifier: String },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Add { msg, after, at } => {
            let scheduled_at = match (at.as_deref(), after.as_deref()) {
                (Some(value), None) => parse_datetime(value)?,
                (None, Some(value)) => parse_relative_datetime(value)?,
                _ => anyhow::bail!("Provide either --at or --in"),
            };

            let mut reminders = load_reminders()?;

            reminders.push(Reminder::new(msg, scheduled_at));

            save_reminders(&reminders)?;

            println!("Reminder added successfully!");
        }
        Commands::List { json } => {
            let reminders = load_reminders()?;

            if json {
                println!("{}", serde_json::to_string_pretty(&reminders)?);
            } else if reminders.is_empty() {
                println!("No reminders found.");
            } else {
                println!(
                    "{:<36}  {:<12} {:<20} MESSAGE",
                    "ID", "STATUS", "SCHEDULED AT"
                );

                println!("{}", "-".repeat(100));

                for reminder in &reminders {
                    println!(
                        "{:<40}  {:<12} {:<20} {}",
                        reminder.id,
                        format!("{:?}", reminder.status),
                        reminder.scheduled_at.format("%Y-%m-%d %H:%M"),
                        reminder.message
                    );
                }
            }
        }
        Commands::Remove { identifier } => {
            let mut reminders = load_reminders()?;

            let removed = remove_reminder_by_identifier(&mut reminders, &identifier);

            if removed > 0 {
                save_reminders(&reminders)?;
                println!("{removed} reminder(s) removed.");
            } else {
                println!("No matching reminder found.");
            }
        }
    }
    Ok(())
}
