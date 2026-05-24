use axum::{
    Router,
    routing::get,
    extract::{State, WebSocketUpgrade},
    extract::ws::{WebSocket, Message},
    response::{IntoResponse, Json},
};
use std::sync::Arc;
use tokio::sync::{RwLock, broadcast};
use serde::{Deserialize, Serialize};
use tower_http::cors::{CorsLayer, Any};
use crate::core::events::SimEvent;

/// Shared state accessible from API handlers.
#[derive(Clone)]
pub struct ApiState {
    pub world_state: Arc<RwLock<WorldSnapshot>>,
    pub event_tx: broadcast::Sender<SimEvent>,
    pub world_map: Arc<WorldMapResponse>,
}

/// Static world terrain data (sent once, never changes).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldMapResponse {
    pub width: u32,
    pub height: u32,
    /// base64-encoded Vec<u8>: biome per tile, row-major (y*width+x)
    /// 0=Mountain, 1=Forest, 2=River, 3=Plains, 4=Desert
    pub biomes: String,
    /// base64-encoded Vec<u8>: elevation per tile scaled 0-255
    pub elevations: String,
}

/// Point-in-time snapshot of the simulation for the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorldSnapshot {
    pub tick: u64,
    pub year: f64,
    pub season: String,
    pub population: usize,
    pub group_count: usize,
    pub avatars: Vec<AvatarSummary>,
    pub groups: Vec<GroupSummary>,
    pub recent_events: Vec<EventSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarSummary {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub age: f32,
    pub stage: String,
    pub sex: String,
    pub hp: f32,
    pub group_id: Option<u64>,
    pub dominant_belief: Option<String>,
    pub action: Option<String>,
    pub stress: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupSummary {
    pub id: u64,
    pub name: String,
    pub size: usize,
    pub leader_id: Option<u64>,
    pub culture_tags: Vec<String>,
    pub at_war_with: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventSummary {
    pub tick: u64,
    pub kind: String,
    pub data: serde_json::Value,
}

pub fn build_router(state: ApiState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/state",   get(get_state))
        .route("/api/avatars", get(get_avatars))
        .route("/api/groups",  get(get_groups))
        .route("/api/events",  get(get_events))
        .route("/api/world",   get(get_world))
        .route("/ws/live",     get(ws_handler))
        .route("/health",      get(health))
        .layer(cors)
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

async fn get_state(State(state): State<ApiState>) -> impl IntoResponse {
    let snapshot = state.world_state.read().await;
    Json(serde_json::json!({
        "tick":       snapshot.tick,
        "year":       snapshot.year,
        "season":     snapshot.season,
        "population": snapshot.population,
        "groups":     snapshot.group_count,
    }))
}

async fn get_avatars(State(state): State<ApiState>) -> impl IntoResponse {
    let snapshot = state.world_state.read().await;
    Json(snapshot.avatars.clone())
}

async fn get_groups(State(state): State<ApiState>) -> impl IntoResponse {
    let snapshot = state.world_state.read().await;
    Json(snapshot.groups.clone())
}

async fn get_events(State(state): State<ApiState>) -> impl IntoResponse {
    let snapshot = state.world_state.read().await;
    Json(snapshot.recent_events.clone())
}

async fn get_world(State(state): State<ApiState>) -> impl IntoResponse {
    Json(state.world_map.as_ref().clone())
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<ApiState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: ApiState) {
    let mut rx = state.event_tx.subscribe();

    {
        let snapshot = state.world_state.read().await;
        if let Ok(json) = serde_json::to_string(&*snapshot) {
            if socket.send(Message::Text(json)).await.is_err() {
                return;
            }
        }
    }

    loop {
        match rx.recv().await {
            Ok(event) => {
                let summary = EventSummary {
                    tick: event.tick,
                    kind: format!("{:?}", event.kind),
                    data: event.data,
                };
                if let Ok(json) = serde_json::to_string(&summary) {
                    if socket.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => {
                let snapshot = state.world_state.read().await;
                if let Ok(json) = serde_json::to_string(&*snapshot) {
                    let _ = socket.send(Message::Text(json)).await;
                }
            }
            Err(_) => break,
        }
    }
}
