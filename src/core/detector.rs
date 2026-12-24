use crate::config::{AppConfig, Lang};
use crate::core::dict::Dictionary;
use crate::core::guards::{
    build_whitelist, is_slash_command, is_valid_camelcase, should_ignore_for_lang, EN_BAD_BIGRAMS,
    EN_BAD_INITIALS, TH_EN_COLLISIONS,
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

#[derive(Debug, Clone)]
pub struct TailSwitch {
    pub target_lang: Lang,
    pub tail_chars: usize,
    pub old_tail: String,
    pub new_tail: String,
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
        // Allow CLI slash commands typed on Thai layout (e.g. `ฝทนกำส` -> `/model`,
        // `ฝยสฟื` -> `/plan`) to auto-switch TH -> EN!
        if current_lang == Lang::Th
            && !self.dict.contains_th(th_text)
            && is_slash_command(en_text, &self.dict)
        {
            return DetectionResult {
                should_switch: true,
                target_lang: Some(Lang::En),
                en_text: en_text.to_string(),
                th_text: th_text.to_string(),
                en_score: 10.0,
                th_score: -5.0,
                confidence: if is_boundary {
                    Confidence::Boundary
                } else {
                    Confidence::Instant
                },
            };
        }

        if should_ignore_for_lang(
            en_text,
            th_text,
            current_lang,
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
                    // Wait when typing a strict prefix of an EN whitelist command/acronym
                    // (e.g. `mkd` -> `mkdir`, `rmd` -> `rmdir`, `gre` -> `grep`).
                    if en_text.len() >= 3
                        && en_text.bytes().all(|b| b.is_ascii_alphabetic())
                        && self.whitelist.iter().any(|w| {
                            w.len() > en_low.len() && w.is_ascii() && w.starts_with(en_low.as_str())
                        })
                    {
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
                    // Wait when typing a single-quoted EN string literal like `'col'`, `'id'`,
                    // as long as the Thai rendering isn't a real Thai word/prefix (e.g. `'ko` = `งาน`).
                    if let Some(after_q) = en_text.strip_prefix('\'') {
                        let inner = after_q
                            .trim_end_matches(&['\'', ',', ';', ')', ']'][..])
                            .to_ascii_lowercase();
                        if inner.len() >= 2
                            && inner
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                            && !self.dict.contains_th(th_text)
                            && !self.dict.has_th_prefix(th_text)
                            && (self.dict.contains_en(&inner) || self.dict.has_en_prefix(&inner))
                        {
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
                    }
                    // Do not turn array-indexing syntax like `result[0]` into Thai while still being typed.
                    if let Some((base, rest)) = en_text.split_once('[') {
                        if !base.is_empty()
                            && !rest.contains(']')
                            && self.dict.contains_en(&base.to_ascii_lowercase())
                            && rest.bytes().all(|b| {
                                b.is_ascii_alphanumeric() || b == b'_' || b == b':' || b == b'.'
                            })
                        {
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
                    }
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
                } else if !self.dict.has_th_prefix(th_text)
                    && !self.matches_th_phrase(th_text, true)
                    && ((th_hard_illegal && en_score >= 2.0 && diff >= 6.5)
                        || (en_exact && !th_exact && en_text.chars().count() >= 4 && diff >= 7.0)
                        || (en_exact
                            && !th_exact
                            && en_text.chars().count() >= 4
                            && diff >= 3.0
                            && self.shield.enabled
                            && self
                                .shield
                                .rules
                                .iter()
                                .any(|r| th_text.ends_with(&r.trigger))))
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

    /// Check whether `th_text` can be segmented into known Thai words of length >= 2
    /// (`allow_trailing_prefix == true` also allows the final segment to be a valid Thai prefix).
    fn matches_th_phrase(&self, th_text: &str, allow_trailing_prefix: bool) -> bool {
        let chars: Vec<char> = th_text.chars().collect();
        let n = chars.len();
        if n < 2 {
            return false;
        }
        let mut dp = vec![false; n + 1];
        dp[0] = true;
        let max_len = self.dict.max_th_chars;
        let mut tmp = String::with_capacity(64);
        for i in 0..n {
            if !dp[i] {
                continue;
            }
            if allow_trailing_prefix && i > 0 {
                tmp.clear();
                for &c in &chars[i..n] {
                    tmp.push(c);
                }
                if (self.dict.contains_th(&tmp) && self.shield.allowed_for(&tmp).is_none())
                    || (self.shield.allowed_for(&tmp).is_none() && self.dict.has_th_prefix(&tmp))
                {
                    return true;
                }
            }
            let limit = max_len.min(n - i);
            tmp.clear();
            for j in 1..=limit {
                tmp.push(chars[i + j - 1]);
                if j >= 2 && self.dict.contains_th(&tmp) && self.shield.allowed_for(&tmp).is_none()
                {
                    dp[i + j] = true;
                }
            }
        }
        dp[n]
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

    /// Detect a language switch appended directly to the end of a word with no space,
    /// e.g. `ทดสอบภาษาไทยะำหะำืเสรห้` (`ทดสอบภาษาไทย` + `testenglish`)
    /// or `hellol;ylfu` (`hello` + `สวัสดี`).
    pub fn detect_tail_switch(
        &self,
        en_text: &str,
        th_text: &str,
        current_lang: Lang,
        is_boundary: bool,
    ) -> Option<TailSwitch> {
        if should_ignore_for_lang(
            en_text,
            th_text,
            current_lang,
            &self.whitelist,
            self.code_guard,
            &self.dict,
        )
        .is_some()
        {
            return None;
        }

        let en_chars: Vec<char> = en_text.chars().collect();
        let th_chars: Vec<char> = th_text.chars().collect();
        let n = en_chars.len();
        if n != th_chars.len() || n < 6 {
            return None;
        }

        match current_lang {
            Lang::Th => {
                let en_low = en_text.to_ascii_lowercase();
                if self.dict.contains_th(th_text)
                    || (!is_boundary && self.dict.has_th_prefix(th_text))
                    || self.matches_th_phrase(th_text, !is_boundary)
                    || (en_text.bytes().all(|b| b.is_ascii_alphabetic())
                        && (self.dict.contains_en(&en_low)
                            || (!is_boundary && self.dict.has_en_prefix(&en_low))))
                {
                    return None;
                }
                let mut best: Option<(f32, usize, TailSwitch)> = None;
                let max_split = n.saturating_sub(4);
                for split in 2..=max_split {
                    let tail_len = n - split;
                    if tail_len > 14 {
                        continue;
                    }
                    // Never slice in the middle of the Thai vowel sequence `าะ` (สระเอาะ)
                    // or between a Thai combining mark/tone mark and its following vowel (`ว่|า`).
                    if (th_chars[split - 1] == 'า' && th_chars[split] == 'ะ')
                        || (is_th_combining(th_chars[split - 1])
                            && matches!(th_chars[split], 'า' | 'ะ' | 'ำ'))
                    {
                        continue;
                    }
                    let tail_en: String = en_chars[split..].iter().collect();
                    let tail_th: String = th_chars[split..].iter().collect();
                    // Never slice when the tail itself is still a valid Thai word prefix.
                    if !is_boundary && self.dict.has_th_prefix(&tail_th) {
                        continue;
                    }
                    // Never slice strictly inside a known Thai dictionary word in an unspaced phrase
                    // (e.g. `แนะนำ` + `หรือ` must not split `แนะนำ` into `แน` + `ะนำห` -> `toes`).
                    let spans_thai_word = (split.saturating_sub(8)..split).any(|start| {
                        let end_limit = n.min(start + self.dict.max_th_chars);
                        for end in (split + 1)..=end_limit {
                            if end - start < 3 {
                                continue;
                            }
                            let span: String = th_chars[start..end].iter().collect();
                            if self.dict.contains_th(&span) {
                                return true;
                            }
                            if end == n && !is_boundary && self.dict.has_th_prefix(&span) {
                                return true;
                            }
                        }
                        false
                    });
                    if spans_thai_word {
                        continue;
                    }
                    let prefix_th: String = th_chars[..split].iter().collect();
                    let (ps, p_bad) = self.score_thai(&prefix_th, false);
                    if p_bad || ps < 1.5 {
                        continue;
                    }
                    // Only switch TH->EN mid-phrase for clean alphabetic English words
                    // (never for shifted/punctuation accidents like `าร์ว` -> `kiN;`).
                    let tail_is_clean_alpha = tail_en.bytes().all(|b| b.is_ascii_alphabetic())
                        && (tail_en.bytes().all(|b| b.is_ascii_lowercase())
                            || tail_en.bytes().all(|b| b.is_ascii_uppercase()));
                    if !tail_is_clean_alpha {
                        continue;
                    }
                    if should_ignore_for_lang(
                        &tail_en,
                        &tail_th,
                        current_lang,
                        &self.whitelist,
                        self.code_guard,
                        &self.dict,
                    )
                    .is_some()
                    {
                        continue;
                    }
                    let (th_s, th_bad) = self.score_thai(&tail_th, !is_boundary);
                    let (en_s, en_mid_bad, en_exact) = self.score_english(&tail_en, !is_boundary);
                    if en_mid_bad {
                        continue;
                    }
                    let diff = en_s - th_s;
                    let matched_exact = en_exact
                        && tail_len >= 4
                        && !self.dict.contains_th(&tail_th)
                        && diff >= 6.0;
                    let matched_illegal =
                        th_bad && en_exact && tail_len >= 4 && en_s >= 7.0 && diff >= 14.0;
                    if matched_illegal || matched_exact {
                        let score_key = diff + if en_exact { 4.0 } else { 0.0 };
                        let better = match &best {
                            None => true,
                            Some((bs, bsplit, _)) => {
                                score_key > *bs + 0.01
                                    || ((score_key - *bs).abs() <= 0.01 && split > *bsplit)
                            }
                        };
                        if better {
                            best = Some((
                                score_key,
                                split,
                                TailSwitch {
                                    target_lang: Lang::En,
                                    tail_chars: tail_len,
                                    old_tail: tail_th,
                                    new_tail: tail_en,
                                    confidence: if is_boundary {
                                        Confidence::Boundary
                                    } else {
                                        Confidence::Instant
                                    },
                                },
                            ));
                        }
                    }
                }
                if let Some((_, mut best_split, _)) = best {
                    // Never slice off the leading consonant of a shifted/lowercase English word
                    // (e.g. `ทดสอบภาษาไทย` + `หำสำ` -> `select`, not `หelect`).
                    while best_split > 2 {
                        let ext_en: String = en_chars[best_split - 1..].iter().collect();
                        let ext_th: String = th_chars[best_split - 1..].iter().collect();
                        let ext_low = ext_en.to_ascii_lowercase();
                        let shorter_prefix: String = th_chars[..best_split - 1].iter().collect();
                        let (sps, sp_bad) = self.score_thai(&shorter_prefix, false);
                        let ext_is_shield = self.shield.matches_unsafe_word(&ext_th);
                        let ext_is_en =
                            self.dict.contains_en(&ext_low) || self.dict.has_en_prefix(&ext_low);
                        if !sp_bad && sps >= 1.5 && (ext_is_en || ext_is_shield) {
                            best_split -= 1;
                        } else {
                            break;
                        }
                    }
                    let tail_en: String = en_chars[best_split..].iter().collect();
                    let tail_th: String = th_chars[best_split..].iter().collect();
                    return Some(TailSwitch {
                        target_lang: Lang::En,
                        tail_chars: n - best_split,
                        old_tail: tail_th,
                        new_tail: tail_en,
                        confidence: if is_boundary {
                            Confidence::Boundary
                        } else {
                            Confidence::Instant
                        },
                    });
                }
                None
            }
            Lang::En => {
                if self.dict.contains_en(&en_text.to_ascii_lowercase()) {
                    return None;
                }
                let mut best: Option<(f32, usize, TailSwitch)> = None;
                let max_split = n.saturating_sub(4);
                for split in 2..=max_split {
                    let tail_len = n - split;
                    if tail_len > 16 {
                        continue;
                    }
                    let prefix_en: String = en_chars[..split].iter().collect();
                    let prefix_low = prefix_en.to_ascii_lowercase();
                    let prefix_ok = self.dict.contains_en(&prefix_low)
                        || (prefix_low.len() >= 6
                            && self.dict.en_subword_coverage(&prefix_low) >= 0.85);
                    if !prefix_ok {
                        continue;
                    }
                    let tail_en: String = en_chars[split..].iter().collect();
                    let tail_th: String = th_chars[split..].iter().collect();
                    if !self.dict.contains_th(&tail_th) {
                        continue;
                    }
                    let (th_s, th_bad) = self.score_thai(&tail_th, !is_boundary);
                    if th_bad {
                        continue;
                    }
                    let (en_s, _, _) = self.score_english(&tail_en, !is_boundary);
                    let diff = th_s - en_s;
                    if en_s <= -1.0 && diff >= 8.0 {
                        let better = match &best {
                            None => true,
                            Some((bs, bsplit, _)) => {
                                diff > *bs + 0.01 || ((diff - *bs).abs() <= 0.01 && split > *bsplit)
                            }
                        };
                        if better {
                            best = Some((
                                diff,
                                split,
                                TailSwitch {
                                    target_lang: Lang::Th,
                                    tail_chars: tail_len,
                                    old_tail: tail_en,
                                    new_tail: tail_th,
                                    confidence: if is_boundary {
                                        Confidence::Boundary
                                    } else {
                                        Confidence::Instant
                                    },
                                },
                            ));
                        }
                    }
                }
                best.map(|(_, _, ts)| ts)
            }
        }
    }
}
