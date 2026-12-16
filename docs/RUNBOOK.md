# Operations Runbook — `sentry`

---

## 1. Deploy Update ke VPS (`sentrydashboard.com`)
- **Opsi 1 (1-Click GitHub Actions)**: Repo `sentry` → Actions → **Run workflow**.
- **Opsi 2 (SSH Manual)**:
  ```bash
  ssh memora-vps
  cd ~/app/sentry
  git pull origin main
  docker compose -f docker-compose.prod.yml pull
  docker compose -f docker-compose.prod.yml up -d --remove-orphans
  ```

## 2. Catatan Teknis Penting
- **Kompatibilitas Rust Stable (`sqlx 0.8.6`)**: Workspace sudah di-upgrade dari `sqlx 0.7.4` ke `0.8.6` (`f22bf84`) agar kompatibel dengan perubahan type-inference Rust stable terbaru (`E0277` never-type `#148922`). Jangan downgrade ke `0.7.x`.
- **Caddyfile**: `deploy/Caddyfile` sudah menyediakan route `/health` + security headers + `X-Request-Id`.
