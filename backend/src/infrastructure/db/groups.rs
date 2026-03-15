use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::group::Group;

/// Create a group.
pub async fn create(pool: &PgPool, id: Uuid, user_id: Uuid, name: &str, color: Option<&str>, icon: Option<&str>) -> Result<Group, sqlx::Error> {
    let position: (Option<i32>,) = sqlx::query_as("SELECT MAX(position) FROM groups WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    let pos = position.0.unwrap_or(0) + 1;

    sqlx::query_as::<_, Group>(
        "INSERT INTO groups (id, user_id, name, color, icon, position) VALUES ($1, $2, $3, $4, $5, $6) RETURNING *"
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(color)
    .bind(icon)
    .bind(pos)
    .fetch_one(pool)
    .await
}

/// List groups for a user.
pub async fn list_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Group>, sqlx::Error> {
    sqlx::query_as::<_, Group>("SELECT * FROM groups WHERE user_id = $1 ORDER BY position ASC")
        .bind(user_id)
        .fetch_all(pool)
        .await
}

/// Find group by ID (owned by user).
pub async fn find_by_id(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Option<Group>, sqlx::Error> {
    sqlx::query_as::<_, Group>("SELECT * FROM groups WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// Update a group.
pub async fn update(pool: &PgPool, id: Uuid, user_id: Uuid, name: Option<&str>, color: Option<&str>, icon: Option<&str>, position: Option<i32>) -> Result<Group, sqlx::Error> {
    sqlx::query_as::<_, Group>(
        r#"UPDATE groups SET
            name = COALESCE($3, name),
            color = COALESCE($4, color),
            icon = COALESCE($5, icon),
            position = COALESCE($6, position),
            updated_at = NOW()
           WHERE id = $1 AND user_id = $2
           RETURNING *"#,
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(color)
    .bind(icon)
    .bind(position)
    .fetch_one(pool)
    .await
}

/// Delete a group.
pub async fn delete(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM groups WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}
