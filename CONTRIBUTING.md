# Contributing

## Development process

1. Open an issue describing the defensive analytics, forensics or engineering change.
2. Create a focused branch.
3. Add or update Rust tests for parsing, detection, state and API behaviour, and frontend tests for console behaviour.
4. Update architecture, safe-lab or deployment documentation when trust boundaries or operational behaviour change.
5. Submit a pull request with validation results and security implications.

## Local validation

Rust engine:

```bash
cd engine
cargo fmt --all -- --check
cargo clippy --all-targets --all-features
cargo test
```

Next.js console:

```bash
cd console
npm install
npm run typecheck
npm run lint
npm test
npm run build
```

Build the backend container from the repository root:

```bash
docker build -t phantom-network-engine .
```

## Security requirements

- Use synthetic telemetry or captures from networks you own or are explicitly authorised to assess.
- Never commit packet captures, credentials, personal information or confidential network data.
- Preserve source-provenance labels and explicit capture-scope checks.
- Do not store, export or replay packet payloads in the offline metadata importer.
- Keep public-demo write operations disabled unless a separately reviewed authenticated analyst mode is implemented.
- Do not add exploit execution, unauthorised scanning or credential collection.

Pull requests should explain the threat model, input validation, tests and operational limitations.
