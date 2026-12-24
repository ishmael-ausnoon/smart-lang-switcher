use sls::config::{AppConfig, Lang};
use sls::core::detector::LanguageDetector;
use sls::core::engine_sm::simulate_zero_switch;
use sls::core::keymap::{
    adjust_tail_for_leading_attach, convert_text_pair, count_visible_backspaces,
    is_thai_grapheme_attach,
};

#[test]
fn torture_thai_unspaced_two_word_combinations() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let words = [
        "คำ",
        "แนะนำ",
        "ตัว",
        "ทดสอบ",
        "ทำ",
        "น้ำ",
        "การ",
        "ความ",
        "ระบบ",
        "เพื่อ",
        "และ",
        "กับ",
        "ที่",
        "ใน",
        "ของ",
        "ไป",
        "มา",
        "ว่า",
        "หรือ",
        "เป็น",
        "อยู่",
        "ได้",
        "ไม่",
        "มี",
        "ให้",
        "จะ",
        "แล้ว",
        "ก็",
        "นี้",
        "นั้น",
        "ครับ",
        "ค่ะ",
        "นะ",
        "เลย",
        "มาก",
        "ด้วย",
        "หน่อย",
        "ไหม",
        "แต่",
        "ถ้า",
        "เพราะ",
        "ตอน",
        "เมื่อ",
        "วัน",
        "เดือน",
        "ปี",
        "เวลา",
        "คน",
        "งาน",
        "บ้าน",
        "ห้อง",
        "เงิน",
        "ราคา",
        "เปิด",
        "ปิด",
        "ส่ง",
        "รับ",
        "อ่าน",
        "เขียน",
        "พิมพ์",
        "ผิด",
        "ถูก",
        "แก้",
        "ช่วย",
        "รอ",
        "ดู",
        "รู้",
        "ใหม่",
        "เก่า",
        "ใหญ่",
        "เล็ก",
        "เร็ว",
        "ช้า",
        "ยาก",
        "ง่าย",
        "เช้า",
        "สาย",
        "บ่าย",
        "เย็น",
        "คืน",
        "ประชุม",
        "รายงาน",
        "ข้อมูล",
        "ปัญหา",
        "โปรแกรม",
        "เครื่อง",
        "หน้าจอ",
        "บันทึก",
        "ตั้งค่า",
        "เปลี่ยน",
        "กลับ",
        "ต้องการ",
        "วาง",
        "เพิ่ม",
        "ลบ",
        "เริ่ม",
        "เสร็จ",
        "จบ",
        "ทุก",
        "บาง",
        "หลาย",
        "อื่น",
        "อีก",
        "ขอ",
        "หา",
        "เจอ",
        "พบ",
        "เกิด",
        "อย่า",
        "ห้าม",
        "อาจ",
        "เคย",
        "ส่วน",
        "เฉพาะ",
        "หลัก",
        "ไทย",
        "อังกฤษ",
        "เสาร์",
        "อาทิตย์",
        "จันทร์",
        "อังคาร",
        "พุธ",
        "พฤหัส",
        "ศุกร์",
        "ฟาร์ม",
        "หารือ",
        "อำพัน",
        "กำสรด",
        "หยำแหยะ",
        "หีบ",
        "หีบห่อ",
        "เกาะ",
        "เจาะ",
        "เคาะ",
        "เหมาะ",
        "เสนาะ",
        "ไพรเราะ",
        "เนาะ",
        "เหนาะ",
        "พริ้ง",
        "สวัสดี",
        "ขอบคุณ",
        "ขอโทษ",
        "ยินดี",
        "กรุณา",
        "โปรด",
        "ตรวจสอบ",
        "ยืนยัน",
        "ยกเลิก",
        "ตกลง",
        "อนุมัติ",
        "ปฏิเสธ",
        "เสร็จสิ้น",
        "ดำเนินการ",
        "อัปเดต",
        "ดาวน์โหลด",
        "ติดตั้ง",
        "รายละเอียด",
        "ติดต่อ",
        "สอบถาม",
        "เพิ่มเติม",
        "หมายเหตุ",
        "สรุป",
        "ตัวอย่าง",
        "ขั้นตอน",
        "ผลลัพธ์",
        "สมาชิก",
        "บัญชี",
        "สลิป",
        "ใบเสร็จ",
        "สาธารณสุข",
        "อำเภอ",
        "เมือง",
        "สตูล",
        "โรงพยาบาล",
        "ตำบล",
        "ผู้ป่วย",
        "หมอ",
        "พยาบาล",
        "คลินิก",
        "แพทย์",
        "ยา",
        "นัด",
        "ตรวจ",
        "รักษา",
        "วัคซีน",
        "สิทธิ์",
        "เอกสาร",
        "หนังสือ",
        "ราชการ",
        "งบประมาณ",
        "โครงการ",
        "จัดซื้อ",
        "จัดจ้าง",
        "พัสดุ",
        "ครุภัณฑ์",
        "แผนงาน",
        "ตัวชี้วัด",
        "ประเมิน",
        "นิเทศ",
        "ติดตาม",
        "สำหรับ",
        "ต่อยอด",
        "ไว้",
        "ด้วย",
        "ระหว่าง",
        "อย่าง",
    ];

    let mut total = 0usize;
    let mut fails = Vec::new();
    for &w1 in &words {
        for &w2 in &words {
            // Skip bare 2-char shield triggers
            if det.shield.allowed_for(w1).is_some() || det.shield.allowed_for(w2).is_some() {
                continue;
            }
            let phrase = format!("{w1}{w2}");
            total += 1;
            let sim = simulate_zero_switch(&det, &cfg, &phrase, Lang::Th);
            if sim.output != phrase || sim.end_lang != Lang::Th {
                fails.push(format!(
                    "'{phrase}' ({w1}+{w2}) -> '{}' [{}] ev={:?}",
                    sim.output,
                    sim.end_lang.as_upper(),
                    sim.events
                ));
            }
        }
    }

    println!(
        "Torture TH 2-word pairs: {total}, hallucinations: {}",
        fails.len()
    );
    for f in fails.iter().take(50) {
        println!("  {f}");
    }
    assert!(
        fails.is_empty(),
        "Found {} TH 2-word hallucinations out of {total}",
        fails.len()
    );
}

#[test]
fn torture_thai_slang_chat_dates_and_gov_formats() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let cases = [
        "555 5555 55555",
        "อิอิ อุ๊ย แหม ห๊ะ เฮ้ย โอ๊ย ว้าว กรี๊ด บ๊ายบาย",
        "สู้ๆ ดีๆ ช้าๆ มากๆ จริงๆ น้าา ค่าา คร้าบบ จ้าาา ได้เลยยย",
        "งงมาก ตลกมาก ขำไม่ไหว เจ๋งสุดๆ ปังมาก เลิศมาก สุดปัง ชิลๆ โอเคเลย เคๆ อืมๆ",
        "เออใช่ อ่อเข้าใจแล้ว หรอออ จริงดิ ไม่นะ ไปละนะ เดี๋ยวมา ฝันดีนะ มอนิ่ง กู๊ดไนท์ บายๆ",
        "แท้งกิ้ว ซอรี่ ปลื้มมาก ฮือออ แงงง งื้อ",
        "วันที่ 24 ธ.ค. 2569 เวลา 08.30 น.",
        "โทร. 074-711-000 ราคา 1,250.50 บาท จำนวน 100%",
        "นายอิสมาแอล อุสนุน",
        "รพ.สต.คลองขุด ต.พิมาน อ.เมืองสตูล จ.สตูล",
        "เลขที่ 123/45 กม.ที่ 5 อุณหภูมิ 37.5 ความดัน 120/80",
        "พ.ศ. 2569 ค.ศ. 2026 น.ส. ด.ช. ด.ญ. นพ. พญ. ดร. บจก. หจก.",
    ];

    let mut fails = Vec::new();
    for s in cases {
        let sim = simulate_zero_switch(&det, &cfg, s, Lang::Th);
        if sim.output != s || sim.end_lang != Lang::Th {
            fails.push(format!(
                "TH CHAT/GOV FAIL:\n  in : {s}\n  out: {} [{}]\n  ev : {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn torture_english_acronyms_code_and_shell() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let cases = [
        "JSON HTTP HTTPS REST gRPC SQL CSV PDF PNG SVG HTML CSS JSX TSX YAML TOML",
        "UUID CUDA LLVM WASM SIMD NVMe SATA PCIe BIOS UEFI DHCP SMTP IMAP LDAP OIDC",
        "CORS CSRF XSS JWT API SDK CLI GUI TUI IDE WSL SSH TLS SSL DNS VPN TCP UDP",
        "MTU TTL FPS DPI RGB HEX UTF8 ASCII EOF EOL NULL TRUE FALSE TODO FIXME NOTE",
        "WARN INFO DEBUG TRACE FATAL ERROR",
        "fn main() { let mut x = vec![1, 2, 3]; println!(\"{x:?}\"); }",
        "match opt { Some(v) => v, None => 0 }",
        "SELECT * FROM users WHERE id = 1;",
        "df.loc[0, 'col'] arr[idx] obj.prop pkg::mod::func",
        "std::io::Result<()> async await",
        "const [a, b] = useState(0);",
        "npm run build",
        "git rebase -i HEAD~3",
        "docker compose up -d",
        "kubectl get pods -n prod",
        "python -m pytest -q",
        "localhost:8080 127.0.0.1:3000",
        "v1.0.0 v1.0.1 v1.0.2",
        "win_x86_64 x86_64-pc-windows-msvc",
        "README.md Cargo.toml Cargo.lock build.rs THIRD_PARTY.md",
        "src/core/detector.rs tests/real_world_stress.rs",
        "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "HKCU\\...\\Run",
        "C:\\Users\\Public\\Documents\\file.txt",
        "ls cd rm cp mv pwd cat mkdir rmdir grep find awk sed jq curl",
        "ps top htop kill df du tar zip unzip chmod chown ssh scp rsync",
        "env var val tmp dir lib pkg src bin doc dev sys mod pub ref mut",
    ];

    let mut fails = Vec::new();
    for s in cases {
        let sim = simulate_zero_switch(&det, &cfg, s, Lang::En);
        if sim.output != s || sim.end_lang != Lang::En {
            fails.push(format!(
                "EN/CODE FAIL:\n  in : {s}\n  out: {} [{}]\n  ev : {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn torture_shield_zero_flash_comprehensive() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let sensitive_words = [
        "super",
        "support",
        "submit",
        "sudo",
        "summary",
        "success",
        "sub",
        "sum",
        "sun",
        "sure",
        "surface",
        "subscribe",
        "subject",
        "select",
        "send",
        "server",
        "search",
        "session",
        "self",
        "set",
        "setup",
        "second",
        "secret",
        "security",
        "section",
        "seller",
        "season",
        "senior",
        "sense",
        "serial",
        "seen",
        "seed",
        "seek",
        "Super",
        "Select",
        "Support",
        "Server",
        "Submit",
        "SUPER",
        "SELECT",
        "SUPPORT",
        "SERVER",
        "SUBMIT",
        "SEARCH",
    ];

    let mut fails = Vec::new();
    for word in sensitive_words {
        let (_, th_typed) = convert_text_pair(word, Lang::En);
        let sim = simulate_zero_switch(&det, &cfg, &th_typed, Lang::Th);
        if sim.output != word || sim.end_lang != Lang::En || sim.leaked_sensitive {
            fails.push(format!(
                "SHIELD FAIL '{word}' (typed '{th_typed}'): out='{}' [{}] leaked={} ev={:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.leaked_sensitive,
                sim.events
            ));
        }
    }

    for valid_th in ["หีบ", "หีบห่อ", "หีบเพลง", "หีบบัตร"]
    {
        let sim = simulate_zero_switch(&det, &cfg, valid_th, Lang::Th);
        if sim.output != valid_th || sim.end_lang != Lang::Th || sim.leaked_sensitive {
            fails.push(format!(
                "VALID THAI SHIELD FAIL '{valid_th}': out='{}' [{}] leaked={}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.leaked_sensitive
            ));
        }
    }

    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn torture_thai_grapheme_attach_coverage() {
    let attaching = [
        '\u{0E31}', '\u{0E33}', '\u{0E34}', '\u{0E35}', '\u{0E36}', '\u{0E37}', '\u{0E38}',
        '\u{0E39}', '\u{0E3A}', '\u{0E47}', '\u{0E48}', '\u{0E49}', '\u{0E4A}', '\u{0E4B}',
        '\u{0E4C}', '\u{0E4D}', '\u{0E4E}',
    ];
    for ch in attaching {
        assert!(
            is_thai_grapheme_attach(ch),
            "expected attach for U+{:04X}",
            ch as u32
        );
        let s = format!("ก{ch}");
        assert_eq!(count_visible_backspaces(&s, true), 1);
        assert_eq!(count_visible_backspaces(&s, false), 2);
        let tail = format!("{ch}ก");
        assert_eq!(
            adjust_tail_for_leading_attach(Some('น'), &tail, "test", true),
            (2, "นtest".to_string())
        );
    }
    // Non-attaching Thai consonants/leading vowels
    for ch in ['ก', 'น', 'บ', 'ห', 'ะ', 'า', 'เ', 'แ', 'โ', 'ใ', 'ไ'] {
        assert!(
            !is_thai_grapheme_attach(ch),
            "unexpected attach for U+{:04X}",
            ch as u32
        );
    }
}

#[test]
fn torture_config_toml_roundtrip() {
    let cfg = AppConfig::default();
    let encoded = toml::to_string_pretty(&cfg).expect("serialize config");
    let decoded: AppConfig = toml::from_str(&encoded).expect("deserialize config");
    assert_eq!(decoded.mode, cfg.mode);
    assert_eq!(decoded.sensitive_shield, cfg.sensitive_shield);
    assert_eq!(decoded.allow_in_terminals, cfg.allow_in_terminals);
    assert_eq!(decoded.shield_rules, cfg.shield_rules);
    assert_eq!(decoded.per_app_rules.len(), cfg.per_app_rules.len());
}

#[test]
fn torture_intentional_th_words_typed_on_en_layout() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let th_words = [
        "สวัสดี",
        "ขอบคุณ",
        "ขอโทษ",
        "ยินดี",
        "กรุณา",
        "ทดสอบ",
        "ภาษาไทย",
        "ระบบ",
        "โปรแกรม",
        "เปลี่ยนภาษา",
        "ทำงาน",
        "กำลัง",
        "บ้าน",
        "ห้อง",
        "เงิน",
        "ราคา",
        "เปิด",
        "ปิด",
        "บันทึก",
        "ตั้งค่า",
        "ตรวจสอบ",
        "ยืนยัน",
        "ยกเลิก",
        "ตกลง",
        "อนุมัติ",
        "ดำเนินการ",
        "เสร็จสิ้น",
        "รายละเอียด",
        "ติดต่อ",
        "สอบถาม",
        "เพิ่มเติม",
        "หมายเหตุ",
        "สรุป",
        "ตัวอย่าง",
        "ขั้นตอน",
        "ปัญหา",
        "หน้าจอ",
        "เครื่อง",
        "ข้อมูล",
        "รายงาน",
        "ประชุม",
        "สาธารณสุข",
        "อำเภอ",
        "เมือง",
        "สตูล",
        "โรงพยาบาล",
        "ตำบล",
        "ผู้ป่วย",
        "หมอ",
        "พยาบาล",
        "แพทย์",
        "เอกสาร",
        "หนังสือ",
        "ราชการ",
        "งบประมาณ",
        "โครงการ",
        "แนะนำ",
        "สำหรับ",
        "ต่อยอด",
        "ได้",
        "ให้",
        "ใน",
        "ใหม่",
        "แล้ว",
        "เป็น",
        "อยู่",
        "ไม่",
        "มี",
        "จะ",
        "นี้",
        "นั้น",
        "ครับ",
        "ค่ะ",
        "เลย",
        "มาก",
        "ด้วย",
        "หน่อย",
        "ไหม",
        "แต่",
        "ถ้า",
        "เพราะ",
        "เมื่อ",
        "เวลา",
        "คน",
        "งาน",
        "หีบ",
        "หีบห่อ",
        "เพราะพริ้ง",
        "ประเทศไทย",
        "เสาร์",
        "อาทิตย์",
        "จันทร์",
        "อังคาร",
        "พุธ",
    ];

    let mut fails = Vec::new();
    for th in th_words {
        if th.chars().count() < cfg.min_chars {
            continue;
        }
        let (en_typed, _) = convert_text_pair(th, Lang::Th);
        let sim = simulate_zero_switch(&det, &cfg, &en_typed, Lang::En);
        if sim.output != th || sim.end_lang != Lang::Th {
            fails.push(format!(
                "EN->TH FAIL '{th}' (typed '{en_typed}'): out='{}' [{}] ev={:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }
    // 2-char Thai words are intentionally not switched standalone (min_chars = 3),
    // but are fixed via retro-fix when followed by a 3+ char Thai word.
    for short_th in ["ใน", "มี", "จะ", "คน"] {
        let (en_short, _) = convert_text_pair(short_th, Lang::Th);
        let input = format!("{en_short} mflv[");
        let expected = format!("{short_th} ทดสอบ");
        let sim = simulate_zero_switch(&det, &cfg, &input, Lang::En);
        if sim.output != expected || sim.end_lang != Lang::Th {
            fails.push(format!(
                "EN->TH RETRO FAIL '{input}': out='{}' [{}] expected='{expected}' ev={:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }
    println!(
        "Intentional EN->TH words: {}, fails: {}",
        th_words.len(),
        fails.len()
    );
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn torture_intentional_en_words_typed_on_th_layout() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let en_words = [
        "hello", "world", "home", "house", "test", "english", "thai", "system", "program",
        "switch", "window", "terminal", "config", "build", "release", "debug", "cargo", "rust",
        "github", "commit", "push", "pull", "merge", "branch", "clone", "fetch", "status", "open",
        "save", "close", "read", "write", "print", "delete", "create", "update", "start", "stop",
        "restart", "install", "export", "import", "search", "select", "super", "support", "submit",
        "sudo", "server", "session", "secret", "security", "service", "setup", "send", "second",
        "source", "script", "screen", "scroll", "string", "struct", "static", "public", "private",
        "return", "async", "await", "match", "where", "while", "break", "continue", "please",
        "thanks", "thank", "sorry", "morning", "evening", "meeting", "report", "office",
        "hospital", "patient", "doctor", "budget", "project", "version", "license", "python",
        "docker", "linux", "ubuntu", "chrome", "folder", "number", "letter", "button",
    ];

    let mut fails = Vec::new();
    for en in en_words {
        let (_, th_typed) = convert_text_pair(en, Lang::En);
        let sim = simulate_zero_switch(&det, &cfg, &th_typed, Lang::Th);
        if sim.output != en || sim.end_lang != Lang::En || sim.leaked_sensitive {
            fails.push(format!(
                "TH->EN FAIL '{en}' (typed '{th_typed}'): out='{}' [{}] leaked={} ev={:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.leaked_sensitive,
                sim.events
            ));
        }
    }
    println!(
        "Intentional TH->EN words: {}, fails: {}",
        en_words.len(),
        fails.len()
    );
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
