export type Severity = "critical" | "high" | "medium" | "low";
export type IncidentStatus = "open" | "investigating" | "resolved" | "false_positive";
export type EventSource = "simulated" | "offline_import" | "sensor";

export interface Alert {
  id: string;
  created_at: string;
  title: string;
  description: string;
  severity: Severity;
  rule_id: string;
  tactic: string;
  technique?: string;
  source_ip: string;
  evidence: string[];
  event_count: number;
  source: EventSource;
}

export interface Incident {
  id: string;
  alert_id: string;
  title: string;
  severity: Severity;
  status: IncidentStatus;
  owner?: string;
  created_at: string;
  updated_at: string;
  notes: string[];
}

export interface Metrics {
  events_total: number;
  alerts_total: number;
  open_incidents: number;
  simulated_events: number;
  offline_imported_events: number;
  denied_events: number;
  bytes_total: number;
  high_critical_alerts: number;
}

export interface NetworkEvent {
  id: string;
  timestamp: string;
  source: EventSource;
  src_ip: string;
  dst_ip: string;
  src_port: number;
  dst_port: number;
  protocol: string;
  bytes: number;
  action: string;
}

export interface PcapImportSummary {
  import_id: string;
  imported_at: string;
  filename: string;
  capture_scope: string;
  packets_seen: number;
  packets_parsed: number;
  packets_skipped: number;
  events_created: number;
  unique_assets: number;
  bytes_total: number;
  alerts_created: number;
  protocol_counts: Record<string, number>;
  source: EventSource;
}
