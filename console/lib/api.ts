import type {
  Alert,
  Incident,
  Metrics,
  NetworkEvent,
  PcapImportSummary
} from "./types";

const BASE = process.env.NEXT_PUBLIC_API_BASE ?? "http://127.0.0.1:8787";

async function get<T>(path: string): Promise<T> {
  const response = await fetch(`${BASE}${path}`, { cache: "no-store" });
  if (!response.ok) {
    throw new Error(`Engine API ${response.status}`);
  }
  return response.json() as Promise<T>;
}

export const api = {
  metrics: () => get<Metrics>("/api/metrics"),
  alerts: () => get<Alert[]>("/api/alerts"),
  incidents: () => get<Incident[]>("/api/incidents"),
  events: () => get<NetworkEvent[]>("/api/events"),
  imports: () => get<PcapImportSummary[]>("/api/forensics/imports"),
  health: () => get<{ status: string; mode: string; read_only: boolean }>("/health"),
  refreshLab: (count = 240) =>
    fetch(`${BASE}/api/lab/refresh`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ count })
    }),
  updateIncident: (id: string, body: unknown) =>
    fetch(`${BASE}/api/incidents/${id}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body)
    }),
  importPcap: (file: File, captureScope: string) =>
    fetch(`${BASE}/api/forensics/pcap`, {
      method: "POST",
      headers: {
        "Content-Type": "application/vnd.tcpdump.pcap",
        "x-phantom-authorized": "true",
        "x-phantom-capture-scope": captureScope,
        "x-phantom-filename": file.name
      },
      body: file
    })
};
