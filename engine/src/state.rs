use crate::{detection::detect, lab::generate_lab_events, model::*};
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState { pub inner: Arc<RwLock<Store>> }
pub struct Store { pub events: Vec<NetworkEvent>, pub alerts: Vec<Alert>, pub incidents: Vec<Incident> }

impl AppState {
    pub fn new() -> Self {
        let events = generate_lab_events(240);
        let alerts = detect(&events);
        let incidents = alerts.iter().map(|a| Incident {
            id: Uuid::new_v4(), alert_id: a.id, title: a.title.clone(), severity: a.severity.clone(),
            status: IncidentStatus::Open, owner: None, created_at: a.created_at,
            updated_at: a.created_at, notes: vec![],
        }).collect();
        Self { inner: Arc::new(RwLock::new(Store { events, alerts, incidents })) }
    }
    pub fn refresh_lab(&self, count: usize) {
        let events = generate_lab_events(count.min(2000));
        let alerts = detect(&events);
        let incidents = alerts.iter().map(|a| Incident {
            id: Uuid::new_v4(), alert_id: a.id, title: a.title.clone(), severity: a.severity.clone(),
            status: IncidentStatus::Open, owner: None, created_at: a.created_at,
            updated_at: a.created_at, notes: vec![],
        }).collect();
        if let Ok(mut store) = self.inner.write() { store.events = events; store.alerts = alerts; store.incidents = incidents; }
    }
}

impl Default for AppState {
    fn default() -> Self { Self::new() }
}
