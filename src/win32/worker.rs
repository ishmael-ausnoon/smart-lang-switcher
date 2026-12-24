use crate::win32::clipboard;
use crate::win32::input::{
    send_ctrl_combo, send_replace_and_optional_key, send_single_vk, send_unicode_chars,
};
use crate::win32::layout::switch_os_layout;
use crate::win32::osd::OsdTone;
use sls::config::{FallbackShortcut, Lang, SwitchMethod};
use sls::core::keymap::{convert_selection_text, VK_C, VK_V};
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum WorkerTask {
    TypeText(String),
    TypeVk(u32),
    FlushTextAndVk {
        text: String,
        vk: u32,
    },
    RestoreWindowLang(Lang),
    ShieldFix {
        backspaces: usize,
        new_text: String,
        trailing_vk: Option<u32>,
    },
    FixAndSwitch {
        backspaces: usize,
        new_text: String,
        trailing_vk: Option<u32>,
        target_lang: Lang,
        return_back: bool,
        default_lang: Option<Lang>,
        old_text: String,
    },
    UndoFix {
        backspaces: usize,
        restore_text: String,
        restore_lang: Lang,
        is_shield: bool,
        from_text: String,
        to_text: String,
    },
    ManualFix {
        backspaces: usize,
        new_text: String,
        target_lang: Lang,
        old_text: String,
    },
    FixSelection,
    ReturnDefault(Lang),
    Quit,
}

#[derive(Debug, Clone)]
pub enum UiEvent {
    Osd { text: String, tone: OsdTone },
    RefreshTray,
    RestartHook,
    ReloadConfig,
    Quit,
}

pub fn run_worker_loop(
    rx: Receiver<WorkerTask>,
    shared: std::sync::Arc<std::sync::Mutex<crate::win32::hook::SharedState>>,
    notify_ui: impl Fn(UiEvent) + Send + 'static,
) {
    while let Ok(task) = rx.recv() {
        let (switch_method, fallback): (SwitchMethod, FallbackShortcut) = {
            if let Ok(st) = shared.lock() {
                (st.config.switch_method, st.config.fallback_shortcut)
            } else {
                (SwitchMethod::Auto, FallbackShortcut::Grave)
            }
        };

        match task {
            WorkerTask::Quit => break,
            WorkerTask::TypeText(text) => send_unicode_chars(&text),
            WorkerTask::TypeVk(vk) => send_single_vk(vk),
            WorkerTask::FlushTextAndVk { text, vk } => {
                send_replace_and_optional_key(0, &text, Some(vk));
            }
            WorkerTask::RestoreWindowLang(lang) => {
                switch_os_layout(lang, switch_method, fallback);
                if let Ok(mut st) = shared.lock() {
                    st.pending_lang = None;
                }
            }
            WorkerTask::ShieldFix {
                backspaces,
                new_text,
                trailing_vk,
            } => {
                send_replace_and_optional_key(backspaces, &new_text, trailing_vk);
                let _ok = switch_os_layout(Lang::En, switch_method, fallback);
                if let Ok(mut st) = shared.lock() {
                    if st.pending_lang == Some(Lang::En) {
                        st.pending_lang = None;
                    }
                }
                // Privacy-masked OSD: never display the suppressed trigger word
                notify_ui(UiEvent::Osd {
                    text: format!("Shield -> {new_text}  [EN]"),
                    tone: OsdTone::Green,
                });
            }
            WorkerTask::FixAndSwitch {
                backspaces,
                new_text,
                trailing_vk,
                target_lang,
                return_back,
                default_lang,
                old_text,
            } => {
                send_replace_and_optional_key(backspaces, &new_text, trailing_vk);
                let final_lang = if return_back {
                    default_lang.unwrap_or(target_lang)
                } else {
                    target_lang
                };
                let _ok = switch_os_layout(final_lang, switch_method, fallback);
                if let Ok(mut st) = shared.lock() {
                    if st.pending_lang == Some(final_lang) {
                        st.pending_lang = None;
                    }
                    if return_back {
                        st.auto_switched_away = false;
                    }
                }
                notify_ui(UiEvent::Osd {
                    text: format!("{old_text} -> {new_text}  [{}]", final_lang.as_upper()),
                    tone: OsdTone::Green,
                });
            }
            WorkerTask::UndoFix {
                backspaces,
                restore_text,
                restore_lang,
                is_shield,
                from_text,
                to_text,
            } => {
                send_replace_and_optional_key(backspaces, &restore_text, None);
                switch_os_layout(restore_lang, switch_method, fallback);
                if let Ok(mut st) = shared.lock() {
                    st.pending_lang = None;
                }
                let text = if is_shield {
                    format!("Undo -> [{}]", restore_lang.as_upper())
                } else {
                    format!("Undo: {from_text} -> {to_text}")
                };
                notify_ui(UiEvent::Osd {
                    text,
                    tone: OsdTone::Amber,
                });
            }
            WorkerTask::ManualFix {
                backspaces,
                new_text,
                target_lang,
                old_text,
            } => {
                send_replace_and_optional_key(backspaces, &new_text, None);
                switch_os_layout(target_lang, switch_method, fallback);
                if let Ok(mut st) = shared.lock() {
                    st.pending_lang = None;
                }
                notify_ui(UiEvent::Osd {
                    text: format!("{old_text} -> {new_text}  [{}]", target_lang.as_upper()),
                    tone: OsdTone::Info,
                });
            }
            WorkerTask::FixSelection => {
                let old_clip = clipboard::read_text();
                let seq_before = clipboard::sequence_number();
                send_ctrl_combo(VK_C);
                thread::sleep(Duration::from_millis(80));
                if clipboard::sequence_number() != seq_before {
                    if let Some(selected) = clipboard::read_text() {
                        if !selected.trim().is_empty() {
                            let (converted, target_lang) = convert_selection_text(&selected);
                            if clipboard::write_text(&converted) {
                                send_ctrl_combo(VK_V);
                                thread::sleep(Duration::from_millis(90));
                                switch_os_layout(target_lang, switch_method, fallback);
                                if let Some(prev) = old_clip {
                                    clipboard::write_text(&prev);
                                }
                                notify_ui(UiEvent::Osd {
                                    text: format!("Selection -> [{}]", target_lang.as_upper()),
                                    tone: OsdTone::Info,
                                });
                            }
                        }
                    }
                }
            }
            WorkerTask::ReturnDefault(lang) => {
                switch_os_layout(lang, switch_method, fallback);
                notify_ui(UiEvent::Osd {
                    text: format!("Return [{}]", lang.as_upper()),
                    tone: OsdTone::Info,
                });
            }
        }
    }
}
