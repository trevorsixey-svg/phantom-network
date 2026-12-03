# PHANTOM NETWORK deployment guide

This repository deploys as two services:

- **Frontend:** Next.js console on Vercel.
- **Backend:** Rust/Axum API on Render.

The public deployment is configured as a read-only portfolio demo. It serves generated telemetry and security signals, but disables incident mutations, lab regeneration and PCAP uploads. Do not expose the unauthenticated write endpoints as a public service.

## 1. Deploy the Rust API to Render

1. Sign in at [Render](https://render.com/) using the GitHub account that can access this repository.
2. Choose **New → Blueprint** and connect \`trevorsixey-svg/phantom-network\`.
3. Render detects the root-level \`render.yaml\`. Review the proposed service named \`phantom-network-api\`.
4. When prompted for \`CORS_ALLOWED_ORIGINS\`, enter the Vercel production origin after creating the frontend, or temporarily enter \`http://localhost:3000\` and update it later.
5. Approve the Blueprint and wait for the Rust build and deployment.
6. Copy the service URL, for example \`https://phantom-network-api.onrender.com\`.

The Blueprint configures:
- Root directory: \`engine\`
- Build command: \`cargo build --release\`
- Start command: \`./target/release/phantom-network-engine\`
- Health check: \`/health\`
- Bind address: \`0.0.0.0\`
- Public mode: \`PHANTOM_READ_ONLY=true\`

Render supplies the \`PORT\` environment variable. The Rust engine reads it at startup.

Verify the API by opening \`https://YOUR-API.onrender.com/health\`. It should return JSON with \`"status":"ok"\` and \`"read_only":true\`.

## 2. Deploy the Next.js console to Vercel

1. Sign in at [Vercel](https://vercel.com/) with GitHub.
2. Choose **Add New → Project** and import \`trevorsixey-svg/phantom-network\`.
3. Set **Root Directory** to \`console\`.
4. Confirm the framework is **Next.js**. Keep the default build command and output settings.
5. Add this environment variable for **Production**:

   \`NEXT_PUBLIC_API_BASE=https://YOUR-API.onrender.com\`

   Replace the example value with the actual Render service URL. Do not add a trailing slash.
6. Deploy the project and copy its production origin, for example \`https://phantom-network.vercel.app\`.

## 3. Allow the Vercel origin in Render

1. Return to Render and open the \`phantom-network-api\` service.
2. Open **Environment**.
3. Set \`CORS_ALLOWED_ORIGINS\` to the exact Vercel origin, such as \`https://phantom-network.vercel.app\`.
4. Save and redeploy the API.
5. If you later attach a custom frontend domain, add that exact origin to the comma-separated list as well.

CORS origins are scheme + hostname + optional port only. Do not include a path or trailing slash.

## 4. Verify the complete deployment

1. Open the Render health URL and confirm the engine reports \`status=ok\` and \`read_only=true\`.
2. Open the Vercel URL and wait for the engine indicator to show **ENGINE CONNECTED**.
3. Confirm the dashboard shows events, alerts, incident examples and network topology.
4. Confirm the public demo labels itself read-only and that mutation controls are disabled.
5. Test the page in a private/incognito browser window.

## 5. Free-tier limitations

Render's free web service can sleep after 15 minutes without traffic and may take about a minute to wake. Its filesystem is ephemeral and it has no persistent disk. This project currently stores its dataset and incident/import history in memory, so those records reset when the service restarts or redeploys.

This is suitable for a public portfolio demonstration, not a production SOC or continuous monitoring service. Persistent incidents, audit history, user accounts, authentication, rate limiting and secure analyst uploads must be implemented before enabling full operations for external users.

## 6. Updating the application

Push changes to the \`main\` branch. Render and Vercel can automatically redeploy from GitHub. Keep the GitHub Actions workflow passing before promoting changes to production.
