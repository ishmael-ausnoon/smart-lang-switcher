use crate::config::Lang;

pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12;
pub const VK_PAUSE: u32 = 0x13;
pub const VK_CAPITAL: u32 = 0x14;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_C: u32 = 0x43;
pub const VK_V: u32 = 0x56;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_F8: u32 = 0x77;
pub const VK_F9: u32 = 0x78;
pub const VK_F10: u32 = 0x79;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_OEM_3: u32 = 0xC0;

/// `(vk, en_unshifted, en_shifted, th_unshifted, th_shifted)`
pub const VK_KEYMAP: &[(u32, char, char, char, char)] = &[
    (0xC0, '`', '~', '_', '%'),
    (0x31, '1', '!', 'ๅ', '+'),
    (0x32, '2', '@', '/', '๑'),
    (0x33, '3', '#', '-', '๒'),
    (0x34, '4', '$', 'ภ', '๓'),
    (0x35, '5', '%', 'ถ', '๔'),
    (0x36, '6', '^', 'ุ', 'ู'),
    (0x37, '7', '&', 'ึ', '฿'),
    (0x38, '8', '*', 'ค', '๕'),
    (0x39, '9', '(', 'ต', '๖'),
    (0x30, '0', ')', 'จ', '๗'),
    (0xBD, '-', '_', 'ข', '๘'),
    (0xBB, '=', '+', 'ช', '๙'),
    (0x51, 'q', 'Q', 'ๆ', '๐'),
    (0x57, 'w', 'W', 'ไ', '"'),
    (0x45, 'e', 'E', 'ำ', 'ฎ'),
    (0x52, 'r', 'R', 'พ', 'ฑ'),
    (0x54, 't', 'T', 'ะ', 'ธ'),
    (0x59, 'y', 'Y', 'ั', 'ํ'),
    (0x55, 'u', 'U', 'ี', '๊'),
    (0x49, 'i', 'I', 'ร', 'ณ'),
    (0x4F, 'o', 'O', 'น', 'ฯ'),
    (0x50, 'p', 'P', 'ย', 'ญ'),
    (0xDB, '[', '{', 'บ', 'ฐ'),
    (0xDD, ']', '}', 'ล', ','),
    (0xDC, '\\', '|', 'ฃ', 'ฅ'),
    (0x41, 'a', 'A', 'ฟ', 'ฤ'),
    (0x53, 's', 'S', 'ห', 'ฆ'),
    (0x44, 'd', 'D', 'ก', 'ฏ'),
    (0x46, 'f', 'F', 'ด', 'โ'),
    (0x47, 'g', 'G', 'เ', 'ฌ'),
    (0x48, 'h', 'H', '้', '็'),
    (0x4A, 'j', 'J', '่', '๋'),
    (0x4B, 'k', 'K', 'า', 'ษ'),
    (0x4C, 'l', 'L', 'ส', 'ศ'),
    (0xBA, ';', ':', 'ว', 'ซ'),
    (0xDE, '\'', '"', 'ง', '.'),
    (0x5A, 'z', 'Z', 'ผ', '('),
    (0x58, 'x', 'X', 'ป', ')'),
    (0x43, 'c', 'C', 'แ', 'ฉ'),
    (0x56, 'v', 'V', 'อ', 'ฮ'),
    (0x42, 'b', 'B', 'ิ', 'ฺ'),
    (0x4E, 'n', 'N', 'ื', '์'),
    (0x4D, 'm', 'M', 'ท', '?'),
    (0xBC, ',', '<', 'ม', 'ฒ'),
    (0xBE, '.', '>', 'ใ', 'ฬ'),
    (0xBF, '/', '?', 'ฝ', 'ฦ'),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyStroke {
    pub vk_code: u32,
    pub shift: bool,
    pub caps: bool,
}

impl KeyStroke {
    pub fn to_en(self) -> char {
        let Some(&(_, eu, es, _, _)) = lookup_vk(self.vk_code) else {
            return '\0';
        };
        if (0x41..=0x5A).contains(&self.vk_code) {
            if self.shift ^ self.caps {
                es
            } else {
                eu
            }
        } else if self.shift {
            es
        } else {
            eu
        }
    }

    pub fn to_th(self) -> char {
        let Some(&(_, _, _, tu, ts)) = lookup_vk(self.vk_code) else {
            return '\0';
        };
        if self.shift {
            ts
        } else {
            tu
        }
    }

    pub fn to_lang(self, lang: Lang) -> char {
        match lang {
            Lang::En => self.to_en(),
            Lang::Th => self.to_th(),
        }
    }
}

#[inline]
pub fn lookup_vk(vk: u32) -> Option<&'static (u32, char, char, char, char)> {
    VK_KEYMAP.iter().find(|entry| entry.0 == vk)
}

#[inline]
pub fn is_mapped_vk(vk: u32) -> bool {
    lookup_vk(vk).is_some()
}

pub fn convert_strokes(strokes: &[KeyStroke], target: Lang) -> String {
    let mut s = String::with_capacity(strokes.len() * 3);
    for &st in strokes {
        let ch = st.to_lang(target);
        if ch != '\0' {
            s.push(ch);
        }
    }
    s
}

pub fn en_char_to_th(ch: char) -> char {
    match ch {
        '%' => '๔',
        '"' => '.',
        '_' => '๘',
        '+' => '๙',
        _ => {
            for &(_, eu, es, tu, ts) in VK_KEYMAP {
                if ch == eu {
                    return tu;
                }
                if ch == es {
                    return ts;
                }
            }
            ch
        }
    }
}

pub fn th_char_to_en(ch: char) -> char {
    match ch {
        '"' => 'W',
        '(' => 'Z',
        ')' => 'X',
        ',' => '}',
        '.' => '"',
        '?' => 'M',
        '-' => '3',
        '/' => '2',
        _ => {
            for &(_, eu, es, tu, ts) in VK_KEYMAP {
                if ch == tu {
                    return eu;
                }
                if ch == ts {
                    return es;
                }
            }
            ch
        }
    }
}

pub fn convert_text_pair(text: &str, source: Lang) -> (String, String) {
    match source {
        Lang::En => (text.to_string(), text.chars().map(en_char_to_th).collect()),
        Lang::Th => (text.chars().map(th_char_to_en).collect(), text.to_string()),
    }
}

pub fn convert_selection_text(text: &str) -> (String, Lang) {
    let mut th_count = 0usize;
    let mut en_count = 0usize;
    for c in text.chars() {
        if ('\u{0E00}'..='\u{0E7F}').contains(&c) {
            th_count += 1;
        } else if c.is_ascii_alphabetic() {
            en_count += 1;
        }
    }
    if th_count > en_count {
        (text.chars().map(th_char_to_en).collect(), Lang::En)
    } else {
        (text.chars().map(en_char_to_th).collect(), Lang::Th)
    }
}

pub fn is_thai_char(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// Thai combining marks (`Extend`) and `U+0E33` SARA AM (`SpacingMark`) that
/// UAX #29 grapheme-aware editors (e.g. modern terminals / TUIs) delete together
/// with their preceding character on a single `Backspace`.
#[inline]
pub fn is_thai_grapheme_attach(c: char) -> bool {
    matches!(
        c,
        '\u{0E31}' | '\u{0E33}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}'
    )
}

/// Count how many `VK_BACK` presses are needed to erase `text`.
/// When `grapheme_aware` is `true`, Thai combining/spacing marks attach to the
/// previous visible character so we don't over-delete a preceding space or letter.
pub fn count_visible_backspaces(text: &str, grapheme_aware: bool) -> usize {
    if !grapheme_aware {
        return text.encode_utf16().count();
    }
    let mut count = 0usize;
    for ch in text.chars() {
        if count > 0 && is_thai_grapheme_attach(ch) {
            continue;
        }
        count += 1;
    }
    count
}

/// When a grapheme-aware terminal deletes a tail that starts with a Thai
/// combining/spacing mark (e.g. `house` starting with `h` -> `้` attaching to
/// the preceding `น` in `บ้าน` to form `[น้]`), that single Backspace removes
/// `prev_char` together with the mark — so we re-emit `prev_char` right before
/// `new_text` to keep the preceding word intact (`บ้านhouse`, not `บ้าhouse`).
pub fn adjust_tail_for_leading_attach(
    prev_char: Option<char>,
    vis_tail: &str,
    new_tail: &str,
    grapheme_aware: bool,
) -> (usize, String) {
    let bs = count_visible_backspaces(vis_tail, grapheme_aware);
    if grapheme_aware {
        if let (Some(prev), Some(first)) = (prev_char, vis_tail.chars().next()) {
            if is_thai_grapheme_attach(first) {
                let mut restored = String::with_capacity(prev.len_utf8() + new_tail.len());
                restored.push(prev);
                restored.push_str(new_tail);
                return (bs, restored);
            }
        }
    }
    (bs, new_tail.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymap_has_all_47_keys_and_unique_vks() {
        assert_eq!(VK_KEYMAP.len(), 47);
        let mut seen = std::collections::HashSet::new();
        for &(vk, ..) in VK_KEYMAP {
            assert!(seen.insert(vk), "duplicate VK {vk:#x}");
        }
    }

    #[test]
    fn keystroke_case_and_thai_conversion() {
        let s = KeyStroke {
            vk_code: 0x53,
            shift: false,
            caps: false,
        };
        assert_eq!(s.to_en(), 's');
        assert_eq!(s.to_th(), 'ห');

        let s_shift = KeyStroke {
            vk_code: 0x53,
            shift: true,
            caps: false,
        };
        assert_eq!(s_shift.to_en(), 'S');
        assert_eq!(s_shift.to_th(), 'ฆ');

        let s_caps = KeyStroke {
            vk_code: 0x53,
            shift: false,
            caps: true,
        };
        assert_eq!(s_caps.to_en(), 'S');
        assert_eq!(s_caps.to_th(), 'ห');
    }

    #[test]
    fn selection_detects_direction() {
        let (out, lang) = convert_selection_text("l;ylfu");
        assert_eq!(lang, Lang::Th);
        assert_eq!(out, "สวัสดี");

        let (out2, lang2) = convert_selection_text("้ำสสน");
        assert_eq!(lang2, Lang::En);
        assert_eq!(out2, "hello");
    }
}
