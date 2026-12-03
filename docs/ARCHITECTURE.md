# Architecture

```text
Synthetic lab telemetry
        |
        v
Rust normalisation + explainable detection rules
        |
        +--> Metrics / events / alerts / incidents REST API
        |                    |
        |                    v
        |             Next.js analyst console
        |
        +--> Evidence + ATT&CK references
```

## Trust boundaries

- Default generator emits private lab addresses only.
- Every generated record carries `source=simulated`.
- No raw payload content is generated or retained.
- Engine binds to loopback by default.
- CORS is permissive for local development only; production must restrict allowed origins.
- Detection rules are transparent heuristics and require validation before operational use.

## Detection rules

| Rule | Logic | ATT&CK |
|---|---|---|
| PN-1001 | 30+ recent events to 12+ destination ports | T1046 |
| PN-1002 | 8+ denied SSH/RDP events | T1110 |
| PN-1003 | 50 MB+ aggregate bytes over 5+ events | T1041 |
| PN-1004 | 20+ denied events | Heuristic; no technique asserted |

## API
- `GET /health`
- `GET /api/metrics`
- `GET /api/events`
- `GET /api/alerts`
- `GET /api/incidents`
- `PATCH /api/incidents/{id}`
- `POST /api/lab/refresh`
