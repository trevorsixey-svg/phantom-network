use crate::{
    model::*,
    pcap::{parse_pcap, MAX_CAPTURE_BYTES},
    state::AppState,
};
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub count: Option<usize>,
}

#[derive(Deserialize)]
pub struct StatusRequest {
    pub status: IncidentStatus,
    pub owner: Option<String>,
    pub note: Option<String>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

type ApiError = (StatusCode, Json<ErrorBody>);

fn api_error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(ErrorBody {
            error: message.into(),
        }),
    )
}

pub fn router(state: AppState) -> Router {
    let allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,http://127.0.0.1:3000".to_string())
        .split(',')
        .filter_map(|origin| origin.trim().parse::<HeaderValue>().ok())
        .collect::<Vec<_>>();

    Router::new()
        .route("/health", get(health))
        .route("/api/metrics", get(metrics))
        .route("/api/events", get(events))
        .route("/api/alerts", get(alerts))
        .route("/api/incidents", get(incidents))
        .route("/api/incidents/:id", patch(update_incident))
        .route("/api/lab/refresh", post(refresh_lab))
        .route("/api/forensics/pcap", post(import_pcap))
        .route("/api/forensics/imports", get(pcap_imports))
        .with_state(state)
        .layer(DefaultBodyLimit::max(MAX_CAPTURE_BYTES))
        .layer(
            CorsLayer::new()
                .allow_origin(allowed_origins)
                .allow_methods([Method::GET, Method::POST, Method::PATCH])
                .allow_headers([
                    header::CONTENT_TYPE,
                    HeaderName::from_static("x-phantom-authorized"),
                    HeaderName::from_static("x-phantom-capture-scope"),
                    HeaderName::from_static("x-phantom-filename"),
                ]),
        )
        .layer(TraceLayer::new_for_http())
}

async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "phantom-network-engine",
        "mode": "defensive-lab-and-offline-forensics",
        "read_only": state.read_only
    }))
}

async fn metrics(State(state): State<AppState>) -> Json<Metrics> {
    let store = state.inner.read().unwrap();
    Json(Metrics {
        events_total: store.events.len(),
        alerts_total: store.alerts.len(),
        open_incidents: store
            .incidents
            .iter()
            .filter(|incident| {
                incident.status == IncidentStatus::Open
                    || incident.status == IncidentStatus::Investigating
            })
            .count(),
        simulated_events: store
            .events
            .iter()
            .filter(|event| event.source == EventSource::Simulated)
            .count(),
        offline_imported_events: store
            .events
            .iter()
            .filter(|event| event.source == EventSource::OfflineImport)
            .count(),
        denied_events: store
            .events
            .iter()
            .filter(|event| event.action == "denied")
            .count(),
        bytes_total: store.events.iter().map(|event| event.bytes).sum(),
        high_critical_alerts: store
            .alerts
            .iter()
            .filter(|alert| {
                alert.severity == Severity::High || alert.severity == Severity::Critical
            })
            .count(),
    })
}

async fn events(State(state): State<AppState>) -> Json<Vec<NetworkEvent>> {
    Json(state.inner.read().unwrap().events.clone())
}

async fn alerts(State(state): State<AppState>) -> Json<Vec<Alert>> {
    Json(state.inner.read().unwrap().alerts.clone())
}

async fn incidents(State(state): State<AppState>) -> Json<Vec<Incident>> {
    Json(state.inner.read().unwrap().incidents.clone())
}

async fn refresh_lab(
    State(state): State<AppState>,
    Json(request): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if state.read_only {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "This public demo is read-only",
        ));
    }
    let count = request.count.unwrap_or(240).clamp(20, 2000);
    state.refresh_lab(count);
    Ok(Json(serde_json::json!({
        "status": "refreshed",
        "events": count,
        "source": "simulated"
    })))
}

async fn pcap_imports(State(state): State<AppState>) -> Json<Vec<PcapImportSummary>> {
    Json(state.imports())
}

async fn import_pcap(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<PcapImportSummary>), ApiError> {
    if state.read_only {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "PCAP uploads are disabled in the public read-only demo",
        ));
    }

    let confirmed = headers
        .get("x-phantom-authorized")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    if !confirmed {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "Explicit authorization confirmation is required before importing a capture",
        ));
    }

    let capture_scope = headers
        .get("x-phantom-capture-scope")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "Provide the authorised capture scope (for example, an isolated lab network)",
            )
        })?;
    if capture_scope.len() > 200 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Capture scope must be 200 characters or fewer",
        ));
    }

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream");
    if content_type != "application/vnd.tcpdump.pcap" && content_type != "application/octet-stream"
    {
        return Err(api_error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Use a classic PCAP file with application/vnd.tcpdump.pcap content type",
        ));
    }

    if body.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "The capture file is empty",
        ));
    }
    if body.len() > MAX_CAPTURE_BYTES {
        return Err(api_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Capture exceeds the 25 MiB upload limit",
        ));
    }

    let raw_filename = headers
        .get("x-phantom-filename")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("capture.pcap");
    let filename: String = raw_filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("capture.pcap")
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
        .take(120)
        .collect();
    let filename = if filename.is_empty() {
        "capture.pcap".to_string()
    } else {
        filename
    };

    let parsed = parse_pcap(&body)
        .map_err(|message| api_error(StatusCode::UNPROCESSABLE_ENTITY, message))?;
    if parsed.events.is_empty() {
        return Err(api_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "No supported Ethernet IPv4/IPv6 packets with network metadata were found",
        ));
    }

    let events_created = parsed.events.len();
    let mut assets = HashSet::new();
    let mut protocol_counts = BTreeMap::new();
    let mut bytes_total = 0u64;
    for event in &parsed.events {
        assets.insert(event.src_ip.clone());
        assets.insert(event.dst_ip.clone());
        *protocol_counts
            .entry(event.protocol.clone())
            .or_insert(0usize) += 1;
        bytes_total = bytes_total.saturating_add(event.bytes);
    }

    let alerts_created = state.import_offline_events(parsed.events).map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to update the analysis store",
        )
    })?;

    let summary = PcapImportSummary {
        import_id: Uuid::new_v4(),
        imported_at: Utc::now(),
        filename,
        capture_scope: capture_scope.to_string(),
        packets_seen: parsed.packets_seen,
        packets_parsed: events_created,
        packets_skipped: parsed.packets_skipped,
        events_created,
        unique_assets: assets.len(),
        bytes_total,
        alerts_created,
        protocol_counts,
        source: EventSource::OfflineImport,
    };

    state.record_import(summary.clone()).map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to record import summary",
        )
    })?;

    Ok((StatusCode::CREATED, Json(summary)))
}

async fn update_incident(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<StatusRequest>,
) -> Result<Json<Incident>, StatusCode> {
    if state.read_only {
        return Err(StatusCode::FORBIDDEN);
    }

    let mut store = state
        .inner
        .write()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let incident = store
        .incidents
        .iter_mut()
        .find(|incident| incident.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;

    incident.status = request.status;
    if request.owner.is_some() {
        incident.owner = request.owner;
    }
    if let Some(note) = request.note {
        if !note.trim().is_empty() {
            incident.notes.push(note.chars().take(500).collect());
        }
    }
    incident.updated_at = Utc::now();
    Ok(Json(incident.clone()))
}

#[cfg(test)]
mod api_security_tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn incident_list(app: &Router) -> Vec<Incident> {
        let response = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/api/incidents")
                    .body(Body::empty())
                    .expect("build incidents request"),
            )
            .await
            .expect("serve incidents request");
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("collect incidents response")
            .to_bytes();
        serde_json::from_slice(&bytes).expect("decode incidents response")
    }

    #[tokio::test]
    async fn public_read_only_mode_blocks_every_mutating_endpoint() {
        let mut state = AppState::new();
        state.read_only = true;
        let app = router(state);

        let refresh = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/lab/refresh")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"count":40}"#))
                    .expect("build refresh request"),
            )
            .await
            .expect("serve refresh request");
        assert_eq!(refresh.status(), StatusCode::FORBIDDEN);

        let incidents = incident_list(&app).await;
        let incident_id = incidents
            .first()
            .expect("generated lab should contain incidents")
            .id;
        let update = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::PATCH)
                    .uri(format!("/api/incidents/{incident_id}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"status":"investigating","owner":"analyst","note":"reviewed"}"#,
                    ))
                    .expect("build incident update request"),
            )
            .await
            .expect("serve incident update request");
        assert_eq!(update.status(), StatusCode::FORBIDDEN);

        let upload = app
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/forensics/pcap")
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .body(Body::from(vec![0_u8; 24]))
                    .expect("build PCAP request"),
            )
            .await
            .expect("serve PCAP request");
        assert_eq!(upload.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn writable_mode_updates_incidents_and_refreshes_lab() {
        let mut state = AppState::new();
        state.read_only = false;
        let app = router(state);

        let incidents = incident_list(&app).await;
        let incident_id = incidents
            .first()
            .expect("generated lab should contain incidents")
            .id;
        let update = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::PATCH)
                    .uri(format!("/api/incidents/{incident_id}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"status":"investigating","owner":"analyst","note":"reviewed"}"#,
                    ))
                    .expect("build incident update request"),
            )
            .await
            .expect("serve incident update request");
        assert_eq!(update.status(), StatusCode::OK);

        let refresh = app
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/lab/refresh")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"count":40}"#))
                    .expect("build refresh request"),
            )
            .await
            .expect("serve refresh request");
        assert_eq!(refresh.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn pcap_import_requires_confirmation_scope_and_supported_media_type() {
        let mut state = AppState::new();
        state.read_only = false;
        let app = router(state);

        let missing_confirmation = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/forensics/pcap")
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .body(Body::from(vec![0_u8; 24]))
                    .expect("build unauthorised PCAP request"),
            )
            .await
            .expect("serve unauthorised PCAP request");
        assert_eq!(missing_confirmation.status(), StatusCode::FORBIDDEN);

        let missing_scope = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/forensics/pcap")
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .header("x-phantom-authorized", "true")
                    .body(Body::from(vec![0_u8; 24]))
                    .expect("build PCAP request without scope"),
            )
            .await
            .expect("serve PCAP request without scope");
        assert_eq!(missing_scope.status(), StatusCode::BAD_REQUEST);

        let unsupported_type = app
            .oneshot(
                axum::http::Request::builder()
                    .method(Method::POST)
                    .uri("/api/forensics/pcap")
                    .header(header::CONTENT_TYPE, "text/plain")
                    .header("x-phantom-authorized", "true")
                    .header("x-phantom-capture-scope", "isolated lab network")
                    .body(Body::from(vec![0_u8; 24]))
                    .expect("build PCAP request with unsupported media type"),
            )
            .await
            .expect("serve PCAP request with unsupported media type");
        assert_eq!(
            unsupported_type.status(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }
}
