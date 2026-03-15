use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::attachment::Attachment;

/// Create an attachment record.
pub async fn create(pool: &PgPool, id: Uuid, task_id: Uuid, filename: &str, original_name: &str, content_type: &str, size_bytes: i64) -> Result<Attachment, sqlx::Error> {
    sqlx::query_as::<_, Attachment>(
        "INSERT INTO attachments (id, task_id, filename, original_name, content_type, size_bytes) VALUES ($1, $2, $3, $4, $5, $6) RETURNING *"
    )
    .bind(id)
    .bind(task_id)
    .bind(filename)
    .bind(original_name)
    .bind(content_type)
    .bind(size_bytes)
    .fetch_one(pool)
    .await
}

/// List attachments for a task.
pub async fn list_by_task(pool: &PgPool, task_id: Uuid) -> Result<Vec<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>("SELECT * FROM attachments WHERE task_id = $1 ORDER BY created_at DESC")
        .bind(task_id)
        .fetch_all(pool)
        .await
}

/// Find attachment by ID.
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>("SELECT * FROM attachments WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Delete an attachment record.
pub async fn delete(pool: &PgPool, id: Uuid, task_id: Uuid) -> Result<Option<Attachment>, sqlx::Error> {
    sqlx::query_as::<_, Attachment>("DELETE FROM attachments WHERE id = $1 AND task_id = $2 RETURNING *")
        .bind(id)
        .bind(task_id)
        .fetch_optional(pool)
        .await
}
