# Changelog

บันทึกประวัติการเปลี่ยนแปลงสำคัญทั้งหมดของ **Smart Lang Switcher (`sls.exe`)**  
อ้างอิงรูปแบบ [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) และใช้ [Semantic Versioning](https://semver.org/)

## [Unreleased]

## [1.0.7] — 2026-12-28
### Fixed
- แก้ปัญหาคำที่เข้า Pre-Screen Shield (เช่น `super` → `supพ`) ค้างเป็นภาษาไทยหลังแก้คำกลางคำ โดยเพิ่ม `request_layout(Lang::En)` ใน `ShieldDecision::ConvertEn` (`src/win32/hook.rs`) และ `request_layout(def_l)` ในจุด `ReturnDefault` ทั้งตอนกด Space/Enter และตอน idle
- รวม `LAYOUT_GEN` และ `DESIRED_LANG` ใน `src/win32/layout.rs` เป็น `LAYOUT_STATE: AtomicU64` พร้อม `LayoutGuard` เพื่อล้างค่า desired language แบบ atomic หลังสลับภาษาเสร็จ ป้องกันสถานะเก่าค้างไปบล็อกการสลับภาษาครั้งถัดไป

### Added
- Unit test `layout_state_transitions_are_atomic_and_non_stale` ใน `src/win32/layout.rs`

### Changed
- เพิ่มเอกสารมาตรฐานครบชุด (`CHANGELOG.md`, `CONTRIBUTING.md`, `docs/overview.md`, `docs/architecture.md`, `docs/handoff.md`)
- เปิดหน้าเว็บไซต์โครงการบน GitHub Pages (`index.html`, `styles.css`, `script.js`, `.nojekyll`) ที่ [https://ishmael-ausnoon.github.io/smart-lang-switcher/](https://ishmael-ausnoon.github.io/smart-lang-switcher/)

## [1.0.6] — 2026-12-24
### Added
- เมนู System Tray **`ตรวจสอบเวอร์ชันใหม่ (ปัจจุบัน vX.Y.Z)...`** เปิดหน้า GitHub Releases ล่าสุดใน Browser (Zero Network 100%)
- คำแนะนำวิธีอัปเดตเวอร์ชันใน `README.md` และกล่อง About

### Changed
- ปรับเครดิตผู้พัฒนาให้แสดงเฉพาะชื่อผู้พัฒนา (`นายอิสมาแอล อุสนุน`) และ GitHub (`@ishmael-ausnoon`) ทั้งในซอร์สโค้ด, `LICENSE`, `build.rs`, `README.md`, และต้นแบบ Python

## [1.0.5] — 2026-12-24
### Changed
- เปลี่ยนค่าเริ่มต้น `google_form_url` เป็น Google Form ใหม่แบบ **Dropdown** สำหรับช่อง `ทิศทางภาษา` (`TH -> EN`, `EN -> TH`) และ `โหมดที่ใช้งาน` (`zero_switch`, `en_default`, `th_default`, `manual`)
- อัปเดตคู่มือ Google Apps Script ใน `docs/google-form-setup.md` ให้รองรับ `addListItem()`

## [1.0.4] — 2026-12-24
### Added
- ระบบรายงานคำผิดแบบ Zero Network จาก System Tray:
  - **`รายงานคำผิด (GitHub)`** เปิด Pre-filled GitHub Issue Form (`.github/ISSUE_TEMPLATE/wrong-word.yml`)
  - **`รายงานคำผิด (Google Form)...`** เปิด Pre-filled Google Form สาธารณะ (ตั้งค่าเริ่มต้นใน `config.rs` และปรับ/ปิดได้ใน `config.toml`)
  - Module `src/core/feedback.rs` พร้อม `mask_sensitive_text()`, RFC 3986 percent-encoding และตรวจ `https://` เท่านั้น
- GitHub Actions workflow `.github/workflows/verify-wrong-word.yml` รัน `sls --sim` ตรวจสอบ Issue ที่ติด label `wrong-word` อัตโนมัติและติดป้าย `verified-bug` / `cannot-reproduce`
- คู่มือ `docs/google-form-setup.md`

## [1.0.3] — 2026-12-24
### Added
- ชุดทดสอบหนัก `tests/torture_suite.rs` (42,849 คู่คำไทยพิมพ์ติดกัน, สแลง/แชท/วันที่/ราชการ, 27 ชุด EN/acronyms/code/CLI, Shield 44 เคส, Thai grapheme marks 17 ตัว, EN→TH 94 คำ, TH→EN 98 คำ)

### Fixed
- แก้ปัญหาคำไทยพิมพ์ติดกัน 2 คำโดนตัดหลอน (861 → 0 จาก 42,849 คู่) ด้วย `matches_th_phrase()`, ตรวจ `has_th_prefix(&tail_th)`, และปรับ `spans_thai_word`
- เพิ่ม Code/CLI Guards ใน `src/core/guards.rs` (mixed-case acronyms อย่าง `PCIe`, semver `v1.0.0`, `host:port`, scope path `::`, arch target triples, dotted identifiers, relative POSIX paths, `'literal'`, และเพิ่มคำสั่ง CLI/tech ใน `DEFAULT_WHITELIST`)
- รอเมื่อกำลังพิมพ์ prefix ของคำสั่งใน whitelist (`mkd`→`mkdir`) และ string literal (`'co`→`'col'`)
- แก้เคส `release` / `restart` ไม่ให้โดนตัดเป็น `พำ+lease` / `พำ+start`
- แก้เคสคำอังกฤษลงท้าย `-se` (เช่น `close`) ไม่ให้คำทริกเกอร์ `ห*` / `ห*ำ` ชะลอการสลับกลางคำ

## [1.0.2] — 2026-12-24
### Fixed
- แก้ปัญหาการหลอนกลางคำที่ตรวจพบจาก `tests/real_world_stress.rs` (รวม `result[0];`, `has_leaked_trigger` หลัง `midword_autofix`, และป้องกันการตัดระหว่างวรรณยุกต์กับสระ `า/ะ/ำ`)

## [1.0.1] — 2026-12-24
### Added
- แนวทางการต่อยอด & การมีส่วนร่วม (Future Roadmap & Contributing) ใน `README.md`

### Fixed
- ป้องกันการตัดกลางคำไทยในวลีที่พิมพ์ติดกันไม่เว้นวรรคด้วย guard `spans_thai_word`

## [1.0.0] — 2026-12-24
### Added
- พอร์ตแกนหลักเป็น **Pure Rust + Win32 API (`sls.exe`)** พร้อม static CRT (`+crt-static`)
- **Zero-Switch Typing** พร้อม Compact Front-Coded Dictionary (`62,055` คำไทย / `17,087` คำอังกฤษ) อ่านแบบ Zero-allocation จาก `.rdata`
- **Pre-Screen Sensitive Shield (Zero-Flash)** กักตัวอักษรที่ 2 ไว้ใน RAM ก่อนวาดลงจอ ครอบคลุมทั้งตัวพิมพ์เล็กและ Shift/CapsLock
- **Sticky Default Language** (`zero_switch`, `en_default`, `th_default`, `manual`)
- **Tail-Switch Detection** และ **Carry-Over Buffer** สำหรับพิมพ์ไทย↔อังกฤษติดกันโดยไม่เว้นวรรค (เช่น `houseบ้านhouse`, `ทดสอบtestทดสอบ`)
- รองรับ **Terminal / CLI** ผ่านตัวเลือก `allow_in_terminals` ที่ System Tray, แก้ Slash commands (`ฝทนกำส` → `/model`, `แสร` → `cli`), และนับ/คืนตัวอักษร Thai grapheme-aware (`ำ`, `[น้]`)
- เคารพการสลับภาษาด้วยมือ (`~`, `Ctrl+Shift`), ดึง HKL จาก focus thread, ยกเลิก layout switch ที่ล้าสมัย และ poll HKL ทุก 8 ms
- ปุ่มลัด `F9` (พัก/เปิด), `Shift+Backspace` (Undo & จำไม่แก้ซ้ำ), `Shift+CapsLock` (แปลงข้อความที่เลือก)
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` startup toggle (ไม่ใช้สิทธิ์ Admin), Mini OSD, Per-window memory, Sleep/Resume watchdog, Smart guards (Password field, Fullscreen game, Code, Barcode burst)
- CLI flags: `--background`, `--install-startup`, `--uninstall-startup`, `--status`, `--bench`, `--sim`, `--reload`, `--quit`, `--version`
- GitHub Actions release workflow (`.github/workflows/release.yml`) และชุดทดสอบพื้นฐาน (`detector_tests`, `shield_zero_flash`, `false_positive_sweep`)
