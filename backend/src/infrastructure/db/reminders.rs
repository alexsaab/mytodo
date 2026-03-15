use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::models::reminder::{Reminder, ReminderType};

/// Pending reminder with user email and task title.
#[derive(Debug, sqlx::FromRow)]
pub struct PendingReminder {
    // Reminder fields
    pub id: Uuid,
    pub task_id: Uuid,
    pub remind_at: DateTime<Utc>,
    pub reminder_type: ReminderType,
    pub is_sent: bool,
    pub created_at: DateTime<Utc>,
    // Joined fields
    pub email: String,
    pub title: String,
    pub user_id: Uuid,
}

/// Create a reminder.
pub async fn create(pool: &PgPool, id: Uuid, task_id: Uuid, remind_at: DateTime<Utc>, reminder_type: &ReminderType) -> Result<Reminder, sqlx::Error> {
    sqlx::query_as::<_, Reminder>(
        "INSERT INTO reminders (id, task_id, remind_at, reminder_type) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(id)
    .bind(task_id)
    .bind(remind_at)
    .bind(reminder_type)
    .fetch_one(pool)
    .await
}

/// List reminders for a task.
pub async fn list_by_task(pool: &PgPool, task_id: Uuid) -> Result<Vec<Reminder>, sqlx::Error> {
    sqlx::query_as::<_, Reminder>("SELECT * FROM reminders WHERE task_id = $1 ORDER BY remind_at ASC")
        .bind(task_id)
        .fetch_all(pool)
        .await
}

/// Get pending reminders that need to be sent (with user email and task title).
pub async fn get_pending(pool: &PgPool) -> Result<Vec<PendingReminder>, sqlx::Error> {
    sqlx::query_as::<_, PendingReminder>(
        r#"SELECT r.id, r.task_id, r.remind_at, r.reminder_type, r.is_sent, r.created_at,
                  u.email, t.title, t.user_id
           FROM reminders r
           JOIN tasks t ON r.task_id = t.id
           JOIN users u ON t.user_id = u.id
           WHERE r.is_sent = false AND r.remind_at <= NOW()
           ORDER BY r.remind_at ASC
           LIMIT 100"#,
    )
    .fetch_all(pool)
    .await
}

/// Mark a reminder as sent.
pub async fn mark_sent(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE reminders SET is_sent = true WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Update a reminder.
pub async fn update(pool: &PgPool, id: Uuid, task_id: Uuid, remind_at: Option<DateTime<Utc>>, reminder_type: Option<&ReminderType>) -> Result<Reminder, sqlx::Error> {
    sqlx::query_as::<_, Reminder>(
        r#"UPDATE reminders SET
            remind_at = COALESCE($3, remind_at),
            reminder_type = COALESCE($4, reminder_type),
            is_sent = false
           WHERE id = $1 AND task_id = $2
           RETURNING *"#,
    )
    .bind(id)
    .bind(task_id)
    .bind(remind_at)
    .bind(reminder_type)
    .fetch_one(pool)
    .await
}

/// Delete a reminder.
pub async fn delete(pool: &PgPool, id: Uuid, task_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM reminders WHERE id = $1 AND task_id = $2")
        .bind(id)
        .bind(task_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}
