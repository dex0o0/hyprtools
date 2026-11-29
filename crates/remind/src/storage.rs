use crate::reminder::Reminder;
use uuid::Uuid;

fn config_path() -> anyhow::Result<std::path::PathBuf> {
    let conf_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;

    let app_dir = conf_dir.join("remind");
    std::fs::create_dir_all(&app_dir)?;

    Ok(app_dir.join("reminders.json"))
}

pub fn save_reminders(reminders: &[Reminder]) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(reminders)?;
    std::fs::write(config_path()?, json)?;
    Ok(())
}

pub fn load_reminders() -> anyhow::Result<Vec<Reminder>> {
    match std::fs::read_to_string(config_path()?) {
        Ok(contents) => {
            let reminders = serde_json::from_str(&contents)?;
            Ok(reminders)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.into()),
    }
}

pub fn remove_reminder_by_identifier(reminders: &mut Vec<Reminder>, identifier: &str) -> usize {
    let target_id = Uuid::parse_str(identifier).ok();
    let old_len = reminders.len();

    reminders.retain(|reminder| {
        if let Some(id) = target_id {
            reminder.id != id
        } else {
            reminder.message != identifier
        }
    });

    old_len - reminders.len()
}
