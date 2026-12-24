use crate::config::{AppMode, Lang, APP_VERSION};
use crate::core::shield::Shield;

pub const GITHUB_ISSUE_NEW_URL: &str =
    "https://github.com/ishmael-ausnoon/smart-lang-switcher/issues/new";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackDraft {
    pub app: String,
    pub src_lang: Lang,
    pub target_lang: Lang,
    pub typed_text: String,
    pub wrong_output: String,
    pub mode: AppMode,
    pub version: String,
}

impl FeedbackDraft {
    pub fn empty(mode: AppMode) -> Self {
        Self {
            app: String::new(),
            src_lang: Lang::Th,
            target_lang: Lang::En,
            typed_text: String::new(),
            wrong_output: String::new(),
            mode,
            version: APP_VERSION.to_string(),
        }
    }

    pub fn from_autofix(
        shield: &Shield,
        app: &str,
        src_lang: Lang,
        old_text: &str,
        new_text: &str,
        mode: AppMode,
    ) -> Self {
        Self {
            app: sanitize_app_name(app),
            src_lang,
            target_lang: src_lang.other(),
            typed_text: mask_sensitive_text(shield, old_text),
            wrong_output: mask_sensitive_text(shield, new_text),
            mode,
            version: APP_VERSION.to_string(),
        }
    }

    pub fn direction_label(&self) -> String {
        format!(
            "{} -> {}",
            self.src_lang.as_upper(),
            self.target_lang.as_upper()
        )
    }

    pub fn preview_label(&self) -> String {
        let a: String = self.typed_text.chars().take(12).collect();
        let b: String = self.wrong_output.chars().take(12).collect();
        format!("{a} → {b}")
    }
}

/// Keep only clean executable basename characters to avoid leaking paths/args.
pub fn sanitize_app_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    trimmed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(64)
        .collect()
}

/// Mask bare Pre-Screen Shield triggers (e.g. `หี` -> `ห*`) before building any URL.
pub fn mask_sensitive_text(shield: &Shield, text: &str) -> String {
    if !shield.enabled || text.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    for rule in &shield.rules {
        if rule.trigger.chars().count() < 2 {
            continue;
        }
        let mut masked_rule = String::with_capacity(rule.trigger.len());
        for (i, ch) in rule.trigger.chars().enumerate() {
            if i == 1 {
                masked_rule.push('*');
            } else {
                masked_rule.push(ch);
            }
        }
        let mut rebuilt = String::with_capacity(out.len());
        let mut cursor = 0usize;
        while let Some(rel) = out[cursor..].find(&rule.trigger) {
            let start = cursor + rel;
            let end = start + rule.trigger.len();
            let next_ch = out[end..].chars().next();
            rebuilt.push_str(&out[cursor..start]);
            match next_ch {
                Some(c) if rule.allowed_next.contains(&c) => {
                    rebuilt.push_str(&rule.trigger);
                }
                _ => {
                    rebuilt.push_str(&masked_rule);
                }
            }
            cursor = end;
        }
        rebuilt.push_str(&out[cursor..]);
        out = rebuilt;
    }
    out
}

/// RFC 3986 percent-encoding for UTF-8 query parameter values (zero external crates).
pub fn percent_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
    out
}

/// Build a zero-network pre-filled GitHub Issue Form URL for `.github/ISSUE_TEMPLATE/wrong-word.yml`.
pub fn build_github_issue_url(draft: &FeedbackDraft) -> String {
    let title = if draft.typed_text.is_empty() {
        "[wrong-word] แจ้งคำที่สลับผิด/หลอน".to_string()
    } else {
        format!(
            "[wrong-word] {} -> {} ({})",
            draft.typed_text,
            draft.wrong_output,
            draft.direction_label()
        )
    };
    let mut params = vec![
        ("template", "wrong-word.yml".to_string()),
        ("labels", "wrong-word".to_string()),
        ("title", title),
        ("direction", draft.direction_label()),
        ("mode", draft.mode.as_str().to_string()),
        ("version", draft.version.clone()),
    ];
    if !draft.typed_text.is_empty() {
        params.push(("typed_text", draft.typed_text.clone()));
    }
    if !draft.wrong_output.is_empty() {
        params.push(("wrong_output", draft.wrong_output.clone()));
    }
    if !draft.app.is_empty() {
        params.push(("app", draft.app.clone()));
    }
    let query = params
        .into_iter()
        .map(|(k, v)| format!("{k}={}", percent_encode_query(&v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{GITHUB_ISSUE_NEW_URL}?{query}")
}

/// Build a safe `https://` Google Form URL (supports optional `{typed}`, `{output}`,
/// `{direction}`, `{mode}`, `{app}`, `{version}` placeholders for pre-filled links).
pub fn build_google_form_url(template_url: &str, draft: &FeedbackDraft) -> Option<String> {
    let trimmed = template_url.trim();
    if trimmed.is_empty() || !trimmed.starts_with("https://") {
        return None;
    }
    if !trimmed.contains('{') {
        return Some(trimmed.to_string());
    }
    let url = trimmed
        .replace("{typed}", &percent_encode_query(&draft.typed_text))
        .replace("{output}", &percent_encode_query(&draft.wrong_output))
        .replace(
            "{direction}",
            &percent_encode_query(&draft.direction_label()),
        )
        .replace("{mode}", &percent_encode_query(draft.mode.as_str()))
        .replace("{app}", &percent_encode_query(&draft.app))
        .replace("{version}", &percent_encode_query(&draft.version));
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    #[test]
    fn masks_sensitive_triggers_but_keeps_valid_thai() {
        let cfg = AppConfig::default();
        let shield = Shield::from_parsed(true, cfg.parse_shield_rules());
        assert_eq!(mask_sensitive_text(&shield, "หียำพ"), "ห*ยำพ");
        assert_eq!(mask_sensitive_text(&shield, "แสนหำ"), "แสนห*");
        assert_eq!(mask_sensitive_text(&shield, "หีบห่อ"), "หีบห่อ");
    }

    #[test]
    fn builds_prefilled_github_and_google_form_urls() {
        let cfg = AppConfig::default();
        let shield = Shield::from_parsed(true, cfg.parse_shield_rules());
        let draft = FeedbackDraft::from_autofix(
            &shield,
            "WindowsTerminal.exe",
            Lang::Th,
            "คำหารือ",
            "คำskinv",
            AppMode::ZeroSwitch,
        );
        let gh = build_github_issue_url(&draft);
        assert!(
            gh.starts_with("https://github.com/ishmael-ausnoon/smart-lang-switcher/issues/new?")
        );
        assert!(gh.contains("template=wrong-word.yml"));
        assert!(gh.contains("app=WindowsTerminal.exe"));
        assert!(gh.contains("mode=zero_switch"));
        assert!(gh.contains("direction=TH%20-%3E%20EN"));

        let gf = build_google_form_url(
            "https://docs.google.com/forms/d/e/ABC/viewform?usp=pp_url&entry.1={typed}&entry.2={output}&entry.3={app}",
            &draft,
        )
        .expect("valid https form");
        assert!(gf.contains("entry.3=WindowsTerminal.exe"));
        assert!(build_google_form_url("http://insecure.example/form", &draft).is_none());
        assert!(build_google_form_url("file:///C:/Windows/System32/cmd.exe", &draft).is_none());
        assert!(build_google_form_url("", &draft).is_none());

        let default_gf =
            build_google_form_url(&cfg.google_form_url, &draft).expect("default google form url");
        assert!(default_gf.starts_with("https://docs.google.com/forms/d/e/"));
        assert!(!default_gf.contains("{typed}"));
        assert!(default_gf.contains("WindowsTerminal.exe"));
    }
}
