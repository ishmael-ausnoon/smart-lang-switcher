# Smart Lang Switcher (`TH ↔ EN`)

> 🌐 **หน้าโครงการ:** https://ishmael-ausnoon.github.io/smart-lang-switcher/

> **คุณเคยประสบปัญหานี้ไหม...**
>
> - ตั้งใจพิมพ์ `สวัสดีครับ` แต่พอกดส่งดันกลายเป็น `l;ylfu8iy[` เต็มหน้าแชท!
> - แชร์หน้าจอประชุมหรือขึ้นโปรเจกเตอร์อยู่ แล้วลืมเปลี่ยนแป้นพิมพ์เป็นอังกฤษ พอพิมพ์ `super`, `support`, `submit` หรือ `select`, `send`, `server` ดันโผล่คำไทยชวนอาย (`ห*` / `ห*ำ`) ขึ้นมาเต็มจอ!
> - ต้องคอยกด `~` / `Alt+Shift` / `Win+Space` สลับภาษาไปมาทั้งวัน พิมพ์โค้ดที พิมพ์แชทที จนเสียจังหวะคิด
> - อยากได้โปรแกรมเล็ก ๆ เบาเครื่อง รันเงียบใน System Tray และแก้ให้ทันใจโดยไม่หน่วง ไม่ส่งข้อมูลออกเน็ต

**Smart Lang Switcher (`sls.exe`)** คือเครื่องมือสลับภาษาและแก้คำพิมพ์ผิดแป้น (`TH ↔ EN`) บน Windows ที่เขียนด้วย **Rust + Pure Win32 API** (ไม่ใช้ Electron/WebView) ออกแบบให้ **ไม่ต้องแตะปุ่มเปลี่ยนภาษาอีกต่อไป** พร้อมเกราะป้องกันคำชวนอาย **ก่อนที่ตัวอักษรจะถูกวาดลงจอแม้แต่เฟรมเดียว**

![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=flat-square&logo=windows)
![Language](https://img.shields.io/badge/Written%20in-Rust%20%2B%20Win32-DEA584?style=flat-square&logo=rust)
![Privacy](https://img.shields.io/badge/Network-Zero%20%7C%20Offline%20First-10B981?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-F59E0B?style=flat-square)

---

## จุดเด่นที่ทำให้ต่างจากตัวอื่น

### 1. Zero-Switch Typing — พิมพ์ไปก่อน เดี๋ยวจัดการให้
พิมพ์ได้ทันทีทั้งไทยและอังกฤษ (`US QWERTY ↔ Thai Kedmanee`) ระบบจะประเมินจาก **ไวยากรณ์ไทย + โครงสร้าง/bigram อังกฤษ + คลังคำศัพท์ฝังตัว (~62,000+ คำไทย / ~17,000+ คำอังกฤษ) + บริบทคำก่อนหน้า** เมื่อมั่นใจจะลบและแทนด้วยคำที่ถูกต้องพร้อมสลับแป้นให้อัตโนมัติด้วย Atomic `SendInput (KEYEVENTF_UNICODE)` และคิวกันตัวอักษรตกหล่นระหว่าง Windows กำลังสลับภาษา
- **Tail-Switch Detection:** รองรับแม้พิมพ์ไทยและอังกฤษ **ติดกันโดยไม่เว้นวรรค** (เช่น `houseบ้านhouse`, `ทดสอบtestทดสอบ`) พร้อม Carry-Over Buffer สำหรับพิมพ์สลับต่อเนื่องเป็นลูกโซ่

### 2. Pre-Screen Sensitive Shield (Zero-Flash) — กันคำอายก่อนขึ้นจอ!
เวลาค้างแป้นไทยแล้วเผลอพิมพ์คำอังกฤษอย่าง `super`/`SUPER`, `support`, `submit`, `sudo` (เกิดคำเสี่ยง `ห*` ตั้งแต่ 2 ตัวแรก) หรือ `select`/`SELECT`, `send`, `server`, `search`, `set` (เกิดคำเสี่ยง `ห*ำ` / คู่ Shift) ระบบจะ **กักตัวอักษรที่ 2 ไว้ใน RAM ก่อนที่ Windows จะวาดลงจอ**:

```mermaid
flowchart LR
    A["พิมพ์ติดแป้น TH<br/>(เช่น s + u)"] --> B{"Pre-Screen Shield<br/>กักตัวที่ 2 ใน RAM"}
    B -->|"จอบนโปรเจกเตอร์"| C["เห็นเพียง 'ห'<br/>(ไม่เคยหลุดคำเสี่ยง)"]
    B -->|"ตัวถัดไปเป็นคำไทยจริง<br/>(เช่น 'บ')"| D["ปล่อยผ่านทันที -> 'หีบ'"]
    B -->|"ตัวถัดไปไม่ใช่คำไทย<br/>(เช่น 'p' จาก super)"| E["ลบ 'ห' แทนด้วย 'sup'<br/>+ สลับเป็น EN ทันที"]
```

- ครอบคลุมทั้ง **ตัวพิมพ์เล็ก** และ **Shift / CapsLock** (`super`/`SUPER`, `select`/`SELECT`)
- เมื่อกด `Space` / `Enter` / หยุดพิมพ์ตรงคำที่กัก ค่าเริ่มต้นจะแปลงเป็นภาษาอังกฤษให้อัตโนมัติ (`convert_en`)
- ปิดบังคำต้องห้ามใน **Mini OSD** และ **ไม่บันทึกคำที่พิมพ์ลงดิสก์**
- *หมายเหตุ:* ในซอร์สโค้ดกฎตรวจจับและชุดทดสอบจำเป็นต้องเก็บสตริงคำจริงเพื่อให้โปรแกรมดักจับได้ถูกต้อง 100%

### 3. Sticky Default Language — ยึดภาษาหลักที่ถนัด
จุดแตกต่างเฉพาะตัวของโปรเจกต์นี้ (เปลี่ยนได้ทันทีจากเมนูคลิกขวาที่ System Tray):
- **`zero_switch` (ค่าเริ่มต้น):** ตรวจจับและสลับสองทางอัตโนมัติ ค้างที่ภาษาที่กำลังพิมพ์
- **`en_default`:** ยึด **EN** เป็นหลัก — พลาดเป็นไทยแก้ให้ แล้ว **ดีดกลับ EN อัตโนมัติ** เมื่อกด `Enter` หรือหยุดพิมพ์ครบเวลา
- **`th_default`:** ยึด **TH** เป็นหลัก — พลาดเป็นอังกฤษแก้ให้ แล้ว **ดีดกลับ TH อัตโนมัติ**
- **`manual`:** แก้เฉพาะเมื่อกดปุ่มลัด

### 4. เบา ลื่นไหล และปลอดภัย (Privacy-First)
- **Pure Rust + `windows-sys`:** ไม่มี Python/GC/WebView2 ฝังมาด้วย
- **Compact Front-Coded Dictionary:** อ่านแบบ Zero-allocation จาก `.rdata` ด้วย Binary Search `O(log N)` ทั้งคำเต็มและ Prefix
- **Zero-Blocking `WH_KEYBOARD_LL`:** แยก `SendInput`, การสลับภาษา และ Clipboard ไปทำงานบน Worker Thread
- **Smart Guards:** Code Guard (`camelCase`, `snake_case`, URL, email, path, `--flag`, `/slash-cmd`, `0x...`), Password Field Guard (`ES_PASSWORD`), Fullscreen Game Guard, Barcode Burst Guard (`< 22 ms`), Exclude Apps (Password Managers / Games)
- **Terminal / CLI Ready:** เปิดใช้งานใน Windows Terminal / PowerShell / CMD ได้ในคลิกเดียวจาก System Tray รองรับการแก้คำสั่ง Slash (`ฝทนกำส` → `/model`, `แสร` → `cli`) และการลบสระ/วรรณยุกต์ไทยแบบ Grapheme-Aware (`ำ`, `[น้]`) ไม่กินตัวอักษรหรือช่องว่างด้านหน้า
- **Per-Window Memory & Watchdog:** จำภาษาแยกตามหน้าต่าง และกู้คืน Hook อัตโนมัติหลังเครื่อง Sleep/Resume
- **ปุ่มลัดใช้งานง่าย:**
  - `F9` (ตั้งค่าได้) — พัก / เปิดการทำงานชั่วคราว
  - `Shift + Backspace` — Undo คำที่เพิ่งแก้อัตโนมัติ (จำไม่แก้ซ้ำในรอบนั้น) หรือกดซ้ำเพื่อแก้ย้อนสูงสุด **8 คำ**
  - `Shift + CapsLock` — แก้ภาษาข้อความที่ลากคลุมดำไว้
- **Zero Network / Zero Keylogging:** ไม่มีโค้ดออกเน็ต ไม่ส่ง telemetry ไม่บันทึกสิ่งที่พิมพ์ลงดิสก์

---

## ผลลัพธ์จริงจากการ Build & ทดสอบ (`v1.0.6`)

| ตัวชี้วัด | ผลจริง (Windows x64 Release) |
| :--- | :--- |
| ขนาดไฟล์ `sls.exe` (รวมคลังคำ + ไอคอน + static CRT) | **`1.57 MB`** (`1,649,664 bytes`) |
| หน่วยความจำจริง (Private Memory ขณะพัก) | **`1.75 MB`** (Working Set ~`11 MB` รวม Win32 DLLs) |
| ชุดทดสอบ Benchmark + Zero-Flash Shield (`--bench`) | **`53/53 (100.0%)`** |
| False Positive Sweep — คลังคำไทย (PyThaiNLP) | **`0 / 62,055 คำ`** (`0%`) |
| False Positive Sweep — คลังคำอังกฤษ | **`0 / 17,087 คำ`** (`0%`) |
| Progressive Stress Test (พิมพ์ทีละตัว: 50+ ประโยคไทย, 35+ อังกฤษ/โค้ด, 62k TH + 17k EN) | **หลอน `0` คำ** (12/12 เคสแปลงคำผิดแป้นผ่านครบ) |
| Torture Suite (42,849 คู่คำไทยติดกัน, แชท/ราชการ, 27 เคส EN/Code/CLI, 44 Shield, EN→TH 94 + TH→EN 98) | **หลอน `0` คำ / หลุด `0` คำ** |
| `cargo clippy --all-targets -- -D warnings` | **0 warnings / 0 errors** |

---

## เริ่มใช้งาน (Windows 10/11)

### วิธีที่ 1: ใช้ไฟล์ Portable `sls.exe`
1. ดาวน์โหลด `sls.exe` (และตรวจสอบความถูกต้องได้จาก `SHA256.txt`) จากหน้า [Releases](https://github.com/ishmael-ausnoon/smart-lang-switcher/releases)
2. ดับเบิลคลิก `sls.exe` — ไอคอนโล่พร้อมจุดสถานะ (เขียว=Active / ส้ม=Manual / เทา=Paused) จะขึ้นที่ System Tray
3. คลิกขวาที่ไอคอน System Tray เพื่อ:
   - สลับโหมด (`Zero-Switch` / `EN เป็นหลัก` / `TH เป็นหลัก` / `Manual`)
   - เปิด/ปิด `Pre-Screen Shield`, `Mini OSD`, **`ทำงานใน Terminal / CLI (WT, PS, CMD)`**, และ **`ทำงานอัตโนมัติพร้อม Windows`** (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` — ไม่ต้องใช้สิทธิ์ Admin)
   - เปิด `config.toml` / โฟลเดอร์คำศัพท์ส่วนตัว (`user_th.txt`, `user_en.txt`) / `Reload Config` / `เกี่ยวกับ (About)`

### วิธีที่ 2: Build จากซอร์สโค้ด
```powershell
git clone https://github.com/ishmael-ausnoon/smart-lang-switcher.git
cd smart-lang-switcher

# รัน fmt, clippy, tests, benchmark, build release และสร้าง dist\SHA256.txt
.\scripts\build-release.ps1

# วัดขนาดไฟล์และ RAM ขณะทำงานเบื้องหลัง
.\scripts\check-footprint.ps1
```

### วิธีอัปเดตเป็นเวอร์ชันใหม่
`sls.exe` เป็น Zero Network จึง **ไม่เช็กหรือแจ้งเตือนเวอร์ชันใหม่เอง** ผู้ใช้อัปเดตด้วยมือได้ใน 30 วินาที:
1. คลิกขวาไอคอน System Tray → **`ตรวจสอบเวอร์ชันใหม่...`** (เปิดหน้า [Releases ล่าสุด](https://github.com/ishmael-ausnoon/smart-lang-switcher/releases/latest) ใน Browser) แล้วดาวน์โหลด `sls.exe` ตัวใหม่ (ตรวจ `SHA256.txt` ได้)
2. คลิกขวาไอคอน → **ออกจากโปรแกรม** (หรือรัน `sls.exe --quit`)
3. นำ `sls.exe` ใหม่ไปทับไฟล์เดิม แล้วเปิดใหม่
4. ค่าตั้งค่าและคำศัพท์ส่วนตัวอยู่ที่ `%APPDATA%\SmartLangSwitcher\` จะไม่ถูกลบ (หากเคยตั้ง `google_form_url` เองไว้ ค่าเดิมจะยังอยู่ ลบบรรทัดนั้นแล้ว Reload Config เพื่อใช้ค่าเริ่มต้นใหม่)

### คำสั่ง CLI ที่มีให้ใช้
```powershell
sls.exe                          # เปิดทำงาน + System Tray icon
sls.exe --background             # เปิดเงียบ (สำหรับ Startup)
sls.exe --install-startup        # เพิ่มเข้า HKCU\...\Run
sls.exe --uninstall-startup      # ลบออกจาก HKCU\...\Run
sls.exe --status                 # ตรวจสถานะการรัน, startup, config และคลังคำ
sls.exe --bench                  # รันชุดทดสอบความแม่นยำและ Zero-Flash Shield
sls.exe --sim "l;ylfu8iy[" --lang en  # จำลองการพิมพ์ทีละตัวผ่าน CLI
sls.exe --reload                 # โหลด config.toml ใหม่ใน instance ที่รันอยู่
sls.exe --quit                   # ปิด instance ที่รันอยู่อย่างสะอาด
```

---

## โครงสร้างโปรเจกต์

```text
smart-lang-switcher/
├── Cargo.toml                 # Release profile (opt-level = "z", LTO, strip, panic = "abort")
├── build.rs                   # บีบอัดพจนานุกรมเป็น front-coded binary + ฝังไอคอน/manifest
├── config.example.toml        # ตัวอย่างไฟล์ตั้งค่าทั้งหมด
├── CHANGELOG.md               # ประวัติการเปลี่ยนแปลงแต่ละเวอร์ชัน (v1.0.0–v1.0.6)
├── CONTRIBUTING.md            # แนวทางการร่วมพัฒนาและแจ้งคำผิด
├── index.html / styles.css / script.js  # หน้าเว็บไซต์โครงการ (GitHub Pages)
├── assets/                    # ไอคอนโล่ .ico (Active / Manual / Paused)
├── dict/                      # คลังคำศัพท์ไทย (~62k) และอังกฤษ (~17k)
├── src/
│   ├── main.rs                # Entry point + CLI flags
│   ├── lib.rs                 # Public library exports สำหรับ tests
│   ├── config.rs              # โหลด/บันทึก %APPDATA%\SmartLangSwitcher\config.toml
│   ├── core/                  # Pure Rust (Zero Win32): keymap, dict, shield, guards, detector, feedback, engine_sm, bench
│   └── win32/                 # Windows-only: hook, worker, input, layout, context, clipboard, osd, tray, startup, single_instance
├── tests/                     # detector_tests, shield_zero_flash, false_positive_sweep, real_world_stress, torture_suite
├── scripts/                   # build-release.ps1, check-footprint.ps1
└── docs/
    ├── overview.md            # สรุปโครงการฉบับสมบูรณ์ (แนวคิด, ประโยชน์, เทคโนโลยี, ผลทดสอบ)
    ├── architecture.md        # สถาปัตยกรรมเชิงเทคนิคและ data flow
    ├── plan.md                # พิมพ์เขียวและแผนงาน
    ├── handoff.md             # บันทึกสถานะล่าสุดสำหรับส่งต่องาน
    ├── google-form-setup.md   # สคริปต์สร้าง Google Form Dropdown
    ├── open_source_th_en.md   # เปรียบเทียบโปรเจกต์ Open-Source ไทยและต่างประเทศ
    └── legacy/smart_lang_switcher.py  # ต้นแบบ Python v2.1 (Test Oracle)
```

---

## แนวทางสำหรับการต่อยอด & การมีส่วนร่วม (Future Roadmap & Contributing)

สถาปัตยกรรมของโปรเจกต์นี้ออกแบบให้แยก **`src/core/` (Pure Rust ไม่พึ่ง Windows API)** ออกจาก **`src/win32/`** อย่างชัดเจน เพื่อให้ผู้ที่สนใจสามารถนำไปพัฒนาต่อยอดหรือร่วมส่ง Pull Request ได้ง่ายในหลายทิศทาง:

1. **เพิ่มผังแป้นพิมพ์อื่น ๆ (Additional Keyboard Layouts)**
   - เพิ่มตารางแป้นพิมพ์ไทย **ปัตตะโชติ (Pattachote)** และ **มนูญชัย (Manoonchai)** รวมถึงฝั่งอังกฤษอย่าง **Dvorak / Colemak** ใน `src/core/keymap.rs` พร้อมตั้งค่าเลือก layout ใน `config.toml`
2. **ยกระดับความแม่นยำสำหรับคำสแลง / คำทับศัพท์ ( Statistical N-gram / Tiny ML )**
   - ต่อยอด `src/core/detector.rs` ด้วย Character Trigram หรือโมเดลขนาดจิ๋ว (Quantized weights ระดับไม่กี่ร้อย KB) เพื่อจับคำสแลงไทย คำย่อแชท หรือชื่อเฉพาะที่ไม่อยู่ในพจนานุกรม โดยยังคงขนาดไฟล์ `.exe < 3 MB` และไม่ต่อเน็ต
3. **พอร์ตข้ามแพลตฟอร์ม (Cross-Platform Ports: macOS & Linux)**
   - นำ `src/core/` ไปเชื่อมต่อกับระบบดักคีย์บอร์ดของระบบปฏิบัติการอื่นได้ทันที เช่น:
     - **macOS:** `CGEventTap` + `TISSelectInputSource` + Menu Bar App
     - **Linux:** IBus / Fcitx5 plugin หรือ `evdev` / X11 / Wayland input-method protocol
4. **ตัวช่วยตั้งค่าแบบแยกโปรเซส (`sls-settings`)**
   - สร้าง GUI ตั้งค่าขนาดเล็กแยกออกเป็นโปรเซสเสริมที่เปิดเฉพาะตอนปรับค่าแล้วปิดคืนหน่วยความจำทันที เพื่อให้ background daemon (`sls.exe`) กิน RAM ต่ำระดับ `~1.8 MB` ตลอดเวลา
5. **รองรับหน้าต่าง Run as Administrator (Optional UIPI / Task Scheduler Mode)**
   - เพิ่มคำสั่งทางเลือก `--install-startup-admin` ผ่าน Windows Task Scheduler สำหรับผู้ใช้สายระบบที่ต้องการให้สลับภาษาอัตโนมัติใน Elevated Terminal / Admin Tools
6. **เผยแพร่ผ่าน Package Managers**
   - จัดทำ manifest สำหรับ **Winget** (`winget install ...`) และ **Scoop** เพื่อให้ติดตั้งและอัปเดตผ่านบรรทัดคำสั่งได้สะดวกยิ่งขึ้น

### อยากร่วมพัฒนาเริ่มอย่างไร?
1. Fork และ clone โปรเจกต์ แล้วแก้ไขหรือเพิ่มเคสทดสอบใน `tests/` (`detector_tests.rs`, `shield_zero_flash.rs`, `false_positive_sweep.rs`)
2. รันสคริปต์ตรวจสอบคุณภาพครบชุดก่อนเปิด Pull Request:
   ```powershell
   .\scripts\build-release.ps1
   ```
   *(สคริปต์จะตรวจทั้ง `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --release`, `--bench` และต้องไม่มี False Positive ในคลังคำไทย 62,000+ คำ)*
3. หากพบคำที่สลับผิดหรือตกหล่น สามารถแจ้งได้ทันทีโดยไม่ต้องส่งข้อมูลออกเบื้องหลัง (Zero Network — โปรแกรมแค่เปิด Browser เฉพาะตอนคุณกดเอง):
   - **GitHub Issue (แนะนำ):** คลิกขวาไอคอน System Tray → **`รายงานคำผิด (GitHub)`** ระบบจะเติมคำที่เพิ่งสลับผิด (mask คำเสี่ยงอัตโนมัติ), โหมด, เวอร์ชัน และชื่อ `.exe` ให้ตรวจก่อนกดส่ง และมีบอท GitHub Actions รัน `sls --sim` ช่วยติดป้าย `verified-bug` / `cannot-reproduce` อัตโนมัติ
   - **Google Form (พร้อมใช้ทันที ไม่ต้องมี GitHub):** คลิกขวาไอคอน System Tray → **`รายงานคำผิด (Google Form)...`** ระบบจะเติม `{typed}`, `{output}`, `{direction}`, `{mode}`, `{app}`, `{version}` ให้อัตโนมัติ (หรือเปลี่ยน/ปิดได้ผ่าน `google_form_url` ใน `config.toml`)
   *(ดูรายละเอียดพิมพ์เขียวเชิงเทคนิคเพิ่มเติมได้ที่ [docs/plan.md](docs/plan.md))*

---

## แรงบันดาลใจจากชุมชน Open-Source

ขอบคุณแนวคิดและข้อมูลจากโครงการเหล่านี้ (ดูรายละเอียดเพิ่มเติมใน [THIRD_PARTY.md](THIRD_PARTY.md) และ [docs/open_source_th_en.md](docs/open_source_th_en.md)):
- **[PyThaiNLP](https://github.com/PyThaiNLP/pythainlp)** (`words_th.txt`, Apache-2.0)
- **[k-affan-th/RightType](https://github.com/k-affan-th/RightType)** — Atomic `SendInput`, Undo `Shift+Backspace`, Per-app rules, Sleep/Resume watchdog, `+crt-static`
- **[chillx2/pimpid](https://github.com/chillx2/pimpid)** — Non-activating Mini OSD, Barcode burst guard, Smart guards
- **[kittipongint/cursor-lingo](https://github.com/kittipongint/cursor-lingo)** — แนวคิดตัวบอกภาษาใกล้เคอร์เซอร์
- **[kertser/KeyboardSwitcher](https://github.com/kertser/KeyboardSwitcher)** — Per-window language memory
- **[stokrattt/EN-UA_Switcher](https://github.com/stokrattt/EN-UA_Switcher)** & **RightLang** — Built-in accuracy benchmarking และ `Shift+CapsLock` selection switching

---

## ผู้พัฒนา (Author)

**นายอิสมาแอล อุสนุน**  
GitHub: [@ishmael-ausnoon](https://github.com/ishmael-ausnoon)

---

## ข้อควรทราบ & สัญญาอนุญาต

- **Antivirus False Positive:** โปรแกรมที่ใช้ `WH_KEYBOARD_LL` อาจถูกซอฟต์แวร์ป้องกันไวรัสบางตัวสงสัยแบบ False Positive ได้ สามารถตรวจสอบซอร์สโค้ดทั้งหมดและค่า `SHA256.txt` ได้โดยตรง (ไม่มีการต่อเน็ต และไม่แพ็กด้วย UPX)
- **Windows UIPI:** ในโหมดผู้ใช้ทั่วไป (ไม่ใช้สิทธิ์ Admin) Windows จะไม่อนุญาตให้แก้ไขข้อความในหน้าต่างที่เปิดแบบ *Run as Administrator*
- **License:** เผยแพร่ภายใต้ [MIT License](LICENSE) © 2026 นายอิสมาแอล อุสนุน
