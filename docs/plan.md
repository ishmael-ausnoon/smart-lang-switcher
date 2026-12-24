# แผนพัฒนา Smart Lang Switcher (`sls`) — เวอร์ชัน Production (Local CLI)

เอกสารนี้ใช้เป็นพิมพ์เขียวหลัก (Single Source of Truth) สำหรับพัฒนา **Smart Lang Switcher** ต่อบน Local CLI (เช่น Claude Code, Codex CLI, Gemini CLI หรือ VS Code + Terminal) โดยยึดต้นแบบจาก `smart_lang_switcher.py` (v2.1) และผสานจุดเด่นจาก Open-Source ฝั่งไทยและต่างประเทศ

---

## 1. เป้าหมายหลักของโครงการ (Goals & Targets)

### 1.1 แนวคิดผลิตภัณฑ์ (Product Vision)
1. **Zero-Switch Typing:** ผู้ใช้ไม่ต้องแตะปุ่มสลับภาษาอีกต่อไป พิมพ์ได้ทันที ยอมให้ขึ้นอักษรผิดชั่วคราวน้อยที่สุดจนระบบมั่นใจ แล้วแก้และสลับแป้นให้อัตโนมัติแบบลื่นไหลไม่สะดุด
2. **Sticky Default Language (จุดแตกต่างเฉพาะตัว):** เลือกได้ระหว่าง:
   - `zero_switch`: ตรวจจับและสลับสองทางอัตโนมัติ ค้างที่ภาษาที่กำลังพิมพ์
   - `en_default`: ยึด EN เป็นหลัก พลาดเป็นไทยแก้ให้ แล้วดีดกลับ EN เมื่อกด `Enter` / หยุดพิมพ์ครบเวลา
   - `th_default`: ยึด TH เป็นหลัก พลาดเป็นอังกฤษแก้ให้ แล้วดีดกลับ TH เมื่อกด `Enter` / หยุดพิมพ์ครบเวลา
   - `manual`: แก้เฉพาะเมื่อกดปุ่มลัด
3. **Pre-Screen Sensitive Shield (Zero-Flash):** ดักคำต้องห้าม/คำหยาบที่เกิดตั้งแต่ตัวที่ 2 (เช่น `su` -> `หี` จาก `super`/`support`/`submit`/`sudo`, `se` -> `หำ` จาก `select`/`send`/`server`/`search`/`set`) โดย **กักตัวอักษรไว้ใน RAM ก่อน Windows วาดลงจอ** เพื่อไม่ให้หลุดขึ้นจอแชร์/โปรเจกเตอร์แม้แต่เฟรมเดียว และปล่อยผ่านคำไทยจริง (เช่น `หีบ`) ได้ปกติ
4. **Privacy-First:** ไม่มีโค้ดเชื่อมต่อเครือข่าย (Zero Network), ไม่ส่ง telemetry, ไม่บันทึกข้อความที่พิมพ์ลงดิสก์

### 1.2 เป้าหมายเชิงวิศวกรรม (Performance & Footprint Budgets)
เน้น **เล็ก ลื่นไหล เสถียร และพร้อมเปิดเครื่องทันที**:

| ตัวชี้วัด | เป้าหมาย (Target) | แนวทางทำให้ได้ตามเป้า |
| :--- | :--- | :--- |
| ขนาดไฟล์ `.exe` (รวมคลังคำ TH/EN) | `~1.5–3.5 MB` | Rust + LTO + `opt-level = "z"` + `strip` + บีบอัดคลังคำ |
| การใช้ RAM ขณะพัก (Idle RSS) | `≤ 8 MB` | ไม่ใช้ Python/GC/WebView2 ใช้ Pure Win32 API + Compact Dict |
| การใช้ CPU ขณะพิมพ์ปกติ | `< 0.5%` | Zero-allocation hot path, ตัดการคำนวณซ้ำใน Hook |
| เวลาทำงานใน `WH_KEYBOARD_LL` (p99) | `< 0.5 ms` (เพดาน `< 1 ms`) | แยกประมวลผลหนักออกสู่ Worker Thread ผ่าน Channel |
| เวลาเปิดโปรแกรมพร้อมใช้งาน (Cold Start) | `< 150 ms` | ไม่แตกไฟล์ temp (ต่างจาก PyInstaller `--onefile`) |
| ความแม่นยำคำไทย/อังกฤษ (False Positive) | `0` บนชุดคำไทยถูกมาตรฐาน | ทดสอบกับคลังคำไทย ~60,000+ คำก่อนปล่อยทุกครั้ง |
| Zero-Flash Sensitive Shield | `0` เฟรมที่คำเสี่ยงหลุดขึ้นจอ | Intercept ใน Hook + Shield State Machine + Mask ใน OSD/Log |

---

## 2. การตัดสินใจด้านเทคโนโลยี (Tech Stack)

| ตัวเลือก | ขนาด `.exe` โดยประมาณ | Idle RAM | Hook Latency / ความลื่น | ความเหมาะกับการพัฒนาผ่าน Local CLI |
| :--- | :---: | :---: | :---: | :---: |
| Python + PyInstaller (`smart_lang_switcher.py`) | `12–25 MB` | `35–60 MB` | ปานกลาง (มี GC / GIL / cold start ช้า) | ดีสำหรับ Prototype (ใช้งานเป็น Test Oracle ต่อไป) |
| C# / .NET NativeAOT | `5–12 MB` | `15–30 MB` | ดี | ดีมากบน Windows อย่างเดียว |
| **Rust + Win32 (`windows-sys`) [แนะนำ]** | **`1.5–3.5 MB`** | **`3–8 MB`** | **ดีที่สุด (Zero GC, ไม่หน่วง)** | **ดีมาก (`cargo test` รัน Core Test บน CLI ได้ในไม่กี่วินาที)** |

> **ข้อสรุป:** ใช้ **Rust (edition 2021/2024)** + crate เบาอย่าง `windows-sys` (ไม่ใช่ `windows` ตัวใหญ่เต็มชุดเพื่อลดขนาดและเวลา compile), `serde` + `toml` (เฉพาะไฟล์ `config.toml`), และ `crossbeam-channel` หรือ `std::sync::mpsc` — **ห้ามใช้ Electron, Tauri หรือ WebView2** เพราะกิน RAM เพิ่ม `50–150 MB`

### แหล่งอ้างอิงจาก Open-Source ที่นำข้อดีมาประยุกต์
- **`k-affan-th/RightType` (Rust):** แนวทาง Atomic `SendInput (KEYEVENTF_UNICODE)`, `Shift+Backspace` Undo (สูงสุด 8 คำ + session blacklist), Per-app rules, Sleep/Resume hook watchdog, Static CRT (`+crt-static`)
- **`chillx2/pimpid` (Rust):** แนวทาง Zero-blocking Hook, Mini OSD (`WS_EX_NOACTIVATE | WS_EX_TRANSPARENT`), Barcode burst guard (`< 22 ms`), Smart Guards (Terminal/Password/Fullscreen), คลังคำไทย ~61,600+ คำ (อ้างอิง PyThaiNLP Apache-2.0)
- **`kittipongint/cursor-lingo`:** แนวทาง OSD ลอยใกล้ Caret แบบไม่รบกวนสายตา
- **`kertser/KeyboardSwitcher`:** แนวทาง Per-window language memory
- **`smart_lang_switcher.py` v2.1 (ใน repo เดิม):** Reference spec สำหรับ Pre-Screen Shield, Sticky Default Language และชุดทดสอบ Benchmark 49 กรณี

---

## 3. โครงสร้างโปรเจกต์ (Recommended Repository Structure)

ออกแบบให้ **`src/core/` ไม่พึ่ง Windows API เลย** เพื่อรัน `cargo test` และ Benchmark ได้เร็วมากบน Local CLI (ทั้ง Windows/macOS/Linux):

```text
smart-lang-switcher/
├── Cargo.toml
├── build.rs                      # ฝัง Win32 manifest/icon + preprocess/compress dictionary
├── config.example.toml           # ตัวอย่างค่าตั้งต้นทั้งหมด
├── dict/
│   ├── source_th.txt             # PyThaiNLP words_th.txt (~60,000+ คำ, Apache-2.0)
│   ├── source_en.txt             # รายการคำศัพท์อังกฤษ (~30,000+ คำ)
│   └── generated/                # ไฟล์ compact dict ที่บิลด์อัตโนมัติ (gitignored)
├── docs/
│   ├── plan.md                   # ไฟล์นี้
│   └── legacy/smart_lang_switcher.py  # ต้นแบบ Python v2.1 ใช้อ้างอิงเทียบผลลัพธ์
├── scripts/
│   ├── build-release.ps1         # บิลด์ release + วัดขนาด + สร้าง SHA256
│   ├── bench-latency.ps1         # วัด p50/p95/p99 latency ของ hook callback
│   └── check-footprint.ps1       # ตรวจ Working Set RAM และ CPU ขณะ idle
├── src/
│   ├── main.rs                   # Entry point + CLI flags (--background, --bench, --install-startup ฯลฯ)
│   ├── config.rs                 # โหลด/บันทึก %APPDATA%\SmartLangSwitcher\config.toml
│   ├── core/                     # Pure Rust (Cross-platform, Zero Win32)
│   │   ├── mod.rs
│   │   ├── keymap.rs             # US QWERTY <-> Thai Kedmanee (รองรับต่อขยาย Pattachote/Manoonchai)
│   │   ├── dict.rs               # Compact binary dictionary (O(log N) หรือ FST/DAFSA + prefix index)
│   │   ├── shield.rs             # Pre-Screen Sensitive Shield state machine (Zero-Flash)
│   │   ├── guards.rs             # Code guard (snake_case, camelCase, URL, email, --flag), Whitelist
│   │   ├── detector.rs           # Scoring engine + Prefix + Context momentum + Retro-fix
│   │   ├── engine_sm.rs          # State machine หลัก (รองรับ test simulation แบบ deterministic)
│   │   └── bench.rs              # Built-in accuracy & zero-flash benchmark suite
│   └── win32/                    # Windows-only (#[cfg(windows)])
│       ├── mod.rs
│       ├── single_instance.rs    # CreateMutexW กันโปรแกรมเปิดซ้อน
│       ├── startup.rs            # HKCU\...\Run + Task Scheduler helper (CLI/Tray)
│       ├── hook.rs               # WH_KEYBOARD_LL + WH_MOUSE_LL (zero-blocking)
│       ├── input.rs              # Atomic SendInput (KEYEVENTF_UNICODE) + Shift-release guard
│       ├── layout.rs             # GetKeyboardLayout / WM_INPUTLANGCHANGEREQUEST / fallback keys
│       ├── context.rs            # Foreground exe, Fullscreen detect, Caret pos, Password field
│       ├── clipboard.rs          # Shift+CapsLock fix selection แบบคืนค่า clipboard เดิม
│       ├── watchdog.rs           # ตรวจ Sleep/Resume (wall clock vs monotonic) + กู้คืน Hook
│       ├── tray.rs               # Pure Win32 Shell_NotifyIconW + Context Menu (ไม่ใช้ GUI framework)
│       ├── osd.rs                # Pure Win32 layered mini popup (WS_EX_NOACTIVATE | TRANSPARENT)
│       └── worker.rs             # Worker thread รับ event จาก hook ทำงานแบบไม่บล็อก
└── tests/
    ├── detector_tests.rs         # เทียบเคสทั้งหมดกับ Python v2.1
    ├── shield_zero_flash.rs      # ยืนยันว่า หี/หำ ไม่ปรากฏใน screen buffer แม้แต่ตัวเดียว
    └── false_positive_sweep.rs   # กวาดคำไทย 60,000+ คำ และคำอังกฤษ 30,000+ คำ (ต้องพลาด 0%)
```

---

## 4. สถาปัตยกรรมเพื่อความ "เล็กและลื่นไหล" (Size & Performance Design)

### 4.1 Rust Release Profile (`Cargo.toml`)
```toml
[profile.release]
opt-level = "z"         # เน้นขนาดเล็กที่สุด (ทดสอบเทียบ "s" และ 3 สำหรับความเร็ว hot path)
lto = "fat"             # Link-time optimization ตัด dead code ข้าม crate
codegen-units = 1
panic = "abort"         # ตัด unwind tables ลดขนาดได้หลายร้อย KB
strip = true            # ลบ debug symbols

# ใช้ windows-sys พร้อมเปิดเฉพาะ feature ที่ใช้จริงเท่านั้น
# เช่น Win32_UI_WindowsAndMessaging, Win32_UI_Input_KeyboardAndMouse,
# Win32_System_Registry, Win32_System_Threading, Win32_UI_Shell, Win32_Graphics_Gdi
```
เพิ่ม `.cargo/config.toml` บน Windows เพื่อไม่ต้องพึ่ง VC++ Redistributable (`vcruntime140.dll`):
```toml
[target.x86_64-pc-windows-msvc]
rustflags = ["-C", "target-feature=+crt-static"]
```

### 4.2 Zero-Blocking Keyboard Hook
Windows จะปลด Keyboard Hook ทิ้งเงียบ ๆ หาก callback ช้าเกิน `LowLevelHookTimeout` (ค่าเริ่มต้น `300 ms`) ดังนั้นต้องออกแบบดังนี้:
1. เก็บ Key Buffer ขนาดคงที่ (เช่น `SmallVec` / fixed array สูงสุด 48 keystrokes) ใน Hook/State Machine เพื่อลด heap allocation
2. ห้ามทำ File I/O, Logging ลงดิสก์, Registry read, `OpenProcess` ซ้ำทุกปุ่ม (cache `hwnd -> (exe_name, effective_mode)` และอัปเดตเฉพาะตอน `hwnd` เปลี่ยน!)
3. ห้ามเรียก `SendInput` หรือ `PostMessageW(..., WM_INPUTLANGCHANGEREQUEST)` โดยตรงใน Hook — ให้ส่งคำสั่งผ่าน bounded channel (`try_send`) ไปที่ Worker Thread
4. **Input Queue Guard:** ขณะ OS กำลังสลับภาษา (`pending_lang` active ภายใน `≤ 500 ms`) หากผู้ใช้พิมพ์ปุ่มถัดไปเข้ามา ให้ Hook คืน `1` (suppress) แล้วส่งต่อตัวอักษรที่แปลงเป็นภาษาเป้าหมายแล้วไปที่ Worker เพื่อให้พิมพ์ต่อเนื่องลื่นไหลไม่ตกหล่นและไม่สลับลำดับ

### 4.3 Compact Dictionary Strategy (เล็ก + เร็ว `O(log N)` หรือ `O(L)`)
แทนการโหลด `HashSet<String>` ซึ่งกิน RAM `15–30 MB` และโหลดช้า:
- แปลง `source_th.txt` + `source_en.txt` ตอน `build.rs` เป็น **UTF-8 concatenated buffer + offset table** หรือ **FST (`fst` crate)** / **DAFSA**
- ฝังเข้า `.exe` ด้วย `include_bytes!` (หากบีบอัดด้วย LZ4/zstd หรือใช้ FST ขนาดคำไทย 60k + อังกฤษ 30k จะเหลือประมาณ `300–600 KB` เท่านั้น และใช้ RAM แทบเป็นศูนย์เมื่ออ่านแบบ read-only static slice)
- รองรับไฟล์คำศัพท์ส่วนตัวภายนอก (`%APPDATA%\SmartLangSwitcher\user_th.txt`, `user_en.txt`) สำหรับโหลดเพิ่มเติมตอนเริ่ม/reload

### 4.4 No-Heavy-GUI Strategy
- **ไม่ต้องใส่หน้าต่างตั้งค่าขนาดใหญ่หรือ WebView** ในไฟล์ daemon หลัก
- ใช้ **System Tray Icon (`Shell_NotifyIconW`)** + เมนูคลิกขวาแบบ Native Win32 สำหรับ:
  - สลับโหมด (`Zero-Switch` / `EN Default` / `TH Default` / `Manual` / `Pause`)
  - เปิด/ปิด `Pre-Screen Shield`
  - เปิด/ปิด `Mini OSD`
  - เปิด/ปิด **`ทำงานอัตโนมัติพร้อม Windows`**
  - เปิดไฟล์ `config.toml` / `user_th.txt` / `user_en.txt` และกด **`Reload Config`**
- ภายหลังหากอยากมีหน้า UI ตั้งค่าสวย ๆ สามารถแยกเป็น `sls-settings.exe` ตัวเล็ก ๆ หรือหน้าเว็บ local ชั่วคราวที่ปิดคืน RAM ได้ ไม่ให้กิน RAM ค้างใน background daemon

---

## 5. สเปกฟีเจอร์หลัก (Core Feature Specifications)

### 5.1 Pre-Screen Sensitive Shield (State Machine)
ดักก่อน Windows วาดตัวอักษรลงหน้าจอเฉพาะเมื่อ `active_lang == TH` และเปิด `shield_enabled = true`:

```text
[Normal]
   │ พิมพ์ตัวอักษรที่ทำให้ท้าย buffer ตรงกับ shield_key (เช่น "หี" หรือ "หำ")
   ▼ (Suppress key! คืนค่า 1 ใน Hook — ตัวสุดท้ายยังไม่ถูกวาดลงจอ)
[Held (shield_held_count = 1)]
   ├─ ผู้ใช้กด Backspace ────────► ลบออกจาก RAM (คืนค่า 1), กลับ [Normal]
   ├─ ตัวถัดไปอยู่ใน allowed_th ──► ปล่อยตัวที่กัก + ตัวใหม่ลงจอทันที (เช่น "หีบ"), กลับ [Normal]
   ├─ ตัวถัดไปไม่อยู่ใน allowed_th ► สั่ง Worker ลบส่วนที่มองเห็น (เช่น "ห") + พิมพ์ EN เต็มคำ (เช่น "sup") + สลับ EN, กลับ [Normal]
   └─ Space / Enter / Idle Timeout ► ทำตาม config.shield_action_on_end (ค่าเริ่มต้น: convert_en)
```

- กฎเริ่มต้น:
  - `หี=บ` (กัน `super`, `support`, `submit`, `sudo`, `sum`, `sun`, `sure` แต่ยอมให้พิมพ์ `หีบ` ได้)
  - `หำ=` (กัน `select`, `send`, `server`, `search`, `session`, `set`, `self`, `see`)
- รองรับเพิ่มกฎใน `config.toml`
- **Privacy Masking:** เมื่อ Shield ทำงาน ป้าย Mini OSD และ log ในหน่วยความจำจะแสดงแค่ `Shield -> sup [EN]` ห้ามแสดงคำต้องห้ามต้นทางซ้ำบนจอเด็ดขาด
- ยังอนุญาตให้กด `Shift+Backspace` Undo กลับเป็นภาษาไทยได้หากผู้ใช้ตั้งใจพิมพ์จริง

### 5.2 Smart Guards (ป้องกันการสลับผิดในบริบทอันตราย)
- **Exclude Processes (ค่าเริ่มต้น):** `cmd.exe`, `powershell.exe`, `pwsh.exe`, `windowsterminal.exe`, `wt.exe`, `bash.exe`, `1password.exe`, `bitwarden.exe`, `keepass.exe`, `enpass.exe`, `dashlane.exe`
- **Password Field Guard:** ตรวจ window style `ES_PASSWORD` (`0x20`) และหยุดแก้ไขทันที (หรือปิดอัตโนมัติขณะโฟกัสช่องรหัสผ่าน)
- **Fullscreen Game Guard:** เช็ค `WS_CAPTION` + monitor bounds (cached per foreground change)
- **Barcode/Macro Burst Guard:** หากช่วงห่างระหว่างปุ่ม `< 22 ms` ติดต่อกัน `≥ 4` ครั้ง ให้พัก auto-switch ชั่วคราว `450 ms`
- **Code Guard:** ข้าม `snake_case`, `camelCase` ที่ทุกส่วนเป็นคำอังกฤษจริง, URL (`http://`, `https://`, `www.`), email (`@`), path (`./`, `../`, `C:\`), CLI flags (`--flag`), hex (`0x...`)

### 5.3 Sticky Default Language & Keyboard Layout Switching
- โหมด `en_default` / `th_default`: ติดตามสถานะ `auto_switched_away` และสลับกลับภาษาหลักเมื่อ:
  - กด `Enter` (ถ้าเปิด `return_on_enter`)
  - กด `Space` (ถ้าเปิด `return_on_space`, ค่าเริ่มต้นปิดสำหรับ `en_default`)
  - หยุดพิมพ์เกิน `return_idle_sec` (ค่าเริ่มต้น `3.0 s`)
- วิธีสลับภาษา Windows:
  1. Primary: `PostMessageW(hwnd_focus, WM_INPUTLANGCHANGEREQUEST, 0, target_hkl)`
  2. Verify: เช็ค `GetKeyboardLayout(tid)` หลังรอช่วงสั้น ๆ
  3. Fallback (ตั้งค่าได้): `grave` (`~`), `alt_shift`, หรือ `win_space` สำหรับแอปที่ดัก WM เอง (เช่น LINE / Chrome / WinUI 3)
- ปล่อยปุ่ม `Shift` ชั่วคราวก่อนส่ง `SendInput` เพื่อป้องกันบั๊กค้างหรือตัวอักษรตกหล่นใน MS Word/Chrome

---

## 6. การตั้งค่าให้ทำงานพร้อมเปิดเครื่อง (Windows Startup & Lifecycle)

### 6.1 วิธีหลัก (แนะนำ — ไม่ต้องใช้สิทธิ์ Admin)
บันทึกใน Registry ของผู้ใช้ปัจจุบัน:
- **Key:** `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`
- **Value Name:** `SmartLangSwitcher`
- **Value Data:** `"C:\Users\<User>\AppData\Local\SmartLangSwitcher\sls.exe" --background`

ข้อดี: เปิดเร็วทันใจหลังล็อกอิน, ถอนง่ายแค่ลบ value เดียว, ไม่เด้ง UAC Prompt

### 6.2 วิธีทางเลือก (สำหรับพิมพ์ในโปรแกรม Run as Administrator)
เนื่องจาก Windows มีกลไก **UIPI (User Interface Privilege Isolation)** แอปธรรมดาจะส่ง `SendInput` เข้าหน้าต่างที่รันเป็น Admin (เช่น Elevated Terminal / IDE บางตัว) ไม่ได้ หากผู้ใช้ต้องการใช้ในหน้าต่าง Admin ด้วย:
- เพิ่มคำสั่งเสริม `--install-startup-admin` สร้าง **Task Scheduler** task แบบ `Run with highest privileges` trigger `At log on` (ไม่แนะนำเป็นค่าเริ่มต้นเพื่อความปลอดภัย)

### 6.3 CLI Flags ที่ต้องรองรับ
```text
sls.exe                         # เปิดทำงานปกติ + Tray icon
sls.exe --background            # เปิดเงียบสำหรับ Startup (ไม่โชว์ popup ใด ๆ นอกจาก tray icon)
sls.exe --install-startup       # เพิ่มเข้า HKCU\...\Run ชี้มาที่ exe ปัจจุบัน + --background
sls.exe --uninstall-startup     # ลบออกจาก HKCU\...\Run
sls.exe --status                # ตรวจสถานะ: รันอยู่ไหม, startup เปิดอยู่ไหม, path ของ config
sls.exe --bench                 # รัน accuracy + zero-flash benchmark ใน terminal แล้วคืน exit code
sls.exe --sim "หียำพ" --lang th  # จำลองการพิมพ์ทีละตัวผ่าน CLI สำหรับ debug ด่วน
sls.exe --reload                # ส่ง IPC/Event ให้ instance ที่รันอยู่โหลด config.toml ใหม่
sls.exe --quit                  # สั่งปิด instance ที่รันอยู่แบบสะอาด
```

### 6.4 Single-Instance & Clean Uninstall
- ใช้ `CreateMutexW(null, FALSE, "Local\\SmartLangSwitcher_SingleInstance")` ป้องกันการเปิดซ้อนหลายตัว
- เมื่อใช้ `--uninstall-startup` หรือถอนการติดตั้ง ต้องลบ Registry Run key และเปิดตัวเลือกเก็บ/ลบ `%APPDATA%\SmartLangSwitcher\`

---

## 7. แผนการพัฒนาแบบแบ่งเฟสสำหรับ Local CLI (Phased Roadmap)

> หลักการทำบน CLI: **จบทีละเฟส -> รัน Test/Measure ผ่าน -> Commit**

### Phase 0: Setup & Baseline
- [ ] สร้าง Rust project (`cargo init --name sls`), ตั้งค่า `Cargo.toml` release profile + `.cargo/config.toml` (`+crt-static`)
- [ ] คัดลอก `smart_lang_switcher.py` v2.1 ไว้ใน `docs/legacy/` เพื่อใช้อ้างอิงเคสทดสอบ
- [ ] เตรียมไฟล์ `dict/source_th.txt` (PyThaiNLP `words_th.txt`, ระบุ license Apache-2.0) และ `dict/source_en.txt`
- **Done Criteria:** `cargo check` และ `cargo test` ผ่านทั้งบน local machine

### Phase 1: Pure Core Engine (Cross-Platform CLI Testable)
- [ ] พอร์ต `keymap.rs` (US QWERTY <-> Thai Kedmanee, bijective unit tests ครบทุกปุ่ม + shifted)
- [ ] สร้าง `build.rs` แปลงพจนานุกรมเป็น compact binary (`fst` หรือ sorted UTF-8 blob) + prefix index + `dict.rs`
- [ ] พอร์ต `guards.rs` (Whitelist, Code guard: `camelCase`, `snake_case`, URL, email, `--flag`, hex, path)
- [ ] พอร์ต `shield.rs` (Zero-Flash state machine: `หี=บ`, `หำ=`, Backspace while held, timeout action)
- [ ] พอร์ต `detector.rs` + `engine_sm.rs` (Mid-word zero-switch, boundary switch, sticky default, context momentum, retro-fix)
- [ ] สร้าง CLI subcommands: `--bench` และ `--sim`
- **Done Criteria:**
  - `sls --bench` ผ่าน 49/49 กรณี (100%)
  - `tests/shield_zero_flash.rs` ยืนยันคำว่า `หี` / `หำ` ไม่ปรากฏใน simulated screen buffer แม้แต่ตัวเดียว
  - `tests/false_positive_sweep.rs` ผ่านคำไทยถูก 60,000+ คำ (False positive `0` หรือระบุคำข้อยกเว้นชัดเจน)

### Phase 2: Win32 Hook & Input Engine
- [ ] สร้าง `single_instance.rs` (`CreateMutexW`)
- [ ] สร้าง `context.rs` (Cached `hwnd` -> `exe_name`, Fullscreen check, Caret pos, Password field check)
- [ ] สร้าง `hook.rs` (`WH_KEYBOARD_LL` + `WH_MOUSE_LL` แบบ zero-blocking, ไม่ alloc ใน hot path)
- [ ] สร้าง `input.rs` (Atomic `SendInput` Unicode + Shift-release workaround) + `layout.rs` (`WM_INPUTLANGCHANGEREQUEST` + fallback)
- [ ] สร้าง `worker.rs` + Pending-language keystroke queue + `Shift+Backspace` Undo (8 คำ + blacklist) + `Shift+CapsLock` (`clipboard.rs`)
- [ ] สร้าง `watchdog.rs` (ตรวจ Sleep/Resume จาก wall-clock vs monotonic delta `> 4 s` แล้วติดตั้ง Hook ใหม่)
- **Done Criteria:**
  - ทดสอบพิมพ์จริงใน Notepad, Chrome, VS Code, LINE, MS Word ไม่มี `ggg...` ไม่มีตัวอักษรตกหล่น
  - พิมพ์ `super` / `select` / `support` / `server` / `submit` ตอนค้างแป้นไทย -> ไม่เห็น `หี`/`หำ` บนจอจริง
  - Hook callback p99 latency `< 0.5 ms`

### Phase 3: Lightweight Tray, Mini OSD & Config
- [ ] สร้าง `config.rs` (`%APPDATA%\SmartLangSwitcher\config.toml`, atomic save, default creation)
- [ ] สร้าง `tray.rs` (Pure Win32 `Shell_NotifyIconW`, จุดสีสถานะ เขียว=Active / ส้ม=Manual / เทา=Paused, เมนูคลิกขวาเปลี่ยนโหมด + เปิดไฟล์ config + Reload)
- [ ] สร้าง `osd.rs` (Pure Win32 layered window `WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW`, แสดงใกล้ Caret หรือมุมขวาล่าง, mask คำต้องห้าม)
- **Done Criteria:**
  - Idle RAM `≤ 8 MB` หลังเปิดใช้งาน 1 ชั่วโมง
  - ไม่มีอาการแย่งโฟกัสจากเกม/Word/IDE เมื่อ Mini OSD ขึ้น

### Phase 4: Windows Startup Integration & Release Optimization
- [ ] สร้าง `startup.rs` (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` add/remove/query + เชื่อมกับ Tray menu checkbox & `--install-startup` / `--uninstall-startup` / `--status`)
- [ ] สร้าง `scripts/build-release.ps1` (บิลด์ release, strip, ตรวจขนาด, สร้าง `SHA256.txt`)
- [ ] สร้าง `scripts/check-footprint.ps1` (รัน `--background` แล้วอ่าน WorkingSet / PrivateMemorySize / CPU time)
- [ ] (Optional) เขียน GitHub Actions workflow `.github/workflows/release.yml` สำหรับ build อัตโนมัติและลดข้อกังวล SmartScreen
- **Done Criteria:**
  - ขนาด `sls.exe` `≤ 3.5 MB` (ตั้งเป้า `~1.5–3 MB`)
  - Restart เครื่องจริง -> `sls.exe --background` เริ่มเองอัตโนมัติใน Tray พร้อมใช้งานทันทีภายใน `< 2 s` หลังเข้าหน้า Desktop

### Phase 5: Hardening & Field Testing (Daily Driver)
- [ ] ใช้จริงต่อเนื่องอย่างน้อย 5–7 วัน เก็บเฉพาะเคสที่สลับผิด (ไม่บันทึกคีย์สโตรกอัตโนมัติ!) มาเพิ่มเป็น Regression Test
- [ ] เพิ่มการรองรับแป้น Pattachote / Manoonchai หรือ Dvorak (ถ้าจำเป็น)
- [ ] ตรวจสอบ Windows Defender / SmartScreen (บันทึก `THIRD_PARTY.md` และ `SHA256.txt`)
- [ ] จัดทำสคริปต์ติดตั้ง/ถอนการติดตั้งตัวจิ๋ว (`install.ps1` / `uninstall.ps1` หรือ Inno Setup / Scoop bucket)

---

## 8. คำสั่งตรวจสอบคุณภาพบน Local CLI (Verification Commands)

```powershell
# 1. ตรวจโค้ดและ Lint
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# 2. รัน Unit Tests + Zero-Flash Shield + Dictionary Sweep
cargo test --release

# 3. ทดสอบ Simulator & Built-in Benchmark โดยไม่เปิด GUI
cargo run --release -- --bench
cargo run --release -- --sim "หียำพ หำสำแะ" --lang th

# 4. บิลด์ Release และตรวจขนาดไฟล์
cargo build --release
(Get-Item .\target\release\sls.exe).Length / 1MB

# 5. ตั้งค่าและตรวจสถานะเปิดพร้อม Windows
.\target\release\sls.exe --install-startup
.\target\release\sls.exe --status
Get-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "SmartLangSwitcher"

# 6. วัด RAM และ CPU ขณะรันเบื้องหลัง
Start-Process .\target\release\sls.exe -ArgumentList "--background"
Start-Sleep -Seconds 3
Get-Process sls | Select-Object Name, Id, @{N="RAM_MB";E={[math]::Round($_.WorkingSet64/1MB,2)}}, @{N="Private_MB";E={[math]::Round($_.PrivateMemorySize64/1MB,2)}}, CPU

# 7. ถอน Startup และปิดโปรแกรมเมื่อต้องการทดสอบใหม่
.\target\release\sls.exe --uninstall-startup
.\target\release\sls.exe --quit
```

---

## 9. รายการความเสี่ยงและ Edge Cases ที่ต้องระวัง

1. **ความขัดแย้งของคำไทยสั้น (False Positive):** เช่น `หีบ` (Shield ต้องปล่อยผ่าน), `แนะ` (`cat`), `ทำ` (`me`) — บังคับเช็ค allowed list + collision list + dictionary ก่อนสลับทุกครั้ง
2. **CapsLock ค้าง / กด Shift เร็ว:** ต้องแยก `shift_eff` และ `caps_on` ให้แม่น และทดสอบกรณีพิมพ์ `SUPER` / `SELECT` ตัวพิมพ์ใหญ่ทั้งหมดติดแป้นไทย (`ฆียำพ` -> พิจารณาขยายกฎ Shield หากจำเป็น)
3. **Antivirus False Positive:** โปรแกรมที่ใช้ `WH_KEYBOARD_LL` มักถูกสงสัยว่าเป็น keylogger ให้ตั้งค่า metadata ใน `.exe` ชัดเจน, ไม่เชื่อมต่อเน็ต, เปิดซอร์ส, ไม่ pack ด้วย UPX (UPX ทำให้ AV เตือนบ่อยขึ้นมาก)
4. **Windows Sleep/Resume / Remote Desktop:** เมื่อตื่นจาก Sleep hook อาจตายเงียบ — ต้องมี `watchdog.rs` เช็ค clock jump และ re-install hook อัตโนมัติ
5. **Dual Monitors / DPI Scaling:** Mini OSD ต้องคำนวณพิกัดจาก `MonitorFromPoint`/`MonitorFromWindow` ไม่ใช่จอหลักอย่างเดียว
6. **Thai Unicode Cluster Length:** การส่ง Backspace ต้องนับเป็น **จำนวน UTF-16 code units / Unicode scalar values ที่แอปปลายทางลบจริง** (ใน Windows ส่วนใหญ่ 1 code point = 1 Backspace แต่ต้องทดสอบสระบน/ล่างและวรรณยุกต์ไทยใน Word, Chrome และ Notepad ให้ชัวร์)
7. **สิทธิ์ Admin (UIPI):** แจ้งผู้ใช้ชัดเจนใน `--status` ว่าในโหมดไม่ใช้ Admin จะไม่สามารถแก้ข้อความในหน้าต่างที่เปิดแบบ Run as Administrator ได้

---

## 10. Prompt สำเร็จรูปสำหรับสั่งงาน Local CLI Agent ทีละเฟส

ก๊อปปี้คำสั่งด้านล่างไปวางใน Local CLI ของคุณทีละขั้นได้เลย:

- **เริ่ม Phase 0 & 1:**
  > "อ่าน `docs/plan.md` และ `docs/legacy/smart_lang_switcher.py` แล้วเริ่มพัฒนา Phase 0 และ Phase 1 เป็น Rust โดยแยก `src/core/` ไม่ให้พึ่ง Windows API และสร้าง `--bench` กับ `--sim` พร้อม unit tests (`cargo test` และ `shield_zero_flash`) ให้ผ่านครบ"
- **ต่อ Phase 2:**
  > "ทำ Phase 2 ใน `docs/plan.md`: สร้างโมดูล `src/win32/` ด้วย `windows-sys` (เปิดเฉพาะ feature ที่จำเป็น) รองรับ zero-blocking `WH_KEYBOARD_LL`, pending keystroke queue, Atomic `SendInput` Unicode, `Shift+Backspace` undo, `Shift+CapsLock` selection, Watchdog หลัง Sleep/Resume และ Pre-Screen Shield แบบไม่ให้คำเสี่ยงขึ้นจอ"
- **ต่อ Phase 3 & 4:**
  > "ทำ Phase 3 และ Phase 4 ใน `docs/plan.md`: เพิ่ม `config.toml`, Pure Win32 System Tray (ไม่ใช้ GUI framework/WebView), Mini OSD แบบ `WS_EX_NOACTIVATE`, Single-Instance Mutex, CLI flags (`--background`, `--install-startup`, `--uninstall-startup`, `--status`, `--reload`, `--quit`), ตั้งค่า release profile (`opt-level = "z"`, LTO, strip, `+crt-static`) และรายงานขนาด `.exe` + RAM"
- **ตรวจคุณภาพก่อนใช้งานจริง:**
  > "รันคำสั่งตรวจสอบในหัวข้อ 8 ของ `docs/plan.md` ทั้งหมด (fmt, clippy, test, bench, build release, footprint) และสรุปขนาดไฟล์, RAM, และผลเทสต์ถ้ามีจุดไหนเกินเป้าหมายให้ปรับให้เล็กและเร็วขึ้น"