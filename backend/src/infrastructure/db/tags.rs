use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::tag::Tag;

/// Create a tag.
pub async fn create(pool: &PgPool, id: Uuid, user_id: Uuid, name: &str, color: Option<&str>) -> Result<Tag, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "INSERT INTO tags (id, user_id, name, color) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(color)
    .fetch_one(pool)
    .await
}

/// List tags for a user.
pub async fn list_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>("SELECT * FROM tags WHERE user_id = $1 ORDER BY name ASC")
        .bind(user_id)
        .fetch_all(pool)
        .await
}

/// Find tag by ID (owned by user).
pub async fn find_by_id(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>("SELECT * FROM tags WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// Get tags for a task.
pub async fn get_for_task(pool: &PgPool, task_id: Uuid) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        "SELECT t.* FROM tags t INNER JOIN task_tags tt ON t.id = tt.tag_id WHERE tt.task_id = $1 ORDER BY t.name ASC"
    )
    .bind(task_id)
    .fetch_all(pool)
    .await
}

/// Update a tag.
pub async fn update(pool: &PgPool, id: Uuid, user_id: Uuid, name: Option<&str>, color: Option<&str>) -> Result<Tag, sqlx::Error> {
    sqlx::query_as::<_, Tag>(
        r#"UPDATE tags SET
            name = COALESCE($3, name),
            color = COALESCE($4, color)
           WHERE id = $1 AND user_id = $2
           RETURNING *"#,
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(color)
    .fetch_one(pool)
    .await
}

/// Delete a tag.
pub async fn delete(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tags WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}
