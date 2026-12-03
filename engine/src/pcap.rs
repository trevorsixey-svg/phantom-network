use crate::model::{EventSource, NetworkEvent};
use chrono::{TimeZone, Utc};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const MAX_CAPTURE_BYTES: usize = 25 * 1024 * 1024;
const MAX_PACKET_BYTES: usize = 1024 * 1024;
const MAX_PACKETS: usize = 100_000;
const GLOBAL_HEADER_LEN: usize = 24;
const RECORD_HEADER_LEN: usize = 16;

#[derive(Debug)]
pub struct PcapParseResult {
    pub events: Vec<NetworkEvent>,
    pub packets_seen: usize,
    pub packets_skipped: usize,
}

#[derive(Clone, Copy)]
enum ByteOrder {
    Little,
    Big,
}

#[derive(Clone, Copy)]
enum TimestampResolution {
    Microseconds,
    Nanoseconds,
}

pub fn parse_pcap(bytes: &[u8]) -> Result<PcapParseResult, String> {
    if bytes.len() > MAX_CAPTURE_BYTES {
        return Err(format!(
            "Capture exceeds the {} MiB upload limit",
            MAX_CAPTURE_BYTES / (1024 * 1024)
        ));
    }
    if bytes.len() < GLOBAL_HEADER_LEN {
        return Err("File is too small to contain a classic PCAP header".into());
    }

    let (byte_order, resolution) = match &bytes[0..4] {
        [0xd4, 0xc3, 0xb2, 0xa1] => {
            (ByteOrder::Little, TimestampResolution::Microseconds)
        }
        [0xa1, 0xb2, 0xc3, 0xd4] => {
            (ByteOrder::Big, TimestampResolution::Microseconds)
        }
        [0x4d, 0x3c, 0xb2, 0xa1] => {
            (ByteOrder::Little, TimestampResolution::Nanoseconds)
        }
        [0xa1, 0xb2, 0x3c, 0x4d] => {
            (ByteOrder::Big, TimestampResolution::Nanoseconds)
        }
        _ => {
            return Err(
                "Unsupported capture format. Version 1 accepts classic PCAP files, not PCAPNG."
                    .into(),
            )
        }
    };

    let major = read_u16(&bytes[4..6], byte_order);
    let minor = read_u16(&bytes[6..8], byte_order);
    if major != 2 || minor != 4 {
        return Err(format!(
            "Unsupported PCAP version {major}.{minor}; expected 2.4"
        ));
    }

    let snaplen = read_u32(&bytes[16..20], byte_order) as usize;
    if snaplen == 0 || snaplen > MAX_PACKET_BYTES {
        return Err("PCAP snap length is invalid or exceeds the 1 MiB packet limit".into());
    }

    let link_type = read_u32(&bytes[20..24], byte_order) & 0xffff;
    if link_type != 1 {
        return Err(format!(
            "Unsupported link type {link_type}; version 1 accepts Ethernet captures only"
        ));
    }

    let mut offset = GLOBAL_HEADER_LEN;
    let mut packets_seen = 0usize;
    let mut packets_skipped = 0usize;
    let mut events = Vec::new();

    while offset < bytes.len() {
        if packets_seen >= MAX_PACKETS {
            return Err(format!("Capture exceeds the {MAX_PACKETS} packet processing limit"));
        }
        if bytes.len() - offset < RECORD_HEADER_LEN {
            return Err("Capture ends with an incomplete packet record header".into());
        }

        let seconds = read_u32(&bytes[offset..offset + 4], byte_order);
        let fraction = read_u32(&bytes[offset + 4..offset + 8], byte_order);
        let captured_len = read_u32(&bytes[offset + 8..offset + 12], byte_order) as usize;
        let original_len = read_u32(&bytes[offset + 12..offset + 16], byte_order);
        offset += RECORD_HEADER_LEN;

        if captured_len > snaplen || captured_len > MAX_PACKET_BYTES {
            return Err("Packet record exceeds the declared snap length or packet limit".into());
        }
        if captured_len > bytes.len().saturating_sub(offset) {
            return Err("Capture ends before a packet record is complete".into());
        }

        let nanoseconds = match resolution {
            TimestampResolution::Microseconds => fraction
                .checked_mul(1_000)
                .ok_or_else(|| "Packet timestamp fraction is invalid".to_string())?,
            TimestampResolution::Nanoseconds => fraction,
        };
        if nanoseconds >= 1_000_000_000 {
            return Err("Packet timestamp fraction is outside its valid range".into());
        }

        let timestamp = Utc
            .timestamp_opt(seconds as i64, nanoseconds)
            .single()
            .ok_or_else(|| "Packet timestamp is outside the supported date range".to_string())?;

        let packet = &bytes[offset..offset + captured_len];
        offset += captured_len;
        packets_seen += 1;

        let wire_len = if original_len == 0 {
            captured_len as u32
        } else {
            original_len
        };

        if let Some(event) = parse_ethernet_frame(packet, timestamp, wire_len) {
            events.push(event);
        } else {
            packets_skipped += 1;
        }
    }

    Ok(PcapParseResult {
        events,
        packets_seen,
        packets_skipped,
    })
}

fn read_u16(bytes: &[u8], order: ByteOrder) -> u16 {
    let value = [bytes[0], bytes[1]];
    match order {
        ByteOrder::Little => u16::from_le_bytes(value),
        ByteOrder::Big => u16::from_be_bytes(value),
    }
}

fn read_u32(bytes: &[u8], order: ByteOrder) -> u32 {
    let value = [bytes[0], bytes[1], bytes[2], bytes[3]];
    match order {
        ByteOrder::Little => u32::from_le_bytes(value),
        ByteOrder::Big => u32::from_be_bytes(value),
    }
}

fn read_be_u16(bytes: &[u8]) -> u16 {
    u16::from_be_bytes([bytes[0], bytes[1]])
}

fn parse_ethernet_frame(
    frame: &[u8],
    timestamp: chrono::DateTime<Utc>,
    wire_len: u32,
) -> Option<NetworkEvent> {
    if frame.len() < 14 {
        return None;
    }

    let mut ether_type = read_be_u16(&frame[12..14]);
    let mut offset = 14usize;
    let mut vlan_depth = 0usize;

    while matches!(ether_type, 0x8100 | 0x88a8 | 0x9100) && vlan_depth < 4 {
        if frame.len() < offset + 4 {
            return None;
        }
        ether_type = read_be_u16(&frame[offset + 2..offset + 4]);
        offset += 4;
        vlan_depth += 1;
    }

    let payload = frame.get(offset..)?;
    match ether_type {
        0x0800 => parse_ipv4(payload, timestamp, wire_len),
        0x86dd => parse_ipv6(payload, timestamp, wire_len),
        _ => None,
    }
}

fn parse_ipv4(
    packet: &[u8],
    timestamp: chrono::DateTime<Utc>,
    wire_len: u32,
) -> Option<NetworkEvent> {
    if packet.len() < 20 || packet[0] >> 4 != 4 {
        return None;
    }

    let header_len = ((packet[0] & 0x0f) as usize) * 4;
    if header_len < 20 || packet.len() < header_len {
        return None;
    }

    let total_len = read_be_u16(&packet[2..4]) as usize;
    if total_len < header_len {
        return None;
    }

    let fragment = read_be_u16(&packet[6..8]);
    if fragment & 0x1fff != 0 {
        // Non-initial fragments do not contain transport ports.
        return None;
    }

    let source = IpAddr::V4(Ipv4Addr::new(
        packet[12], packet[13], packet[14], packet[15],
    ));
    let destination = IpAddr::V4(Ipv4Addr::new(
        packet[16], packet[17], packet[18], packet[19],
    ));
    let captured_end = total_len.min(packet.len());
    let transport = packet.get(header_len..captured_end)?;

    build_event(
        timestamp,
        source,
        destination,
        packet[9],
        transport,
        wire_len,
    )
}

fn parse_ipv6(
    packet: &[u8],
    timestamp: chrono::DateTime<Utc>,
    wire_len: u32,
) -> Option<NetworkEvent> {
    if packet.len() < 40 || packet[0] >> 4 != 6 {
        return None;
    }

    let payload_len = read_be_u16(&packet[4..6]) as usize;
    let packet_end = if payload_len == 0 {
        packet.len()
    } else {
        (40 + payload_len).min(packet.len())
    };

    let source = IpAddr::V6(Ipv6Addr::from(<[u8; 16]>::try_from(&packet[8..24]).ok()?));
    let destination =
        IpAddr::V6(Ipv6Addr::from(<[u8; 16]>::try_from(&packet[24..40]).ok()?));

    let mut next_header = packet[6];
    let mut offset = 40usize;

    for _ in 0..8 {
        let remaining = packet.get(offset..packet_end)?;
        match next_header {
            // Hop-by-hop, routing, destination options and mobility headers.
            0 | 43 | 60 | 135 | 139 | 140 => {
                if remaining.len() < 2 {
                    return None;
                }
                let extension_len = (remaining[1] as usize + 1) * 8;
                if remaining.len() < extension_len {
                    return None;
                }
                next_header = remaining[0];
                offset += extension_len;
            }
            // Fragment header. Only the first fragment contains transport ports.
            44 => {
                if remaining.len() < 8 {
                    return None;
                }
                let fragment_offset = read_be_u16(&remaining[2..4]) & 0xfff8;
                if fragment_offset != 0 {
                    return None;
                }
                next_header = remaining[0];
                offset += 8;
            }
            // Authentication header.
            51 => {
                if remaining.len() < 2 {
                    return None;
                }
                let extension_len = (remaining[1] as usize + 2) * 4;
                if remaining.len() < extension_len {
                    return None;
                }
                next_header = remaining[0];
                offset += extension_len;
            }
            _ => break,
        }
    }

    let transport = packet.get(offset..packet_end)?;
    build_event(
        timestamp,
        source,
        destination,
        next_header,
        transport,
        wire_len,
    )
}

fn build_event(
    timestamp: chrono::DateTime<Utc>,
    source: IpAddr,
    destination: IpAddr,
    protocol_number: u8,
    transport: &[u8],
    wire_len: u32,
) -> Option<NetworkEvent> {
    let (src_port, dst_port, protocol) = match protocol_number {
        6 => {
            if transport.len() < 4 {
                return None;
            }
            (
                read_be_u16(&transport[0..2]),
                read_be_u16(&transport[2..4]),
                "TCP".to_string(),
            )
        }
        17 => {
            if transport.len() < 4 {
                return None;
            }
            (
                read_be_u16(&transport[0..2]),
                read_be_u16(&transport[2..4]),
                "UDP".to_string(),
            )
        }
        1 => (0, 0, "ICMP".to_string()),
        58 => (0, 0, "ICMPv6".to_string()),
        50 => (0, 0, "ESP".to_string()),
        47 => (0, 0, "GRE".to_string()),
        other => (0, 0, format!("IP-{other}")),
    };

    Some(NetworkEvent {
        id: uuid::Uuid::new_v4(),
        timestamp,
        source: EventSource::OfflineImport,
        src_ip: source.to_string(),
        dst_ip: destination.to_string(),
        src_port,
        dst_port,
        protocol,
        bytes: wire_len as u64,
        action: "observed".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn udp_ipv4_frame() -> Vec<u8> {
        let mut frame = vec![0u8; 14];
        frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());

        let ip = [
            0x45, 0x00, 0x00, 0x1c, 0x00, 0x01, 0x00, 0x00, 64, 17, 0x00, 0x00,
            10, 0, 0, 1, 10, 0, 0, 2,
        ];
        frame.extend_from_slice(&ip);
        frame.extend_from_slice(&[
            0x30, 0x39, 0x00, 0x35, 0x00, 0x08, 0x00, 0x00,
        ]);
        frame
    }

    fn capture_with_frame(frame: &[u8]) -> Vec<u8> {
        let mut capture = vec![0xd4, 0xc3, 0xb2, 0xa1];
        capture.extend_from_slice(&2u16.to_le_bytes());
        capture.extend_from_slice(&4u16.to_le_bytes());
        capture.extend_from_slice(&0i32.to_le_bytes());
        capture.extend_from_slice(&0u32.to_le_bytes());
        capture.extend_from_slice(&65535u32.to_le_bytes());
        capture.extend_from_slice(&1u32.to_le_bytes());
        capture.extend_from_slice(&1u32.to_le_bytes());
        capture.extend_from_slice(&500_000u32.to_le_bytes());
        capture.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        capture.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        capture.extend_from_slice(frame);
        capture
    }

    #[test]
    fn parses_ethernet_ipv4_udp_metadata_without_payload_fields() {
        let capture = capture_with_frame(&udp_ipv4_frame());
        let parsed = parse_pcap(&capture).expect("valid test capture");

        assert_eq!(parsed.packets_seen, 1);
        assert_eq!(parsed.packets_skipped, 0);
        assert_eq!(parsed.events.len(), 1);

        let event = &parsed.events[0];
        assert_eq!(event.source, EventSource::OfflineImport);
        assert_eq!(event.src_ip, "10.0.0.1");
        assert_eq!(event.dst_ip, "10.0.0.2");
        assert_eq!(event.src_port, 12345);
        assert_eq!(event.dst_port, 53);
        assert_eq!(event.protocol, "UDP");
        assert_eq!(event.action, "observed");
        assert_eq!(event.timestamp.timestamp(), 1);
        assert_eq!(event.timestamp.timestamp_subsec_millis(), 500);
    }

    #[test]
    fn skips_non_ip_ethernet_frames_without_failing_the_capture() {
        let mut frame = vec![0u8; 14];
        frame[12..14].copy_from_slice(&0x0806u16.to_be_bytes());
        let parsed = parse_pcap(&capture_with_frame(&frame)).expect("valid ARP capture");

        assert_eq!(parsed.packets_seen, 1);
        assert_eq!(parsed.packets_skipped, 1);
        assert!(parsed.events.is_empty());
    }

    #[test]
    fn rejects_unknown_capture_formats() {
        assert!(parse_pcap(b"not a pcap file").is_err());
    }

    #[test]
    fn rejects_truncated_packet_records() {
        let mut capture = capture_with_frame(&udp_ipv4_frame());
        capture.truncate(capture.len() - 3);
        assert!(parse_pcap(&capture).is_err());
    }

    #[test]
    fn rejects_non_ethernet_link_types() {
        let mut capture = capture_with_frame(&udp_ipv4_frame());
        capture[20..24].copy_from_slice(&113u32.to_le_bytes());
        assert!(parse_pcap(&capture).is_err());
    }
}
