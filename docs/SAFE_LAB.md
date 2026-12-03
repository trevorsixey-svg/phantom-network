# Safe lab operating guide

1. Use the built-in synthetic generator for initial testing.
2. Only inspect packet captures collected from systems and networks you own or are explicitly authorised to assess.
3. The offline importer requires an explicit operator confirmation and a declared capture scope for every upload.
4. Version 1 accepts classic PCAP 2.4 files with Ethernet link type. PCAPNG and non-Ethernet link types are rejected.
5. The importer parses metadata only: timestamps, Ethernet/IP addresses, TCP/UDP ports, protocol identifiers and frame lengths. Packet payloads are not stored, exported or replayed.
6. Uploads are limited to 25 MiB and 100,000 packet records. Captures with unsupported or malformed records are rejected; unsupported individual frame types are counted as skipped.
7. Never point this research build at public address ranges or third-party networks for live monitoring. This feature is an offline file importer, not an active scanner or packet-capture agent.
8. Treat detections as leads; validate context before declaring an incident.
9. Preserve provenance labels: simulated, offline_import or sensor. Do not silently combine simulated and observed telemetry.
