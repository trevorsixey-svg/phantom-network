use crate::model::{EventSource, NetworkEvent};
use chrono::{Duration, Utc};
use rand::{seq::SliceRandom, Rng};
use uuid::Uuid;

pub fn generate_lab_events(count: usize) -> Vec<NetworkEvent> {
    let mut rng = rand::thread_rng();
    let mut events = Vec::with_capacity(count);
    let sources = ["10.10.0.12", "10.10.0.24", "10.10.0.31", "10.10.0.44", "10.10.0.51"];
    let destinations = ["10.10.1.10", "10.10.1.20", "10.10.1.30", "10.10.1.40"];
    for index in 0..count {
        let suspicious = index % 11 == 0;
        let src_ip = if suspicious { "10.10.0.99" } else { *sources.choose(&mut rng).unwrap() };
        let dst_port = if suspicious { (20 + index % 50) as u16 } else { *[53, 80, 443, 22, 123, 8080].choose(&mut rng).unwrap() };
        events.push(NetworkEvent {
            id: Uuid::new_v4(), timestamp: Utc::now() - Duration::seconds(rng.gen_range(0..600)),
            source: EventSource::Simulated, src_ip: src_ip.into(),
            dst_ip: (*destinations.choose(&mut rng).unwrap()).into(),
            src_port: rng.gen_range(1024..65535), dst_port,
            protocol: if dst_port == 53 { "UDP" } else { "TCP" }.into(),
            bytes: rng.gen_range(64..900_000), action: if suspicious && index % 3 == 0 { "denied" } else { "allowed" }.into(),
        });
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_events_are_lab_scoped_and_provenanced() {
        let events = generate_lab_events(120);
        assert_eq!(events.len(), 120);
        assert!(events.iter().all(|event| event.source == EventSource::Simulated));
        assert!(events.iter().all(|event| event.src_ip.starts_with("10.10.")));
        assert!(events.iter().all(|event| event.dst_ip.starts_with("10.10.")));
    }

    #[test]
    fn generator_respects_requested_count() {
        assert!(generate_lab_events(0).is_empty());
        assert_eq!(generate_lab_events(17).len(), 17);
    }
}
