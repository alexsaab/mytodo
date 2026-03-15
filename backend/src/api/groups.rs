use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::config::Config;
use crate::domain::models::group::{CreateGroup, UpdateGroup};
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::db::groups;

/// GET /api/groups
pub async fn list(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let list = groups::list_by_user(&pool, user_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

/// POST /api/groups
pub async fn create(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<CreateGroup>,
) -> Result<HttpResponse, AppError> {
    body.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;

    let group = groups::create(
        &pool,
        Uuid::new_v4(),
        user_id,
        &body.name,
        body.color.as_deref(),
        body.icon.as_deref(),
    )
    .await?;

    Ok(HttpResponse::Created().json(group))
}

/// GET /api/groups/{id}
pub async fn get(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let group = groups::find_by_id(&pool, path.into_inner(), user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Group not found".into()))?;
    Ok(HttpResponse::Ok().json(group))
}

/// PUT /api/groups/{id}
pub async fn update(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateGroup>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let group = groups::update(
        &pool,
        path.into_inner(),
        user_id,
        body.name.as_deref(),
        body.color.as_deref(),
        body.icon.as_deref(),
        body.position,
    )
    .await?;
    Ok(HttpResponse::Ok().json(group))
}

/// DELETE /api/groups/{id}
pub async fn delete(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = auth::extract_user_id(&req, &config.jwt_secret)?;
    let deleted = groups::delete(&pool, path.into_inner(), user_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Group not found".into()));
    }
    Ok(HttpResponse::Ok().json(serde_json::json!({"deleted": true})))
}
