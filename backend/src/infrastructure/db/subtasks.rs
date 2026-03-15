use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::subtask::Subtask;

/// Create a subtask.
pub async fn create(pool: &PgPool, id: Uuid, task_id: Uuid, title: &str) -> Result<Subtask, sqlx::Error> {
    let position: (Option<i32>,) = sqlx::query_as("SELECT MAX(position) FROM subtasks WHERE task_id = $1")
        .bind(task_id)
        .fetch_one(pool)
        .await?;
    let pos = position.0.unwrap_or(0) + 1;

    sqlx::query_as::<_, Subtask>(
        "INSERT INTO subtasks (id, task_id, title, position) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(id)
    .bind(task_id)
    .bind(title)
    .bind(pos)
    .fetch_one(pool)
    .await
}

/// List subtasks for a task.
pub async fn list_by_task(pool: &PgPool, task_id: Uuid) -> Result<Vec<Subtask>, sqlx::Error> {
    sqlx::query_as::<_, Subtask>("SELECT * FROM subtasks WHERE task_id = $1 ORDER BY position ASC")
        .bind(task_id)
        .fetch_all(pool)
        .await
}

/// Update a subtask.
pub async fn update(pool: &PgPool, id: Uuid, task_id: Uuid, title: Option<&str>, is_completed: Option<bool>, position: Option<i32>) -> Result<Subtask, sqlx::Error> {
    sqlx::query_as::<_, Subtask>(
        r#"UPDATE subtasks SET
            title = COALESCE($3, title),
            is_completed = COALESCE($4, is_completed),
            position = COALESCE($5, position)
           WHERE id = $1 AND task_id = $2
           RETURNING *"#,
    )
    .bind(id)
    .bind(task_id)
    .bind(title)
    .bind(is_completed)
    .bind(position)
    .fetch_one(pool)
    .await
}

/// Delete a subtask.
pub async fn delete(pool: &PgPool, id: Uuid, task_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM subtasks WHERE id = $1 AND task_id = $2")
        .bind(id)
        .bind(task_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}
