use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::user::User;

/// Create a new user in the database.
pub async fn create_user(pool: &PgPool, id: Uuid, email: &str, password_hash: &str, name: &str, locale: &str) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"INSERT INTO users (id, email, password_hash, name, locale)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING *"#,
    )
    .bind(id)
    .bind(email)
    .bind(password_hash)
    .bind(name)
    .bind(locale)
    .fetch_one(pool)
    .await
}

/// Find a user by email.
pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
}

/// Find a user by ID.
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Update user profile.
pub async fn update_profile(pool: &PgPool, id: Uuid, name: Option<&str>, locale: Option<&str>) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"UPDATE users
           SET name = COALESCE($2, name),
               locale = COALESCE($3, locale),
               updated_at = NOW()
           WHERE id = $1
           RETURNING *"#,
    )
    .bind(id)
    .bind(name)
    .bind(locale)
    .fetch_one(pool)
    .await
}

/// Store a refresh token hash.
pub async fn store_refresh_token(pool: &PgPool, user_id: Uuid, token_hash: &str, expires_at: chrono::DateTime<chrono::Utc>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(())
}

/// Find a refresh token by hash.
pub async fn find_refresh_token(pool: &PgPool, token_hash: &str) -> Result<Option<(Uuid, chrono::DateTime<chrono::Utc>)>, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid, chrono::DateTime<chrono::Utc>)>(
        "SELECT user_id, expires_at FROM refresh_tokens WHERE token_hash = $1"
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// Delete a refresh token by hash.
pub async fn delete_refresh_token(pool: &PgPool, token_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM refresh_tokens WHERE token_hash = $1")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

/// Delete all refresh tokens for a user.
pub async fn delete_all_refresh_tokens(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM refresh_tokens WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
