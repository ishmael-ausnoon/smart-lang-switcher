# Project Handoff Snapshot — Smart Lang Switcher (`v1.0.7`)

> บันทึกสถานะ ณ วันที่ **2026-12-28** — แก้บั๊ก `super` → `supพ` บน Microsoft Word และ push `v1.0.7` (`19f382a`) ขึ้น `origin` แล้ว

## 1. สถานะปัจจุบัน
- **เวอร์ชันล่าสุด:** `v1.0.7` (commit `19f382a`, tag `v1.0.7` pushed ไป `origin` แล้ว — ตรวจสอบสถานะ workflow `Build & Release` และป้าย `Latest` บน GitHub Releases อีกครั้ง)
- **Branch:** `main` (ซิงก์ตรงกับ `origin/main`)
- **Live Website:** https://ishmael-ausnoon.github.io/smart-lang-switcher/ (branch `main`, path `/`, `.nojekyll`) — อัปเดตป้าย/ปุ่มดาวน์โหลดเป็น `v1.0.7` แล้ว
- **Repository:** https://github.com/ishmael-ausnoon/smart-lang-switcher
- **GitHub Releases:** `v1.0.0`–`v1.0.6` rebuild จากประวัติที่ทำความสะอาดแล้ว; `v1.0.7` ถูก trigger จาก tag `v1.0.7` ผ่าน `.github/workflows/release.yml`
- **Local binary (สำคัญ):**
  - `target/release/sls.exe` (build ก่อน bump เลขเวอร์ชันเป็น `1.0.7` แต่รวมโค้ดที่แก้ `super` → `supพ` แล้ว) — **ผู้ใช้ยืนยันว่าใช้งานบน Word โอเคแล้ว**
  - ตอน bump เป็น `1.0.7` ไฟล์ `target/release/sls.exe` ยังเปิดใช้งานอยู่จึงติด `Access is denied (os error 5)` ทำให้ `dist/sls.exe` ในเครื่องยังเป็นไบนารีที่ฝังเลขเวอร์ชัน `1.0.6` (รวมโค้ดแก้แล้ว) — ถ้าต้องการไฟล์ในเครื่องเป็น `1.0.7` ให้ปิด `sls.exe` แล้วรัน `.\scripts\build-release.ps1` หรือดาวน์โหลดจาก GitHub Releases

## 2. สรุปการแก้ไขล่าสุด (`v1.0.7` — `19f382a`)
- **ปัญหา:** พิมพ์ `super` ขณะคีย์บอร์ดเป็น **TH** บน Microsoft Word แล้วกลายเป็น `supพ` (หลัง Shield แก้ `ห` → `sup` คีย์บอร์ดค้างเป็น TH)
- **สาเหตุ:**
  1. `ShieldDecision::ConvertEn` กลางคำใน `src/win32/hook.rs` (และ `ReturnDefault` อีก 2 จุด) ไม่ได้เรียก `request_layout(...)`
  2. `DESIRED_LANG` ใน `src/win32/layout.rs` ไม่เคยถูกล้างหลัง `switch_os_layout` เสร็จ ทำให้ถ้าก่อนหน้านั้นมีการสลับ `EN → TH` ค้างอยู่ `switch_os_layout(Lang::En)` จะ `return false` ทันที
- **การแก้ไข:**
  - `src/win32/hook.rs`: เพิ่ม `request_layout(Lang::En)` และปรับ `pending_until_ms = now + 240` ใน `ShieldDecision::ConvertEn` กลางคำ + เพิ่ม `request_layout(def_l)` ใน `ReturnDefault` ทั้งตอน Space/Enter และตอน idle
  - `src/win32/layout.rs`: รวม `LAYOUT_GEN` + `DESIRED_LANG` เป็น `LAYOUT_STATE: AtomicU64` พร้อม `LayoutGuard` เพื่อล้าง desired language แบบ atomic หลังสลับเสร็จโดยไม่ทับคำขอใหม่ + เพิ่ม unit test `layout_state_transitions_are_atomic_and_non_stale`
  - `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md`, `index.html`: อัปเวอร์ชันเป็น `v1.0.7`

## 3. สรุปผลการตรวจสอบ
- **ผลตรวจรอบ `v1.0.7` (`19f382a`):**
  - `cargo fmt --check`: ผ่าน
  - `cargo clippy --all-targets -- -D warnings`: ผ่าน (0 warnings / 0 errors)
  - `cargo test` (debug, โค้ดเดียวกันก่อน bump เลขเวอร์ชัน): **31 / 31 ผ่าน**
    - lib unit tests (`sls`): `5 / 5`
    - bin unit tests (`sls.exe`): `1 / 1` (`win32::layout::tests::layout_state_transitions_are_atomic_and_non_stale`)
    - `detector_tests`: `8 / 8`
    - `false_positive_sweep`: `1 / 1`
    - `real_world_stress`: `5 / 5`
    - `shield_zero_flash`: `3 / 3`
    - `torture_suite`: `8 / 8`
  - `cargo build --release`: ผ่าน (ก่อน bump เลขเวอร์ชัน) และผู้ใช้ทดสอบสดบน Microsoft Word ยืนยันแล้ว
  - `cargo test --release` และ `--bench` หลัง bump เป็น `1.0.7`: **ยังไม่ได้รันสำเร็จในเครื่อง** เพราะ `target/release/sls.exe` ถูกล็อกอยู่ (ต้องรอผลจาก GitHub Actions `Build & Release` หรือปิด `sls.exe` แล้วรันใหม่)
- **Baseline ที่บันทึกไว้ใน `v1.0.6`:**
  - `false_positive_sweep`: TH `0 / 62,055`, EN `0 / 17,087`
  - `real_world_stress`: Progressive TH `0 / 62,053`, EN `0 / 17,087`, 12/12 แปลงตั้งใจ
  - `torture_suite`: 42,849 คู่คำไทยติดกัน `0` หลอน, 27 ชุด EN/Code/CLI `0`, 44 Shield `0` หลุด, EN→TH `94/94`, TH→EN `98/98`
  - `sls.exe --bench`: `53 / 53 (100.0%)`

## 4. ข้อควรทราบสำหรับผู้ที่กลับมาทำต่อ
- **Build บน Windows:** หาก `vswhere.exe` หา MSVC ไม่เจอในสภาพแวดล้อมจำกัด ให้เรียก `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat` ก่อนรัน `cargo`
- **ข้อควรระวังใน `scripts/build-release.ps1`:** สคริปต์ยังไม่ได้ตรวจ `$LASTEXITCODE` หลังคำสั่ง `cargo` ถ้า `target\release\sls.exe` ถูกล็อก สคริปต์จะพิมพ์ error แต่ยังคัดลอกไฟล์เก่าไป `dist\sls.exe` ต่อและจบด้วย exit code `0` (ควรเพิ่มการตรวจ `$LASTEXITCODE` เมื่อมีโอกาส)
- **ไฟล์ผู้ใช้ในเครื่อง:** `%APPDATA%\SmartLangSwitcher\config.toml` เก็บค่าตั้งค่าเฉพาะเครื่อง (repo default ของ `allow_in_terminals` คือ `false`) และ `google_form_url` ใช้ค่าเริ่มต้นสาธารณะ `viewform?...` จาก `src/config.rs` (ห้ามเก็บลิงก์ `/edit` หรือ Google Sheet ส่วนตัวลง repo)
- **Privacy & Policy:** รักษา Zero Network 100% ใน `sls.exe`, mask คำเสี่ยงในเอกสารสาธารณะทั้งหมด, และแสดงเครดิตผู้พัฒนาเฉพาะชื่อ (`นายอิสมาแอล อุสนุน`) ไม่มีชื่อหน่วยงาน
- **การออกเวอร์ชันใหม่:**
  1. อัปเดตเวอร์ชันใน `Cargo.toml` / `Cargo.lock` และตัวเลขใน `README.md` / `index.html` / `CHANGELOG.md`
  2. รัน `.\scripts\build-release.ps1` (ต้องปิด `sls.exe` เดิมก่อนเขียนทับ `target\release\sls.exe` และ `dist\sls.exe`)
  3. Commit, สร้าง tag `vX.Y.Z`, push `main` และ push tag **ทีละ tag** (GitHub Actions ข้ามการรันเมื่อ push เกิน 3 tags พร้อมกัน)
  4. ตรวจสอบป้าย `Latest` บน GitHub Releases ให้ชี้ที่เวอร์ชันล่าสุดเสมอ

## 5. งานที่ทำต่อได้ในอนาคต (Optional)
- ตรวจผล GitHub Actions ของ tag `v1.0.7` และยืนยันว่า `Latest` ชี้ที่ `v1.0.7`
- เพิ่มการตรวจ `$LASTEXITCODE` ใน `scripts/build-release.ps1` เพื่อไม่ให้คัดลอกไฟล์เก่าเมื่อ `cargo` ล้มเหลว
- เพิ่มการสังเกต/ป้องกัน race ใน `hook.rs`/`worker.rs` กรณีตัวอักษร `TypeText` ในช่วง `pending_lang` ถูกแซงคิวโดยคีย์ถัดไปผ่าน `CallNextHookEx` (เช่น `supre`) หรือตรวจว่าอาการตัว `e` หายบน Word ยังเกิดซ้ำหรือไม่
- เพิ่ม Layout `Pattachote` / `Manoonchai` / `Dvorak` / `Colemak`
- ขยายคลังคำอังกฤษ / Statistical N-gram ขนาดเล็ก
- สร้าง `sls-settings` GUI แยกโปรเซส
- จัดทำ manifest สำหรับ **Winget** และ **Scoop**
- พอร์ต `src/core/` ไป macOS / Linux
- ฝั่งเจ้าของโปรเจกต์: ตั้ง `จำกัดการตอบกลับ 1 ครั้ง` ใน Google Form Settings และทดสอบ pre-fill dropdown จริง 1 รอบ
