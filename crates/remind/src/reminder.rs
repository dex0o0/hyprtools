use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reminder {
    pub id: Uuid,
    pub message: String,
    pub scheduled_at: DateTime<Local>,
    pub status: ReminderStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReminderStatus {
    Pending,
    Triggered,
    Complete,
}

impl Reminder {
    pub fn new(msg: String, scheduled_at: DateTime<Local>) -> Self {
        let id = Uuid::new_v4();
        let status = ReminderStatus::Pending;
        Reminder {
            id,
            message: msg,
            scheduled_at,
            status,
        }
    }
    pub fn trigger(&mut self) {
        if self.status == ReminderStatus::Pending {
            self.status = ReminderStatus::Triggered
        }
    }
    pub fn complete(&mut self) {
        if self.status == ReminderStatus::Triggered {
            self.status = ReminderStatus::Complete
        }
    }
    pub fn is_pending(&self) -> bool {
        self.status == ReminderStatus::Pending
    }
    pub fn is_due(&self) -> bool {
        self.is_pending() && Local::now() >= self.scheduled_at
    }
}

pub fn remove_reminder(reminders: &mut Vec<Reminder>, targt_id: Uuid) {
    reminders.retain(|reminder| reminder.id != targt_id);
}
