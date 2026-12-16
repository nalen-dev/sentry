# Functional Specification (Per Fitur & Per Halaman) — `sentry`

---

## 1. Login (`Login.tsx`)
- **Tujuan**: Autentikasi operator & pengguna dashboard (`0002_web_users_logs.sql`, `0004_sessions_and_trial_seed.sql`).

## 2. Main Overview (`MainPage.tsx`)
- **Tujuan**: Halaman portal/ringkasan utama status keseluruhan site & navigasi cepat ke monitoring zona.

## 3. Live Monitoring Dashboard (`Dashboard.tsx`)
- **Tujuan**: Tampilan visual real-time kondisi suhu pada denah fasilitas (`public/denah.png`), status kesehatan zona/channel DTS, serta indikator warning/alarm suhu tinggi.

## 4. Temperature Curve & Historical Charts (`ChartPage.tsx`)
- **Tujuan**: Analisis grafik profil suhu sepanjang kabel fiber/zona (*distance vs temperature*) serta perbandingan tren historis untuk mendeteksi anomali panas (*hotspot*) secara dini.

## 5. Event & Alarm Logs (`LogsPage.tsx`)
- **Tujuan**: Riwayat log kejadian, peringatan suhu melewati ambang batas, & status konektivitas agent.

## 6. Settings (`SettingPage.tsx`)
- **Tujuan**: Konfigurasi threshold alarm per zona, preferensi tampilan, dan informasi plan/akun (`0003_user_plan.sql`).
