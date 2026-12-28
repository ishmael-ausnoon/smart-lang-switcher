use crate::win32::context::ContextCache;
use crate::win32::input::MAGIC_EXTRA_INFO;
use crate::win32::layout::{cancel_pending_layout, request_layout};
use crate::win32::worker::{UiEvent, WorkerTask};
use sls::config::{is_terminal_exe, AppConfig, AppMode, Lang, ShieldEndAction};
use sls::core::detector::{Confidence, LanguageDetector};
use sls::core::feedback::FeedbackDraft;
use sls::core::guards::BurstGuard;
use sls::core::keymap::{
    adjust_tail_for_leading_attach, convert_strokes, count_visible_backspaces, is_mapped_vk,
    KeyStroke, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F10,
    VK_F8, VK_F9, VK_HOME, VK_LEFT, VK_LSHIFT, VK_LWIN, VK_MENU, VK_NEXT, VK_OEM_3, VK_PAUSE,
    VK_PRIOR, VK_RETURN, VK_RIGHT, VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use sls::core::shield::ShieldDecision;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_APP, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_SYSKEYDOWN,
};

const WM_UI_EVENT: u32 = WM_APP + 2;

pub struct WordRecord {
    pub raw_en: String,
    pub raw_th: String,
    pub current_text: String,
    pub current_lang: Lang,
    pub trailing_sep: &'static str,
    pub was_auto_fixed: bool,
}

pub struct UndoRecord {
    pub app: String,
    pub src_lang: Lang,
    pub old_text: String,
    pub new_text: String,
    pub trailing_sep: &'static str,
    pub is_shield: bool,
    pub extra_strokes: Vec<KeyStroke>,
}

pub struct SharedState {
    pub enabled: bool,
    pub config: AppConfig,
    pub detector: LanguageDetector,
    pub context_cache: ContextCache,

    pub strokes: Vec<KeyStroke>,
    pub shield_held_count: usize,
    pub buffer_id: u64,
    pub buffer_lang: Option<Lang>,
    pub word_history: Vec<WordRecord>,
    pub manual_fix_depth: usize,
    pub last_autofix: Option<UndoRecord>,
    pub last_feedback: Option<FeedbackDraft>,
    pub session_undo_blacklist: HashSet<(String, Lang, String)>,

    pub window_lang_mem: HashMap<isize, Lang>,
    pub prev_lang_hint: Option<Lang>,
    pub last_hwnd: isize,
    pub start_instant: Instant,
    pub last_key_ms: u64,
    pub last_activity_ms: u64,
    pub auto_switched_away: bool,
    pub pending_lang: Option<Lang>,
    pub pending_until_ms: u64,
    pub grave_is_toggle: bool,
    pub host_hwnd: isize,
    pub burst_guard: BurstGuard,

    pub task_tx: Option<SyncSender<WorkerTask>>,
    pub ui_tx: Option<SyncSender<UiEvent>>,
}

impl SharedState {
    pub fn new(config: AppConfig, detector: LanguageDetector) -> Self {
        Self {
            enabled: true,
            config,
            detector,
            context_cache: ContextCache::default(),
            strokes: Vec::with_capacity(48),
            shield_held_count: 0,
            buffer_id: 0,
            buffer_lang: None,
            word_history: Vec::with_capacity(8),
            manual_fix_depth: 0,
            last_autofix: None,
            last_feedback: None,
            session_undo_blacklist: HashSet::new(),
            window_lang_mem: HashMap::new(),
            prev_lang_hint: None,
            last_hwnd: 0,
            start_instant: Instant::now(),
            last_key_ms: 0,
            last_activity_ms: 0,
            auto_switched_away: false,
            pending_lang: None,
            pending_until_ms: 0,
            grave_is_toggle: crate::win32::layout::is_grave_toggle_key(),
            host_hwnd: 0,
            burst_guard: BurstGuard::default(),
            task_tx: None,
            ui_tx: None,
        }
    }

    #[inline]
    pub fn now_ms(&self) -> u64 {
        self.start_instant.elapsed().as_millis() as u64
    }

    #[inline]
    pub fn reset_buffer(&mut self) {
        self.strokes.clear();
        self.shield_held_count = 0;
        self.buffer_lang = None;
        self.buffer_id = self.buffer_id.wrapping_add(1);
    }

    /// Carry over the last `tail_len` converted keystrokes after a mid-word/tail switch
    /// so the next word transition (e.g. `ทดสอบ` + `ะำหะ` + `mflv[`) sees the full
    /// preceding word instead of a broken fragment like `tmflv[`.
    #[inline]
    pub fn carry_buffer(&mut self, tail_len: usize, new_lang: Lang) {
        let start = self.strokes.len().saturating_sub(tail_len);
        let kept: Vec<KeyStroke> = self.strokes[start..].to_vec();
        self.strokes.clear();
        self.strokes.extend(kept);
        self.shield_held_count = 0;
        self.buffer_lang = Some(new_lang);
        self.buffer_id = self.buffer_id.wrapping_add(1);
    }

    #[inline]
    pub fn reset_sentence(&mut self) {
        self.reset_buffer();
        self.word_history.clear();
        self.manual_fix_depth = 0;
        self.last_autofix = None;
        self.prev_lang_hint = None;
    }

    #[inline]
    fn record_autofix(&mut self, rec: UndoRecord) {
        self.last_feedback = Some(FeedbackDraft::from_autofix(
            &self.detector.shield,
            &rec.app,
            rec.src_lang,
            &rec.old_text,
            &rec.new_text,
            self.config.mode,
        ));
        self.last_autofix = Some(rec);
    }

    #[inline]
    fn send_task(&self, task: WorkerTask) {
        if let Some(tx) = &self.task_tx {
            let _ = tx.try_send(task);
        }
    }

    #[inline]
    fn send_ui(&self, evt: UiEvent) {
        if let Some(tx) = &self.ui_tx {
            let _ = tx.try_send(evt);
        }
        if self.host_hwnd != 0 {
            unsafe {
                PostMessageW(self.host_hwnd as HWND, WM_UI_EVENT, 0, 0);
            }
        }
    }

    #[inline]
    fn should_monitor_lang(&self, mode: AppMode, lang: Lang) -> bool {
        match mode {
            AppMode::Manual => false,
            AppMode::EnDefault => lang == Lang::En,
            AppMode::ThDefault => lang == Lang::Th,
            AppMode::ZeroSwitch => true,
        }
    }

    #[inline]
    fn should_shield_th(&self, mode: AppMode, lang: Lang) -> bool {
        self.config.sensitive_shield && lang == Lang::Th && mode != AppMode::Manual
    }

    #[inline]
    fn is_hotkey_match(&self, vk: u32) -> bool {
        match self.config.hotkey.as_str() {
            "F8" => vk == VK_F8,
            "F9" => vk == VK_F9,
            "F10" => vk == VK_F10,
            "Pause" => vk == VK_PAUSE,
            "Ctrl+Alt+Space" if vk == VK_SPACE => unsafe {
                (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0
                    && (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0
            },
            _ => vk == VK_F9,
        }
    }

    fn push_history(&mut self, rec: WordRecord) {
        if self.word_history.len() >= 8 {
            self.word_history.remove(0);
        }
        self.word_history.push(rec);
    }

    fn handle_shift_backspace(&mut self, exe_name: &str) -> bool {
        let now = self.now_ms();
        if let Some(u) = self.last_autofix.take() {
            let extra_len = u.extra_strokes.len();
            let extra_restore = convert_strokes(&u.extra_strokes, u.src_lang);
            let backspaces = u.new_text.chars().count() + u.trailing_sep.len() + extra_len;
            let restore_text = format!("{}{}{}", u.old_text, u.trailing_sep, extra_restore);
            self.session_undo_blacklist.insert((
                u.app,
                u.src_lang,
                u.old_text.to_ascii_lowercase(),
            ));
            self.reset_buffer();
            self.word_history.clear();
            self.pending_lang = Some(u.src_lang);
            self.pending_until_ms = now + 240;
            request_layout(u.src_lang);
            self.prev_lang_hint = Some(u.src_lang);
            self.send_task(WorkerTask::UndoFix {
                backspaces,
                restore_text,
                restore_lang: u.src_lang,
                is_shield: u.is_shield,
                from_text: u.new_text,
                to_text: u.old_text,
            });
            return true;
        }

        if let Some(src_lang) = self.buffer_lang {
            if !self.strokes.is_empty() {
                let target_lang = src_lang.other();
                let raw_en = convert_strokes(&self.strokes, Lang::En);
                let raw_th = convert_strokes(&self.strokes, Lang::Th);
                let old_txt = if src_lang == Lang::En {
                    raw_en.clone()
                } else {
                    raw_th.clone()
                };
                let new_txt = if target_lang == Lang::Th {
                    raw_th.clone()
                } else {
                    raw_en.clone()
                };
                let visible_len = self.strokes.len().saturating_sub(self.shield_held_count);
                self.push_history(WordRecord {
                    raw_en,
                    raw_th,
                    current_text: new_txt.clone(),
                    current_lang: target_lang,
                    trailing_sep: "",
                    was_auto_fixed: false,
                });
                self.manual_fix_depth = 1;
                self.reset_buffer();
                self.pending_lang = Some(target_lang);
                self.pending_until_ms = now + 240;
                request_layout(target_lang);
                self.prev_lang_hint = Some(target_lang);
                self.send_task(WorkerTask::ManualFix {
                    backspaces: visible_len,
                    new_text: new_txt,
                    target_lang,
                    old_text: old_txt,
                });
                return true;
            }
        }

        let _ = exe_name;
        if !self.word_history.is_empty() && self.manual_fix_depth < self.word_history.len() {
            self.manual_fix_depth += 1;
            let idx = self.word_history.len() - self.manual_fix_depth;
            let old_txt = self.word_history[idx].current_text.clone();
            let new_lang = self.word_history[idx].current_lang.other();
            let new_txt = if new_lang == Lang::Th {
                self.word_history[idx].raw_th.clone()
            } else {
                self.word_history[idx].raw_en.clone()
            };
            let backspaces: usize = self.word_history[idx..]
                .iter()
                .map(|r| r.current_text.chars().count() + r.trailing_sep.len())
                .sum();
            self.word_history[idx].current_text = new_txt;
            self.word_history[idx].current_lang = new_lang;
            let mut rebuild = String::new();
            for r in &self.word_history[idx..] {
                rebuild.push_str(&r.current_text);
                rebuild.push_str(r.trailing_sep);
            }
            self.pending_lang = Some(new_lang);
            self.pending_until_ms = now + 240;
            request_layout(new_lang);
            self.prev_lang_hint = Some(new_lang);
            self.send_task(WorkerTask::ManualFix {
                backspaces,
                new_text: rebuild,
                target_lang: new_lang,
                old_text: old_txt,
            });
            return true;
        }

        false
    }
}

static HOOK_STATE: OnceLock<Arc<Mutex<SharedState>>> = OnceLock::new();

pub fn init_hook_state(shared: Arc<Mutex<SharedState>>) {
    let _ = HOOK_STATE.set(shared);
}

pub unsafe extern "system" fn keyboard_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code < 0 {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }
    let Some(shared) = HOOK_STATE.get() else {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    };

    let kb = &*(l_param as *const KBDLLHOOKSTRUCT);
    let vk = kb.vkCode;
    let is_injected = (kb.flags & LLKHF_INJECTED) != 0 || kb.dwExtraInfo == MAGIC_EXTRA_INFO;
    let msg = w_param as u32;

    if is_injected || (msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN) {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    if matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_SHIFT) {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    let Ok(mut st) = shared.try_lock() else {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    };

    if st.is_hotkey_match(vk) {
        st.enabled = !st.enabled;
        st.reset_sentence();
        st.pending_lang = None;
        st.auto_switched_away = false;
        cancel_pending_layout();
        st.send_ui(UiEvent::RefreshTray);
        return 1;
    }

    if !st.enabled {
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    let ctrl = (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
    let alt = (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0;
    let win = (GetAsyncKeyState(VK_LWIN as i32) as u16 & 0x8000) != 0
        || (GetAsyncKeyState(VK_RWIN as i32) as u16 & 0x8000) != 0;
    // Always query live hardware shift state so a dropped KEYUP during layout switch
    // can never leave Shift stuck ON.
    let shift_eff = (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0
        || (GetAsyncKeyState(VK_LSHIFT as i32) as u16 & 0x8000) != 0
        || (GetAsyncKeyState(VK_RSHIFT as i32) as u16 & 0x8000) != 0;

    // Never swallow or pollute buffers on user-initiated language switch keys!
    let is_grave_switch =
        st.grave_is_toggle && vk == VK_OEM_3 && !shift_eff && !ctrl && !alt && !win;
    let is_combo_switch = ((alt || ctrl) && shift_eff) || (win && vk == VK_SPACE);
    if is_grave_switch || is_combo_switch {
        st.reset_sentence();
        st.pending_lang = None;
        st.auto_switched_away = false;
        st.burst_guard = BurstGuard::default();
        cancel_pending_layout();
        let hwnd = st.last_hwnd;
        if hwnd != 0 {
            st.window_lang_mem.remove(&hwnd);
        }
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    if ctrl || alt || win {
        st.reset_sentence();
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    let fg = st.context_cache.query();
    let Some(mode) = st.config.effective_mode_for_app(&fg.exe_name) else {
        st.reset_sentence();
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    };
    if (st.config.pause_on_fullscreen && fg.is_fullscreen)
        || (st.config.password_field_guard && fg.is_password)
    {
        st.reset_sentence();
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    if st.config.enable_shift_capslock && vk == VK_CAPITAL && shift_eff {
        st.reset_sentence();
        st.send_task(WorkerTask::FixSelection);
        return 1;
    }

    if st.config.enable_shift_backspace
        && vk == VK_BACK
        && shift_eff
        && st.handle_shift_backspace(&fg.exe_name)
    {
        return 1;
    }

    let now = st.now_ms();
    if is_mapped_vk(vk) {
        let last_key = st.last_key_ms;
        let bg_enabled = st.config.barcode_guard;
        st.burst_guard.record_key(bg_enabled, now, last_key);
    }

    if fg.hwnd != st.last_hwnd {
        st.reset_sentence();
        cancel_pending_layout();
        st.last_hwnd = fg.hwnd;
        if st.config.per_window_memory && mode == AppMode::ZeroSwitch {
            if let (Some(&mem_lang), Some(cur_lang)) = (st.window_lang_mem.get(&fg.hwnd), fg.lang) {
                if mem_lang != cur_lang {
                    st.pending_lang = Some(mem_lang);
                    st.pending_until_ms = now + 240;
                    request_layout(mem_lang);
                    st.send_task(WorkerTask::RestoreWindowLang(mem_lang));
                }
            }
        }
    } else if fg.hwnd != 0 && st.pending_lang.is_none() {
        if let Some(cur_lang) = fg.lang {
            st.window_lang_mem.insert(fg.hwnd, cur_lang);
        }
    }

    if let Some(pend) = st.pending_lang {
        if fg.lang == Some(pend) || now > st.pending_until_ms {
            st.pending_lang = None;
        }
    }

    let default_lang = mode.default_lang();
    if let Some(def_l) = default_lang {
        if fg.lang == Some(def_l) && st.pending_lang.is_none() {
            st.auto_switched_away = false;
        }
    }

    // Queue keystrokes while OS is actively switching layout — AND keep tracking
    // them in `st.strokes` so back-to-back words in the opposite language
    // (e.g. `บ้าน` immediately followed by `house` or `house` followed by `[hko`)
    // are never forced blindly into the wrong language!
    if let Some(pend) = st.pending_lang {
        if fg.lang != Some(pend) {
            if is_mapped_vk(vk) {
                let caps_on = (GetKeyState(VK_CAPITAL as i32) & 1) != 0;
                let stroke = KeyStroke {
                    vk_code: vk,
                    shift: shift_eff,
                    caps: caps_on,
                };
                st.last_key_ms = now;
                st.last_activity_ms = now;

                if st.buffer_lang != Some(pend) {
                    st.reset_buffer();
                    st.buffer_lang = Some(pend);
                }
                if st.strokes.len() >= 48 {
                    st.reset_buffer();
                    st.buffer_lang = Some(pend);
                }
                st.strokes.push(stroke);
                st.buffer_id = st.buffer_id.wrapping_add(1);

                // Check whether the user already pivoted back to the opposite language
                if st.config.midword_autofix && st.strokes.len() >= 3 {
                    let en_raw = convert_strokes(&st.strokes, Lang::En);
                    let th_raw = convert_strokes(&st.strokes, Lang::Th);
                    let res = st
                        .detector
                        .evaluate_strokes(&st.strokes, pend, false, None, None);
                    let old_raw = if pend == Lang::En {
                        en_raw.clone()
                    } else {
                        th_raw.clone()
                    };
                    if res.should_switch {
                        let target_lang = res.target_lang.unwrap_or(pend.other());
                        let grapheme_bs = is_terminal_exe(&fg.exe_name);
                        let vis_len = st.strokes.len().saturating_sub(1);
                        let vis_text = convert_strokes(&st.strokes[..vis_len], pend);
                        let backspaces = count_visible_backspaces(&vis_text, grapheme_bs);
                        let new_text = if target_lang == Lang::Th {
                            res.th_text.clone()
                        } else {
                            res.en_text.clone()
                        };
                        let keep_len = st.strokes.len();
                        st.carry_buffer(keep_len, target_lang);
                        st.pending_lang = Some(target_lang);
                        st.pending_until_ms = now + 240;
                        request_layout(target_lang);
                        st.prev_lang_hint = Some(target_lang);
                        if fg.hwnd != 0 {
                            st.window_lang_mem.insert(fg.hwnd, target_lang);
                        }
                        st.record_autofix(UndoRecord {
                            app: fg.exe_name.clone(),
                            src_lang: pend,
                            old_text: old_raw.clone(),
                            new_text: new_text.clone(),
                            trailing_sep: "",
                            is_shield: res.confidence == Confidence::Shield,
                            extra_strokes: Vec::new(),
                        });
                        st.send_task(WorkerTask::FixAndSwitch {
                            backspaces,
                            new_text,
                            trailing_vk: None,
                            target_lang,
                            return_back: false,
                            default_lang,
                            old_text: old_raw,
                        });
                        return 1;
                    } else if let Some(ts) = st
                        .detector
                        .detect_tail_switch(&en_raw, &th_raw, pend, false)
                    {
                        let target_lang = ts.target_lang;
                        let grapheme_bs = is_terminal_exe(&fg.exe_name);
                        let tail_start = st.strokes.len().saturating_sub(ts.tail_chars);
                        let vis_end = st.strokes.len().saturating_sub(1);
                        let vis_tail = if tail_start < vis_end {
                            convert_strokes(&st.strokes[tail_start..vis_end], pend)
                        } else {
                            String::new()
                        };
                        let prev_ch = if tail_start > 0 {
                            Some(st.strokes[tail_start - 1].to_lang(pend))
                        } else {
                            None
                        };
                        let (backspaces, replace_text) = adjust_tail_for_leading_attach(
                            prev_ch,
                            &vis_tail,
                            &ts.new_tail,
                            grapheme_bs,
                        );
                        st.carry_buffer(ts.tail_chars, target_lang);
                        st.pending_lang = Some(target_lang);
                        st.pending_until_ms = now + 240;
                        request_layout(target_lang);
                        st.prev_lang_hint = Some(target_lang);
                        if fg.hwnd != 0 {
                            st.window_lang_mem.insert(fg.hwnd, target_lang);
                        }
                        st.record_autofix(UndoRecord {
                            app: fg.exe_name.clone(),
                            src_lang: pend,
                            old_text: ts.old_tail.clone(),
                            new_text: ts.new_tail.clone(),
                            trailing_sep: "",
                            is_shield: false,
                            extra_strokes: Vec::new(),
                        });
                        st.send_task(WorkerTask::FixAndSwitch {
                            backspaces,
                            new_text: replace_text,
                            trailing_vk: None,
                            target_lang,
                            return_back: false,
                            default_lang,
                            old_text: ts.old_tail,
                        });
                        return 1;
                    }
                }

                let ch = stroke.to_lang(pend);
                if let Some(u) = st.last_autofix.as_mut() {
                    u.extra_strokes.push(stroke);
                }
                if ch != '\0' {
                    st.send_task(WorkerTask::TypeText(ch.to_string()));
                }
                return 1;
            } else if matches!(vk, VK_SPACE | VK_RETURN | VK_BACK) {
                if vk == VK_RETURN {
                    st.reset_sentence();
                } else if vk == VK_SPACE {
                    st.reset_buffer();
                    st.last_autofix = None;
                } else if vk == VK_BACK && !st.strokes.is_empty() {
                    st.strokes.pop();
                    st.buffer_id = st.buffer_id.wrapping_add(1);
                }
                st.last_activity_ms = now;
                st.send_task(WorkerTask::TypeVk(vk));
                return 1;
            }
        }
    }

    // Backspace: pop from RAM shield first so held char is never touched on screen
    if vk == VK_BACK {
        st.last_key_ms = now;
        st.last_activity_ms = now;
        st.manual_fix_depth = 0;
        if st.shield_held_count > 0 && !st.strokes.is_empty() {
            st.strokes.pop();
            st.shield_held_count -= 1;
            st.buffer_id = st.buffer_id.wrapping_add(1);
            return 1;
        }
        if !st.strokes.is_empty() {
            st.strokes.pop();
            st.buffer_id = st.buffer_id.wrapping_add(1);
        } else {
            st.word_history.clear();
            st.last_autofix = None;
        }
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    if matches!(
        vk,
        VK_LEFT
            | VK_RIGHT
            | VK_UP
            | VK_DOWN
            | VK_HOME
            | VK_END
            | VK_DELETE
            | VK_PRIOR
            | VK_NEXT
            | VK_TAB
            | VK_ESCAPE
    ) {
        st.reset_sentence();
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    // Space / Enter boundary handling
    if vk == VK_SPACE || vk == VK_RETURN {
        st.last_activity_ms = now;
        st.manual_fix_depth = 0;

        if st.shield_held_count > 0 && !st.strokes.is_empty() {
            match st.config.shield_action_on_end {
                ShieldEndAction::ConvertEn => {
                    let en_text = convert_strokes(&st.strokes, Lang::En);
                    let th_raw = convert_strokes(&st.strokes, Lang::Th);
                    let vis_len = st.strokes.len().saturating_sub(st.shield_held_count);
                    st.reset_buffer();
                    st.pending_lang = Some(Lang::En);
                    st.pending_until_ms = now + 240;
                    request_layout(Lang::En);
                    st.prev_lang_hint = if vk == VK_SPACE { Some(Lang::En) } else { None };
                    if fg.hwnd != 0 {
                        st.window_lang_mem.insert(fg.hwnd, Lang::En);
                    }
                    if vk == VK_SPACE {
                        st.record_autofix(UndoRecord {
                            app: fg.exe_name.clone(),
                            src_lang: Lang::Th,
                            old_text: th_raw,
                            new_text: en_text.clone(),
                            trailing_sep: " ",
                            is_shield: true,
                            extra_strokes: Vec::new(),
                        });
                    }
                    st.send_task(WorkerTask::ShieldFix {
                        backspaces: vis_len,
                        new_text: en_text,
                        trailing_vk: Some(vk),
                    });
                    return 1;
                }
                ShieldEndAction::FlushTh => {
                    let start = st.strokes.len().saturating_sub(st.shield_held_count);
                    let held_txt = convert_strokes(&st.strokes[start..], Lang::Th);
                    st.reset_buffer();
                    st.send_task(WorkerTask::FlushTextAndVk { text: held_txt, vk });
                    return 1;
                }
            }
        }

        if let Some(lang) = fg.lang {
            if !st.burst_guard.is_suppressed(now)
                && !st.strokes.is_empty()
                && st.buffer_lang == Some(lang)
                && st.should_monitor_lang(mode, lang)
            {
                let en_raw = convert_strokes(&st.strokes, Lang::En);
                let th_raw = convert_strokes(&st.strokes, Lang::Th);
                let mut old_raw = if lang == Lang::En {
                    en_raw.clone()
                } else {
                    th_raw.clone()
                };
                let bl_key = (fg.exe_name.clone(), lang, old_raw.to_ascii_lowercase());
                if !st.session_undo_blacklist.contains(&bl_key) {
                    let res = st.detector.evaluate_strokes(
                        &st.strokes,
                        lang,
                        true,
                        st.prev_lang_hint,
                        None,
                    );
                    if res.should_switch {
                        let target_lang = res.target_lang.unwrap_or(lang.other());
                        let grapheme_bs = is_terminal_exe(&fg.exe_name);
                        let mut old_count = count_visible_backspaces(&old_raw, grapheme_bs);
                        let mut new_text = if target_lang == Lang::Th {
                            res.th_text.clone()
                        } else {
                            res.en_text.clone()
                        };

                        if st.config.retro_fix_prev {
                            if let Some(prev) = st.word_history.last() {
                                if !prev.was_auto_fixed
                                    && prev.current_lang == lang
                                    && prev.trailing_sep == " "
                                    && prev.raw_en.chars().count() <= 3
                                {
                                    let pr = st.detector.evaluate(
                                        &prev.raw_en,
                                        &prev.raw_th,
                                        lang,
                                        true,
                                        None,
                                        Some(2),
                                    );
                                    if pr.should_switch && pr.target_lang == Some(target_lang) {
                                        let prev_old = prev.current_text.clone();
                                        let prev_new = if target_lang == Lang::Th {
                                            prev.raw_th.clone()
                                        } else {
                                            prev.raw_en.clone()
                                        };
                                        old_count += prev_old.chars().count() + 1;
                                        old_raw = format!("{prev_old} {old_raw}");
                                        new_text = format!("{prev_new} {new_text}");
                                        if let Some(p_mut) = st.word_history.last_mut() {
                                            p_mut.current_text = prev_new;
                                            p_mut.current_lang = target_lang;
                                            p_mut.was_auto_fixed = true;
                                        }
                                    }
                                }
                            }
                        }

                        st.reset_buffer();
                        st.prev_lang_hint = Some(target_lang);
                        if fg.hwnd != 0 {
                            st.window_lang_mem.insert(fg.hwnd, target_lang);
                        }

                        if vk == VK_SPACE {
                            let last_tok = new_text
                                .split(' ')
                                .next_back()
                                .unwrap_or(&new_text)
                                .to_string();
                            st.push_history(WordRecord {
                                raw_en: en_raw,
                                raw_th: th_raw,
                                current_text: last_tok,
                                current_lang: target_lang,
                                trailing_sep: " ",
                                was_auto_fixed: true,
                            });
                            st.record_autofix(UndoRecord {
                                app: fg.exe_name.clone(),
                                src_lang: lang,
                                old_text: old_raw.clone(),
                                new_text: new_text.clone(),
                                trailing_sep: " ",
                                is_shield: res.confidence == Confidence::Shield,
                                extra_strokes: Vec::new(),
                            });
                        } else {
                            st.word_history.clear();
                            st.last_autofix = None;
                            st.prev_lang_hint = None;
                        }

                        let mut return_back = false;
                        if let Some(def_l) = default_lang {
                            if target_lang != def_l {
                                if (vk == VK_RETURN && st.config.return_on_enter)
                                    || (vk == VK_SPACE && st.config.return_on_space)
                                {
                                    return_back = true;
                                } else {
                                    st.auto_switched_away = true;
                                    st.pending_lang = Some(target_lang);
                                    st.pending_until_ms = now + 240;
                                    request_layout(target_lang);
                                }
                            }
                        } else if mode == AppMode::ZeroSwitch {
                            st.pending_lang = Some(target_lang);
                            st.pending_until_ms = now + 240;
                            request_layout(target_lang);
                        }

                        if res.confidence == Confidence::Shield {
                            st.send_task(WorkerTask::ShieldFix {
                                backspaces: old_count,
                                new_text,
                                trailing_vk: Some(vk),
                            });
                        } else {
                            st.send_task(WorkerTask::FixAndSwitch {
                                backspaces: old_count,
                                new_text,
                                trailing_vk: Some(vk),
                                target_lang,
                                return_back,
                                default_lang,
                                old_text: old_raw,
                            });
                        }
                        return 1;
                    } else if let Some(ts) =
                        st.detector.detect_tail_switch(&en_raw, &th_raw, lang, true)
                    {
                        let target_lang = ts.target_lang;
                        let backspaces =
                            count_visible_backspaces(&ts.old_tail, is_terminal_exe(&fg.exe_name));
                        st.reset_buffer();
                        st.prev_lang_hint = Some(target_lang);
                        if fg.hwnd != 0 {
                            st.window_lang_mem.insert(fg.hwnd, target_lang);
                        }
                        let mut return_back = false;
                        if let Some(def_l) = default_lang {
                            if target_lang != def_l {
                                if (vk == VK_RETURN && st.config.return_on_enter)
                                    || (vk == VK_SPACE && st.config.return_on_space)
                                {
                                    return_back = true;
                                } else {
                                    st.auto_switched_away = true;
                                    st.pending_lang = Some(target_lang);
                                    st.pending_until_ms = now + 240;
                                    request_layout(target_lang);
                                }
                            }
                        } else if mode == AppMode::ZeroSwitch {
                            st.pending_lang = Some(target_lang);
                            st.pending_until_ms = now + 240;
                            request_layout(target_lang);
                        }
                        if vk == VK_SPACE {
                            st.record_autofix(UndoRecord {
                                app: fg.exe_name.clone(),
                                src_lang: lang,
                                old_text: ts.old_tail.clone(),
                                new_text: ts.new_tail.clone(),
                                trailing_sep: " ",
                                is_shield: false,
                                extra_strokes: Vec::new(),
                            });
                        } else {
                            st.last_autofix = None;
                        }
                        st.send_task(WorkerTask::FixAndSwitch {
                            backspaces,
                            new_text: ts.new_tail,
                            trailing_vk: Some(vk),
                            target_lang,
                            return_back,
                            default_lang,
                            old_text: ts.old_tail,
                        });
                        return 1;
                    }
                }

                st.push_history(WordRecord {
                    raw_en: en_raw.clone(),
                    raw_th: th_raw.clone(),
                    current_text: old_raw,
                    current_lang: lang,
                    trailing_sep: if vk == VK_SPACE { " " } else { "" },
                    was_auto_fixed: false,
                });
                let (_, _, ee) = st.detector.score_english(&en_raw, false);
                let (ts, ti) = st.detector.score_thai(&th_raw, false);
                if lang == Lang::En && ee {
                    st.prev_lang_hint = Some(Lang::En);
                } else if lang == Lang::Th && ts >= 5.0 && !ti {
                    st.prev_lang_hint = Some(Lang::Th);
                }
            }
        }

        if vk == VK_RETURN {
            st.reset_sentence();
        } else {
            st.reset_buffer();
            st.last_autofix = None;
        }

        if let (Some(def_l), Some(cur_l)) = (default_lang, fg.lang) {
            if cur_l != def_l {
                let allow_ret = !st.config.return_only_if_auto || st.auto_switched_away;
                if allow_ret
                    && ((vk == VK_RETURN && st.config.return_on_enter)
                        || (vk == VK_SPACE && st.config.return_on_space))
                {
                    st.auto_switched_away = false;
                    st.pending_lang = Some(def_l);
                    st.pending_until_ms = now + 400;
                    request_layout(def_l);
                    st.send_task(WorkerTask::ReturnDefault(def_l));
                }
            }
        }
        return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
    }

    // Normal character keystrokes
    if is_mapped_vk(vk) {
        if let Some(lang) = fg.lang {
            let caps_on = (GetKeyState(VK_CAPITAL as i32) & 1) != 0;
            st.last_key_ms = now;
            st.last_activity_ms = now;
            st.manual_fix_depth = 0;

            if st.buffer_lang.is_some() && st.buffer_lang != Some(lang) {
                st.reset_buffer();
            }

            let stroke = KeyStroke {
                vk_code: vk,
                shift: shift_eff,
                caps: caps_on,
            };
            let monitor_word = st.should_monitor_lang(mode, lang);
            let shield_active = st.should_shield_th(mode, lang);

            if (monitor_word || shield_active) && !st.burst_guard.is_suppressed(now) {
                if st.strokes.len() >= 48 {
                    st.reset_buffer();
                }

                // Layer 1: Decide immediately when a char is held in RAM by Pre-Screen Shield
                if shield_active {
                    let prev_th = convert_strokes(&st.strokes, Lang::Th);
                    let next_th = stroke.to_th();
                    match st
                        .detector
                        .shield
                        .decide_on_char(st.shield_held_count, &prev_th, next_th)
                    {
                        ShieldDecision::ReleaseThai => {
                            st.strokes.push(stroke);
                            st.buffer_id = st.buffer_id.wrapping_add(1);
                            let start = st.strokes.len().saturating_sub(st.shield_held_count + 1);
                            let release_txt = convert_strokes(&st.strokes[start..], Lang::Th);
                            st.shield_held_count = 0;
                            st.send_task(WorkerTask::TypeText(release_txt));
                            return 1;
                        }
                        ShieldDecision::ConvertEn => {
                            let vis_len = st.strokes.len().saturating_sub(st.shield_held_count);
                            st.strokes.push(stroke);
                            let en_text = convert_strokes(&st.strokes, Lang::En);
                            let th_raw = convert_strokes(&st.strokes, Lang::Th);
                            st.reset_buffer();
                            st.pending_lang = Some(Lang::En);
                            st.pending_until_ms = now + 240;
                            request_layout(Lang::En);
                            st.prev_lang_hint = Some(Lang::En);
                            if fg.hwnd != 0 {
                                st.window_lang_mem.insert(fg.hwnd, Lang::En);
                            }
                            if default_lang.is_some() && default_lang != Some(Lang::En) {
                                st.auto_switched_away = true;
                            }
                            st.record_autofix(UndoRecord {
                                app: fg.exe_name.clone(),
                                src_lang: Lang::Th,
                                old_text: th_raw,
                                new_text: en_text.clone(),
                                trailing_sep: "",
                                is_shield: true,
                                extra_strokes: Vec::new(),
                            });
                            st.send_task(WorkerTask::ShieldFix {
                                backspaces: vis_len,
                                new_text: en_text,
                                trailing_vk: None,
                            });
                            return 1;
                        }
                        ShieldDecision::HoldLastChar => {
                            st.buffer_lang = Some(lang);
                            st.strokes.push(stroke);
                            st.buffer_id = st.buffer_id.wrapping_add(1);
                            st.shield_held_count = 1;
                            return 1;
                        }
                        ShieldDecision::None => {}
                    }
                }

                st.buffer_lang = Some(lang);
                st.strokes.push(stroke);
                st.buffer_id = st.buffer_id.wrapping_add(1);

                // Layer 2: Mid-word Zero-Switch auto-fix
                if monitor_word && st.config.midword_autofix {
                    let en_raw = convert_strokes(&st.strokes, Lang::En);
                    let th_raw = convert_strokes(&st.strokes, Lang::Th);
                    let mut old_raw = if lang == Lang::En {
                        en_raw.clone()
                    } else {
                        th_raw.clone()
                    };
                    let bl_key = (fg.exe_name.clone(), lang, old_raw.to_ascii_lowercase());
                    if !st.session_undo_blacklist.contains(&bl_key) {
                        let res = st.detector.evaluate_strokes(
                            &st.strokes,
                            lang,
                            false,
                            st.prev_lang_hint,
                            None,
                        );
                        if res.should_switch {
                            let target_lang = res.target_lang.unwrap_or(lang.other());
                            let grapheme_bs = is_terminal_exe(&fg.exe_name);
                            let vis_len = st.strokes.len().saturating_sub(1);
                            let vis_text = convert_strokes(&st.strokes[..vis_len], lang);
                            let mut backspaces = count_visible_backspaces(&vis_text, grapheme_bs);
                            let mut new_text = if target_lang == Lang::Th {
                                res.th_text.clone()
                            } else {
                                res.en_text.clone()
                            };

                            if st.config.retro_fix_prev {
                                if let Some(prev) = st.word_history.last() {
                                    if !prev.was_auto_fixed
                                        && prev.current_lang == lang
                                        && prev.trailing_sep == " "
                                        && prev.raw_en.chars().count() <= 3
                                    {
                                        let pr = st.detector.evaluate(
                                            &prev.raw_en,
                                            &prev.raw_th,
                                            lang,
                                            true,
                                            None,
                                            Some(2),
                                        );
                                        if pr.should_switch && pr.target_lang == Some(target_lang) {
                                            let prev_old = prev.current_text.clone();
                                            let prev_new = if target_lang == Lang::Th {
                                                prev.raw_th.clone()
                                            } else {
                                                prev.raw_en.clone()
                                            };
                                            backspaces +=
                                                count_visible_backspaces(&prev_old, grapheme_bs)
                                                    + 1;
                                            old_raw = format!("{prev_old} {old_raw}");
                                            new_text = format!("{prev_new} {new_text}");
                                            if let Some(p_mut) = st.word_history.last_mut() {
                                                p_mut.current_text = prev_new;
                                                p_mut.current_lang = target_lang;
                                                p_mut.was_auto_fixed = true;
                                            }
                                        }
                                    }
                                }
                            }

                            let keep_len = st.strokes.len();
                            st.carry_buffer(keep_len, target_lang);
                            st.pending_lang = Some(target_lang);
                            st.pending_until_ms = now + 240;
                            request_layout(target_lang);
                            st.prev_lang_hint = Some(target_lang);
                            if fg.hwnd != 0 {
                                st.window_lang_mem.insert(fg.hwnd, target_lang);
                            }
                            if let Some(def_l) = default_lang {
                                if target_lang != def_l {
                                    st.auto_switched_away = true;
                                }
                            }
                            st.record_autofix(UndoRecord {
                                app: fg.exe_name.clone(),
                                src_lang: lang,
                                old_text: old_raw.clone(),
                                new_text: new_text.clone(),
                                trailing_sep: "",
                                is_shield: res.confidence == Confidence::Shield,
                                extra_strokes: Vec::new(),
                            });
                            if res.confidence == Confidence::Shield {
                                st.send_task(WorkerTask::ShieldFix {
                                    backspaces,
                                    new_text,
                                    trailing_vk: None,
                                });
                            } else {
                                st.send_task(WorkerTask::FixAndSwitch {
                                    backspaces,
                                    new_text,
                                    trailing_vk: None,
                                    target_lang,
                                    return_back: false,
                                    default_lang,
                                    old_text: old_raw,
                                });
                            }
                            return 1;
                        } else if let Some(ts) = st
                            .detector
                            .detect_tail_switch(&en_raw, &th_raw, lang, false)
                        {
                            let target_lang = ts.target_lang;
                            let grapheme_bs = is_terminal_exe(&fg.exe_name);
                            let tail_start = st.strokes.len().saturating_sub(ts.tail_chars);
                            let vis_end = st.strokes.len().saturating_sub(1);
                            let vis_tail = if tail_start < vis_end {
                                convert_strokes(&st.strokes[tail_start..vis_end], lang)
                            } else {
                                String::new()
                            };
                            let prev_ch = if tail_start > 0 {
                                Some(st.strokes[tail_start - 1].to_lang(lang))
                            } else {
                                None
                            };
                            let (backspaces, replace_text) = adjust_tail_for_leading_attach(
                                prev_ch,
                                &vis_tail,
                                &ts.new_tail,
                                grapheme_bs,
                            );
                            st.carry_buffer(ts.tail_chars, target_lang);
                            st.pending_lang = Some(target_lang);
                            st.pending_until_ms = now + 240;
                            request_layout(target_lang);
                            st.prev_lang_hint = Some(target_lang);
                            if fg.hwnd != 0 {
                                st.window_lang_mem.insert(fg.hwnd, target_lang);
                            }
                            if let Some(def_l) = default_lang {
                                if target_lang != def_l {
                                    st.auto_switched_away = true;
                                }
                            }
                            st.record_autofix(UndoRecord {
                                app: fg.exe_name.clone(),
                                src_lang: lang,
                                old_text: ts.old_tail.clone(),
                                new_text: ts.new_tail.clone(),
                                trailing_sep: "",
                                is_shield: false,
                                extra_strokes: Vec::new(),
                            });
                            st.send_task(WorkerTask::FixAndSwitch {
                                backspaces,
                                new_text: replace_text,
                                trailing_vk: None,
                                target_lang,
                                return_back: false,
                                default_lang,
                                old_text: ts.old_tail,
                            });
                            return 1;
                        }
                    }
                }
            }
        }
    }

    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

pub unsafe extern "system" fn mouse_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0
        && matches!(
            w_param as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN
        )
    {
        if let Some(shared) = HOOK_STATE.get() {
            if let Ok(mut st) = shared.try_lock() {
                st.reset_sentence();
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

pub fn run_timer_watchdog(
    shared: Arc<Mutex<SharedState>>,
    running: Arc<std::sync::atomic::AtomicBool>,
) {
    let mut last_wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let mut last_mono = Instant::now();

    while running.load(std::sync::atomic::Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(80));

        let wall_now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let mono_now = Instant::now();
        let wall_delta = wall_now.saturating_sub(last_wall).as_secs_f64();
        let mono_delta = mono_now.duration_since(last_mono).as_secs_f64();
        last_wall = wall_now;
        last_mono = mono_now;

        if wall_delta - mono_delta > 4.0 {
            if let Ok(mut st) = shared.lock() {
                st.context_cache.invalidate();
                st.send_ui(UiEvent::RestartHook);
            }
            continue;
        }

        if let Ok(mut st) = shared.lock() {
            if !st.enabled {
                continue;
            }
            let now = st.now_ms();

            // 1. Shield idle timeout
            let shield_idle = st.config.shield_idle_ms.max(600);
            if st.shield_held_count > 0
                && !st.strokes.is_empty()
                && now.saturating_sub(st.last_key_ms) >= shield_idle
            {
                match st.config.shield_action_on_end {
                    ShieldEndAction::ConvertEn => {
                        let vis_len = st.strokes.len().saturating_sub(st.shield_held_count);
                        let en_text = convert_strokes(&st.strokes, Lang::En);
                        let th_raw = convert_strokes(&st.strokes, Lang::Th);
                        let hwnd = st.last_hwnd;
                        st.reset_buffer();
                        st.pending_lang = Some(Lang::En);
                        st.pending_until_ms = now + 240;
                        request_layout(Lang::En);
                        st.prev_lang_hint = Some(Lang::En);
                        if hwnd != 0 {
                            st.window_lang_mem.insert(hwnd, Lang::En);
                        }
                        st.record_autofix(UndoRecord {
                            app: String::new(),
                            src_lang: Lang::Th,
                            old_text: th_raw,
                            new_text: en_text.clone(),
                            trailing_sep: "",
                            is_shield: true,
                            extra_strokes: Vec::new(),
                        });
                        st.send_task(WorkerTask::ShieldFix {
                            backspaces: vis_len,
                            new_text: en_text,
                            trailing_vk: None,
                        });
                    }
                    ShieldEndAction::FlushTh => {
                        let start = st.strokes.len().saturating_sub(st.shield_held_count);
                        let held_txt = convert_strokes(&st.strokes[start..], Lang::Th);
                        st.reset_buffer();
                        st.send_task(WorkerTask::TypeText(held_txt));
                    }
                }
                continue;
            }

            // 2. Word idle evaluation
            let word_idle = st.config.word_idle_ms.max(300);
            if !st.strokes.is_empty()
                && st.shield_held_count == 0
                && !st.burst_guard.is_suppressed(now)
                && now.saturating_sub(st.last_key_ms) >= word_idle
            {
                let fg = st.context_cache.query();
                if let (Some(buf_lang), Some(live_lang), Some(mode)) = (
                    st.buffer_lang,
                    fg.lang,
                    st.config.effective_mode_for_app(&fg.exe_name),
                ) {
                    if live_lang == buf_lang
                        && st.should_monitor_lang(mode, buf_lang)
                        && !(st.config.pause_on_fullscreen && fg.is_fullscreen)
                        && !(st.config.password_field_guard && fg.is_password)
                    {
                        let en_raw = convert_strokes(&st.strokes, Lang::En);
                        let th_raw = convert_strokes(&st.strokes, Lang::Th);
                        let old_raw = if buf_lang == Lang::En {
                            en_raw.clone()
                        } else {
                            th_raw.clone()
                        };
                        let bl_key = (fg.exe_name.clone(), buf_lang, old_raw.to_ascii_lowercase());
                        if !st.session_undo_blacklist.contains(&bl_key) {
                            let res = st.detector.evaluate_strokes(
                                &st.strokes,
                                buf_lang,
                                true,
                                st.prev_lang_hint,
                                None,
                            );
                            if res.should_switch {
                                let target_lang = res.target_lang.unwrap_or(buf_lang.other());
                                let new_text = if target_lang == Lang::Th {
                                    res.th_text.clone()
                                } else {
                                    res.en_text.clone()
                                };
                                let count = count_visible_backspaces(
                                    &old_raw,
                                    is_terminal_exe(&fg.exe_name),
                                );
                                let def_l = mode.default_lang();
                                st.reset_buffer();
                                st.pending_lang = Some(target_lang);
                                st.pending_until_ms = now + 240;
                                request_layout(target_lang);
                                st.prev_lang_hint = Some(target_lang);
                                if fg.hwnd != 0 {
                                    st.window_lang_mem.insert(fg.hwnd, target_lang);
                                }
                                if let Some(d) = def_l {
                                    if target_lang != d {
                                        st.auto_switched_away = true;
                                    }
                                }
                                st.record_autofix(UndoRecord {
                                    app: fg.exe_name,
                                    src_lang: buf_lang,
                                    old_text: old_raw.clone(),
                                    new_text: new_text.clone(),
                                    trailing_sep: "",
                                    is_shield: res.confidence == Confidence::Shield,
                                    extra_strokes: Vec::new(),
                                });
                                if res.confidence == Confidence::Shield {
                                    st.send_task(WorkerTask::ShieldFix {
                                        backspaces: count,
                                        new_text,
                                        trailing_vk: None,
                                    });
                                } else {
                                    st.send_task(WorkerTask::FixAndSwitch {
                                        backspaces: count,
                                        new_text,
                                        trailing_vk: None,
                                        target_lang,
                                        return_back: false,
                                        default_lang: def_l,
                                        old_text: old_raw,
                                    });
                                }
                            } else if let Some(ts) = st
                                .detector
                                .detect_tail_switch(&en_raw, &th_raw, buf_lang, true)
                            {
                                let target_lang = ts.target_lang;
                                let count = count_visible_backspaces(
                                    &ts.old_tail,
                                    is_terminal_exe(&fg.exe_name),
                                );
                                let def_l = mode.default_lang();
                                st.reset_buffer();
                                st.pending_lang = Some(target_lang);
                                st.pending_until_ms = now + 240;
                                request_layout(target_lang);
                                st.prev_lang_hint = Some(target_lang);
                                if fg.hwnd != 0 {
                                    st.window_lang_mem.insert(fg.hwnd, target_lang);
                                }
                                if let Some(d) = def_l {
                                    if target_lang != d {
                                        st.auto_switched_away = true;
                                    }
                                }
                                st.record_autofix(UndoRecord {
                                    app: fg.exe_name,
                                    src_lang: buf_lang,
                                    old_text: ts.old_tail.clone(),
                                    new_text: ts.new_tail.clone(),
                                    trailing_sep: "",
                                    is_shield: false,
                                    extra_strokes: Vec::new(),
                                });
                                st.send_task(WorkerTask::FixAndSwitch {
                                    backspaces: count,
                                    new_text: ts.new_tail,
                                    trailing_vk: None,
                                    target_lang,
                                    return_back: false,
                                    default_lang: def_l,
                                    old_text: ts.old_tail,
                                });
                            }
                        }
                    }
                }
            }

            // 3. Sticky default language return on idle
            if st.config.return_on_idle {
                let fg = st.context_cache.query();
                if let (Some(live_lang), Some(mode)) =
                    (fg.lang, st.config.effective_mode_for_app(&fg.exe_name))
                {
                    if let Some(def_l) = mode.default_lang() {
                        let allow_ret = !st.config.return_only_if_auto || st.auto_switched_away;
                        let idle_ms = (st.config.return_idle_sec.max(1.0) * 1000.0) as u64;
                        if live_lang != def_l
                            && allow_ret
                            && st.strokes.is_empty()
                            && st.last_activity_ms > 0
                            && now.saturating_sub(st.last_activity_ms) >= idle_ms
                        {
                            st.auto_switched_away = false;
                            st.pending_lang = Some(def_l);
                            st.pending_until_ms = now + 400;
                            request_layout(def_l);
                            st.last_activity_ms = now;
                            st.send_task(WorkerTask::ReturnDefault(def_l));
                        }
                    }
                }
            }
        }
    }
}

pub const HOOK_KIND_KB: i32 = WH_KEYBOARD_LL;
pub const HOOK_KIND_MOUSE: i32 = WH_MOUSE_LL;
