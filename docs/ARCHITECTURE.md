# Architecture — `sentry`

---

## 1. Arsitektur End-to-End (Edge DTS → Cloud → Dashboard)

```mermaid
flowchart LR
    subgraph SITE["Industrial Site (OT Zone)"]
        DTS["DTS Sensor / Fiber Optic\nTemperature Source"]
        AGENT["sentry-agent (Rust)\nsource -> curve -> aggregator -> outbox"]
        DTS --> AGENT
    end

    subgraph CLOUD["VPS / Cloud (sentrydashboard.com)"]
        CADDY["Caddy / Host Nginx\nTLS + Headers"]
        API["sentry-api (Rust Axum)\ningest, public, auth, observability"]
        DB[("PostgreSQL\nsentry_db")]
        WEB["sentry-web\n(React + TS / Tauri)"]
        CADDY --> WEB
        CADDY --> API
        API <--> DB
    end

    AGENT -->|HTTPS Batch Ingest\n(Outbox Retry)| CADDY
    USER["Operator / Engineer"] -->|HTTPS| CADDY
```

---

## 2. Struktur Workspace Rust
- `crates/shared`: Struct kontrak telemetri, status zona, dan DTO bersama.
- `crates/api`:
  - `ingest.rs` — Endpoint ingesti data kurva suhu & status dari `sentry-agent`.
  - `public.rs` — Endpoint dashboard, chart historis, log alarm, dan denah zona.
  - `auth.rs` — Sesi & autentikasi user (`0004_sessions_and_trial_seed.sql`).
  - `observability.rs` — App Standard v1 (NDJSON logs, `X-Request-Id`, DB `/health` check).
- `crates/agent`: Edge collector dengan `outbox.rs` untuk menjamin tidak ada data hilang saat koneksi ke cloud terputus.
