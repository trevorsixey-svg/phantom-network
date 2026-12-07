# PHANTOM NETWORK

**High-performance network security and threat intelligence workspace**

PHANTOM NETWORK is a defensive network-observability research platform. It combines a Rust event engine, a TypeScript operations console and explainable detection rules to help analysts inspect network telemetry, investigate anomalies and manage security incidents.

> **Safe-use boundary:** The platform uses generated lab telemetry and operator-confirmed offline PCAP metadata imports. Only inspect captures collected from systems and networks you own or are explicitly authorised to assess. The importer does not retain packet payloads, replay traffic, scan public IP ranges, exploit hosts or perform live third-party monitoring. Simulated and offline-imported records retain separate provenance labels. Detection results are investigative leads, not proof of compromise.

## Architecture

- **Rust / Tokio / Axum:** asynchronous event ingestion, normalisation, explainable detections, a bounded offline PCAP metadata parser and REST API.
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
- SVG network-topology view derived from the current analysis dataset, with denied connections highlighted.
- Operator-confirmed classic PCAP 2.4 Ethernet import, limited to 25 MiB and 100,000 packet records.
- Metadata-only Ethernet, IPv4/IPv6, TCP/UDP, ICMP and common IPv6 extension-header parsing; original packet payloads are not stored.
- Import summaries with capture scope, packet counts, asset counts, protocol distribution and source provenance.
- Offline detection windows anchored to the newest packet timestamp, so historical captures can be analysed.
- Lab dataset regeneration from the analyst console.
- REST health, metrics, events, alerts, incidents, lab-regeneration and offline-forensics endpoints.
- Explicit simulated-data banner and source provenance.
- No credentials or packet payloads are stored by the importer; only network metadata is retained in the current in-memory analysis window.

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
├── Dockerfile               # Multi-stage Rust API image for Koyeb
├── .dockerignore            # Excludes frontend and build artifacts from API image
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

Open `http://localhost:3000`. The console expects the engine at `http://127.0.0.1:8787`; copy `console/.env.example` to `console/.env.local` to override it. The engine CORS policy is configured through `CORS_ALLOWED_ORIGINS`; set it to the exact deployed frontend origin when hosting the console.

## Deployment

See [DEPLOYMENT.md](DEPLOYMENT.md) for the Koyeb Rust backend and Vercel Next.js frontend deployment steps, environment variables, and public read-only demo settings.

## API surface

- `GET /health` — engine health and operating mode.
- `GET /api/metrics` — aggregate event, alert and incident counts.
- `GET /api/events`, `GET /api/alerts`, `GET /api/incidents` — current analysis window.
- `PATCH /api/incidents/{id}` — update an incident workflow state.
- `POST /api/lab/refresh` — generate a fresh synthetic lab dataset.
- `POST /api/forensics/pcap` — import an authorised classic PCAP file as metadata only.
- `GET /api/forensics/imports` — recent import summaries for the current engine session.

The PCAP endpoint requires `x-phantom-authorized: true` and a declared `x-phantom-capture-scope` header. It accepts classic PCAP 2.4 with Ethernet link type only, limits uploads to 25 MiB and 100,000 packet records, and discards packet payloads after metadata parsing. A successful import replaces the current analysis window; **Regenerate lab** restores a fresh synthetic dataset.

## Engineering and security checks

The pull-request workflow checks the actual PR revision, not the base branch. Rust formatting, Clippy (warnings are errors), Rust unit tests and the production Docker build run separately from the console TypeScript, lint, test and production build. CodeQL analyses Rust, JavaScript/TypeScript and GitHub Actions.

The Docker image defaults to `PHANTOM_READ_ONLY=true` and port `8000`. Override read-only mode only for a controlled, authenticated environment; the explicit PCAP confirmation header is an operator acknowledgement, not an authentication mechanism.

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
- [x] Offline classic-PCAP metadata importer with explicit operator confirmation and payload exclusion.
- [ ] SQLite persistence and retention controls.
- [ ] Optional Linux eBPF sensor for systems the operator owns/administers.
- [ ] Role-based analyst workflow and audit history.
- [ ] Signed release artefacts and reproducible builds.

## Data provenance

Generated records are marked `simulated`; imported PCAP metadata is marked `offline_import`. Each import records the capture filename, operator-declared scope, import time and packet counts. The importer requires explicit authorisation confirmation and never writes packet payloads to disk. The current incident and import state is memory-first; SQLite persistence and audit history remain planned. The platform should never silently mix simulated and observed telemetry.

## Licence

MIT. See [LICENSE](LICENSE).
