# Project Handoff Snapshot — Smart Lang Switcher (`v1.0.6`)

> บันทึกสถานะ ณ วันที่ **2026-12-25** — โปรเจกต์อยู่ในสถานะ **เสร็จสมบูรณ์ พร้อมใช้งานสาธารณะ (Stable)** ไม่มีงานค้างในโค้ดหรือ CI

## 1. สถานะปัจจุบัน
- **เวอร์ชันล่าสุด:** `v1.0.6` (tag `v1.0.6` ถูกตั้งเป็น **`Latest`** บน GitHub Releases)
- **Branch:** `main` (ซิงก์ตรงกับ `origin/main`)
- **Live Website:** https://ishmael-ausnoon.github.io/smart-lang-switcher/ (`HTTP 200`, branch `main`, path `/`, `.nojekyll`)
- **Repository:** https://github.com/ishmael-ausnoon/smart-lang-switcher
- **GitHub Releases:** `v1.0.0`–`v1.0.6` rebuild จากประวัติที่ทำความสะอาดแล้ว (ไม่มีชื่อหน่วยงานหลงเหลือในทุก commit, tag และ release binary)
- **Workflows:** `Build & Release` และ `pages-build-deployment` ผ่านเขียวทั้งหมด, ลบ run `action_required` เก่าออกครบแล้ว
- **Local binary:** `dist/sls.exe` (`v1.0.6`, `1.57 MB`, benchmark `53/53`)

## 2. สรุปผลการตรวจสอบฐาน (Baseline)
- `cargo fmt --check`: ผ่าน
- `cargo clippy --all-targets -- -D warnings`: 0 warnings / 0 errors
- `cargo test --release`:
  - unit tests: `5 / 5`
  - `detector_tests`: `8 / 8`
  - `shield_zero_flash`: `3 / 3`
  - `false_positive_sweep`: TH `0 / 62,055`, EN `0 / 17,087`
  - `real_world_stress`: `5 / 5` (Progressive TH `0 / 62,053`, EN `0 / 17,087`, 12/12 แปลงตั้งใจ)
  - `torture_suite`: `8 / 8` (42,849 คู่คำไทยติดกัน `0` หลอน, 27 ชุด EN/Code/CLI `0`, 44 Shield `0` หลุด, EN→TH `94/94`, TH→EN `98/98`)
- `sls.exe --bench`: `53 / 53 (100.0%)`

## 3. ข้อควรทราบสำหรับผู้ที่กลับมาทำต่อ
- **Build บน Windows:** หาก `vswhere.exe` หา MSVC ไม่เจอในสภาพแวดล้อมจำกัด ให้เรียก `vcvars64.bat` ของ VS 2022 Build Tools ก่อนรัน `cargo`
- **ไฟล์ผู้ใช้ในเครื่อง:** `%APPDATA%\SmartLangSwitcher\config.toml` เก็บค่าตั้งค่าเฉพาะเครื่อง (repo default ของ `allow_in_terminals` คือ `false`) และ `google_form_url` ใช้ค่าเริ่มต้นสาธารณะ `viewform?...` จาก `src/config.rs` (ห้ามเก็บลิงก์ `/edit` หรือ Google Sheet ส่วนตัวลง repo)
- **Privacy & Policy:** รักษา Zero Network 100% ใน `sls.exe`, mask คำเสี่ยงในเอกสารสาธารณะทั้งหมด, และแสดงเครดิตผู้พัฒนาเฉพาะชื่อ (`นายอิสมาแอล อุสนุน`) ไม่มีชื่อหน่วยงาน
- **การออกเวอร์ชันใหม่:**
  1. อัปเดตเวอร์ชันใน `Cargo.toml` และตัวเลขใน `README.md` / `index.html` / `CHANGELOG.md`
  2. รัน `.\scripts\build-release.ps1` (ต้องปิด `sls.exe` เดิมก่อนเขียนทับ `dist\sls.exe`)
  3. Commit, สร้าง tag `vX.Y.Z`, push `main` และ push tag **ทีละ tag** (GitHub Actions ข้ามการรันเมื่อ push เกิน 3 tags พร้อมกัน)
  4. ตรวจสอบป้าย `Latest` บน GitHub Releases ให้ชี้ที่เวอร์ชันล่าสุดเสมอ

## 4. งานที่ทำต่อได้ในอนาคต (Optional)
- เพิ่ม Layout `Pattachote` / `Manoonchai` / `Dvorak` / `Colemak`
- ขยายคลังคำอังกฤษ / Statistical N-gram ขนาดเล็ก
- สร้าง `sls-settings` GUI แยกโปรเซส
- จัดทำ manifest สำหรับ **Winget** และ **Scoop**
- พอร์ต `src/core/` ไป macOS / Linux
- ฝั่งเจ้าของโปรเจกต์: ตั้ง `จำกัดการตอบกลับ 1 ครั้ง` ใน Google Form Settings และทดสอบ pre-fill dropdown จริง 1 รอบ
