use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventSource {
    Simulated,
    OfflineImport,
    Sensor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkEvent {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub source: EventSource,
    pub src_ip: String,
    pub dst_ip: String,
    pub src_port: u16,
    pub dst_port: u16,
    pub protocol: String,
    pub bytes: u64,
    pub action: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IncidentStatus {
    Open,
    Investigating,
    Resolved,
    FalsePositive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub rule_id: String,
    pub tactic: String,
    pub technique: Option<String>,
    pub source_ip: String,
    pub evidence: Vec<String>,
    pub event_count: usize,
    pub source: EventSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub id: Uuid,
    pub alert_id: Uuid,
    pub title: String,
    pub severity: Severity,
    pub status: IncidentStatus,
    pub owner: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcapImportSummary {
    pub import_id: Uuid,
    pub imported_at: DateTime<Utc>,
    pub filename: String,
    pub capture_scope: String,
    pub packets_seen: usize,
    pub packets_parsed: usize,
    pub packets_skipped: usize,
    pub events_created: usize,
    pub unique_assets: usize,
    pub bytes_total: u64,
    pub alerts_created: usize,
    pub protocol_counts: BTreeMap<String, usize>,
    pub source: EventSource,
}

#[derive(Debug, Clone, Serialize)]
pub struct Metrics {
    pub events_total: usize,
    pub alerts_total: usize,
    pub open_incidents: usize,
    pub simulated_events: usize,
    pub offline_imported_events: usize,
    pub denied_events: usize,
    pub bytes_total: u64,
    pub high_critical_alerts: usize,
}
