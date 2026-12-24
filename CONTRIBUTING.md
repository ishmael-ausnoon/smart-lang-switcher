# แนวทางการร่วมพัฒนา (Contributing Guide)

ขอบคุณที่สนใจร่วมพัฒนา **Smart Lang Switcher (`sls.exe`)** ครับ โปรเจกต์นี้ยึดหลัก **เล็ก เร็ว ไม่ต่อเน็ต (Zero Network) และไม่หลอนระหว่างพิมพ์จริง**

## 1. แจ้งคำที่สลับผิด / บั๊ก
ไม่ต้องแก้โค้ดก็ช่วยได้ทันที:
- **GitHub Issue (แนะนำ):** คลิกขวาไอคอน System Tray → **`รายงานคำผิด (GitHub)`** หรือเปิด Issue ด้วยเทมเพลต [wrong-word.yml](.github/ISSUE_TEMPLATE/wrong-word.yml) — บอท GitHub Actions จะรัน `sls --sim` ช่วยตรวจสอบและติดป้าย `verified-bug` / `cannot-reproduce` ให้อัตโนมัติ
- **Google Form (ไม่ต้องมีบัญชี GitHub):** คลิกขวาไอคอน System Tray → **`รายงานคำผิด (Google Form)...`**

> **คำเตือนความเป็นส่วนตัว:** ห้ามส่งรหัสผ่าน ข้อมูลส่วนบุคคล หรือข้อความลับลงใน Issue หรือ Form ใช้เพียงคำสั้นๆ ที่สลับผิดก็เพียงพอ

## 2. มาตรฐานการพัฒนา
1. **รักษาจุดขายหลัก 3 ข้อเสมอ:**
   - Zero Network 100% ใน `sls.exe` (ไม่มี HTTP client / telemetry / auto-download)
   - ไม่บันทึกสิ่งที่ผู้ใช้พิมพ์ลงดิสก์
   - `src/core/` ต้องเป็น Pure Rust ไม่พึ่ง Win32 API (เพื่อทดสอบข้ามแพลตฟอร์มและต่อยอดได้)
2. **ห้ามทำให้เกิด False Positive:** การแก้กฎตรวจจับใน `src/core/detector.rs` หรือ `src/core/guards.rs` ต้องเพิ่มเคส regression test ใน `tests/` และผ่านชุดทดสอบทั้งหมด 100%
3. **Mask คำเสี่ยงในเอกสารสาธารณะ:** ใน `README.md`, `docs/`, `index.html` ให้ mask คำเสี่ยง (เช่น `ห*` / `ห*ำ` / `ห*ยำพ`) เก็บสตริงจริงไว้เฉพาะในซอร์สโค้ดกฎและไฟล์ทดสอบเท่านั้น
4. **ไม่ฝังไฟล์/ข้อมูลส่วนตัว:** ห้าม commit ไฟล์ทดสอบส่วนตัว, ลิงก์ `/edit` หรือ Google Sheet ส่วนตัว

## 3. วิธี Build และรันชุดทดสอบ
ต้องมี Rust toolchain (`stable`, `rustfmt`, `clippy`) และ MSVC Build Tools บน Windows:

```powershell
# ตรวจครบชุด (fmt, clippy, tests, bench, build release, SHA256)
.\scripts\build-release.ps1

# หรือรันแยกทีละขั้นตอน
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo run --release -- --bench
cargo run --release -- --sim "l;ylfu8iy[" --lang en
```

## 4. ขั้นตอนส่ง Pull Request
1. Fork และสร้าง branch จาก `main`
2. แก้โค้ดพร้อมเพิ่ม test Case ที่ยืนยันปัญหาและวิธีแก้
3. ตรวจสอบว่า `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` และ `cargo test --release` ผ่านครบทั้งหมด (รวม `false_positive_sweep`, `real_world_stress`, `torture_suite`)
4. เปิด Pull Request อธิบาย **ปัญหาเดิม**, **วิธีแก้**, และ **ผลทดสอบ**

## 5. แนวทางต่อยอดที่เปิดรับ
- ผังแป้นพิมพ์อื่น (Pattachote, Manoonchai, Dvorak, Colemak) ใน `src/core/keymap.rs`
- ตัวช่วยปรับแต่งการตั้งค่าแบบแยกโปรเซส (`sls-settings`) เพื่อคง RAM ของ daemon ที่ `~1.8 MB`
- Manifest สำหรับ Winget / Scoop
- พอร์ต `src/core/` ไปยัง macOS (`CGEventTap`) หรือ Linux (IBus / Fcitx5 / Wayland)
