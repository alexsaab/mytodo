use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;
use argon2::{Argon2, PasswordHasher, PasswordVerifier, PasswordHash, password_hash::SaltString};

use crate::config::Config;
use crate::domain::models::user::{AuthResponse, CreateUser, LoginRequest, UpdateProfile, UserProfile};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::users;

/// POST /api/auth/register
pub async fn register(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<CreateUser>,
) -> Result<HttpResponse, AppError> {
    body.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;

    // Check if email is already taken
    if users::find_by_email(&pool, &body.email).await?.is_some() {
        return Err(AppError::Conflict("Email already registered".into()));
    }

    // Hash password using argon2 v0.5 API
    let salt = SaltString::generate(&mut rand::thread_rng());
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {e}")))?
        .to_string();

    let user_id = Uuid::new_v4();
    let locale = body.locale.as_deref().unwrap_or(&config.default_locale);
    let user = users::create_user(&pool, user_id, &body.email, &password_hash, &body.name, locale).await?;

    // Generate tokens
    let access_token = auth::generate_access_token(user.id, &config.jwt_secret, config.jwt_expiration_hours)?;
    let refresh_token = auth::generate_refresh_token(user.id, &config.jwt_secret, config.jwt_refresh_expiration_days)?;

    // Store refresh token
    let token_hash = auth::hash_token(&refresh_token);
    let expires_at = chrono::Utc::now() + chrono::Duration::days(config.jwt_refresh_expiration_days);
    users::store_refresh_token(&pool, user.id, &token_hash, expires_at).await?;

    Ok(HttpResponse::Created().json(AuthResponse {
        access_token,
        refresh_token,
        user: UserProfile::from(user),
    }))
}

/// POST /api/auth/login
pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let user = users::find_by_email(&pool, &body.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

    // Verify password using argon2 v0.5 API
    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;
    Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;

    // Generate tokens
    let access_token = auth::generate_access_token(user.id, &config.jwt_secret, config.jwt_expiration_hours)?;
    let refresh_token = auth::generate_refresh_token(user.id, &config.jwt_secret, config.jwt_refresh_expiration_days)?;

    // Store refresh token
    let token_hash = auth::hash_token(&refresh_token);
    let expires_at = chrono::Utc::now() + chrono::Duration::days(config.jwt_refresh_expiration_days);
    users::store_refresh_token(&pool, user.id, &token_hash, expires_at).await?;

    Ok(HttpResponse::Ok().json(AuthResponse {
        access_token,
        refresh_token,
        user: UserProfile::from(user),
    }))
}

/// POST /api/auth/refresh
pub async fn refresh_token(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse, AppError> {
    let old_refresh = body
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("refresh_token is required".into()))?;

    // Validate the old refresh token
    let claims = auth::validate_token(old_refresh, &config.jwt_secret)?;
    if claims.token_type != "refresh" {
        return Err(AppError::Unauthorized("Invalid token type".into()));
    }

    // Check stored token
    let token_hash = auth::hash_token(old_refresh);
    let stored = users::find_refresh_token(&pool, &token_hash)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Refresh token not found".into()))?;

    if stored.1 < chrono::Utc::now() {
        users::delete_refresh_token(&pool, &token_hash).await?;
        return Err(AppError::Unauthorized("Refresh token expired".into()));
    }

    // Delete old refresh token
    users::delete_refresh_token(&pool, &token_hash).await?;

    // Generate new tokens
    let user_id = claims.sub;
    let access_token = auth::generate_access_token(user_id, &config.jwt_secret, config.jwt_expiration_hours)?;
    let new_refresh = auth::generate_refresh_token(user_id, &config.jwt_secret, config.jwt_refresh_expiration_days)?;

    // Store new refresh token
    let new_hash = auth::hash_token(&new_refresh);
    let expires_at = chrono::Utc::now() + chrono::Duration::days(config.jwt_refresh_expiration_days);
    users::store_refresh_token(&pool, user_id, &new_hash, expires_at).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "access_token": access_token,
        "refresh_token": new_refresh,
    })))
}

/// POST /api/auth/logout
pub async fn logout(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    users::delete_all_refresh_tokens(&pool, user_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Logged out"})))
}

/// GET /api/auth/profile
pub async fn get_profile(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let user = users::find_by_id(&pool, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;
    Ok(HttpResponse::Ok().json(UserProfile::from(user)))
}

/// PUT /api/auth/profile
pub async fn update_profile(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<UpdateProfile>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let user = users::update_profile(
        &pool,
        user_id,
        body.name.as_deref(),
        body.locale.as_deref(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(UserProfile::from(user)))
}
