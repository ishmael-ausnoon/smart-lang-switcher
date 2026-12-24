use crate::config::{AppConfig, Lang};
use crate::core::detector::LanguageDetector;
use crate::core::engine_sm::simulate_zero_switch;
use crate::core::keymap::convert_text_pair;

pub struct BenchReport {
    pub passed: usize,
    pub total: usize,
    pub failures: Vec<String>,
}

pub fn run_benchmark(config: &AppConfig) -> BenchReport {
    let detector = LanguageDetector::new(config);

    let word_cases: &[(&str, Lang, Option<Lang>)] = &[
        ("l;ylfu", Lang::En, Some(Lang::Th)),
        ("-v[86I", Lang::En, Some(Lang::Th)),
        ("8iy[", Lang::En, Some(Lang::Th)),
        ("c]h;", Lang::En, Some(Lang::Th)),
        ("gxHo", Lang::En, Some(Lang::Th)),
        ("wfh", Lang::En, Some(Lang::Th)),
        ("vp^j", Lang::En, Some(Lang::Th)),
        ("me'ko", Lang::En, Some(Lang::Th)),
        ("mew,", Lang::En, Some(Lang::Th)),
        ("w,j", Lang::En, Some(Lang::Th)),
        ("dki", Lang::En, Some(Lang::Th)),
        ("้ำสสน", Lang::Th, Some(Lang::En)),
        ("ไนพสก", Lang::Th, Some(Lang::En)),
        ("ีหำพ", Lang::Th, Some(Lang::En)),
        ("พำะีพื", Lang::Th, Some(Lang::En)),
        ("ดรสำ", Lang::Th, Some(Lang::En)),
        ("นยำื", Lang::Th, Some(Lang::En)),
        ("ฟสหน", Lang::Th, Some(Lang::En)),
        ("หียำพ", Lang::Th, Some(Lang::En)),   // super
        ("หำสำแะ", Lang::Th, Some(Lang::En)), // select
        ("หียยนพะ", Lang::Th, Some(Lang::En)), // support
        ("หำพอำพ", Lang::Th, Some(Lang::En)), // server
        ("หีบ", Lang::Th, None),               // valid Thai!
        ("แนะ", Lang::Th, None),
        ("ทำ", Lang::Th, None),
        ("hello", Lang::En, None),
        ("return;", Lang::En, None),
        ("hello,", Lang::En, None),
        ("don't", Lang::En, None),
        ("github", Lang::En, None),
        ("สวัสดี", Lang::Th, None),
        ("ขอบคุณ", Lang::Th, None),
        ("กำลังทำงาน", Lang::Th, None),
        ("getUser", Lang::En, None),
        ("myVariable", Lang::En, None),
        ("user_id", Lang::En, None),
        ("https://google.com", Lang::En, None),
        ("test@mail.com", Lang::En, None),
        ("--verbose", Lang::En, None),
        ("api", Lang::En, None),
        ("5555", Lang::En, None),
        ("me", Lang::En, None),
        ("cat", Lang::En, None),
    ];

    // Zero-Flash Shield cases (lowercase + CapsLock-on + Shift)
    let shield_cases: &[(&str, Lang, &str, Lang)] = &[
        ("หียำพ", Lang::Th, "super", Lang::En),
        ("หำสำแะ", Lang::Th, "select", Lang::En),
        ("หียยนพะ", Lang::Th, "support", Lang::En),
        ("หำพอำพ", Lang::Th, "server", Lang::En),
        ("หีิทระ", Lang::Th, "submit", Lang::En),
        ("หีบ", Lang::Th, "หีบ", Lang::Th),
        ("ฆียำพ", Lang::Th, "Super", Lang::En), // Shift+s then uper
        ("ฆำสำแะ", Lang::Th, "Select", Lang::En), // Shift+s then elect
        ("ฆ๊ญฎฑ", Lang::Th, "SUPER", Lang::En), // Shift held throughout SUPER
        ("ฆฎศฎฉธ", Lang::Th, "SELECT", Lang::En), // Shift held throughout SELECT
    ];

    let mut passed = 0usize;
    let mut failures = Vec::new();

    for &(word, lang, expected) in word_cases {
        let (en_t, th_t) = convert_text_pair(word, lang);
        let res = detector.evaluate(&en_t, &th_t, lang, true, None, None);
        let actual = if res.should_switch {
            res.target_lang
        } else {
            None
        };
        if actual == expected {
            passed += 1;
        } else {
            failures.push(format!(
                "FAIL '{word}' ({}): got {actual:?}, expected {expected:?} (EN:{:+.1} / TH:{:+.1})",
                lang.as_upper(),
                res.en_score,
                res.th_score
            ));
        }
    }

    for &(raw, lang, exp_out, exp_lang) in shield_cases {
        let sim = simulate_zero_switch(&detector, config, raw, lang);
        if sim.output == exp_out && sim.end_lang == exp_lang && !sim.leaked_sensitive {
            passed += 1;
        } else {
            let leak = if sim.leaked_sensitive {
                " [LEAKED]"
            } else {
                ""
            };
            failures.push(format!(
                "FAIL [Shield] expected '{exp_out}' ({}), got '{}' ({}){leak}",
                exp_lang.as_upper(),
                sim.output,
                sim.end_lang.as_upper()
            ));
        }
    }

    BenchReport {
        passed,
        total: word_cases.len() + shield_cases.len(),
        failures,
    }
}
