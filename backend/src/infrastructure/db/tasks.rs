use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::task::{Task, TaskFilters};

/// Create a new task.
pub async fn create(pool: &PgPool, id: Uuid, user_id: Uuid, title: &str, description: Option<&str>, group_id: Option<Uuid>, priority: i16, due_date: Option<chrono::NaiveDate>) -> Result<Task, sqlx::Error> {
    let position = next_position(pool, user_id).await?;
    sqlx::query_as::<_, Task>(
        r#"INSERT INTO tasks (id, user_id, group_id, title, description, priority, due_date, position)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING *"#,
    )
    .bind(id)
    .bind(user_id)
    .bind(group_id)
    .bind(title)
    .bind(description)
    .bind(priority)
    .bind(due_date)
    .bind(position)
    .fetch_one(pool)
    .await
}

/// Get next position for a user's tasks.
async fn next_position(pool: &PgPool, user_id: Uuid) -> Result<i32, sqlx::Error> {
    let row: (Option<i32>,) = sqlx::query_as("SELECT MAX(position) FROM tasks WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0.unwrap_or(0) + 1)
}

/// Find task by ID (owned by user).
pub async fn find_by_id(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// List tasks for a user with optional filters.
pub async fn list(pool: &PgPool, user_id: Uuid, filters: &TaskFilters) -> Result<Vec<Task>, sqlx::Error> {
    let mut query = String::from("SELECT * FROM tasks WHERE user_id = $1");
    let mut param_idx = 2u32;

    if filters.group_id.is_some() {
        query.push_str(&format!(" AND group_id = ${param_idx}"));
        param_idx += 1;
    }
    if filters.is_completed.is_some() {
        query.push_str(&format!(" AND is_completed = ${param_idx}"));
        param_idx += 1;
    }
    if filters.priority.is_some() {
        query.push_str(&format!(" AND priority = ${param_idx}"));
        param_idx += 1;
    }
    if filters.due_before.is_some() {
        query.push_str(&format!(" AND due_date <= ${param_idx}"));
        param_idx += 1;
    }
    if filters.due_after.is_some() {
        query.push_str(&format!(" AND due_date >= ${param_idx}"));
        param_idx += 1;
    }
    if filters.search.is_some() {
        query.push_str(&format!(" AND (title ILIKE ${param_idx} OR description ILIKE ${param_idx})"));
        param_idx += 1;
    }
    if filters.tag_id.is_some() {
        query.push_str(&format!(" AND id IN (SELECT task_id FROM task_tags WHERE tag_id = ${param_idx})"));
        // param_idx += 1;
    }

    query.push_str(" ORDER BY is_completed ASC, position ASC, created_at DESC");

    let mut q = sqlx::query_as::<_, Task>(&query).bind(user_id);

    if let Some(group_id) = filters.group_id {
        q = q.bind(group_id);
    }
    if let Some(is_completed) = filters.is_completed {
        q = q.bind(is_completed);
    }
    if let Some(priority) = filters.priority {
        q = q.bind(priority);
    }
    if let Some(due_before) = filters.due_before {
        q = q.bind(due_before);
    }
    if let Some(due_after) = filters.due_after {
        q = q.bind(due_after);
    }
    if let Some(ref search) = filters.search {
        q = q.bind(format!("%{search}%"));
    }
    if let Some(tag_id) = filters.tag_id {
        q = q.bind(tag_id);
    }

    q.fetch_all(pool).await
}

/// Update a task.
pub async fn update(pool: &PgPool, id: Uuid, user_id: Uuid, title: Option<&str>, description: Option<&str>, group_id: Option<Uuid>, priority: Option<i16>, is_completed: Option<bool>, due_date: Option<chrono::NaiveDate>, position: Option<i32>) -> Result<Task, sqlx::Error> {
    // Handle completion timestamp
    let completed_at = if is_completed == Some(true) {
        Some(chrono::Utc::now())
    } else if is_completed == Some(false) {
        None
    } else {
        // Keep existing value — use a separate query
        None
    };

    sqlx::query_as::<_, Task>(
        r#"UPDATE tasks SET
            title = COALESCE($3, title),
            description = COALESCE($4, description),
            group_id = CASE WHEN $5::uuid IS NOT NULL THEN $5 ELSE group_id END,
            priority = COALESCE($6, priority),
            is_completed = COALESCE($7, is_completed),
            due_date = CASE WHEN $8::date IS NOT NULL THEN $8 ELSE due_date END,
            position = COALESCE($9, position),
            completed_at = CASE
                WHEN $7 = true THEN $10
                WHEN $7 = false THEN NULL
                ELSE completed_at
            END,
            updated_at = NOW()
           WHERE id = $1 AND user_id = $2
           RETURNING *"#,
    )
    .bind(id)
    .bind(user_id)
    .bind(title)
    .bind(description)
    .bind(group_id)
    .bind(priority)
    .bind(is_completed)
    .bind(due_date)
    .bind(position)
    .bind(completed_at)
    .fetch_one(pool)
    .await
}

/// Delete a task.
pub async fn delete(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// Set tags for a task (replace all).
pub async fn set_tags(pool: &PgPool, task_id: Uuid, tag_ids: &[Uuid]) -> Result<(), sqlx::Error> {
    // Delete existing tags
    sqlx::query("DELETE FROM task_tags WHERE task_id = $1")
        .bind(task_id)
        .execute(pool)
        .await?;

    // Insert new tags
    for tag_id in tag_ids {
        sqlx::query("INSERT INTO task_tags (task_id, tag_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(task_id)
            .bind(tag_id)
            .execute(pool)
            .await?;
    }

    Ok(())
}
