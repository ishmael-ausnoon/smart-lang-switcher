use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct ShieldRule {
    pub trigger: String,
    pub allowed_next: HashSet<char>,
}

#[derive(Debug, Clone)]
pub struct Shield {
    pub enabled: bool,
    pub rules: Vec<ShieldRule>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShieldDecision {
    None,
    /// Suppress the last typed character (hold it in RAM, never draw it on screen).
    HoldLastChar,
    /// Next char is allowed Thai continuation; release held chars + new char together.
    ReleaseThai,
    /// Next char is NOT allowed Thai; delete visible prefix and convert entire buffer to EN.
    ConvertEn,
}

impl Shield {
    pub fn from_parsed(enabled: bool, parsed: Vec<(String, HashSet<char>)>) -> Self {
        let rules = parsed
            .into_iter()
            .map(|(trigger, allowed_next)| ShieldRule {
                trigger,
                allowed_next,
            })
            .collect();
        Self { enabled, rules }
    }

    pub fn update(&mut self, enabled: bool, parsed: Vec<(String, HashSet<char>)>) {
        self.enabled = enabled;
        self.rules = parsed
            .into_iter()
            .map(|(trigger, allowed_next)| ShieldRule {
                trigger,
                allowed_next,
            })
            .collect();
    }

    #[inline]
    pub fn allowed_for(&self, th_text: &str) -> Option<&HashSet<char>> {
        if !self.enabled {
            return None;
        }
        self.rules
            .iter()
            .find(|r| r.trigger == th_text)
            .map(|r| &r.allowed_next)
    }

    /// Evaluate a full Thai word (for boundary evaluation / benchmark fallback).
    pub fn matches_unsafe_word(&self, th_text: &str) -> bool {
        if !self.enabled {
            return false;
        }
        for rule in &self.rules {
            if let Some(rest) = th_text.strip_prefix(&rule.trigger) {
                if let Some(next_ch) = rest.chars().next() {
                    if !rule.allowed_next.contains(&next_ch) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Check whether a simulated screen string leaked any bare trigger word.
    pub fn has_leaked_trigger(&self, screen_text: &str) -> bool {
        if !self.enabled {
            return false;
        }
        for rule in &self.rules {
            let mut search = screen_text;
            while let Some(idx) = search.find(&rule.trigger) {
                let after = &search[idx + rule.trigger.len()..];
                match after.chars().next() {
                    Some(c) if rule.allowed_next.contains(&c) => {
                        search = after;
                    }
                    _ => return true,
                }
            }
        }
        false
    }

    pub fn decide_on_char(&self, held_count: usize, prev_th: &str, new_ch: char) -> ShieldDecision {
        if !self.enabled {
            return ShieldDecision::None;
        }
        if held_count > 0 {
            if let Some(allowed) = self.allowed_for(prev_th) {
                if allowed.contains(&new_ch) {
                    return ShieldDecision::ReleaseThai;
                }
            }
            return ShieldDecision::ConvertEn;
        }
        let mut combined = String::with_capacity(prev_th.len() + new_ch.len_utf8());
        combined.push_str(prev_th);
        combined.push(new_ch);
        if self.allowed_for(&combined).is_some() {
            ShieldDecision::HoldLastChar
        } else {
            ShieldDecision::None
        }
    }
}
