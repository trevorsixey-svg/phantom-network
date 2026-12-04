# Security Policy

## Scope

PHANTOM NETWORK is a defensive network-telemetry research platform. The public portfolio configuration is read-only. Offline PCAP analysis is intended only for captures collected from systems and networks the operator owns or is explicitly authorised to assess. The importer accepts classic PCAP Ethernet metadata and does not retain packet payloads. Review [docs/SAFE_LAB.md](docs/SAFE_LAB.md) before using forensic features.

Do not commit packet captures, credentials, private indicators, personal information or confidential network records. Do not expose unauthenticated write endpoints or use the project for live monitoring of third-party networks.

## Reporting a vulnerability

Do not publish exploit details, secrets, packet captures or sensitive information in a public issue. If GitHub private vulnerability reporting is available, use the repository Security tab. Otherwise, contact the maintainer privately through the GitHub profile with the affected endpoint or component, impact and safe reproduction steps.

## Supported versions

Security fixes are applied to the latest code on the default branch. This is a research demonstration, not a production SOC or continuous monitoring service.
