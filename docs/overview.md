# Project Overview — Smart Lang Switcher (`sls.exe`)

เอกสารสรุปภาพรวมโครงการฉบับสมบูรณ์สำหรับใช้อ้างอิง นำเสนอ หรือต่อยอดในอนาคต

- **ชื่อโครงการ:** Smart Lang Switcher (`sls.exe`)
- **เวอร์ชันล่าสุด:** `v1.0.6` (2026-12-24)
- **ผู้พัฒนา:** นายอิสมาแอล อุสนุน (GitHub: [@ishmael-ausnoon](https://github.com/ishmael-ausnoon))
- **สัญญาอนุญาต:** MIT License
- **Repository:** https://github.com/ishmael-ausnoon/smart-lang-switcher
- **หน้าเว็บไซต์ (GitHub Pages):** https://ishmael-ausnoon.github.io/smart-lang-switcher/
- **Release ล่าสุด:** https://github.com/ishmael-ausnoon/smart-lang-switcher/releases/latest

---

## 1. ปัญหาที่แก้ (Problem Statement)
ผู้ใช้ภาษาไทยที่ต้องสลับพิมพ์ **TH ↔ EN** ทั้งวันบน Windows มักเจอปัญหา 4 อย่างซ้ำๆ:
1. พิมพ์ยาวๆ แล้วลืมสลับแป้น (เช่น `l;ylfu8iy[` แทน `สวัสดีครับ`) ต้องลบพิมพ์ใหม่
2. เผลอพิมพ์คำอังกฤษตอนค้างแป้นไทยขณะแชร์หน้าจอ/ขึ้นโปรเจกเตอร์ เช่น `super`, `select`, `support`, `submit`, `server` แล้วโผล่คำไทยชวนอาย (`ห*` / `ห*ำ`) ขึ้นจอทันที
3. พิมพ์ไทยกับอังกฤษติดกันไม่เว้นวรรค (เช่น `houseบ้านhouse`, `ทดสอบtestทดสอบ`) หรือพิมพ์ใน Terminal / CLI แล้วเครื่องมือทั่วไปไม่รองรับ
4. เครื่องมือบางตัวใช้ runtime ใหญ่ (Python/Electron), กิน RAM สูง หรือมีโค้ดต่อเน็ตที่ผู้ใช้ไม่สบายใจเรื่องความปลอดภัย

## 2. แนวคิดการออกแบบ (Design Philosophy)
- **Zero-Switch Typing:** พิมพ์ไปก่อน ไม่ต้องกดปุ่มสลับภาษาเอง เมื่อระบบมั่นใจจะลบแล้วแทนด้วยข้อความที่ถูกต้องพร้อมสลับ Layout อัตโนมัติ
- **Zero-Flash Protection:** กักตัวอักษรที่อาจประกอบเป็นคำเสี่ยงไว้ใน RAM *ก่อน* ที่ Windows จะวาดลงจอแม้แต่เฟรมเดียว
- **Zero Network & Zero Keylogging:** ไม่มีโค้ด HTTP client, ไม่ส่ง telemetry, ไม่บันทึกสิ่งที่พิมพ์ลงดิสก์ — แม้กระทั่งการแจ้งคำผิดหรือตรวจเวอร์ชันใหม่ก็ใช้แค่การเปิด Browser เมื่อผู้ใช้กดเอง
- **Core / Platform Separation:** แยกตรรกะตรวจจับทั้งหมดไว้ใน `src/core/` (Pure Rust ไม่พึ่ง Win32) เพื่อให้ทดสอบได้เร็ว 100% และพอร์ตไป OS อื่นได้ง่าย

## 3. ประโยชน์ที่ผู้ใช้ได้รับ (Benefits)
- ประหยัดเวลาและไม่เสียจังหวะคิดเวลาสลับแชท โค้ด เอกสาร และ CLI
- ปลอดภัยทางภาพลักษณ์ขณะประชุมหรือนำเสนอหน้าจอ (Zero-Flash Shield)
- มั่นใจเรื่องความเป็นส่วนตัว (เปิดซอร์ส 100% + Offline + ตรวจ SHA256 ได้)
- เครื่องเบาสุดขีด พกพาได้ไฟล์เดียวไม่ต้องติดตั้ง ไม่ต้องใช้สิทธิ์ Admin

## 4. ความสามารถหลัก (Key Features)
- **Bidirectional Auto-Switch (`US QWERTY ↔ Thai Kedmanee`):** ประเมินจากไวยากรณ์ไทย + โครงสร้าง/bigram อังกฤษ + คลังคำฝังตัว + บริบทคำก่อนหน้า
- **Pre-Screen Sensitive Shield (Zero-Flash):** ครอบคลุมทั้งตัวพิมพ์เล็กและ Shift/CapsLock, ปิดบังใน Mini OSD, ปล่อยคำไทยจริงอย่าง `หีบ`/`หีบห่อ` ผ่านได้ปกติ
- **Sticky Default Language:** `zero_switch` (ค่าเริ่มต้น), `en_default`, `th_default`, `manual`
- **Tail-Switch Detection & Carry-Over Buffer:** จับสลับภาษาแบบไม่เว้นวรรคต่อเนื่อง (`houseบ้านhouse`, `ทดสอบtestทดสอบ`)
- **Terminal / CLI Ready:** เปิด/ปิดผ่าน System Tray (`allow_in_terminals`), แก้ Slash commands (`ฝทนกำส` → `/model`, `แสร` → `cli`), นับและคืนตัวอักษรแบบ Grapheme-Aware สำหรับสระ/วรรณยุกต์ไทย (`ำ`, `[น้]`)
- **Smart Guards:** Code guard (`camelCase`, `snake_case`, URL, email, path, `--flag`, `::`, `host:port`, semver, arch triples, dotted identifiers, `'literal'`, whitelist prefixes), Password field guard (`ES_PASSWORD`), Fullscreen game guard, Barcode burst guard (`< 22 ms`), Exclude apps (Password managers / games)
- **Undo & Selection Convert:** `Shift+Backspace` (Undo & จำไม่แก้ซ้ำในรอบนั้น), `Shift+CapsLock` (สลับภาษาข้อความที่คลุมดำ), `F9` (พัก/เปิดการทำงาน)
- **Zero-Network Feedback & Update:** เมนู System Tray เปิด Pre-filled GitHub Issue (มีบอท `sls --sim` Auto-Verify), Google Form แบบ Dropdown, และหน้า GitHub Releases ล่าสุด
- **CLI Utilities:** `--background`, `--install-startup`, `--uninstall-startup`, `--status`, `--bench`, `--sim`, `--reload`, `--quit`, `--version`

## 5. เทคโนโลยีที่ใช้ (Tech Stack)
- **ภาษา:** Rust (Edition 2021, Release profile: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, `+crt-static`)
- **Platform Layer:** Pure Win32 API ผ่าน `windows-sys 0.59` (ไม่ใช้ Electron/WebView/Python runtime)
- **Config Serialization:** `serde` + `toml` (`%APPDATA%\SmartLangSwitcher\config.toml`)
- **Embedded Dictionary:** Custom front-coded block binary (`build.rs`, block size 16, binary search `O(log N)` จาก `.rdata`) — PyThaiNLP `words_th.txt` (`62,055` คำ, Apache-2.0) + curated EN (`17,087` คำ)
- **Resource & Branding:** `winresource` ฝังไอคอน `.ico` 3 สถานะ (Active / Manual / Paused) และ DPI-aware manifest
- **CI/CD & Web:** GitHub Actions (`release.yml`, `verify-wrong-word.yml`), GitHub Pages (HTML/CSS/JS)

## 6. ผลลัพธ์จากการ Build และทดสอบจริง (`v1.0.6`)
| ตัวชี้วัด | ผลจริง (Windows x64 Release) |
| :--- | :--- |
| ขนาดไฟล์ `sls.exe` (GitHub Release / Local) | `1.56–1.57 MB` (`1,639,936` / `1,649,152 bytes`) |
| Private Memory ขณะพัก | `1.75 MB` (Working Set ~`11 MB` รวม Win32 DLLs) |
| Unit tests (`--lib`) | `5 / 5` (keymap + feedback masking & URL safety) |
| Benchmark + Zero-Flash Shield (`--bench`) | `53 / 53 (100.0%)` |
| `detector_tests.rs` | `8 / 8` |
| `shield_zero_flash.rs` | `3 / 3` |
| `false_positive_sweep.rs` | TH `0 / 62,055`, EN `0 / 17,087` |
| `real_world_stress.rs` | `5 / 5` (Progressive TH `0 / 62,053`, EN `0 / 17,087`, 50+ TH & 35+ EN/code `0` หลอน, 12/12 แปลงตั้งใจ) |
| `torture_suite.rs` | `8 / 8` (42,849 คู่คำไทยติดกัน `0` หลอน, 27 ชุด EN/Code/CLI `0`, 44 Shield `0` หลุด, 17 Thai grapheme marks, EN→TH `94/94`, TH→EN `98/98`) |
| `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` | `0` warnings / `0` errors |

## 7. ข้อจำกัดที่ทราบ (Known Limitations)
- **Windows UIPI:** ในโหมดผู้ใช้ทั่วไป Windows ไม่อนุญาตให้ inject ข้อความเข้าหน้าต่างที่เปิดแบบ *Run as Administrator*
- **Antivirus / SmartScreen:** ไม่มี code signing certificate (โครงการโอเพนซอร์สฟรี) อาจขึ้น SmartScreen ครั้งแรก (`More info → Run anyway`) — ผู้ใช้ตรวจซอร์สและ `SHA256.txt` ได้
- **Layout ที่รองรับ:** ปัจจุบันรองรับเฉพาะ `US QWERTY ↔ Thai Kedmanee`
- **ไม่มี auto-update ในตัว:** ตั้งใจเลือกแนวทาง Zero Network 100% ผู้ใช้กดเมนู `ตรวจสอบเวอร์ชันใหม่` เปิดหน้า Releases เอง

## 8. แนวทางต่อยอดในอนาคต (Future Roadmap)
1. เพิ่ม Layout อื่น (Pattachote, Manoonchai, Dvorak, Colemak)
2. ขยายคลังคำอังกฤษ / Statistical N-gram ขนาดจิ๋ว (ยังคง `.exe < 3 MB`)
3. พอร์ต `src/core/` สู่ macOS / Linux
4. สร้าง GUI ตั้งค่าแยกโปรเซส (`sls-settings`)
5. เผยแพร่ผ่าน Winget / Scoop
6. พิจารณาโหมด Task Scheduler สำหรับ Elevated windows แบบ opt-in

## 9. เอกสารที่เกี่ยวข้อง
- [README.md](../README.md) — หน้าแนะนำสำหรับผู้ใช้ทั่วไป
- [CHANGELOG.md](../CHANGELOG.md) — ประวัติการเปลี่ยนแปลงแต่ละเวอร์ชัน
- [CONTRIBUTING.md](../CONTRIBUTING.md) — คู่มือร่วมพัฒนาและแจ้งคำผิด
- [docs/architecture.md](architecture.md) — สถาปัตยกรรมเชิงเทคนิค
- [docs/plan.md](plan.md) — พิมพ์เขียวตอนวางแผน
- [docs/handoff.md](handoff.md) — บันทึกสถานะล่าสุดสำหรับส่งต่องาน
- [docs/google-form-setup.md](google-form-setup.md) — สคริปต์สร้าง Google Form Dropdown
- [docs/open_source_th_en.md](open_source_th_en.md) — สรุปเปรียบเทียบโปรเจกต์ Open-Source อ้างอิง
- [THIRD_PARTY.md](../THIRD_PARTY.md) — เครดิตและสัญญาอนุญาตข้อมูลบุคคลที่สาม
