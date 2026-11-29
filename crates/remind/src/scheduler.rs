use crate::storage::{load_reminders, save_reminders};
use std::{process::Command, thread, time::Duration};

pub fn run() -> anyhow::Result<()> {
    println!("Remind daemon started.");

    loop {
        let mut reminders = load_reminders()?;
        let mut changed = false;

        for reminder in &mut reminders {
            if reminder.is_due() {
                let notification = Command::new("notify-send")
                    .args([
                        "-a",
                        "Remind",
                        "-u",
                        "critical",
                        "Reminder",
                        reminder.message.as_str(),
                    ])
                    .status();

                match notification {
                    Ok(status) if status.success() => {
                        reminder.trigger();
                        changed = true;

                        println!("Reminder triggered: {}", reminder.message);
                    }

                    Ok(status) => {
                        eprintln!("Notification failed for {}: {}", reminder.id, status);
                    }

                    Err(error) => {
                        eprintln!("Could not execute notify-send: {}", error);
                    }
                }
            }
        }

        if changed {
            save_reminders(&reminders)?;
        }

        thread::sleep(Duration::from_secs(5));
    }
}
