"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import {
  Activity,
  AlertTriangle,
  ArrowUpRight,
  FileSearch,
  Network,
  RefreshCw,
  Shield,
  ShieldAlert,
  Workflow,
  Zap
} from "lucide-react";
import { api } from "@/lib/api";
import NetworkTopology from "@/components/NetworkTopology";
import type {
  Alert,
  Incident,
  Metrics,
  NetworkEvent,
  PcapImportSummary
} from "@/lib/types";

const severityClass = (severity: string) =>
  severity === "critical"
    ? "critical"
    : severity === "high"
      ? "high"
      : severity === "medium"
        ? "medium"
        : "low";

export default function Console() {
  const [metrics, setMetrics] = useState<Metrics | null>(null);
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const [events, setEvents] = useState<NetworkEvent[]>([]);
  const [selected, setSelected] = useState<Alert | null>(null);
  const [status, setStatus] = useState("connecting");
  const [readOnly, setReadOnly] = useState(false);
  const [error, setError] = useState("");

  const [pcapFile, setPcapFile] = useState<File | null>(null);
  const [pcapScope, setPcapScope] = useState("Isolated lab network under my administration");
  const [pcapConfirmed, setPcapConfirmed] = useState(false);
  const [pcapBusy, setPcapBusy] = useState(false);
  const [pcapError, setPcapError] = useState("");
  const [pcapHistory, setPcapHistory] = useState<PcapImportSummary[]>([]);

  const load = useCallback(async () => {
    try {
      const [metricsData, alertData, incidentData, eventData, healthData, importData] =
        await Promise.all([
          api.metrics(),
          api.alerts(),
          api.incidents(),
          api.events(),
          api.health(),
          api.imports()
        ]);

      setMetrics(metricsData);
      setAlerts(alertData);
      setIncidents(incidentData);
      setEvents(eventData);
      setStatus(healthData.status);
      setReadOnly(healthData.read_only);
      setPcapHistory(importData);
      setError("");
      setSelected((current) => current ?? alertData[0] ?? null);
    } catch (loadError) {
      setStatus("offline");
      setError(loadError instanceof Error ? loadError.message : "Engine unavailable");
    }
  }, []);

  useEffect(() => {
    void load();
    const timer = setInterval(() => void load(), 8000);
    return () => clearInterval(timer);
  }, [load]);

  const protocolCounts = useMemo(
    () =>
      events.reduce<Record<string, number>>((accumulator, event) => {
        accumulator[event.protocol] = (accumulator[event.protocol] ?? 0) + 1;
        return accumulator;
      }, {}),
    [events]
  );

  async function changeIncident(incident: Incident, next: string) {
    const response = await api.updateIncident(incident.id, { status: next });
    if (response.ok) {
      await load();
    }
  }

  async function regenerateLab() {
    try {
      const response = await api.refreshLab(240);
      if (!response.ok) {
        throw new Error(`Lab refresh failed: ${response.status}`);
      }
      setSelected(null);
      await load();
    } catch (refreshError) {
      setError(
        refreshError instanceof Error
          ? refreshError.message
          : "Unable to regenerate lab telemetry"
      );
    }
  }

  async function importPcap() {
    if (!pcapFile) {
      setPcapError("Choose a classic PCAP capture first.");
      return;
    }
    if (!pcapConfirmed) {
      setPcapError("Confirm that you are authorised to assess this capture.");
      return;
    }
    if (!pcapScope.trim()) {
      setPcapError("Describe the authorised capture scope.");
      return;
    }

    setPcapBusy(true);
    setPcapError("");
    try {
      const response = await api.importPcap(pcapFile, pcapScope.trim());
      const result = (await response.json()) as PcapImportSummary | { error?: string };
      if (!response.ok) {
        throw new Error(
          "error" in result && result.error
            ? result.error
            : `PCAP import failed: ${response.status}`
        );
      }

      setPcapFile(null);
      setPcapConfirmed(false);
      setSelected(null);
      await load();
    } catch (importError) {
      setPcapError(
        importError instanceof Error
          ? importError.message
          : "Unable to process the capture"
      );
    } finally {
      setPcapBusy(false);
    }
  }

  const bytes = metrics?.bytes_total ?? 0;
  const formatBytes = (value: number) =>
    value > 1e9
      ? (value / 1e9).toFixed(2) + " GB"
      : value > 1e6
        ? (value / 1e6).toFixed(1) + " MB"
        : (value / 1e3).toFixed(1) + " KB";

  const offlineMode = (metrics?.offline_imported_events ?? 0) > 0;

  return (
    <main className="shell">
      <header className="topbar">
        <a className="brand" href="#">
          <span className="brandicon"><Shield size={21} /></span>
          <span>
            PHANTOM<span> NETWORK</span>
            <small>SECURITY INTELLIGENCE PLATFORM</small>
          </span>
        </a>
        <div className="topright">
          <span className={status === "ok" ? "online" : "offline"} />
          {status === "ok" ? "ENGINE CONNECTED" : "ENGINE " + status.toUpperCase()}
          <button className="iconbutton" onClick={() => void load()} title="Refresh dashboard">
            <RefreshCw size={15} />
          </button>
          <button
            className="iconbutton"
            onClick={() => void regenerateLab()}
            title="Return to a newly generated safe lab dataset"
            disabled={readOnly}
          >
            Regenerate lab
          </button>
        </div>
      </header>

      <section className="hero">
        <div>
          <div className="eyebrow">DEFENSIVE SECURITY OPERATIONS / LAB MODE</div>
          <h1>Network clarity.<br /><em>Threat context.</em></h1>
          <p>
            Inspect telemetry, investigate explainable detections and manage security
            incidents in a controlled lab environment.
          </p>
        </div>
        <div className="hero-badge">
          <ShieldAlert size={34} />
          <strong>DEFENSIVE MODE</strong>
          <small>SIMULATED + OFFLINE METADATA</small>
        </div>
      </section>

      {error && (
        <div className="notice">
          <AlertTriangle size={16} />
          {error}. Start the Rust engine locally or configure NEXT_PUBLIC_API_BASE.
        </div>
      )}

      {readOnly && (
        <div className="notice">
          PUBLIC READ-ONLY DEMO — incident changes, lab regeneration and PCAP uploads are disabled.
        </div>
      )}

      <div className="labnotice">
        <Zap size={15} />
        {readOnly
          ? "PUBLIC DEMO — simulated telemetry, read-only access."
          : offlineMode
            ? "OFFLINE PCAP METADATA ACTIVE — packet payloads are not retained."
            : "SIMULATED LAB DATA ONLY — generated network events, not live monitoring."}
      </div>

      <section className="metrics">
        <Metric icon={<Activity />} label="NETWORK EVENTS" value={metrics?.events_total ?? "—"} detail="Current analysis window" />
        <Metric icon={<ShieldAlert />} label="DETECTION ALERTS" value={metrics?.alerts_total ?? "—"} detail="Explainable rule matches" />
        <Metric icon={<Workflow />} label="OPEN INCIDENTS" value={metrics?.open_incidents ?? "—"} detail="Open + investigating" />
        <Metric icon={<Network />} label="OBSERVED VOLUME" value={formatBytes(bytes)} detail="Aggregate event bytes" />
      </section>

      <section className="gridmain">
        <div className="panel">
          <div className="panelhead">
            <div>
              <span className="eyebrow">01 / DETECTION QUEUE</span>
              <h2>Security signals</h2>
            </div>
            <span className="count">{alerts.length} ALERTS</span>
          </div>
          <div className="alertlist">
            {alerts.map((alert) => (
              <button
                key={alert.id}
                className={selected?.id === alert.id ? "alertrow active" : "alertrow"}
                onClick={() => setSelected(alert)}
              >
                <span className={`sev ${severityClass(alert.severity)}`} />
                <span className="alertcopy">
                  <strong>{alert.title}</strong>
                  <small>{alert.rule_id} · {alert.source_ip} · {alert.event_count} events</small>
                </span>
                <span className={`pill ${severityClass(alert.severity)}`}>{alert.severity}</span>
                <ArrowUpRight size={14} />
              </button>
            ))}
            {!alerts.length && <div className="empty">No detection alerts in the current analysis window.</div>}
          </div>
        </div>

        <aside className="panel detail">
          <span className="eyebrow">02 / ALERT INVESTIGATION</span>
          {selected ? (
            <>
              <span className={`pill ${severityClass(selected.severity)}`}>{selected.severity.toUpperCase()}</span>
              <h2>{selected.title}</h2>
              <p>{selected.description}</p>
              <div className="detailgrid">
                <Detail label="RULE" value={selected.rule_id} />
                <Detail label="SOURCE IP" value={selected.source_ip} />
                <Detail label="TACTIC" value={selected.tactic} />
                <Detail label="TECHNIQUE" value={selected.technique ?? "Not mapped"} />
              </div>
              <h3>Evidence</h3>
              {selected.evidence.map((item) => <div className="evidence" key={item}>{item}</div>)}
              <small className="muted">Source: {selected.source}</small>
            </>
          ) : (
            <div className="empty">Select an alert to inspect evidence.</div>
          )}
        </aside>
      </section>

      <section className="panel topology-panel">
        <div className="panelhead">
          <div>
            <span className="eyebrow">03 / NETWORK INTELLIGENCE</span>
            <h2>Network topology</h2>
          </div>
          <span className="count">CURRENT ANALYSIS MAP</span>
        </div>
        <NetworkTopology events={events} />
      </section>

      <section className="panel forensics-panel">
        <div className="panelhead">
          <div>
            <span className="eyebrow">04 / OFFLINE FORENSICS</span>
            <h2>PCAP metadata analysis</h2>
          </div>
          <span className="count">CLASSIC PCAP · METADATA ONLY</span>
        </div>

        <div className="forensics-grid">
          <label className="forensics-field">
            <span>CAPTURE FILE</span>
            <input
              key={pcapHistory[0]?.import_id ?? "pcap-file"}
              type="file"
              accept=".pcap,.cap,application/vnd.tcpdump.pcap,application/octet-stream"
              disabled={readOnly}
              onChange={(event) => setPcapFile(event.target.files?.[0] ?? null)}
            />
          </label>
          <label className="forensics-field">
            <span>AUTHORISED CAPTURE SCOPE</span>
            <input
              type="text"
              maxLength={200}
              disabled={readOnly}
              value={pcapScope}
              onChange={(event) => setPcapScope(event.target.value)}
              placeholder="e.g. isolated lab network I administer"
            />
          </label>
        </div>

        <label className="confirm-row">
          <input
            type="checkbox"
            checked={pcapConfirmed}
            disabled={readOnly}
            onChange={(event) => setPcapConfirmed(event.target.checked)}
          />
          <span>
            I confirm this capture was collected from systems and networks I own
            or am explicitly authorised to assess.
          </span>
        </label>

        <div className="forensics-actions">
          <button
            className="forensics-submit"
            onClick={() => void importPcap()}
            disabled={readOnly || pcapBusy || !pcapFile || !pcapConfirmed || !pcapScope.trim()}
          >
            <FileSearch size={16} />
            {pcapBusy ? "Analysing capture…" : "Import metadata only"}
          </button>
          <span>25 MiB maximum · 100,000 packet limit · no payload retention</span>
        </div>

        <p className="forensics-note">
          Version 1 supports classic PCAP 2.4 Ethernet captures with IPv4/IPv6
          metadata. PCAPNG and non-Ethernet link types are not supported yet.
          The importer reads timestamps, IP addresses, ports, protocol and frame
          lengths; it does not save packet payloads or replay traffic.
        </p>

        {pcapError && <div className="notice error">{pcapError}</div>}

        {pcapHistory.length > 0 && (
          <div className="pcap-history">
            <h3>Recent imports · current engine session</h3>
            {pcapHistory.slice().reverse().slice(0, 5).map((item) => (
              <div className="pcap-history-row" key={item.import_id}>
                <div>
                  <strong>{item.filename}</strong>
                  <small>{item.capture_scope} · {new Date(item.imported_at).toLocaleString()}</small>
                </div>
                <span>{item.events_created.toLocaleString()} events</span>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="panel incidents">
        <div className="panelhead">
          <div>
            <span className="eyebrow">05 / CASE MANAGEMENT</span>
            <h2>Incident workflow</h2>
          </div>
          <span className="count">{incidents.length} CASES</span>
        </div>
        <div className="tablewrap">
          <table>
            <thead>
              <tr><th>INCIDENT</th><th>SEVERITY</th><th>STATUS</th><th>LAST UPDATED</th><th>WORKFLOW</th></tr>
            </thead>
            <tbody>
              {incidents.map((incident) => (
                <tr key={incident.id}>
                  <td><strong>{incident.title}</strong><small>{incident.id.slice(0, 8)}</small></td>
                  <td><span className={`pill ${severityClass(incident.severity)}`}>{incident.severity}</span></td>
                  <td>{incident.status.replace("_", " ")}</td>
                  <td>{new Date(incident.updated_at).toLocaleTimeString()}</td>
                  <td>
                    <select disabled={readOnly} value={incident.status} onChange={(event) => void changeIncident(incident, event.target.value)}>
                      <option value="open">Open</option>
                      <option value="investigating">Investigating</option>
                      <option value="resolved">Resolved</option>
                      <option value="false_positive">False positive</option>
                    </select>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {!incidents.length && <div className="empty">No incidents generated.</div>}
        </div>
      </section>

      <section className="bottomgrid">
        <div className="panel">
          <span className="eyebrow">06 / PROTOCOL DISTRIBUTION</span>
          <h2>Traffic composition</h2>
          {Object.entries(protocolCounts).map(([name, count]) => (
            <div className="protocol" key={name}>
              <span>{name}</span>
              <div><i style={{ width: `${events.length ? count / events.length * 100 : 0}%` }} /></div>
              <b>{count}</b>
            </div>
          ))}
        </div>
        <div className="panel">
          <span className="eyebrow">07 / DATA PROVENANCE</span>
          <h2>Network activity</h2>
          <div className="labstats">
            <div><strong>{metrics?.simulated_events ?? "—"}</strong><small>Simulated events</small></div>
            <div><strong>{metrics?.offline_imported_events ?? "—"}</strong><small>Offline-imported events</small></div>
            <div><strong>{metrics?.high_critical_alerts ?? "—"}</strong><small>High / critical alerts</small></div>
          </div>
          <small className="muted">
            Refresh interval: 8 seconds · Source labels remain attached to each event.
          </small>
        </div>
      </section>

      <footer>
        <span>PHANTOM NETWORK / RESEARCH BUILD 0.2.0</span>
        <span>RUST ENGINE · TYPESCRIPT CONSOLE · DEFENSIVE LAB + OFFLINE PCAP</span>
      </footer>
    </main>
  );
}

function Metric({
  icon,
  label,
  value,
  detail
}: {
  icon: ReactNode;
  label: string;
  value: string | number;
  detail: string;
}) {
  return (
    <div className="metric">
      <div>{icon}<span>{label}</span></div>
      <strong>{value}</strong>
      <small>{detail}</small>
    </div>
  );
}

function Detail({ label, value }: { label: string; value: string }) {
  return <div><small>{label}</small><strong>{value}</strong></div>;
}
