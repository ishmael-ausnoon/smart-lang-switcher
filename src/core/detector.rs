use crate::config::{AppConfig, Lang};
use crate::core::dict::Dictionary;
use crate::core::guards::{
    build_whitelist, is_valid_camelcase, should_ignore, EN_BAD_BIGRAMS, EN_BAD_INITIALS,
    TH_EN_COLLISIONS,
};
use crate::core::keymap::{convert_strokes, KeyStroke};
use crate::core::shield::Shield;
use std::collections::HashSet;

const EN_COMMON_BIGRAMS: &[&str] = &[
    "th", "he", "in", "er", "an", "re", "on", "at", "en", "nd", "ti", "es", "or", "te", "of", "ed",
    "is", "it", "al", "ar", "st", "to", "nt", "ng", "se", "ha", "as", "ou", "io", "le", "ve", "co",
    "me", "de", "hi", "ri", "ro", "ic", "ne", "ea", "ra", "ce", "li", "ch", "ll", "be", "ma", "si",
    "om", "ur", "ca", "el", "ta", "la", "ns", "di", "fo", "ho", "pe", "ec", "pr", "no", "ct", "us",
    "ac", "ot", "il", "tr", "ly", "nc", "et", "ut", "ss", "so", "rs", "un", "lo", "wa", "ge", "ie",
    "wh", "ee", "wi", "em", "ad", "ol", "rt", "po", "we", "na", "ul", "ni", "ts", "mo", "ow", "pa",
    "im", "mi", "ai", "sh", "ir", "su", "id", "os", "iv", "ia", "am", "fi", "ci", "vi", "pl", "ig",
    "tu", "ev", "ld", "ry", "mp", "fe", "bl", "ab", "gh", "ty", "op", "wo", "sa", "ay", "ex", "ke",
    "fr", "oo", "av", "ag", "if", "ap", "gr", "od", "bo", "sp", "rd", "do", "uc", "bu", "ei", "ov",
    "by", "rm", "ep", "tt", "oc", "fa", "ef", "cu", "rn", "sc", "gi", "da", "yo", "cr", "cl", "du",
    "ga", "qu", "ue", "ck", "ph", "wr", "kn", "sw", "sk", "sm", "sn", "tw", "dr", "br", "fl", "gl",
    "sl", "gu", "ru", "py", "up", "ba", "va", "za", "xe", "ox", "eq", "aw", "ew", "ib", "ob", "ub",
    "lu", "mu", "nu", "pu", "fu", "hu", "ku", "yu", "bi", "pi", "ki", "ju", "jo", "ja", "je", "go",
    "my", "sy", "cy", "dy", "ok", "ip", "pt", "ft", "lt", "gt", "wn",
];

#[inline]
fn is_th_consonant(c: char) -> bool {
    matches!(c, 'ก'..='ฮ')
}

#[inline]
fn is_th_leading_vowel(c: char) -> bool {
    matches!(c, 'เ' | 'แ' | 'โ' | 'ใ' | 'ไ')
}

#[inline]
fn is_th_upper_lower_vowel(c: char) -> bool {
    matches!(c, 'ั' | 'ิ' | 'ี' | 'ึ' | 'ื' | 'ุ' | 'ู' | '็')
}

#[inline]
fn is_th_tone_mark(c: char) -> bool {
    matches!(c, '่' | '้' | '๊' | '๋')
}

#[inline]
fn is_th_combining(c: char) -> bool {
    is_th_upper_lower_vowel(c) || is_th_tone_mark(c) || matches!(c, '์' | 'ํ' | 'ฺ')
}

#[inline]
fn is_th_special_follow_bad(c: char) -> bool {
    is_th_combining(c) || matches!(c, 'ะ' | 'า' | 'ำ' | 'ๆ' | 'ฯ')
}

#[inline]
fn is_th_rare(c: char) -> bool {
    matches!(
        c,
        'ฃ' | 'ฅ'
            | 'ฦ'
            | 'ฺ'
            | 'ํ'
            | 'ฯ'
            | 'ฌ'
            | 'ฆ'
            | 'ฏ'
            | 'ฎ'
            | 'ฐ'
            | 'ฑ'
            | 'ฒ'
            | 'ฬ'
    )
}

#[inline]
fn is_th_digit(c: char) -> bool {
    matches!(c, '๐'..='๙')
}

#[inline]
fn is_th_punct_bad(c: char) -> bool {
    matches!(
        c,
        '(' | ')'
            | '.'
            | ','
            | ';'
            | '"'
            | '\''
            | '+'
            | '-'
            | '*'
            | '/'
            | '_'
            | '='
            | '%'
            | '@'
            | '#'
            | '&'
            | '!'
            | '<'
            | '>'
            | '?'
            | '['
            | ']'
            | '{'
            | '}'
            | '|'
            | '\\'
            | '`'
            | '~'
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    None,
    Instant,
    Boundary,
    Shield,
}

#[derive(Debug, Clone)]
pub struct DetectionResult {
    pub should_switch: bool,
    pub target_lang: Option<Lang>,
    pub en_text: String,
    pub th_text: String,
    pub en_score: f32,
    pub th_score: f32,
    pub confidence: Confidence,
}

pub struct LanguageDetector {
    pub dict: Dictionary,
    pub shield: Shield,
    pub whitelist: HashSet<String>,
    pub code_guard: bool,
    pub min_chars: usize,
}

impl LanguageDetector {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            dict: Dictionary::new(),
            shield: Shield::from_parsed(config.sensitive_shield, config.parse_shield_rules()),
            whitelist: build_whitelist(&config.whitelist),
            code_guard: config.code_guard,
            min_chars: config.min_chars.max(2),
        }
    }

    pub fn reload_config(&mut self, config: &AppConfig) {
        self.shield
            .update(config.sensitive_shield, config.parse_shield_rules());
        self.whitelist = build_whitelist(&config.whitelist);
        self.code_guard = config.code_guard;
        self.min_chars = config.min_chars.max(2);
    }

    pub fn score_thai(&self, text: &str, is_partial: bool) -> (f32, bool) {
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        if n == 0 {
            return (-10.0, true);
        }

        let mut score = 0.0f32;
        let mut hard_illegal = false;

        if self.dict.contains_th(text) {
            score += 9.5;
        } else if is_partial && n >= 2 && self.dict.has_th_prefix(text) {
            score += 2.5;
        } else if n >= 4 {
            let cov = self.dict.th_subword_coverage(text);
            if cov >= 0.75 {
                score += 7.5;
            } else if cov >= 0.55 {
                score += 3.5;
            }
        }

        let first = chars[0];
        if is_th_combining(first) || matches!(first, 'ะ' | 'า' | 'ำ' | 'ๆ' | 'ฯ' | 'ๅ')
        {
            score -= 10.5;
            hard_illegal = true;
        }

        let has_th_cons = chars.iter().copied().any(is_th_consonant);
        let mut vowel_count = 0usize;
        let mut consonant_count = 0usize;

        for idx in 0..n {
            let ch = chars[idx];
            let prev = if idx > 0 { chars[idx - 1] } else { '\0' };

            if is_th_consonant(ch) {
                consonant_count += 1;
            }
            if is_th_leading_vowel(ch)
                || is_th_upper_lower_vowel(ch)
                || matches!(ch, 'ะ' | 'า' | 'ำ')
            {
                vowel_count += 1;
            }

            if is_th_punct_bad(ch) {
                if idx < n - 1 {
                    score -= 6.5;
                    hard_illegal = true;
                } else {
                    score -= 1.5;
                }
            } else if (is_th_digit(ch) && has_th_cons) || ch.is_ascii_alphabetic() {
                score -= 5.0;
                hard_illegal = true;
            } else if is_th_rare(ch) {
                score -= 2.2;
            }

            if is_th_leading_vowel(prev) && is_th_special_follow_bad(ch) {
                score -= 10.0;
                hard_illegal = true;
            }
            if is_th_tone_mark(prev) && is_th_tone_mark(ch) {
                score -= 9.5;
                hard_illegal = true;
            }
            if is_th_tone_mark(prev) && is_th_upper_lower_vowel(ch) {
                score -= 9.5;
                hard_illegal = true;
            }
            if is_th_upper_lower_vowel(prev) && is_th_upper_lower_vowel(ch) {
                score -= 9.0;
                hard_illegal = true;
            }
            if (matches!(prev, 'ะ' | 'ำ') && (is_th_combining(ch) || matches!(ch, 'ะ' | 'า' | 'ำ')))
                || (prev == 'า' && (is_th_combining(ch) || matches!(ch, 'า' | 'ำ')))
            {
                score -= 9.0;
                hard_illegal = true;
            }
            if is_th_upper_lower_vowel(prev) && matches!(ch, 'ะ' | 'ำ' | 'า') {
                score -= 8.5;
                hard_illegal = true;
            }
        }

        if !is_partial && n >= 2 {
            let last = chars[n - 1];
            if is_th_leading_vowel(last) {
                score -= 6.5;
                hard_illegal = true;
            } else if last == 'ั' {
                score -= 7.0;
                hard_illegal = true;
            } else if last == 'ื' {
                score -= 5.0;
                hard_illegal = true;
            } else if last == '็' {
                score -= 5.5;
                hard_illegal = true;
            }
        }

        if n >= 4 && vowel_count == 0 && !self.dict.contains_th(text) {
            score -= 3.5;
        } else if consonant_count >= 1 && vowel_count >= 1 && !hard_illegal {
            score += 2.0;
        }

        (score, hard_illegal)
    }

    pub fn score_english(&self, text: &str, is_partial: bool) -> (f32, bool, bool) {
        let n = text.chars().count();
        if n == 0 {
            return (-10.0, false, false);
        }

        let mut score = 0.0f32;
        let mut has_mid_anomaly = false;
        let mut is_exact = false;

        let stripped_end = text.trim_end_matches(&['.', ',', ';', ':', '!', '?', ')', ']'][..]);
        let low = text.to_ascii_lowercase();
        let stripped_low = stripped_end.to_ascii_lowercase();

        if (stripped_low.len() >= 2 && self.dict.contains_en(&stripped_low))
            || self.dict.contains_en(&low)
        {
            score += 9.5;
            is_exact = true;
        } else if is_partial && low.len() >= 3 && self.dict.has_en_prefix(&low) {
            score += 3.0;
        }

        let has_alpha = text.chars().any(|c| c.is_ascii_alphabetic());
        let chars: Vec<char> = text.chars().collect();
        for (idx, &ch) in chars.iter().enumerate() {
            if !ch.is_ascii_alphabetic() && has_alpha {
                if idx < chars.len() - 1 {
                    if ch == '\'' && idx >= 1 {
                        let tail: String = chars[idx + 1..].iter().collect();
                        let tl = tail.to_ascii_lowercase();
                        if matches!(tl.as_str(), "t" | "s" | "m" | "re" | "ve" | "ll" | "d") {
                            continue;
                        }
                    }
                    score -= 6.5;
                    has_mid_anomaly = true;
                } else if matches!(ch, '[' | ']' | '^' | '`' | '|' | '\\') {
                    score -= 4.5;
                    has_mid_anomaly = true;
                } else if matches!(ch, ';' | ',') {
                    score -= 0.5;
                } else if ch.is_ascii_digit() {
                    score -= 1.0;
                }
            }
        }

        let alpha_chars: Vec<u8> = stripped_end
            .bytes()
            .filter(|b| b.is_ascii_alphabetic())
            .map(|b| b.to_ascii_lowercase())
            .collect();

        if alpha_chars.len() == 1
            && n >= 2
            && !matches!(alpha_chars[0], b'a' | b'i')
            && text.ends_with(&[',', '.', ';', '\'', '[', ']'][..])
        {
            score -= 4.0;
        }

        if has_alpha && n >= 3 {
            let is_all_upper = chars.iter().all(|c| !c.is_alphabetic() || c.is_uppercase());
            if !is_all_upper {
                let mid_caps = chars[1..].iter().filter(|c| c.is_uppercase()).count();
                if mid_caps >= 1 && !is_exact && !is_valid_camelcase(text, &self.dict) {
                    score -= 4.5 * mid_caps as f32;
                    has_mid_anomaly = true;
                }
            }
        }

        if alpha_chars.len() >= 3 {
            let v_count = alpha_chars.iter().filter(|b| b"aeiouy".contains(b)).count();
            if v_count == 0 {
                score -= 4.5;
            } else {
                let ratio = v_count as f32 / alpha_chars.len() as f32;
                if (0.2..=0.65).contains(&ratio) {
                    score += 1.5;
                }
            }
        }

        if alpha_chars.len() >= 2 {
            let init = [alpha_chars[0], alpha_chars[1]];
            if let Ok(init_s) = std::str::from_utf8(&init) {
                if EN_BAD_INITIALS.contains(&init_s) && !is_exact {
                    score -= 3.8;
                }
            }
            let mut common_hits = 0usize;
            let mut bad_hits = 0usize;
            for w in alpha_chars.windows(2) {
                if let Ok(bg) = std::str::from_utf8(w) {
                    if EN_COMMON_BIGRAMS.contains(&bg) {
                        common_hits += 1;
                    } else if EN_BAD_BIGRAMS.contains(&bg) {
                        bad_hits += 1;
                    }
                }
            }
            if common_hits > 0 {
                score += 3.5f32.min(common_hits as f32 * 0.75);
            }
            if bad_hits > 0 {
                score -= 6.0f32.min(bad_hits as f32 * 1.8);
            }
        }

        if stripped_low.len() >= 4
            && (stripped_low.ends_with("ing")
                || stripped_low.ends_with("tion")
                || stripped_low.ends_with("ment")
                || stripped_low.ends_with("ness")
                || stripped_low.ends_with("able")
                || stripped_low.ends_with("ly")
                || stripped_low.ends_with("ed")
                || stripped_low.ends_with("er")
                || stripped_low.ends_with("es"))
        {
            score += 2.0;
        }

        (score, has_mid_anomaly, is_exact)
    }

    pub fn evaluate(
        &self,
        en_text: &str,
        th_text: &str,
        current_lang: Lang,
        is_boundary: bool,
        prev_lang_hint: Option<Lang>,
        force_min_chars: Option<usize>,
    ) -> DetectionResult {
        if should_ignore(
            en_text,
            th_text,
            &self.whitelist,
            self.code_guard,
            &self.dict,
        )
        .is_some()
        {
            return DetectionResult {
                should_switch: false,
                target_lang: None,
                en_text: en_text.to_string(),
                th_text: th_text.to_string(),
                en_score: 0.0,
                th_score: 0.0,
                confidence: Confidence::None,
            };
        }

        if current_lang == Lang::Th
            && !self.dict.contains_th(th_text)
            && self.shield.matches_unsafe_word(th_text)
        {
            return DetectionResult {
                should_switch: true,
                target_lang: Some(Lang::En),
                en_text: en_text.to_string(),
                th_text: th_text.to_string(),
                en_score: 9.0,
                th_score: -5.0,
                confidence: Confidence::Shield,
            };
        }

        let min_len = force_min_chars.unwrap_or(self.min_chars).max(2);
        if en_text.chars().count() < min_len {
            return DetectionResult {
                should_switch: false,
                target_lang: None,
                en_text: en_text.to_string(),
                th_text: th_text.to_string(),
                en_score: 0.0,
                th_score: 0.0,
                confidence: Confidence::None,
            };
        }

        let (mut en_score, en_mid_anomaly, en_exact) = self.score_english(en_text, !is_boundary);
        let (mut th_score, th_hard_illegal) = self.score_thai(th_text, !is_boundary);
        let th_exact = self.dict.contains_th(th_text);

        if prev_lang_hint == Some(Lang::Th) && !th_hard_illegal {
            th_score += 1.2;
        } else if prev_lang_hint == Some(Lang::En) && en_score > 0.0 {
            en_score += 1.2;
        }

        let en_low = en_text.to_ascii_lowercase();
        if TH_EN_COLLISIONS.contains(&en_low.as_str()) && th_exact && en_exact {
            return DetectionResult {
                should_switch: false,
                target_lang: None,
                en_text: en_text.to_string(),
                th_text: th_text.to_string(),
                en_score,
                th_score,
                confidence: Confidence::None,
            };
        }

        if current_lang == Lang::En && en_text.ends_with(',') && th_exact && !en_exact {
            th_score += 2.0;
        }

        match current_lang {
            Lang::En => {
                if th_hard_illegal && th_score < 2.0 {
                    return DetectionResult {
                        should_switch: false,
                        target_lang: None,
                        en_text: en_text.to_string(),
                        th_text: th_text.to_string(),
                        en_score,
                        th_score,
                        confidence: Confidence::None,
                    };
                }
                let diff = th_score - en_score;
                if is_boundary {
                    if th_score >= 1.5 && diff >= 4.0 && en_score <= 3.5 {
                        return DetectionResult {
                            should_switch: true,
                            target_lang: Some(Lang::Th),
                            en_text: en_text.to_string(),
                            th_text: th_text.to_string(),
                            en_score,
                            th_score,
                            confidence: Confidence::Boundary,
                        };
                    }
                } else if (en_mid_anomaly && th_score >= 1.5 && diff >= 6.0)
                    || (th_score >= 3.0 && en_score <= -3.5 && diff >= 7.5)
                    || (self.dict.contains_th(th_text)
                        && th_text.chars().count() >= 4
                        && diff >= 7.0)
                {
                    return DetectionResult {
                        should_switch: true,
                        target_lang: Some(Lang::Th),
                        en_text: en_text.to_string(),
                        th_text: th_text.to_string(),
                        en_score,
                        th_score,
                        confidence: Confidence::Instant,
                    };
                }
            }
            Lang::Th => {
                let diff = en_score - th_score;
                if is_boundary {
                    if (en_score >= 1.5 && diff >= 4.0 && th_score <= 3.5)
                        || (en_exact && !th_exact && en_text.chars().count() >= 4 && diff >= 2.0)
                    {
                        return DetectionResult {
                            should_switch: true,
                            target_lang: Some(Lang::En),
                            en_text: en_text.to_string(),
                            th_text: th_text.to_string(),
                            en_score,
                            th_score,
                            confidence: Confidence::Boundary,
                        };
                    }
                } else if (th_hard_illegal && en_score >= 2.0 && diff >= 6.5)
                    || (en_exact && !th_exact && en_text.chars().count() >= 4 && diff >= 7.0)
                {
                    return DetectionResult {
                        should_switch: true,
                        target_lang: Some(Lang::En),
                        en_text: en_text.to_string(),
                        th_text: th_text.to_string(),
                        en_score,
                        th_score,
                        confidence: Confidence::Instant,
                    };
                }
            }
        }

        DetectionResult {
            should_switch: false,
            target_lang: None,
            en_text: en_text.to_string(),
            th_text: th_text.to_string(),
            en_score,
            th_score,
            confidence: Confidence::None,
        }
    }

    pub fn evaluate_strokes(
        &self,
        strokes: &[KeyStroke],
        current_lang: Lang,
        is_boundary: bool,
        prev_lang_hint: Option<Lang>,
        force_min_chars: Option<usize>,
    ) -> DetectionResult {
        let en = convert_strokes(strokes, Lang::En);
        let th = convert_strokes(strokes, Lang::Th);
        self.evaluate(
            &en,
            &th,
            current_lang,
            is_boundary,
            prev_lang_hint,
            force_min_chars,
        )
    }
}
