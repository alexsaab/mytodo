use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::Message;
use futures_util::StreamExt;
use sqlx::PgPool;

use crate::config::Config;
use crate::errors::AppError;
use crate::infrastructure::auth;
use crate::infrastructure::ws::WsManager;

/// GET /api/ws — WebSocket upgrade handler.
/// Connect with: ws://host/api/ws?token=<access_token>
pub async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    _pool: web::Data<PgPool>,
    config: web::Data<Config>,
    ws_mgr: web::Data<WsManager>,
) -> Result<HttpResponse, AppError> {
    // Extract token from query param
    let query: std::collections::HashMap<String, String> =
        serde_urlencoded::from_str(req.query_string()).unwrap_or_default();

    let token = query
        .get("token")
        .ok_or_else(|| AppError::Unauthorized("Token required for WebSocket".into()))?;

    let claims = auth::validate_token(token, &config.jwt_secret)?;
    let user_id = claims.sub;

    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, stream)
        .map_err(|e| AppError::Internal(format!("WebSocket upgrade failed: {e}")))?;

    let ws_mgr_clone = ws_mgr.get_ref().clone();

    // Spawn WebSocket handler task
    actix_rt::spawn(async move {
        ws_mgr_clone.add_session(user_id, session.clone()).await;

        while let Some(Ok(msg)) = msg_stream.next().await {
            match msg {
                Message::Ping(bytes) => {
                    let _ = session.pong(&bytes).await;
                }
                Message::Text(text) => {
                    // Echo back for now; could parse commands
                    let _ = session.text(text.to_string()).await;
                }
                Message::Close(_) => {
                    break;
                }
                _ => {}
            }
        }

        // Note: Simplified cleanup. In production, track session index.
        log::info!("WebSocket closed for user {user_id}");
    });

    Ok(response)
}
