use crate::model::{EventSource, NetworkEvent};
use chrono::{Duration, Utc};
use rand::{seq::SliceRandom, Rng};
use uuid::Uuid;

pub fn generate_lab_events(count: usize) -> Vec<NetworkEvent> {
    let mut rng = rand::thread_rng();
    let mut events = Vec::with_capacity(count);
    let sources = [
        "10.10.0.12",
        "10.10.0.24",
        "10.10.0.31",
        "10.10.0.44",
        "10.10.0.51",
    ];
    let destinations = ["10.10.1.10", "10.10.1.20", "10.10.1.30", "10.10.1.40"];
    for index in 0..count {
        let is_scan = index % 7 == 0;
        let is_auth_failure = index % 19 == 0;
        let is_bulk_transfer = index % 23 == 0;
        let src_ip = if is_scan {
            "10.10.0.99"
        } else if is_auth_failure {
            "10.10.0.77"
        } else if is_bulk_transfer {
            "10.10.0.88"
        } else {
            *sources.choose(&mut rng).unwrap()
        };
        let dst_port = if is_scan {
            (1000 + index % 1000) as u16
        } else if is_auth_failure {
            22
        } else {
            *[53, 80, 443, 22, 123, 8080].choose(&mut rng).unwrap()
        };
        let bytes = if is_bulk_transfer {
            6_000_000
        } else {
            rng.gen_range(64..900_000)
        };
        let action = if is_auth_failure || (is_scan && index % 3 == 0) {
            "denied"
        } else {
            "allowed"
        };
        events.push(NetworkEvent {
            id: Uuid::new_v4(),
            timestamp: Utc::now() - Duration::seconds(rng.gen_range(0..600)),
            source: EventSource::Simulated,
            src_ip: src_ip.into(),
            dst_ip: (*destinations.choose(&mut rng).unwrap()).into(),
            src_port: rng.gen_range(1024..65535),
            dst_port,
            protocol: if dst_port == 53 { "UDP" } else { "TCP" }.into(),
            bytes,
            action: action.into(),
        });
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::detect;
    #[test]
    fn generated_events_are_lab_scoped_and_provenanced() {
        let events = generate_lab_events(120);
        assert_eq!(events.len(), 120);
        assert!(events
            .iter()
            .all(|event| event.source == EventSource::Simulated));
        assert!(events
            .iter()
            .all(|event| event.src_ip.starts_with("10.10.")));
        assert!(events
            .iter()
            .all(|event| event.dst_ip.starts_with("10.10.")));
    }

    #[test]
    fn default_lab_window_triggers_multiple_explainable_rules() {
        let events = generate_lab_events(240);
        let rules = detect(&events)
            .into_iter()
            .map(|alert| alert.rule_id)
            .collect::<std::collections::HashSet<_>>();
        assert!(rules.contains("PN-1001"));
        assert!(rules.contains("PN-1002"));
        assert!(rules.contains("PN-1003"));
    }

    #[test]
    fn generator_respects_requested_count() {
        assert!(generate_lab_events(0).is_empty());
        assert_eq!(generate_lab_events(17).len(), 17);
    }
}
