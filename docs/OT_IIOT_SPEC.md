# OT & IIoT Specification — `sentry` (DTS Edge Agent & Telemetry)

---

## 1. Pipeline Edge Agent (`crates/agent/src/`)
```mermaid
flowchart LR
    SRC["source.rs\nAkuisisi Data DTS"] --> CURVE["curve.rs\nParsing Profil Suhu"]
    CURVE --> AGG["aggregator.rs\nAgregasi Zona & Statistik"]
    AGG --> OUTBOX["outbox.rs\nLocal Persistent Queue"]
    OUTBOX --> CLOUD["cloud.rs\nHTTPS Push ke sentry-api"]
    STATUS["status.rs\nHeartbeat & Agent Health"] --> CLOUD
```

- **Ketahanan Jaringan Lapangan (`outbox.rs`)**: Jika koneksi internet dari lokasi pabrik/tambang ke `sentrydashboard.com` terputus, agent menyimpan payload ke antrean lokal (*outbox*) dan mengirim ulang otomatis saat koneksi kembali normal.
- **Simulasi & Pengujian Lokal**: Tersedia `simulator.py` dan `dev-gateway.mjs` di root repo untuk menguji alur data DTS tanpa hardware fisik.
- **Catatan Audit OT/Sensor Mendatang**: *(Tambahkan detail merek interrogator DTS, protokol serial/Modbus/TCP, dan peta zona kabel/denah setiap ada perubahan instalasi lapangan).*
