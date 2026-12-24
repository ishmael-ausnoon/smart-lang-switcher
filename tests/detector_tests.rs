use sls::config::{AppConfig, Lang};
use sls::core::bench::run_benchmark;
use sls::core::detector::LanguageDetector;
use sls::core::guards::{code_guard_reason, is_snake_case, is_valid_camelcase};
use sls::core::keymap::{convert_selection_text, convert_text_pair};

#[test]
fn benchmark_suite_passes_100_percent() {
    let cfg = AppConfig::default();
    let report = run_benchmark(&cfg);
    assert_eq!(
        report.passed,
        report.total,
        "benchmark failures:\n{}",
        report.failures.join("\n")
    );
}

#[test]
fn code_guards_protect_common_tokens() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);
    assert!(is_snake_case("user_profile_id"));
    assert!(is_valid_camelcase("getUserName", &det.dict));
    assert!(code_guard_reason("https://github.com/ishmael-ausnoon", true, &det.dict).is_some());
    assert!(code_guard_reason("hello@example.com", true, &det.dict).is_some());
    assert!(code_guard_reason("--install-startup", true, &det.dict).is_some());
    assert!(code_guard_reason("0xDEADBEEF", true, &det.dict).is_some());
    assert!(code_guard_reason("C:\\Windows\\System32", true, &det.dict).is_some());
}

#[test]
fn bidirectional_text_conversion_roundtrip() {
    let (en, th) = convert_text_pair("l;ylfu", Lang::En);
    assert_eq!(en, "l;ylfu");
    assert_eq!(th, "สวัสดี");

    let (sel_th, lang_th) = convert_selection_text("l;ylfu");
    assert_eq!(lang_th, Lang::Th);
    assert_eq!(sel_th, "สวัสดี");

    let (sel_en, lang_en) = convert_selection_text("้ำสสน");
    assert_eq!(lang_en, Lang::En);
    assert_eq!(sel_en, "hello");
}

#[test]
fn compact_dict_contains_core_words_and_prefixes() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);
    assert!(det.dict.base_th().len() >= 60_000);
    assert!(det.dict.base_en().len() >= 15_000);
    assert!(det.dict.contains_th("สวัสดี"));
    assert!(det.dict.contains_th("หีบ"));
    assert!(det.dict.contains_en("super"));
    assert!(det.dict.contains_en("select"));
    assert!(det.dict.has_th_prefix("สวัส"));
    assert!(det.dict.has_en_prefix("supp"));
}

#[test]
fn allow_in_terminals_toggle_preserves_password_manager_exclusion() {
    let mut cfg = AppConfig::default();
    assert_eq!(cfg.effective_mode_for_app("windowsterminal.exe"), None);
    assert_eq!(cfg.effective_mode_for_app("pwsh.exe"), None);
    assert_eq!(cfg.effective_mode_for_app("keepass.exe"), None);

    cfg.allow_in_terminals = true;
    assert_eq!(
        cfg.effective_mode_for_app("windowsterminal.exe"),
        Some(cfg.mode)
    );
    assert_eq!(cfg.effective_mode_for_app("pwsh.exe"), Some(cfg.mode));
    assert_eq!(cfg.effective_mode_for_app("cmd.exe"), Some(cfg.mode));
    assert_eq!(cfg.effective_mode_for_app("keepass.exe"), None);
    assert_eq!(cfg.effective_mode_for_app("1password.exe"), None);
}

#[test]
fn concatenated_mixed_language_tail_switch() {
    use sls::core::engine_sm::simulate_zero_switch;

    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let sim1 = simulate_zero_switch(&det, &cfg, "ทดสอบภาษาไทยะำหะำืเสรห้", Lang::Th);
    assert_eq!(sim1.output, "ทดสอบภาษาไทยtestenglish");
    assert_eq!(sim1.end_lang, Lang::En);

    let sim2 = simulate_zero_switch(&det, &cfg, "สวัสดีครับ้ำสสน", Lang::Th);
    assert_eq!(sim2.output, "สวัสดีครับhello");
    assert_eq!(sim2.end_lang, Lang::En);

    let sim3 = simulate_zero_switch(&det, &cfg, "ทดสอบภาษาไทยหำสำแะ", Lang::Th);
    assert_eq!(sim3.output, "ทดสอบภาษาไทยselect");
    assert_eq!(sim3.end_lang, Lang::En);

    let sim4 = simulate_zero_switch(&det, &cfg, "ทดสอบภาษาไทยหียำพ", Lang::Th);
    assert_eq!(sim4.output, "ทดสอบภาษาไทยsuper");
    assert_eq!(sim4.end_lang, Lang::En);

    let sim5 = simulate_zero_switch(&det, &cfg, "hellol;ylfu", Lang::En);
    assert_eq!(sim5.output, "helloสวัสดี");
    assert_eq!(sim5.end_lang, Lang::Th);

    let sim6 = simulate_zero_switch(&det, &cfg, "testenglishmflv[", Lang::En);
    assert_eq!(sim6.output, "testenglishทดสอบ");
    assert_eq!(sim6.end_lang, Lang::Th);

    // Chained rapid switches with carry-over buffer (real-world CLI typing!)
    let sim7 = simulate_zero_switch(&det, &cfg, "ทดสอบะำหะmflv[", Lang::Th);
    assert_eq!(sim7.output, "ทดสอบtestทดสอบ");
    assert_eq!(sim7.end_lang, Lang::Th);

    let sim8 = simulate_zero_switch(&det, &cfg, "ะำหะ้นีหำ[hko", Lang::Th);
    assert_eq!(sim8.output, "testhouseบ้าน");
    assert_eq!(sim8.end_lang, Lang::Th);

    // Real Thai phrases with no spaces must stay Thai untouched
    for safe_th in [
        "เพราะพริ้ง",
        "ประเทศไทย",
        "ทดสอบระบบภาษาไทย",
        "สำนักงานสาธารณสุขอำเภอเมืองสตูล",
        "เพิ่มคำแนะนำสำหรับการต่อยอดไว้ด้วย",
    ] {
        let sim = simulate_zero_switch(&det, &cfg, safe_th, Lang::Th);
        assert_eq!(sim.output, safe_th, "unexpected split on '{safe_th}'");
        assert_eq!(sim.end_lang, Lang::Th);
    }
}

#[test]
fn thai_grapheme_aware_backspace_count() {
    use sls::core::keymap::count_visible_backspaces;

    // `ะำ` (U+0E30 + U+0E33 SARA AM SpacingMark) is 1 cluster in grapheme-aware TUIs,
    // and 2 code units in classic Win32 text controls.
    assert_eq!(count_visible_backspaces("ะำ", true), 1);
    assert_eq!(count_visible_backspaces("ะำ", false), 2);
    assert_eq!(count_visible_backspaces("้ำ", true), 1);
    assert_eq!(count_visible_backspaces("้น", true), 2);
    assert_eq!(count_visible_backspaces("ห", true), 1);
    assert_eq!(count_visible_backspaces("mflv", true), 4);

    // Leading Thai combining mark (`้` from `house`) attaches to preceding `น` in `บ้าน`:
    // terminal Backspace erases `[น้]`, so we re-emit `น` before `hous` -> `บ้านhouse`.
    use sls::core::keymap::adjust_tail_for_leading_attach;
    assert_eq!(
        adjust_tail_for_leading_attach(Some('น'), "้นี", "hous", true),
        (2, "นhous".to_string())
    );
    assert_eq!(
        adjust_tail_for_leading_attach(Some('น'), "้ำ", "hel", true),
        (1, "นhel".to_string())
    );
    // Classic Win32 text controls delete 1 code unit per Backspace -> no re-emit needed.
    assert_eq!(
        adjust_tail_for_leading_attach(Some('น'), "้นี", "hous", false),
        (3, "hous".to_string())
    );
}

#[test]
fn cli_slash_commands_and_acronyms_switch_cleanly() {
    use sls::core::engine_sm::simulate_zero_switch;

    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    // `/model` typed on Thai layout -> auto-converts TH -> EN
    let sim1 = simulate_zero_switch(&det, &cfg, "ฝทนกำส", Lang::Th);
    assert_eq!(sim1.output, "/model");
    assert_eq!(sim1.end_lang, Lang::En);

    // `/plan` typed on Thai layout -> auto-converts TH -> EN
    let sim2 = simulate_zero_switch(&det, &cfg, "ฝยสฟื", Lang::Th);
    assert_eq!(sim2.output, "/plan");
    assert_eq!(sim2.end_lang, Lang::En);

    // `cli` typed on Thai layout (`แสร`) -> auto-converts TH -> EN
    let sim3 = simulate_zero_switch(&det, &cfg, "แสร", Lang::Th);
    assert_eq!(sim3.output, "cli");
    assert_eq!(sim3.end_lang, Lang::En);

    // `cli` and `/model` typed in EN stay protected
    let sim4 = simulate_zero_switch(&det, &cfg, "cli", Lang::En);
    assert_eq!(sim4.output, "cli");
    assert_eq!(sim4.end_lang, Lang::En);

    let sim5 = simulate_zero_switch(&det, &cfg, "/model", Lang::En);
    assert_eq!(sim5.output, "/model");
    assert_eq!(sim5.end_lang, Lang::En);

    // Thai abbreviations remain protected
    let sim6 = simulate_zero_switch(&det, &cfg, "กทม", Lang::Th);
    assert_eq!(sim6.output, "กทม");
    assert_eq!(sim6.end_lang, Lang::Th);
}
