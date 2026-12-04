use crate::model::{Alert, EventSource, NetworkEvent, Severity};
use chrono::{Duration, Utc};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub fn detect(events: &[NetworkEvent]) -> Vec<Alert> {
    let latest_timestamp = events
        .iter()
        .map(|event| event.timestamp.timestamp_millis())
        .max()
        .unwrap_or_else(|| Utc::now().timestamp_millis());
    let window_start = latest_timestamp - Duration::minutes(10).num_milliseconds();

    let mut by_source: HashMap<&str, Vec<&NetworkEvent>> = HashMap::new();
    for event in events {
        by_source.entry(&event.src_ip).or_default().push(event);
    }

    let mut alerts = Vec::new();

    for (ip, rows) in by_source {
        let recent_rows: Vec<&NetworkEvent> = rows
            .iter()
            .copied()
            .filter(|event| event.timestamp.timestamp_millis() >= window_start)
            .collect();
        let recent = recent_rows.len();
        let denied = rows.iter().filter(|event| event.action == "denied").count();
        let auth_failures = rows
            .iter()
            .filter(|event| event.dst_port == 22 || event.dst_port == 3389)
            .filter(|event| event.action == "denied")
            .count();
        let unique_ports = recent_rows
            .iter()
            .map(|event| event.dst_port)
            .collect::<HashSet<_>>()
            .len();
        let outbound_bytes: u64 = rows.iter().map(|event| event.bytes).sum();
        let source = rows
            .first()
            .map(|event| event.source.clone())
            .unwrap_or(EventSource::Simulated);

        let mut push = |rule_id: &str,
                        title: &str,
                        description: &str,
                        severity: Severity,
                        tactic: &str,
                        technique: Option<&str>,
                        evidence: Vec<String>,
                        count: usize| {
            alerts.push(Alert {
                id: Uuid::new_v4(),
                created_at: Utc::now(),
                title: title.into(),
                description: description.into(),
                severity,
                rule_id: rule_id.into(),
                tactic: tactic.into(),
                technique: technique.map(str::to_owned),
                source_ip: ip.to_owned(),
                evidence,
                event_count: count,
                source: source.clone(),
            });
        };

        if recent >= 30 && unique_ports >= 12 {
            push(
                "PN-1001",
                "Port-sweep pattern",
                "One source contacted many destination ports in a short window.",
                Severity::High,
                "Discovery",
                Some("T1046"),
                vec![
                    format!("{recent} events in the 10-minute capture window"),
                    format!("{unique_ports} distinct destination ports"),
                ],
                recent,
            );
        }
        if auth_failures >= 8 {
            push(
                "PN-1002",
                "Repeated remote-access denials",
                "Repeated denied SSH/RDP connection attempts warrant review.",
                Severity::High,
                "Credential Access",
                Some("T1110"),
                vec![format!("{auth_failures} denied SSH/RDP events")],
                auth_failures,
            );
        }
        if outbound_bytes >= 50_000_000 && rows.len() >= 5 {
            push(
                "PN-1003",
                "Unusual outbound volume",
                "A source generated a high aggregate byte count; validate against its baseline.",
                Severity::Medium,
                "Exfiltration",
                Some("T1041"),
                vec![
                    format!("{outbound_bytes} aggregate bytes"),
                    format!("{} events", rows.len()),
                ],
                rows.len(),
            );
        }
        if denied >= 20 {
            push(
                "PN-1004",
                "Elevated denied-connection rate",
                "A high number of denied connections may indicate misconfiguration or probing.",
                Severity::Medium,
                "Initial Access",
                None,
                vec![format!("{denied} denied events")],
                denied,
            );
        }
    }

    alerts.sort_by_key(|alert| match alert.severity {
        Severity::Critical => 0,
        Severity::High => 1,
        Severity::Medium => 2,
        Severity::Low => 3,
    });
    alerts
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    #[test]
    fn detects_multi_port_sweep_pattern() {
        let events = (1..=35)
            .map(|port| NetworkEvent {
                id: Uuid::new_v4(),
                timestamp: Utc::now(),
                source: EventSource::Simulated,
                src_ip: "10.0.0.8".into(),
                dst_ip: "10.0.0.10".into(),
                src_port: 45000,
                dst_port: port,
                protocol: "TCP".into(),
                bytes: 100,
                action: "allowed".into(),
            })
            .collect::<Vec<_>>();
        assert!(detect(&events)
            .iter()
            .any(|alert| alert.rule_id == "PN-1001"));
    }

    #[test]
    fn anchors_the_detection_window_to_historical_capture_time() {
        let captured_at = Utc::now() - Duration::days(30);
        let events = (1..=35)
            .map(|port| NetworkEvent {
                id: Uuid::new_v4(),
                timestamp: captured_at,
                source: EventSource::OfflineImport,
                src_ip: "192.0.2.8".into(),
                dst_ip: "192.0.2.10".into(),
                src_port: 45000,
                dst_port: port,
                protocol: "TCP".into(),
                bytes: 100,
                action: "observed".into(),
            })
            .collect::<Vec<_>>();

        assert!(detect(&events)
            .iter()
            .any(|alert| alert.rule_id == "PN-1001"));
    }
}
