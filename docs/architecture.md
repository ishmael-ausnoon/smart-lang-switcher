# Architecture — Smart Lang Switcher (`sls.exe`)

เอกสารอธิบายสถาปัตยกรรม โครงสร้างโมดูล และการไหลของข้อมูลเชิงเทคนิค

## 1. การแบ่งชั้น (Layered Structure)

```text
src/
├── main.rs            # Entry point, CLI flags (--sim, --bench, --status, --reload, --quit, startup)
├── lib.rs             # Public exports สำหรับ integration tests และ reuse
├── config.rs          # AppConfig, AppMode, Per-App rules, DEFAULT_GOOGLE_FORM_URL, config.toml I/O
├── core/              # Pure Rust (Zero Win32 dependencies)
│   ├── keymap.rs      # US QWERTY ↔ Thai Kedmanee 47 keys, Thai grapheme-aware backspace helpers
│   ├── dict.rs        # Compact front-coded block dictionary (.rdata, O(log N) lookup + prefix)
│   ├── shield.rs      # Pre-Screen Sensitive Shield state rules (Hold / ReleaseThai / ConvertEn)
│   ├── guards.rs      # Code, URL, path, semver, host:port, ::, literal, whitelist, BurstGuard
│   ├── detector.rs    # TH/EN scoring, matches_th_phrase DP, evaluate(), detect_tail_switch()
│   ├── feedback.rs    # Sensitive masking, RFC 3986 encoding, GitHub Issue / Google Form URL builders
│   ├── engine_sm.rs   # Deterministic char-by-char simulator (ใช้ใน --sim และ tests)
│   └── bench.rs       # Built-in 53-case accuracy & Zero-Flash Shield benchmark
└── win32/             # Windows-only runtime
    ├── app.rs         # Hidden message window, lifecycle, tray commands, ShellExecuteW, IPC
    ├── hook.rs        # WH_KEYBOARD_LL / WH_MOUSE_LL, SharedState, pending_lang, Undo/Feedback RAM
    ├── worker.rs      # Dedicated background thread for SendInput / layout switch / clipboard
    ├── input.rs       # Atomic SendInput (KEYEVENTF_UNICODE) + MAGIC_EXTRA_INFO anti-recursion
    ├── layout.rs      # Focus-thread HKL query, request_layout(), LAYOUT_GEN cancellation, 8ms poll
    ├── context.rs     # Foreground exe, ES_PASSWORD check, fullscreen detection, ContextCache
    ├── clipboard.rs   # Safe selection capture/replace for Shift+CapsLock
    ├── osd.rs         # Non-activating caret / bottom-right Mini OSD
    ├── tray.rs        # Pure Win32 NotifyIcon + dynamic context menu + About MessageBox
    ├── startup.rs     # HKCU\Software\Microsoft\Windows\CurrentVersion\Run (no Admin)
    └── single_instance.rs # Named Mutex + Reload/Quit Events
```

## 2. การไหลของข้อมูลเมื่อกดคีย์ (Keystroke Pipeline)

```mermaid
flowchart TD
    K["WH_KEYBOARD_LL<br/>(hook.rs)"] --> G{"Excluded / Password /<br/>Fullscreen / Manual?"}
    G -->|"ใช่"| PASS["ส่งคีย์ผ่านปกติ"]
    G -->|"ไม่ใช่"| S{"TH Mode &<br/>Pre-Screen Shield?"}
    S -->|"HoldLastChar"| HOLD["กักตัวอักษรที่ 2 ใน RAM<br/>(ไม่วาดลงจอ)"]
    S -->|"ReleaseThai"| REL["ปล่อยผ่านพร้อมคำไทยจริง"]
    S -->|"ConvertEn"| FIX["ส่ง WorkerTask::ShieldFix<br/>แทนด้วย EN + สลับ Layout"]
    S -->|"None"| BUF["บันทึก KeyStroke + BurstGuard"]
    BUF --> DET["LanguageDetector<br/>(evaluate / detect_tail_switch)"]
    DET -->|"สลับภาษา"| W["Worker Thread (worker.rs)<br/>Atomic SendInput + Layout Switch"]
    DET -->|"ไม่สลับ"| PASS
    W --> FB["record_autofix()<br/>เก็บ Undo + FeedbackDraft ใน RAM"]
```

## 3. กลไกสำคัญ

### 3.1 Zero-Blocking Hook & Layout Race Prevention
- Hook callback (`WH_KEYBOARD_LL`) ไม่เคยเรียก `SendInput`, `Sleep` หรือ `Clipboard` โดยตรง — ทุกงานหนักถูกส่งผ่าน bounded `sync_channel` ไปยัง `worker.rs`
- `input.rs` ใส่ `MAGIC_EXTRA_INFO` เพื่อไม่ให้คีย์ที่โปรแกรมสร้างเองวนกลับเข้า hook
- `layout.rs` ดึง HKL จาก **focus thread** (ไม่ใช่ outer frame) และใช้ `LAYOUT_GEN` + `DESIRED_LANG` เพื่อยกเลิกคำสั่งสลับภาษาที่ล้าสมัย พร้อม poll HKL ทุก 8 ms
- ขณะรอ Windows สลับภาษา (`pending_lang`), `hook.rs` คิว keystrokes ไว้และประเมิน `evaluate_strokes` / `detect_tail_switch` ต่อเนื่องเพื่อไม่ให้ตัวอักษรตกหล่นหรือสลับกลับผิด

### 3.2 Compact Front-Coded Dictionary (`build.rs` + `src/core/dict.rs`)
- ตอน compile, `build.rs` อ่าน `dict/source_th.txt` (`62,055` คำ) และ `dict/source_en.txt` (`17,087` คำ) จัดเรียง UTF-8 byte order และบีบอัดเป็นบล็อกละ `BLOCK_SIZE = 16` คำด้วย prefix-sharing
- ฝังไฟล์ `dict_th.bin` / `dict_en.bin` ลง `.rdata` ด้วย `include_bytes!`
- การค้นหาทั้ง `contains_bytes` และ `has_prefix_bytes` ใช้ Binary Search ข้ามบล็อก `O(log N)` แบบ **Zero heap allocation**

### 3.3 Thai Phrase & Mixed-Language Tail Detection (`src/core/detector.rs`)
- `matches_th_phrase(th_text, allow_trailing_prefix)` ใช้ Dynamic Programming ตรวจว่าข้อความไทยต่อเนื่องประกอบขึ้นจากคำไทยในพจนานุกรมความยาว ≥ 2 (ยกเว้นทริกเกอร์ Shield) และอนุญาตให้ส่วนท้ายเป็น prefix ระหว่างพิมพ์ เพื่อหยุดการตัดหลอนในวลีไทยไม่เว้นวรรค
- `detect_tail_switch()` ตรวจรอยต่อที่สลับภาษาโดยไม่เว้นวรรค พร้อมกฎกันการตัดผิดจุด:
  - ห้ามตัดกลาง `าะ` หรือระหว่าง combining mark/tone mark กับ `า/ะ/ำ`
  - ห้ามตัดเมื่อ `tail_th` ยังเป็น valid Thai prefix หรือมีคำไทยความยาว ≥ 3 คร่อมจุดตัด
  - ห้ามตัดเมื่อทั้ง `en_text` เป็นคำหรือ prefix อังกฤษที่ถูกต้อง (เช่น `release`, `restart`)
  - ใน Terminal (`is_terminal_exe`), `count_visible_backspaces` และ `adjust_tail_for_leading_attach` คำนวณ UAX #29 cluster เพื่อไม่กินตัวอักษรหน้า `ำ` หรือ `[น้]`

### 3.4 Pre-Screen Sensitive Shield (`src/core/shield.rs`)
- เก็บกฎเป็น `(trigger, allowed_next)` ใน RAM ครอบคลุมทั้งตัวพิมพ์เล็กและ Shift/CapsLock (`หี=บ`, `หำ=`, `ฆี=บ`, `ฆำ=`, `ฆ๊=`, `ฆฎ=`)
- กักตัวอักษรที่ 2 ก่อนวาดลงจอ → ถ้าตัวถัดไปอยู่ใน `allowed_next` จะปล่อยผ่านพร้อมกัน (`หีบ`), มิฉะนั้นลบส่วนที่เห็นแล้วแทนด้วย EN
- `feedback.rs` ใช้ `mask_sensitive_text()` ปิดบังคำทริกเกอร์ก่อนสร้าง URL รายงานคำผิดทุกครั้ง

### 3.5 Zero-Network Feedback & CI Auto-Verify
- `sls.exe` ไม่มีโค้ดเครือข่าย — เมนู Tray เรียก `ShellExecuteW("open", https_url)` เท่านั้น
- `.github/workflows/verify-wrong-word.yml` ทำงานบน `ubuntu-latest` เมื่อมีการเปิด/แก้ Issue ที่มี label `wrong-word`:
  - อ่าน `ISSUE_BODY` ผ่าน environment variable (ไม่ interpolate ลง shell command โดยตรง)
  - รัน `./target/release/sls --sim <typed> --lang <lang>` ผ่าน Python `subprocess.run([...])`
  - ติด label `verified-bug` หรือ `cannot-reproduce` และโพสต์ผลจำลองผ่าน `--body-file`

## 4. CI/CD Workflows
- `.github/workflows/release.yml` — รัน `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --release`, `--bench`, `cargo build --release --locked`, สร้าง `SHA256.txt` + `.zip` และ publish GitHub Release เมื่อ push tag `v*`
- `.github/workflows/verify-wrong-word.yml` — Auto-verify Issue `wrong-word`
- GitHub Pages (`build_type: legacy`, branch `main`, path `/`) — เสิร์ฟ `index.html`, `styles.css`, `script.js` พร้อม `.nojekyll`
