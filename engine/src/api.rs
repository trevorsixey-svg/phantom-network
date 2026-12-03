use crate::{model::*, state::AppState};
use axum::{extract::{Path, State}, http::{header, HeaderValue, Method, StatusCode}, routing::{get, post, patch}, Json, Router};
use chrono::Utc;
use serde::Deserialize;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RefreshRequest { pub count: Option<usize> }
#[derive(Deserialize)]
pub struct StatusRequest { pub status: IncidentStatus, pub owner: Option<String>, pub note: Option<String> }

pub fn router(state: AppState) -> Router {
    Router::new().route("/health", get(health)).route("/api/metrics", get(metrics))
        .route("/api/events", get(events)).route("/api/alerts", get(alerts))
        .route("/api/incidents", get(incidents)).route("/api/incidents/:id", patch(update_incident))
        .route("/api/lab/refresh", post(refresh_lab))
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin([
                    HeaderValue::from_static("http://localhost:3000"),
                    HeaderValue::from_static("http://127.0.0.1:3000"),
                ])
                .allow_methods([Method::GET, Method::POST, Method::PATCH])
                .allow_headers([header::CONTENT_TYPE]),
        )
        .layer(TraceLayer::new_for_http())
}
async fn health() -> Json<serde_json::Value> { Json(serde_json::json!({"status":"ok","service":"phantom-network-engine","mode":"simulated-lab"})) }
async fn metrics(State(state): State<AppState>) -> Json<Metrics> {
    let s=state.inner.read().unwrap(); Json(Metrics {
        events_total:s.events.len(), alerts_total:s.alerts.len(),
        open_incidents:s.incidents.iter().filter(|i| i.status==IncidentStatus::Open || i.status==IncidentStatus::Investigating).count(),
        simulated_events:s.events.iter().filter(|e|e.source==EventSource::Simulated).count(),
        denied_events:s.events.iter().filter(|e|e.action=="denied").count(),
        bytes_total:s.events.iter().map(|e|e.bytes).sum(),
        high_critical_alerts:s.alerts.iter().filter(|a|a.severity==Severity::High||a.severity==Severity::Critical).count()
    })
}
async fn events(State(state): State<AppState>) -> Json<Vec<NetworkEvent>> { Json(state.inner.read().unwrap().events.clone()) }
async fn alerts(State(state): State<AppState>) -> Json<Vec<Alert>> { Json(state.inner.read().unwrap().alerts.clone()) }
async fn incidents(State(state): State<AppState>) -> Json<Vec<Incident>> { Json(state.inner.read().unwrap().incidents.clone()) }
async fn refresh_lab(State(state): State<AppState>, Json(req): Json<RefreshRequest>) -> Json<serde_json::Value> {
    let count=req.count.unwrap_or(240).clamp(20,2000); state.refresh_lab(count);
    Json(serde_json::json!({"status":"refreshed","events":count,"source":"simulated"}))
}
async fn update_incident(State(state): State<AppState>, Path(id): Path<Uuid>, Json(req): Json<StatusRequest>) -> Result<Json<Incident>,StatusCode> {
    let mut store=state.inner.write().map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?;
    let incident=store.incidents.iter_mut().find(|i|i.id==id).ok_or(StatusCode::NOT_FOUND)?;
    incident.status=req.status; if req.owner.is_some(){incident.owner=req.owner;}
    if let Some(note)=req.note { if !note.trim().is_empty(){incident.notes.push(note.chars().take(500).collect());} }
    incident.updated_at=Utc::now(); Ok(Json(incident.clone()))
}
