# AGENTS.md — `sentry` (DTS Industrial Temperature Monitoring & Cloud Dashboard)

> **Baca file ini & folder `docs/` sebelum mengubah kode.** Patuhi *Definition of Done* termasuk update `docs/` setiap perubahan fitur/bugfix atau protokol edge agent.

---

## 1. Ringkasan Project
- **Domain Produksi**: `https://sentrydashboard.com`
- **Tujuan**: Platform monitoring suhu industri berbasis **DTS (Distributed Temperature Sensing)** — mengumpulkan kurva suhu dari edge agent lapangan (`crates/agent`) ke cloud API (`crates/api`) + PostgreSQL (`sentry_db`), divisualisasikan pada Dashboard Web & Desktop Tauri (`app/`), plus landing page (`site/`).
- **Stack**:
  - **API (`crates/api`)**: Rust (`Axum` + `sqlx 0.8.6` PostgreSQL + App Standard v1 NDJSON/`X-Request-Id`/DB `/health`).
  - **Edge Agent (`crates/agent`)**: Rust daemon lapangan (pembacaan sumber DTS, agregator kurva suhu, *local outbox* untuk ketahanan saat jaringan putus, & push ke Cloud API).
  - **Shared (`crates/shared`)**: Tipe data & kontrak DTO bersama antara `agent` dan `api`.
  - **Web / Desktop App (`app/`)**: React + TypeScript + Vite + Tailwind + Tauri (`src-tauri`).
  - **Marketing Site (`site/`)**: Astro static site.
- **Deploy**: GHCR (`ghcr.io/nalen-dev/sentry-*`), `docker-compose.prod.yml` + Caddyfile (`deploy/Caddyfile`).

---

## 2. Peta Dokumentasi
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Diagram Mermaid end-to-end (DTS Edge Agent → Cloud API → Dashboard), migrasi PostgreSQL, & kontrak API.
- [docs/FEATURES.md](docs/FEATURES.md) — Penjelasan detail per fitur & per halaman (`Login`, `MainPage`, `Dashboard`, `ChartPage`, `LogsPage`, `SettingPage`).
- [docs/OT_IIOT_SPEC.md](docs/OT_IIOT_SPEC.md) — Spesifikasi Edge Agent (`source`, `curve`, `aggregator`, `outbox`, `cloud`), format telemetri DTS, & resiliensi jaringan lapangan.
- [docs/RUNBOOK.md](docs/RUNBOOK.md) — Build, test, deploy GHCR, & catatan upgrade `sqlx 0.8.6`.

---

## 3. Perintah Build & Verifikasi
```bash
# Rust API & Agent
cargo test --workspace

# Web Dashboard
cd app && npm ci && npm run build
```

---

## 4. Definition of Done (DoD)
1. `cargo test --workspace` dan `app` build lulus.
2. Update `docs/FEATURES.md`, `docs/ARCHITECTURE.md`, `docs/OT_IIOT_SPEC.md`, atau `docs/RUNBOOK.md` di commit yang sama.
