# PHANTOM NETWORK

**High-performance network security and threat intelligence workspace**

PHANTOM NETWORK is a defensive network-observability research platform. It combines a Rust event engine, a TypeScript operations console and explainable detection rules to help analysts inspect network telemetry, investigate anomalies and manage security incidents.

> **Safe-use boundary:** The initial release operates on generated lab telemetry only. Offline PCAP import is planned, not yet implemented. It does not scan public IP ranges, exploit hosts, intercept third-party traffic or perform unauthorised monitoring. Demo events are always labelled as simulated. Detection results are investigative leads, not proof of compromise.

## Architecture

- **Rust / Tokio / Axum:** asynchronous event ingestion, normalisation, rule-based detections and REST API.
- **Next.js / React / TypeScript:** responsive SOC-style interface, alert investigation and SVG network topology.
- **SQLite:** optional local persistence can be added in a later milestone; the initial engine is memory-first.
- **GitHub Actions:** formatting, linting, tests and production build.

## Initial capabilities

- Deterministic lab telemetry generator.
- Normalised network event schema.
- Explainable detections for scan-like bursts, repeated authentication failures, unusual outbound volume and denied-connection spikes.
- Severity scoring, evidence fields and MITRE ATT&CK technique references where relevant.
- Incident queue with status updates.
- Network asset and protocol summaries.
- SVG network-topology view derived from generated source/destination telemetry, with denied connections highlighted.
- Lab dataset regeneration from the analyst console.
- REST health, metrics, events, alerts, incidents and lab-regeneration endpoints.
- Explicit simulated-data banner and source provenance.
- No credentials, packet payloads or personal content are collected by the demo generator.

## Repository layout

```text
phantom-network/
├── engine/                 # Rust API and detection engine
│   ├── Cargo.toml
│   └── src/
├── console/                 # Next.js TypeScript analyst console
│   ├── app/
│   └── components/
├── docs/                    # Architecture and safe lab guide
├── .github/workflows/       # CI
└── README.md
```

## Run locally

Requirements: Rust stable, Node.js 20+, npm.

Terminal 1 — start the engine:

```bash
cd engine
cargo run
```

The API listens on `http://127.0.0.1:8787`.

Terminal 2 — start the console:

```bash
cd console
npm install
npm run dev
```

Open `http://localhost:3000`. The console expects the engine at `http://127.0.0.1:8787`; copy `console/.env.example` to `console/.env.local` to override it. The engine CORS policy allows the local development console origins only.

## Verify

```bash
cd engine && cargo fmt --check && cargo test
cd console && npm run typecheck && npm run lint && npm test && npm run build
```

## Roadmap

- [x] Rust event engine and defensive detection rules.
- [x] TypeScript security operations console.
- [x] Lab telemetry and incident workflow.
- [x] Network topology visualisation for simulated lab connections.
- [ ] Offline PCAP metadata importer with explicit operator confirmation.
- [ ] SQLite persistence and retention controls.
- [ ] Optional Linux eBPF sensor for systems the operator owns/administers.
- [ ] Role-based analyst workflow and audit history.
- [ ] Signed release artefacts and reproducible builds.

## Data provenance

Generated records are marked `simulated`. A future sensor or importer must preserve source, capture time, collection scope and operator authorisation metadata. The platform should never silently mix simulated and observed telemetry.

## Licence

MIT. See [LICENSE](LICENSE).
