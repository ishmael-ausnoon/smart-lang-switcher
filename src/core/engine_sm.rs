use crate::config::{AppConfig, Lang, ShieldEndAction};
use crate::core::detector::{Confidence, LanguageDetector};
use crate::core::keymap::convert_text_pair;
use crate::core::shield::ShieldDecision;

#[derive(Debug, Clone)]
pub struct SimResult {
    pub output: String,
    pub end_lang: Lang,
    pub events: Vec<String>,
    pub leaked_sensitive: bool,
}

#[derive(Debug, Clone)]
struct SimWord {
    en: String,
    th: String,
    lang: Lang,
    sep: char,
}

pub fn simulate_zero_switch(
    detector: &LanguageDetector,
    config: &AppConfig,
    raw_typed: &str,
    start_lang: Lang,
) -> SimResult {
    let mut curr_lang = start_lang;
    let mut buf_en = String::new();
    let mut buf_th = String::new();
    let mut output = String::new();
    let mut events = Vec::new();
    let mut prev_lang_hint: Option<Lang> = None;
    let mut history: Vec<SimWord> = Vec::new();
    let mut shield_held = 0usize;
    let mut leaked_sensitive = false;

    for (idx, raw_ch) in raw_typed.chars().enumerate() {
        if raw_ch == ' ' {
            if shield_held > 0 {
                match config.shield_action_on_end {
                    ShieldEndAction::ConvertEn => {
                        let vis_len = buf_en.chars().count().saturating_sub(shield_held);
                        pop_chars(&mut output, vis_len);
                        output.push_str(&buf_en);
                        output.push(' ');
                        events.push(format!(
                            "[ตัวที่ {} / Shield + Space] แปลงคำเสี่ยง -> '{}' [EN] (ไม่เคยแสดงบนจอ!)",
                            idx + 1,
                            buf_en
                        ));
                        curr_lang = Lang::En;
                        prev_lang_hint = Some(Lang::En);
                        history.push(SimWord {
                            en: buf_en.clone(),
                            th: buf_th.clone(),
                            lang: Lang::En,
                            sep: ' ',
                        });
                    }
                    ShieldEndAction::FlushTh => {
                        let tail = tail_chars(&buf_th, shield_held);
                        output.push_str(tail);
                        output.push(' ');
                        history.push(SimWord {
                            en: buf_en.clone(),
                            th: buf_th.clone(),
                            lang: Lang::Th,
                            sep: ' ',
                        });
                    }
                }
                shield_held = 0;
                buf_en.clear();
                buf_th.clear();
                continue;
            }

            if !buf_en.is_empty() {
                let res =
                    detector.evaluate(&buf_en, &buf_th, curr_lang, true, prev_lang_hint, None);
                if res.should_switch {
                    let target = res.target_lang.unwrap_or(curr_lang.other());
                    let old_txt = if curr_lang == Lang::En {
                        &buf_en
                    } else {
                        &buf_th
                    };
                    let new_txt = if target == Lang::Th { &buf_th } else { &buf_en };
                    if !old_txt.is_empty() && output.ends_with(old_txt) {
                        pop_chars(&mut output, old_txt.chars().count());
                        output.push_str(new_txt);
                    }
                    output.push(' ');
                    if res.confidence == Confidence::Shield {
                        events.push(format!(
                            "[ตัวที่ {} / Shield] แปลงคำเสี่ยง -> '{}' [EN]",
                            idx + 1,
                            new_txt
                        ));
                    } else {
                        events.push(format!(
                            "[ตัวที่ {} / Space] แก้จบคำ {}->{}: '{}' -> '{}'",
                            idx + 1,
                            curr_lang.as_upper(),
                            target.as_upper(),
                            old_txt,
                            new_txt
                        ));
                    }
                    curr_lang = target;
                    prev_lang_hint = Some(curr_lang);
                    history.push(SimWord {
                        en: buf_en.clone(),
                        th: buf_th.clone(),
                        lang: curr_lang,
                        sep: ' ',
                    });
                } else if let Some(ts) =
                    detector.detect_tail_switch(&buf_en, &buf_th, curr_lang, true)
                {
                    if output.ends_with(&ts.old_tail) {
                        pop_chars(&mut output, ts.tail_chars);
                        output.push_str(&ts.new_tail);
                    }
                    output.push(' ');
                    events.push(format!(
                        "[ตัวที่ {} / Space ต่อท้าย] สลับลื่นไหล {}->{}: '{}' -> '{}'",
                        idx + 1,
                        curr_lang.as_upper(),
                        ts.target_lang.as_upper(),
                        ts.old_tail,
                        ts.new_tail
                    ));
                    curr_lang = ts.target_lang;
                    prev_lang_hint = Some(curr_lang);
                    history.push(SimWord {
                        en: buf_en.clone(),
                        th: buf_th.clone(),
                        lang: curr_lang,
                        sep: ' ',
                    });
                } else {
                    output.push(' ');
                    history.push(SimWord {
                        en: buf_en.clone(),
                        th: buf_th.clone(),
                        lang: curr_lang,
                        sep: ' ',
                    });
                    let (_, _, ee) = detector.score_english(&buf_en, false);
                    let (ts, ti) = detector.score_thai(&buf_th, false);
                    if curr_lang == Lang::En && ee {
                        prev_lang_hint = Some(Lang::En);
                    } else if curr_lang == Lang::Th && ts >= 5.0 && !ti {
                        prev_lang_hint = Some(Lang::Th);
                    }
                }
                buf_en.clear();
                buf_th.clear();
            } else {
                output.push(' ');
            }
            continue;
        }

        let char_src = if ('\u{0E00}'..='\u{0E7F}').contains(&raw_ch) {
            Lang::Th
        } else if start_lang == Lang::Th
            && (raw_ch.is_ascii_alphabetic() || matches!(raw_ch, '[' | ']' | ';'))
        {
            Lang::En
        } else {
            start_lang
        };
        let (en_c, th_c) = convert_text_pair(&raw_ch.to_string(), char_src);
        let en_ch = en_c.chars().next().unwrap_or(raw_ch);
        let th_ch = th_c.chars().next().unwrap_or(raw_ch);

        if curr_lang == Lang::Th && config.sensitive_shield {
            match detector.shield.decide_on_char(shield_held, &buf_th, th_ch) {
                ShieldDecision::ReleaseThai => {
                    buf_en.push(en_ch);
                    buf_th.push(th_ch);
                    let rel = tail_chars(&buf_th, shield_held + 1);
                    output.push_str(rel);
                    shield_held = 0;
                    events.push(format!(
                        "[ตัวที่ {} / Shield ปล่อยผ่าน] ต่อคำไทยถูกต้อง '{}' -> แสดงบนจอทันที!",
                        idx + 1,
                        buf_th
                    ));
                    continue;
                }
                ShieldDecision::ConvertEn => {
                    let vis_len = buf_en.chars().count().saturating_sub(shield_held);
                    buf_en.push(en_ch);
                    buf_th.push(th_ch);
                    pop_chars(&mut output, vis_len);
                    output.push_str(&buf_en);
                    events.push(format!(
                        "[ตัวที่ {} / Shield -> EN] ลบส่วนที่เห็น -> พิมพ์ '{}' (คำเสี่ยงไม่เคยขึ้นจอ!)",
                        idx + 1,
                        buf_en
                    ));
                    shield_held = 0;
                    curr_lang = Lang::En;
                    prev_lang_hint = Some(Lang::En);
                    continue;
                }
                ShieldDecision::HoldLastChar => {
                    buf_en.push(en_ch);
                    buf_th.push(th_ch);
                    shield_held = 1;
                    events.push(format!(
                        "[ตัวที่ {} / Shield กักไว้ใน RAM] กักตัวที่ {} ไว้ก่อนขึ้นจอ",
                        idx + 1,
                        idx + 1
                    ));
                    continue;
                }
                ShieldDecision::None => {}
            }
        }

        buf_en.push(en_ch);
        buf_th.push(th_ch);
        if curr_lang == Lang::En {
            output.push(en_ch);
        } else {
            output.push(th_ch);
        }

        if config.midword_autofix {
            let res = detector.evaluate(&buf_en, &buf_th, curr_lang, false, prev_lang_hint, None);
            if res.should_switch {
                let target = res.target_lang.unwrap_or(curr_lang.other());
                let old_txt = if curr_lang == Lang::En {
                    &buf_en
                } else {
                    &buf_th
                };
                let new_txt = if target == Lang::Th { &buf_th } else { &buf_en };
                if !old_txt.is_empty() && output.ends_with(old_txt) {
                    pop_chars(&mut output, old_txt.chars().count());
                    output.push_str(new_txt);
                }

                if config.retro_fix_prev {
                    if let Some(prev) = history.last_mut() {
                        if prev.lang == curr_lang && prev.en.chars().count() <= 3 && prev.sep == ' '
                        {
                            let pr = detector.evaluate(
                                &prev.en,
                                &prev.th,
                                curr_lang,
                                true,
                                None,
                                Some(2),
                            );
                            if pr.should_switch && pr.target_lang == Some(target) {
                                let prev_old = if curr_lang == Lang::En {
                                    prev.en.as_str()
                                } else {
                                    prev.th.as_str()
                                };
                                let prev_new = if target == Lang::Th {
                                    prev.th.as_str()
                                } else {
                                    prev.en.as_str()
                                };
                                let tail = format!("{prev_old} {new_txt}");
                                if output.ends_with(&tail) {
                                    pop_chars(&mut output, tail.chars().count());
                                    output.push_str(prev_new);
                                    output.push(' ');
                                    output.push_str(new_txt);
                                    prev.lang = target;
                                    events.push(format!(
                                        "[ตัวที่ {} / Retro-Fix] ย้อนแก้คำสั้น '{}' -> '{}'!",
                                        idx + 1,
                                        prev_old,
                                        prev_new
                                    ));
                                }
                            }
                        }
                    }
                }

                events.push(format!(
                    "[ตัวที่ {} / กลางคำ] สลับลื่นไหล {}->{}: '{}' -> '{}'",
                    idx + 1,
                    curr_lang.as_upper(),
                    target.as_upper(),
                    old_txt,
                    new_txt
                ));
                curr_lang = target;
                prev_lang_hint = Some(curr_lang);
            } else if let Some(ts) = detector.detect_tail_switch(&buf_en, &buf_th, curr_lang, false)
            {
                if output.ends_with(&ts.old_tail) {
                    pop_chars(&mut output, ts.tail_chars);
                    output.push_str(&ts.new_tail);
                }
                events.push(format!(
                    "[ตัวที่ {} / ต่อท้ายคำ] สลับลื่นไหล {}->{}: '{}' -> '{}'",
                    idx + 1,
                    curr_lang.as_upper(),
                    ts.target_lang.as_upper(),
                    ts.old_tail,
                    ts.new_tail
                ));
                curr_lang = ts.target_lang;
                prev_lang_hint = Some(curr_lang);
                buf_en = tail_chars(&buf_en, ts.tail_chars).to_string();
                buf_th = tail_chars(&buf_th, ts.tail_chars).to_string();
            }
        }

        if detector.shield.has_leaked_trigger(&output) {
            leaked_sensitive = true;
        }
    }

    if shield_held > 0 {
        match config.shield_action_on_end {
            ShieldEndAction::ConvertEn => {
                let vis_len = buf_en.chars().count().saturating_sub(shield_held);
                pop_chars(&mut output, vis_len);
                output.push_str(&buf_en);
                events.push(format!(
                    "[หยุดพิมพ์ / Shield -> EN] แปลงคำเสี่ยง -> '{}' [EN] (ไม่เคยแสดงบนจอ!)",
                    buf_en
                ));
                curr_lang = Lang::En;
            }
            ShieldEndAction::FlushTh => {
                let tail = tail_chars(&buf_th, shield_held);
                output.push_str(tail);
                events.push("[หยุดพิมพ์ / Shield] ปล่อยตัวอักษรไทยที่กักไว้".to_string());
            }
        }
    } else if !buf_en.is_empty() {
        let res = detector.evaluate(&buf_en, &buf_th, curr_lang, true, prev_lang_hint, None);
        if res.should_switch {
            let target = res.target_lang.unwrap_or(curr_lang.other());
            let old_txt = if curr_lang == Lang::En {
                &buf_en
            } else {
                &buf_th
            };
            let new_txt = if target == Lang::Th { &buf_th } else { &buf_en };
            if !old_txt.is_empty() && output.ends_with(old_txt) {
                pop_chars(&mut output, old_txt.chars().count());
                output.push_str(new_txt);
            }
            events.push(format!(
                "[หยุดพิมพ์] แก้คำสุดท้าย {}->{}: '{}' -> '{}'",
                curr_lang.as_upper(),
                target.as_upper(),
                old_txt,
                new_txt
            ));
            curr_lang = target;
        }
    }

    if events.is_empty() {
        events.push("ไม่มีการสลับภาษา (ข้อความเดิมถูกต้องหรืออยู่ในข้อยกเว้น)".to_string());
    }

    SimResult {
        output,
        end_lang: curr_lang,
        events,
        leaked_sensitive,
    }
}

fn pop_chars(s: &mut String, count: usize) {
    for _ in 0..count {
        s.pop();
    }
}

fn tail_chars(s: &str, count: usize) -> &str {
    let total = s.chars().count();
    if count >= total {
        return s;
    }
    let skip = total - count;
    let byte_idx = s.char_indices().nth(skip).map(|(i, _)| i).unwrap_or(0);
    &s[byte_idx..]
}
