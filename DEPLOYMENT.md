# PHANTOM NETWORK deployment guide

PHANTOM NETWORK is deployed as two separate services:

- **Backend:** Rust/Axum API on Koyeb, built from the repository-root Dockerfile.
- **Frontend:** Next.js analyst console on Vercel, using the \`console\` root directory.

The public portfolio deployment is intentionally read-only. It serves generated telemetry, security signals, incident examples and network topology, but disables incident changes, lab regeneration and PCAP uploads. Do not expose the unauthenticated write endpoints as a public service.

## 1. Deploy the Rust API to Koyeb

1. Open the [Koyeb control panel](https://app.koyeb.com/).
2. Choose **Create Web Service** and select **GitHub** as the deployment source.
3. If prompted, install the Koyeb GitHub App and grant it access to \`trevorsixey-svg/phantom-network\`.
4. Select repository \`trevorsixey-svg/phantom-network\` and branch \`main\`.
5. In **Builder**, choose **Dockerfile**.
6. Set the work directory to the repository root. Set the Dockerfile location to \`Dockerfile\`.
7. Name the app and service \`phantom-network-api\`.
8. Choose the **Free** instance, if it is available in your organization. The Free instance is limited to one per organization.
9. Choose **Washington, D.C.** or **Frankfurt**. Washington, D.C. is a sensible default for a US-focused portfolio audience.
10. Under **Exposed ports**, add port \`8000\` with protocol \`HTTP\`, and route public HTTP traffic to that port.
11. Configure the health check as HTTP path \`/health\` on port \`8000\`.
12. Add the environment variables below, then deploy.

### Koyeb environment variables

| Name | Value |
|---|---|
| \`HOST\` | \`0.0.0.0\` |
| \`PHANTOM_READ_ONLY\` | \`true\` |
| \`CORS_ALLOWED_ORIGINS\` | \`http://localhost:3000\` (temporary; replace after Vercel deployment) |
| \`RUST_LOG\` | \`info\` |
| \`PORT\` | Provided automatically by Koyeb; do not set manually |

The root Dockerfile builds \`engine/Cargo.toml\`, copies the compiled Rust binary into a small Debian runtime image, and runs it as a non-root user. It exposes port 8000. Koyeb sets \`PORT\` to the lowest exposed port, so make sure the exposed HTTP port is 8000.

### Verify the backend

After the deployment is healthy, copy the public \`.koyeb.app\` domain shown on the Koyeb service page and open:

\`https://YOUR-KOYEB-DOMAIN.koyeb.app/health\`

Expected JSON fields include:

- \`"status": "ok"\`
- \`"service": "phantom-network-engine"\`
- \`"read_only": true\`

Also check:

- \`https://YOUR-KOYEB-DOMAIN.koyeb.app/api/metrics\`
- \`https://YOUR-KOYEB-DOMAIN.koyeb.app/api/alerts\`

Do not continue to Vercel until the health endpoint returns successfully.

## 2. Deploy the Next.js console to Vercel

1. Open the [Vercel dashboard](https://vercel.com/dashboard).
2. Select **Add New → Project**.
3. Import \`trevorsixey-svg/phantom-network\`.
4. Set **Root Directory** to \`console\`.
5. Confirm the framework is **Next.js**. Keep the default build and output settings.
6. Add this environment variable for the **Production** environment:

   \`NEXT_PUBLIC_API_BASE=https://YOUR-KOYEB-DOMAIN.koyeb.app\`

   Replace the example with the exact Koyeb service domain. Do not add a trailing slash.
7. Deploy and copy the Vercel production URL, for example \`https://phantom-network.vercel.app\`.

If you change \`NEXT_PUBLIC_API_BASE\` later, trigger a new Vercel deployment because Next.js embeds public environment variables during the build.

## 3. Connect Vercel to Koyeb with CORS

1. Return to Koyeb and open the \`phantom-network-api\` service.
2. Open **Settings** or **Environment variables**.
3. Change \`CORS_ALLOWED_ORIGINS\` from the temporary localhost value to the exact Vercel origin, for example:

   \`https://phantom-network.vercel.app\`

4. Do not include a page path or trailing slash.
5. Save the change and redeploy the Koyeb service.

If you later attach a custom domain to Vercel, add that exact origin to the comma-separated CORS list too.

## 4. Verify the full deployment

1. Open the Koyeb \`/health\` endpoint and confirm \`status=ok\` and \`read_only=true\`.
2. Open the Vercel site in a private/incognito browser window.
3. Wait for the header to show **ENGINE CONNECTED**.
4. Confirm metrics, detection alerts, incident examples and network topology load.
5. Confirm the public read-only banner is visible.
6. Confirm incident selectors, lab regeneration and PCAP upload controls are disabled.
7. Inspect the browser console for CORS or failed API requests if the dashboard remains offline.

## 5. Koyeb Free instance limitations

Koyeb documents one Free Web Service per organization, with 512 MB RAM, 0.1 vCPU and 2 GB SSD. It is intended for testing and hobby projects, not production applications. Free instances are available in Washington, D.C. or Frankfurt, cannot use persistent Volumes or custom scaling, and scale down to zero after one hour without traffic.

This project currently stores telemetry, incidents and import summaries in memory. Those records reset when the service restarts or scales down to zero. The public read-only configuration is suitable for a portfolio demonstration, not a production SOC or continuous monitoring service. Persistent incident storage, durable audit history, authentication, rate limiting and secure analyst uploads must be implemented before enabling full operations for external users.

## 6. Updating the application

Koyeb's GitHub deployment can automatically rebuild when changes are pushed to the deployed branch. Vercel can also redeploy from GitHub. Keep GitHub Actions passing before promoting changes.
