use crate::{detection::detect, lab::generate_lab_events, model::*};
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<RwLock<Store>>,
    pub read_only: bool,
}

pub struct Store {
    pub events: Vec<NetworkEvent>,
    pub alerts: Vec<Alert>,
    pub incidents: Vec<Incident>,
    pub imports: Vec<PcapImportSummary>,
}

fn incidents_from_alerts(alerts: &[Alert]) -> Vec<Incident> {
    alerts
        .iter()
        .map(|alert| Incident {
            id: Uuid::new_v4(),
            alert_id: alert.id,
            title: alert.title.clone(),
            severity: alert.severity,
            status: IncidentStatus::Open,
            owner: None,
            created_at: alert.created_at,
            updated_at: alert.created_at,
            notes: vec![],
        })
        .collect()
}

impl AppState {
    pub fn new() -> Self {
        let read_only = std::env::var("PHANTOM_READ_ONLY")
            .is_ok_and(|value| value.eq_ignore_ascii_case("true"));
        let events = generate_lab_events(240);
        let alerts = detect(&events);
        let incidents = incidents_from_alerts(&alerts);

        Self {
            read_only,
            inner: Arc::new(RwLock::new(Store {
                events,
                alerts,
                incidents,
                imports: vec![],
            })),
        }
    }

    pub fn refresh_lab(&self, count: usize) {
        let events = generate_lab_events(count.min(2000));
        let alerts = detect(&events);
        let incidents = incidents_from_alerts(&alerts);

        if let Ok(mut store) = self.inner.write() {
            store.events = events;
            store.alerts = alerts;
            store.incidents = incidents;
        }
    }

    pub fn import_offline_events(&self, events: Vec<NetworkEvent>) -> Result<usize, ()> {
        if events.is_empty() {
            return Err(());
        }

        let alerts = detect(&events);
        let incidents = incidents_from_alerts(&alerts);
        let alert_count = alerts.len();

        let mut store = self.inner.write().map_err(|_| ())?;
        store.events = events;
        store.alerts = alerts;
        store.incidents = incidents;

        Ok(alert_count)
    }

    pub fn record_import(&self, summary: PcapImportSummary) -> Result<(), ()> {
        let mut store = self.inner.write().map_err(|_| ())?;
        store.imports.push(summary);
        if store.imports.len() > 20 {
            let excess = store.imports.len() - 20;
            store.imports.drain(0..excess);
        }
        Ok(())
    }

    pub fn imports(&self) -> Vec<PcapImportSummary> {
        self.inner
            .read()
            .map(|store| store.imports.clone())
            .unwrap_or_default()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
