use sls::config::{AppConfig, Lang, ShieldEndAction};
use sls::core::detector::LanguageDetector;
use sls::core::engine_sm::simulate_zero_switch;

#[test]
fn shield_blocks_lowercase_and_uppercase_without_screen_leak() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let cases = [
        ("หียำพ", "super"),
        ("หำสำแะ", "select"),
        ("หียยนพะ", "support"),
        ("หำพอำพ", "server"),
        ("หีิทระ", "submit"),
        ("หำืก", "send"),
        ("หีกน", "sudo"),
        ("หำฟพแ้", "search"),
        ("ฆียำพ", "Super"),
        ("ฆำสำแะ", "Select"),
        ("ฆ๊ญฎฑ", "SUPER"),
        ("ฆฎศฎฉธ", "SELECT"),
    ];

    for (raw, expected) in cases {
        let sim = simulate_zero_switch(&det, &cfg, raw, Lang::Th);
        assert!(
            !sim.leaked_sensitive,
            "sensitive trigger leaked on screen for '{expected}' -> got '{}'",
            sim.output
        );
        assert_eq!(sim.output, expected, "unexpected output for '{raw}'");
        assert_eq!(sim.end_lang, Lang::En, "expected EN after '{raw}'");
    }
}

#[test]
fn shield_allows_legitimate_thai_words() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    for thai_word in ["หีบ", "หีบห่อ", "หีบเพลง"] {
        let sim = simulate_zero_switch(&det, &cfg, thai_word, Lang::Th);
        assert!(
            !sim.leaked_sensitive,
            "valid Thai '{thai_word}' flagged as leak"
        );
        assert_eq!(sim.output, thai_word);
        assert_eq!(sim.end_lang, Lang::Th);
    }
}

#[test]
fn shield_convert_en_on_space_end() {
    let cfg = AppConfig {
        shield_action_on_end: ShieldEndAction::ConvertEn,
        ..Default::default()
    };
    let det = LanguageDetector::new(&cfg);

    let sim = simulate_zero_switch(&det, &cfg, "หี ", Lang::Th);
    assert!(!sim.leaked_sensitive);
    assert_eq!(sim.output, "su ");
    assert_eq!(sim.end_lang, Lang::En);
}
