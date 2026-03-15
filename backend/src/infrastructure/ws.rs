use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use actix_ws::Session;

/// WebSocket event types.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", content = "data")]
pub enum WsEvent {
    #[serde(rename = "task_created")]
    TaskCreated(serde_json::Value),
    #[serde(rename = "task_updated")]
    TaskUpdated(serde_json::Value),
    #[serde(rename = "task_deleted")]
    TaskDeleted { id: Uuid },
    #[serde(rename = "reminder")]
    Reminder(serde_json::Value),
    #[serde(rename = "ping")]
    Ping,
}

/// Manages active WebSocket connections per user.
#[derive(Clone, Default)]
pub struct WsManager {
    connections: Arc<RwLock<HashMap<Uuid, Vec<Session>>>>,
}

impl WsManager {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new WebSocket session for a user.
    pub async fn add_session(&self, user_id: Uuid, session: Session) {
        let mut conns = self.connections.write().await;
        conns.entry(user_id).or_default().push(session);
        log::info!("WebSocket connected for user {user_id}");
    }

    /// Remove a session (on disconnect).
    pub async fn remove_session(&self, user_id: Uuid, session_idx: usize) {
        let mut conns = self.connections.write().await;
        if let Some(sessions) = conns.get_mut(&user_id) {
            if session_idx < sessions.len() {
                sessions.remove(session_idx);
            }
            if sessions.is_empty() {
                conns.remove(&user_id);
            }
        }
        log::info!("WebSocket disconnected for user {user_id}");
    }

    /// Send an event to all sessions of a user.
    pub async fn send_to_user(&self, user_id: Uuid, event: &WsEvent) {
        let mut conns = self.connections.write().await;
        if let Some(sessions) = conns.get_mut(&user_id) {
            let msg = serde_json::to_string(event).unwrap_or_default();
            let mut closed = vec![];
            for (idx, session) in sessions.iter_mut().enumerate() {
                if session.text(msg.clone()).await.is_err() {
                    closed.push(idx);
                }
            }
            // Remove closed sessions (in reverse to preserve indices)
            for idx in closed.into_iter().rev() {
                sessions.remove(idx);
            }
        }
    }
}
