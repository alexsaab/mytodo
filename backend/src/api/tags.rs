use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::domain::models::tag::{CreateTag, UpdateTag};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::tags;

/// GET /api/tags
pub async fn list(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let list = tags::list_by_user(&pool, user_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

/// POST /api/tags
pub async fn create(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<CreateTag>,
) -> Result<HttpResponse, AppError> {
    body.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;

    let tag = tags::create(
        &pool,
        Uuid::new_v4(),
        user_id,
        &body.name,
        body.color.as_deref(),
    )
    .await?;

    Ok(HttpResponse::Created().json(tag))
}

/// PUT /api/tags/{id}
pub async fn update(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateTag>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let tag = tags::update(
        &pool,
        path.into_inner(),
        user_id,
        body.name.as_deref(),
        body.color.as_deref(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(tag))
}

/// DELETE /api/tags/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let deleted = tags::delete(&pool, path.into_inner(), user_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Tag not found".into()));
    }
    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
