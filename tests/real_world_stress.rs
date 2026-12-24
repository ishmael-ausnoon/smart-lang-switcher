use sls::config::{AppConfig, Lang};
use sls::core::detector::LanguageDetector;
use sls::core::engine_sm::simulate_zero_switch;

#[test]
fn stress_thai_sentences_no_hallucinations() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let thai_sentences = [
        // ทั่วไป / แชท / สำนักงาน / สาธารณสุข
        "สวัสดีครับผมขอทดสอบโปรแกรมเปลี่ยนภาษาหน่อยนะครับ",
        "ขอบคุณมากครับเดี๋ยวผมส่งไฟล์ให้ทางอีเมลนะครับ",
        "ขอโทษด้วยครับเมื่อกี้ลืมสลับแป้นพิมพ์",
        "วันนี้มีประชุมประจำเดือนที่ห้องประชุมสำนักงานสาธารณสุขอำเภอเมืองสตูล",
        "เพิ่มคำแนะนำสำหรับการต่อยอดไว้ด้วยนะครับ",
        "ลองทดสอบพิมพ์จริงดูว่าระหว่างพิมพ์ภาษาไทยมีการหลอนเปลี่ยนคำให้ไหม",
        "ช่วยตรวจรายงานประจำปีงบประมาณให้หน่อยได้ไหมครับ",
        "กรุณากดยืนยันข้อมูลก่อนปิดหน้าต่างโปรแกรมนะครับ",
        "ตอนนี้ระบบกำลังประมวลผลอยู่กรุณารอสักครู่",
        "ทำงานอยู่ครับเดี๋ยวเสร็จแล้วจะรีบโทรกลับไปหา",
        "กินข้าวเที่ยงกันหรือยังครับวันนี้มีเมนูอะไรน่ากินบ้าง",
        "พรุ่งนี้เจอกันที่ออฟฟิศตอนเช้าประมาณแปดโมงครึ่งนะครับ",
        "เป็นไงบ้างครับช่วงนี้สบายดีไหมงานยุ่งหรือเปล่า",
        "ไม่เป็นไรเลยครับค่อยๆทำไปไม่ต้องรีบก็ได้",
        "สุดยอดเลยครับโปรแกรมทำงานลื่นไหลมากไม่สะดุดเลย",
        "อยากได้โปรแกรมเล็กๆเบาเครื่องและไม่ส่งข้อมูลออกอินเทอร์เน็ต",
        "ระบบนี้จะกักตัวอักษรที่เสี่ยงไว้ในหน่วยความจำก่อนวาดลงหน้าจอ",
        "หีบห่อพัสดุจัดส่งเรียบร้อยแล้วเมื่อตอนบ่าย",
        "เสียงเพลงเพราะพริ้งจับใจมากเลยครับ",
        "สรเนาะสรเหนาะแสนเสนาะไพรเราะเกาะเจาะเคาะเหมาะ",
        "สำหรับผู้ที่ต้องการพัฒนาต่อยอดสามารถนำไปปรับใช้ได้เลย",
        "อย่าลืมบันทึกข้อมูลทุกครั้งก่อนออกจากระบบนะครับ",
        "ข้อมูลผู้ป่วยและการเงินต้องได้รับการคุ้มครองอย่างปลอดภัย",
        "ตรวจสอบความถูกต้องของตารางและกราฟอีกครั้งก่อนส่งหัวหน้า",
        "เปิดดูรายละเอียดเพิ่มเติมได้ที่หน้าเว็บไซต์หลักของหน่วยงาน",
        "ขอให้ทุกคนมีความสุขและสุขภาพแข็งแรงตลอดทั้งปีนะครับ",
        "เดี๋ยวแป๊บนะครับกำลังเช็คไฟล์ให้ดูอยู่",
        "อันนี้ดีมากเลยครับใช้งานง่ายและไม่ต้องจำปุ่มลัดเยอะ",
        "ถ้าพิมพ์ผิดก็กดย้อนกลับได้ทันทีไม่เสียจังหวะคิด",
        "ฝนตกหนักมากเลยครับตอนเย็นขับรถกลับบ้านระวังด้วยนะ",
        "วันจันทร์วันอังคารวันพุธวันพฤหัสบดีวันศุกร์วันเสาร์วันอาทิตย์",
        "มกราคมกุมภาพันธ์มีนาคมเมษายนพฤษภาคมมิถุนายน",
        "กรกฎาคมสิงหาคมกันยายนตุลาคมพฤศจิกายนธันวาคม",
        "สำนักงานคณะกรรมการการเลือกตั้ง",
        "โรงพยาบาลส่งเสริมสุขภาพตำบล",
        "ประเทศไทยมีอากาศร้อนชื้นตลอดทั้งปี",
        "การเรียนรู้ตลอดชีวิตเป็นทักษะที่สำคัญมากในยุคปัจจุบัน",
        "สร้างตัวทดสอบมาลองพิมพ์ดูว่ามีคำไหนสลับผิดไหม",
        "ตัวทดสอบนี้จะจำลองการพิมพ์ทีละตัวอักษรเหมือนคนพิมพ์จริง",
        "ระหว่างพิมพ์คำยาวๆแบบไม่เว้นวรรคห้ามตัดคำผิดเด็ดขาด",
        // คำที่มีสระ ำ, ะ, า, แ, โ, ไ, ใ, ั, ี, ื, ุ, ู, ็, ์ เยอะๆ
        "ทำไมทำงานทำไม่ได้สำเร็จสำคัญคำนวณคำสั่งคำถามคำตอบ",
        "แนะนำแนบไฟล์แยกประเภทแมวแม่น้ำแสนสุขแสงแดด",
        "โทรศัพท์โครงการโครงสร้างโรงงานโรงเรียนโลกใบนี้",
        "ไปไหนมาไกลแค่ไหนไม่ต้องกังวลใจได้เลย",
        "ให้ใส่ใจรายละเอียดทุกขั้นตอนเพื่อให้ผลงานออกมาดีที่สุด",
        "น้ำท่วมน้ำไหลน้ำตาลน้ำปลาค่าน้ำค่าไฟ",
        "กำลังดำเนินการตรวจสอบเอกสารประกอบการเบิกจ่าย",
        "แจ้งเตือนข้อผิดพลาดเมื่อไม่สามารถเชื่อมต่อฐานข้อมูลได้",
        "ตั้งค่าระบบเริ่มต้นและตรวจสอบเวอร์ชันล่าสุด",
        "อัปเดตซอฟต์แวร์เรียบร้อยพร้อมใช้งานทันที",
        // คำสั้น/คำจบแยกด้วย Space
        "ได้ ครับ ค่ะ คะ นะ เนาะ จ้า จ๊ะ เลย มาก ด้วย หน่อย ไหม มั้ย เหรอ หรอ",
        "ทำ อะไร อยู่ ไหน ไป ไหน กิน ข้าว หรือ ยัง",
        "แนะ นำ ทำ หีบ หีบบัตร หีบเพลง คำ คำถาม คำแนะนำ",
        "กทม จขกท สสอ สสจ รพ รพสต อสม ดร นพ พญ บจก หจก",
    ];

    let mut fails = Vec::new();
    for sentence in thai_sentences {
        let sim = simulate_zero_switch(&det, &cfg, sentence, Lang::Th);
        if sim.output != sentence || sim.end_lang != Lang::Th {
            fails.push(format!(
                "TH HALLUCINATION:\n  in : {sentence}\n  out: {} [{}]\n  ev : {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }

    assert!(
        fails.is_empty(),
        "Found {} Thai hallucinations:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

#[test]
fn stress_english_sentences_and_code_no_hallucinations() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let en_cases = [
        "hello world this is a real world typing test",
        "please check the updated configuration file before publishing",
        "thanks for sharing this awesome open source project on github",
        "good morning everyone let's start the weekly meeting now",
        "I'm testing whether typing normal english sentences causes false switches",
        "don't forget to save your changes and push the release tag",
        "we'll review the pull request tomorrow afternoon after lunch",
        "can't reproduce the bug locally, could you share more details?",
        "it's working smoothly inside windows terminal and notepad",
        "super select support server submit send sudo search session service",
        "SUPER SELECT SUPPORT SERVER SUBMIT SEND SUDO SEARCH",
        "Super Select Support Server Submit Send Sudo Search",
        "the quick brown fox jumps over the lazy dog",
        "pack my box with five dozen liquor jugs",
        "programming in rust is fast, safe, and memory efficient",
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test --release -- --nocapture",
        "cargo build --release --locked",
        "git clone https://github.com/ishmael-ausnoon/smart-lang-switcher.git",
        "git commit -m fix(win32): respect manual layout switches",
        "contact@example.com test.user@hospital.go.th",
        "https://docs.rs/windows-sys/latest/windows_sys/",
        "./scripts/build-release.ps1 ../config.example.toml",
        "C:\\Users\\Public\\Documents\\report.xlsx",
        "0xDEADBEEF 0x0409 0x041E 1234567890 3.14159",
        "getUserProfileById myVariableName SmartLangSwitcher KeyboardEngine",
        "user_profile_id allow_in_terminals sensitive_shield word_idle_ms",
        "/model /plan /goal /compact /clear /help /status /exit /grill-me",
        "cli api sdk gui cpu gpu ram ssd hdd url uri sql json toml yaml xml html css js ts py rs md",
        "ok btw fyi brb idk tbh imo afk asap thx pls plz gg wp np ty",
        "return; index++; count--; value = result[0]; hello, world!",
        "foo(bar, baz); arr.map(x => x * 2);",
        "Dr. Smith Mr. John Ms. Anna e.g. i.e. etc.",
        "a b c d e f g h i j k l m n o p q r s t u v w x y z",
        "100% 50% 2026-12-24 20:57:51",
    ];

    let mut fails = Vec::new();
    for sentence in en_cases {
        let sim = simulate_zero_switch(&det, &cfg, sentence, Lang::En);
        if sim.output != sentence || sim.end_lang != Lang::En {
            fails.push(format!(
                "EN HALLUCINATION:\n  in : {sentence}\n  out: {} [{}]\n  ev : {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    }

    assert!(
        fails.is_empty(),
        "Found {} English hallucinations:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

#[test]
fn stress_progressive_typing_thai_dict_no_midword_hallucinations() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let mut total = 0usize;
    let mut hits = Vec::new();
    det.dict.base_th().for_each_word(|word| {
        // Skip bare 2-char words that are intentionally held/converted by Pre-Screen Shield
        if det.shield.allowed_for(word).is_some() {
            return;
        }
        total += 1;
        let sim = simulate_zero_switch(&det, &cfg, word, Lang::Th);
        if sim.output != word || sim.end_lang != Lang::Th {
            hits.push(format!(
                "{word} -> {} [{}] {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    });

    println!(
        "Progressive TH dict stress: {total} words, hallucinations: {}",
        hits.len()
    );
    if !hits.is_empty() {
        for h in hits.iter().take(40) {
            println!("  {h}");
        }
    }
    assert!(
        hits.is_empty(),
        "Progressive TH hallucinations: {} / {total}",
        hits.len()
    );
}

#[test]
fn stress_progressive_typing_english_dict_no_midword_hallucinations() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let mut total = 0usize;
    let mut hits = Vec::new();
    det.dict.base_en().for_each_word(|word| {
        total += 1;
        let sim = simulate_zero_switch(&det, &cfg, word, Lang::En);
        if sim.output != word || sim.end_lang != Lang::En {
            hits.push(format!(
                "{word} -> {} [{}] {:?}",
                sim.output,
                sim.end_lang.as_upper(),
                sim.events
            ));
        }
    });

    println!(
        "Progressive EN dict stress: {total} words, hallucinations: {}",
        hits.len()
    );
    if !hits.is_empty() {
        for h in hits.iter().take(40) {
            println!("  {h}");
        }
    }
    assert!(
        hits.is_empty(),
        "Progressive EN hallucinations: {} / {total}",
        hits.len()
    );
}

#[test]
fn stress_intentional_mixed_and_typo_conversions() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let cases = [
        ("l;ylfu", Lang::En, "สวัสดี", Lang::Th),
        ("mflv[", Lang::En, "ทดสอบ", Lang::Th),
        ("้ำสสน", Lang::Th, "hello", Lang::En),
        ("้นทำ", Lang::Th, "home", Lang::En),
        ("หีกน", Lang::Th, "sudo", Lang::En),
        ("หำสำแะ", Lang::Th, "select", Lang::En),
        ("หียำพ", Lang::Th, "super", Lang::En),
        ("ฝทนกำส", Lang::Th, "/model", Lang::En),
        ("แสร", Lang::Th, "cli", Lang::En),
        ("ตัวะำหะ", Lang::Th, "ตัวtest", Lang::En),
        ("house[hko้นีหำ", Lang::En, "houseบ้านhouse", Lang::En),
        ("ทดสอบะำหะmflv[", Lang::Th, "ทดสอบtestทดสอบ", Lang::Th),
    ];

    let mut fails = Vec::new();
    for (raw, start, expected, exp_lang) in cases {
        let sim = simulate_zero_switch(&det, &cfg, raw, start);
        if sim.output != expected || sim.end_lang != exp_lang || sim.leaked_sensitive {
            fails.push(format!(
                "FAIL '{raw}' ({}): got '{}' [{}] leaked={} expected '{expected}' [{}] ev={:?}",
                start.as_upper(),
                sim.output,
                sim.end_lang.as_upper(),
                sim.leaked_sensitive,
                exp_lang.as_upper(),
                sim.events
            ));
        }
    }
    assert!(
        fails.is_empty(),
        "Conversion failures:\n{}",
        fails.join("\n")
    );
}
