use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Reminder type: notification, alarm, or email.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "reminder_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ReminderType {
    Notification,
    Alarm,
    Email,
}

/// Reminder entity.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Reminder {
    pub id: Uuid,
    pub task_id: Uuid,
    pub remind_at: DateTime<Utc>,
    pub reminder_type: ReminderType,
    pub is_sent: bool,
    pub created_at: DateTime<Utc>,
}

/// DTO for creating a reminder.
#[derive(Debug, Deserialize)]
pub struct CreateReminder {
    pub remind_at: DateTime<Utc>,
    pub reminder_type: ReminderType,
}

/// DTO for updating a reminder.
#[derive(Debug, Deserialize)]
pub struct UpdateReminder {
    pub remind_at: Option<DateTime<Utc>>,
    pub reminder_type: Option<ReminderType>,
}
