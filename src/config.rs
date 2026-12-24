use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "Smart Lang Switcher";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_AUTHOR: &str = "นายอิสมาแอล อุสนุน";
pub const APP_ORG: &str = "";
pub const DEFAULT_GOOGLE_FORM_URL: &str = "https://docs.google.com/forms/d/e/1FAIpQLSdWpTqaywfO3Yms_OQbomMkl18t_r4FHJ12ZC7uplrHEHiMSg/viewform?usp=pp_url&entry.160225905={typed}&entry.1044858706={output}&entry.316953522={direction}&entry.1565135456={mode}&entry.160460422={app}&entry.2056581557={version}";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppMode {
    ZeroSwitch,
    EnDefault,
    ThDefault,
    Manual,
}

impl AppMode {
    pub fn as_str(self) -> &'static str {
        match self {
            AppMode::ZeroSwitch => "zero_switch",
            AppMode::EnDefault => "en_default",
            AppMode::ThDefault => "th_default",
            AppMode::Manual => "manual",
        }
    }

    pub fn display_th(self) -> &'static str {
        match self {
            AppMode::ZeroSwitch => "Zero-Switch (สลับสองทางอัตโนมัติ)",
            AppMode::EnDefault => "EN เป็นหลัก",
            AppMode::ThDefault => "TH เป็นหลัก",
            AppMode::Manual => "Manual (เฉพาะปุ่มลัด)",
        }
    }

    pub fn default_lang(self) -> Option<Lang> {
        match self {
            AppMode::EnDefault => Some(Lang::En),
            AppMode::ThDefault => Some(Lang::Th),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleMode {
    ZeroSwitch,
    EnDefault,
    ThDefault,
    Manual,
    Ignore,
}

impl RuleMode {
    pub fn app_mode(self) -> Option<AppMode> {
        match self {
            RuleMode::ZeroSwitch => Some(AppMode::ZeroSwitch),
            RuleMode::EnDefault => Some(AppMode::EnDefault),
            RuleMode::ThDefault => Some(AppMode::ThDefault),
            RuleMode::Manual => Some(AppMode::Manual),
            RuleMode::Ignore => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    En,
    Th,
}

impl Lang {
    pub fn other(self) -> Self {
        match self {
            Lang::En => Lang::Th,
            Lang::Th => Lang::En,
        }
    }

    pub fn as_upper(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Th => "TH",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShieldEndAction {
    ConvertEn,
    FlushTh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsdMode {
    Caret,
    BottomRight,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitchMethod {
    Auto,
    Grave,
    AltShift,
    WinSpace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackShortcut {
    None,
    Grave,
    AltShift,
    WinSpace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub mode: AppMode,
    pub sensitive_shield: bool,
    pub shield_action_on_end: ShieldEndAction,
    pub shield_idle_ms: u64,
    pub midword_autofix: bool,
    pub retro_fix_prev: bool,
    pub per_window_memory: bool,
    pub pause_on_fullscreen: bool,
    pub barcode_guard: bool,
    pub code_guard: bool,
    pub password_field_guard: bool,
    pub allow_in_terminals: bool,
    pub osd_mode: OsdMode,
    pub enable_shift_backspace: bool,
    pub enable_shift_capslock: bool,
    pub hotkey: String,
    pub google_form_url: String,
    pub min_chars: usize,
    pub word_idle_ms: u64,
    pub return_on_enter: bool,
    pub return_on_space: bool,
    pub return_on_idle: bool,
    pub return_idle_sec: f64,
    pub return_only_if_auto: bool,
    pub switch_method: SwitchMethod,
    pub fallback_shortcut: FallbackShortcut,
    pub shield_rules: Vec<String>,
    pub whitelist: Vec<String>,
    pub per_app_rules: HashMap<String, RuleMode>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut per_app_rules = HashMap::new();
        for exe in [
            "cmd.exe",
            "powershell.exe",
            "pwsh.exe",
            "windowsterminal.exe",
            "wt.exe",
            "bash.exe",
            "mintty.exe",
            "keepass.exe",
            "1password.exe",
            "bitwarden.exe",
            "enpass.exe",
            "dashlane.exe",
            "valorant.exe",
            "valorant-win64-shipping.exe",
            "cs2.exe",
            "dota2.exe",
            "leagueoflegends.exe",
        ] {
            per_app_rules.insert(exe.to_string(), RuleMode::Ignore);
        }
        per_app_rules.insert("code.exe".to_string(), RuleMode::EnDefault);
        per_app_rules.insert("pycharm64.exe".to_string(), RuleMode::EnDefault);

        Self {
            mode: AppMode::ZeroSwitch,
            sensitive_shield: true,
            shield_action_on_end: ShieldEndAction::ConvertEn,
            shield_idle_ms: 1200,
            midword_autofix: true,
            retro_fix_prev: true,
            per_window_memory: true,
            pause_on_fullscreen: true,
            barcode_guard: true,
            code_guard: true,
            password_field_guard: true,
            allow_in_terminals: false,
            osd_mode: OsdMode::Caret,
            enable_shift_backspace: true,
            enable_shift_capslock: true,
            hotkey: "F9".to_string(),
            google_form_url: DEFAULT_GOOGLE_FORM_URL.to_string(),
            min_chars: 3,
            word_idle_ms: 550,
            return_on_enter: true,
            return_on_space: false,
            return_on_idle: true,
            return_idle_sec: 3.0,
            return_only_if_auto: true,
            switch_method: SwitchMethod::Auto,
            fallback_shortcut: FallbackShortcut::Grave,
            shield_rules: default_shield_rule_lines(),
            whitelist: Vec::new(),
            per_app_rules,
        }
    }
}

pub const TERMINAL_EXES: &[&str] = &[
    "windowsterminal.exe",
    "wt.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "bash.exe",
    "mintty.exe",
];

pub fn is_terminal_exe(exe: &str) -> bool {
    TERMINAL_EXES.iter().any(|t| t.eq_ignore_ascii_case(exe))
}

pub fn default_shield_rule_lines() -> Vec<String> {
    vec![
        "หี=บ".to_string(),
        "หำ=".to_string(),
        "ฆี=บ".to_string(),
        "ฆำ=".to_string(),
        "ฆ๊=".to_string(),
        "ฆฎ=".to_string(),
    ]
}

impl AppConfig {
    pub fn parse_shield_rules(&self) -> Vec<(String, HashSet<char>)> {
        let mut out = Vec::new();
        for raw in &self.shield_rules {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((word, allowed_str)) = line.split_once('=') {
                let word = word.trim();
                if word.chars().count() < 2 {
                    continue;
                }
                let allowed: HashSet<char> = allowed_str
                    .split(',')
                    .filter_map(|s| {
                        let t = s.trim();
                        if t.chars().count() == 1 {
                            t.chars().next()
                        } else {
                            None
                        }
                    })
                    .collect();
                out.push((word.to_string(), allowed));
            }
        }
        out
    }

    pub fn effective_rule_for_app(&self, exe_lower: &str) -> Option<RuleMode> {
        if let Some(rule) = self.per_app_rules.get(exe_lower) {
            return Some(*rule);
        }
        // Fallback case-insensitive lookup if user wrote uppercase in config.toml
        self.per_app_rules
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(exe_lower))
            .map(|(_, v)| *v)
    }

    pub fn effective_mode_for_app(&self, exe_lower: &str) -> Option<AppMode> {
        match self.effective_rule_for_app(exe_lower) {
            Some(RuleMode::Ignore) => {
                if self.allow_in_terminals && is_terminal_exe(exe_lower) {
                    Some(self.mode)
                } else {
                    None
                }
            }
            Some(rule) => rule.app_mode(),
            None => Some(self.mode),
        }
    }

    pub fn load_or_create() -> (Self, PathBuf) {
        let dir = config_dir();
        let _ = ensure_user_dir(&dir);
        let path = dir.join("config.toml");
        if path.exists() {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str::<AppConfig>(&text) {
                    return (cfg, path);
                }
            }
        }
        let cfg = AppConfig::default();
        let _ = cfg.save_to(&path);
        (cfg, path)
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let header = format!(
            "# {APP_NAME} v{APP_VERSION} — Configuration\n# ผู้พัฒนา: {APP_AUTHOR} ({APP_ORG})\n\n"
        );
        let body = toml::to_string_pretty(self).unwrap_or_default();
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, format!("{header}{body}"))?;
        let _ = fs::rename(&tmp, path).or_else(|_| {
            fs::write(path, format!("{header}{body}"))?;
            let _ = fs::remove_file(&tmp);
            Ok::<(), std::io::Error>(())
        });
        Ok(())
    }

    pub fn save(&self) -> std::io::Result<PathBuf> {
        let dir = config_dir();
        let path = dir.join("config.toml");
        self.save_to(&path)?;
        Ok(path)
    }
}

pub fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata).join("SmartLangSwitcher");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".smart_lang_switcher");
        }
    }
    PathBuf::from(".smart_lang_switcher")
}

pub fn ensure_user_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, header) in [
        ("user_th.txt", "# เพิ่มคำไทยส่วนตัว บรรทัดละ 1 คำ\n"),
        ("user_en.txt", "# เพิ่มคำอังกฤษส่วนตัว บรรทัดละ 1 คำ\n"),
    ] {
        let p = dir.join(name);
        if !p.exists() {
            let _ = fs::write(p, header);
        }
    }
    Ok(())
}

#[allow(dead_code)]
pub fn load_extra_words(dir: &Path, filename: &str, lowercase: bool) -> Vec<String> {
    let p = dir.join(filename);
    let Ok(raw) = fs::read_to_string(p) else {
        return Vec::new();
    };
    raw.lines()
        .map(|l| l.trim().trim_start_matches('\u{feff}'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            if lowercase {
                l.to_ascii_lowercase()
            } else {
                l.to_string()
            }
        })
        .filter(|w| {
            let c = w.chars().count();
            (2..=32).contains(&c)
        })
        .collect()
}
