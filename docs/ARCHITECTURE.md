# Architecture

\`\`\`text
Synthetic lab telemetry ----+
                            |
Authorised offline PCAP ----+--> Rust normalisation + explainable detection rules
(metadata only)             |                  |
                            |                  +--> Metrics / events / alerts / incidents REST API
                            |                                      |
                            |                                      v
                            |                               Next.js analyst console
                            |
                            +--> Import summary + source provenance
\`\`\`

## Trust boundaries

- Default generator emits private lab addresses only.
- Every generated record carries \`source=simulated\`.
- Imported packet records carry \`source=offline_import\` and retain only parsed metadata.
- The PCAP importer requires an explicit authorisation header and a declared capture scope.
- Packet payload bytes are discarded after parsing and are never written to disk.
- Version 1 accepts classic PCAP 2.4 with Ethernet link type; PCAPNG and other link types are rejected.
- Uploads are limited to 25 MiB and 100,000 packet records.
- Engine binds to loopback by default.
- CORS is restricted to local development console origins.
- Detection rules are transparent heuristics and require validation before operational use.
- Offline detection windows are anchored to the newest packet timestamp in the capture, not the current wall-clock time.

## Detection rules

| Rule | Logic | ATT&CK |
|---|---|---|
| PN-1001 | 30+ recent events to 12+ destination ports | T1046 |
| PN-1002 | 8+ denied SSH/RDP events | T1110 |
| PN-1003 | 50 MB+ aggregate bytes over 5+ events | T1041 |
| PN-1004 | 20+ denied events | Heuristic; no technique asserted |

## API

- \`GET /health\`
- \`GET /api/metrics\`
- \`GET /api/events\`
- \`GET /api/alerts\`
- \`GET /api/incidents\`
- \`PATCH /api/incidents/{id}\`
- \`POST /api/lab/refresh\`
- \`POST /api/forensics/pcap\`
- \`GET /api/forensics/imports\`

An offline import replaces the current analysis window; use **Regenerate lab** in the console to return to a new synthetic dataset. Recent import summaries remain in memory for the current engine session. SQLite persistence and a durable audit trail are a subsequent milestone.
