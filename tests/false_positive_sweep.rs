use sls::config::{AppConfig, Lang};
use sls::core::detector::LanguageDetector;
use sls::core::keymap::convert_text_pair;

#[test]
fn false_positive_sweep_thai_and_english_dictionaries() {
    let cfg = AppConfig::default();
    let det = LanguageDetector::new(&cfg);

    let mut th_total = 0usize;
    let mut th_fp = Vec::new();
    det.dict.base_th().for_each_word(|word| {
        th_total += 1;
        let (en_t, th_t) = convert_text_pair(word, Lang::Th);
        let res = det.evaluate(&en_t, &th_t, Lang::Th, true, None, None);
        if res.should_switch {
            th_fp.push(format!(
                "{word} -> {} (EN:{:+.1} TH:{:+.1})",
                res.en_text, res.en_score, res.th_score
            ));
        } else if det
            .detect_tail_switch(&en_t, &th_t, Lang::Th, false)
            .is_some()
        {
            th_fp.push(format!("[tail] {word}"));
        }
    });

    let mut en_total = 0usize;
    let mut en_fp = Vec::new();
    det.dict.base_en().for_each_word(|word| {
        en_total += 1;
        let (en_t, th_t) = convert_text_pair(word, Lang::En);
        let res = det.evaluate(&en_t, &th_t, Lang::En, true, None, None);
        if res.should_switch {
            en_fp.push(format!(
                "{word} -> {} (EN:{:+.1} TH:{:+.1})",
                res.th_text, res.en_score, res.th_score
            ));
        } else if det
            .detect_tail_switch(&en_t, &th_t, Lang::En, false)
            .is_some()
        {
            en_fp.push(format!("[tail] {word}"));
        }
    });

    println!(
        "TH sweep: {th_total} words, false positives: {}",
        th_fp.len()
    );
    println!(
        "EN sweep: {en_total} words, false positives: {}",
        en_fp.len()
    );
    assert!(
        th_fp.is_empty(),
        "Thai false positives ({}): {:?}",
        th_fp.len(),
        &th_fp[..th_fp.len().min(20)]
    );
    assert!(
        en_fp.is_empty(),
        "English false positives ({}): {:?}",
        en_fp.len(),
        &en_fp[..en_fp.len().min(20)]
    );
}
