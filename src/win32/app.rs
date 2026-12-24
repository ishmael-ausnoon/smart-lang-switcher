use crate::win32::hook::{
    init_hook_state, keyboard_hook_proc, mouse_hook_proc, run_timer_watchdog, SharedState,
    HOOK_KIND_KB, HOOK_KIND_MOUSE,
};
use crate::win32::osd::{MiniOsd, OsdTone};
use crate::win32::single_instance::InstanceGuard;
use crate::win32::startup;
use crate::win32::to_wide;
use crate::win32::tray::{
    show_about_box, TrayIcon, TrayVisualState, ID_ABOUT, ID_CHECK_UPDATE, ID_MODE_EN,
    ID_MODE_MANUAL, ID_MODE_TH, ID_MODE_ZERO, ID_OPEN_CONFIG, ID_OPEN_DATA_DIR, ID_QUIT,
    ID_RELOAD_CONFIG, ID_REPORT_GITHUB, ID_REPORT_GOOGLE_FORM, ID_TOGGLE, ID_TOGGLE_OSD,
    ID_TOGGLE_SHIELD, ID_TOGGLE_STARTUP, ID_TOGGLE_TERMINALS, WM_TRAYICON,
};
use crate::win32::worker::{run_worker_loop, UiEvent, WorkerTask};
use sls::config::{
    config_dir, load_extra_words, AppConfig, AppMode, OsdMode, APP_NAME, APP_VERSION,
};
use sls::core::detector::LanguageDetector;
use sls::core::feedback::{build_github_issue_url, build_google_form_url, FeedbackDraft};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::WaitForSingleObject;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostMessageW,
    PostQuitMessage, RegisterClassW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    HHOOK, MSG, SW_SHOWNORMAL, WM_APP, WM_COMMAND, WM_DESTROY, WM_RBUTTONUP, WNDCLASSW,
    WS_OVERLAPPEDWINDOW,
};

const APP_CLASS: &str = "SLS_HiddenHost_Wnd";
const RELEASES_LATEST_URL: &str =
    "https://github.com/ishmael-ausnoon/smart-lang-switcher/releases/latest";
const WM_UI_EVENT: u32 = WM_APP + 2;

struct AppCtx {
    shared: Arc<Mutex<SharedState>>,
    osd: Option<MiniOsd>,
    tray: TrayIcon,
    ui_rx: Receiver<UiEvent>,
    kb_hook: HHOOK,
    mouse_hook: HHOOK,
    hwnd: HWND,
}

static APP_HWND: OnceLock<isize> = OnceLock::new();
static APP_STATE_REF: OnceLock<Arc<Mutex<SharedState>>> = OnceLock::new();
static mut APP_CTX_PTR: *mut AppCtx = ptr::null_mut();

pub fn run(background: bool) -> i32 {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let Ok(instance) = InstanceGuard::acquire() else {
        return 0;
    };

    let (config, _cfg_path) = AppConfig::load_or_create();
    let dir = config_dir();
    let mut detector = LanguageDetector::new(&config);
    detector.dict.set_user_words(
        load_extra_words(&dir, "user_th.txt", false),
        load_extra_words(&dir, "user_en.txt", true),
    );

    let (task_tx, task_rx) = sync_channel::<WorkerTask>(64);
    let (ui_tx, ui_rx) = sync_channel::<UiEvent>(64);

    let shared = Arc::new(Mutex::new(SharedState::new(config.clone(), detector)));
    if let Ok(mut st) = shared.lock() {
        st.task_tx = Some(task_tx.clone());
        st.ui_tx = Some(ui_tx.clone());
    }
    init_hook_state(shared.clone());
    let _ = APP_STATE_REF.set(shared.clone());

    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let cls = to_wide(APP_CLASS);
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(host_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: ptr::null_mut(),
        hCursor: ptr::null_mut(),
        hbrBackground: ptr::null_mut(),
        lpszMenuName: ptr::null(),
        lpszClassName: cls.as_ptr(),
    };
    unsafe { RegisterClassW(&wc) };

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            cls.as_ptr(),
            cls.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null(),
        )
    };
    if hwnd.is_null() {
        return 1;
    }
    let _ = APP_HWND.set(hwnd as isize);
    if let Ok(mut st) = shared.lock() {
        st.host_hwnd = hwnd as isize;
    }

    let osd = MiniOsd::create();
    let mut tray = TrayIcon::new(hwnd);
    let (vis, tip) = visual_and_tip(true, config.mode);
    tray.add(vis, &tip);

    let kb_hook = unsafe { SetWindowsHookExW(HOOK_KIND_KB, Some(keyboard_hook_proc), hinst, 0) };
    let mouse_hook = unsafe { SetWindowsHookExW(HOOK_KIND_MOUSE, Some(mouse_hook_proc), hinst, 0) };

    let mut ctx = Box::new(AppCtx {
        shared: shared.clone(),
        osd,
        tray,
        ui_rx,
        kb_hook,
        mouse_hook,
        hwnd,
    });
    unsafe {
        APP_CTX_PTR = &mut *ctx;
    }

    let running = Arc::new(AtomicBool::new(true));

    // Worker thread for SendInput / layout switching / clipboard
    let worker_shared = shared.clone();
    let worker_ui_tx = ui_tx.clone();
    let worker_hwnd = hwnd as isize;
    let worker_handle = thread::spawn(move || {
        run_worker_loop(task_rx, worker_shared, move |evt| {
            let _ = worker_ui_tx.try_send(evt);
            unsafe {
                PostMessageW(worker_hwnd as HWND, WM_UI_EVENT, 0, 0);
            }
        });
    });

    // Timer + Sleep/Resume watchdog thread
    let timer_shared = shared.clone();
    let timer_running = running.clone();
    let timer_hwnd = hwnd as isize;
    let timer_handle = thread::spawn(move || {
        run_timer_watchdog(timer_shared, timer_running);
        unsafe {
            PostMessageW(timer_hwnd as HWND, WM_UI_EVENT, 0, 0);
        }
    });

    // IPC listener thread for `--reload` and `--quit`
    let ipc_running = running.clone();
    let ipc_ui_tx = ui_tx.clone();
    let ipc_reload_h = instance.reload_event as isize;
    let ipc_quit_h = instance.quit_event as isize;
    let ipc_hwnd = hwnd as isize;
    thread::spawn(move || {
        while ipc_running.load(Ordering::Relaxed) {
            let r = unsafe { WaitForSingleObject(ipc_reload_h as _, 120) };
            if r == WAIT_OBJECT_0 {
                let _ = ipc_ui_tx.try_send(UiEvent::ReloadConfig);
                unsafe {
                    PostMessageW(ipc_hwnd as HWND, WM_UI_EVENT, 0, 0);
                }
            }
            let q = unsafe { WaitForSingleObject(ipc_quit_h as _, 0) };
            if q == WAIT_OBJECT_0 {
                let _ = ipc_ui_tx.try_send(UiEvent::Quit);
                unsafe {
                    PostMessageW(ipc_hwnd as HWND, WM_UI_EVENT, 0, 0);
                }
                break;
            }
        }
    });

    if !background {
        if let Some(o) = &ctx.osd {
            o.show(
                &format!("{APP_NAME} v{APP_VERSION} Ready"),
                OsdTone::Green,
                config.osd_mode,
            );
        }
    }

    // Message loop
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        // Drain any UI events sent from hook thread without PostMessage
        drain_ui_events(&mut ctx);
    }

    running.store(false, Ordering::Relaxed);
    let _ = task_tx.try_send(WorkerTask::Quit);

    unsafe {
        if !ctx.kb_hook.is_null() {
            UnhookWindowsHookEx(ctx.kb_hook);
        }
        if !ctx.mouse_hook.is_null() {
            UnhookWindowsHookEx(ctx.mouse_hook);
        }
        APP_CTX_PTR = ptr::null_mut();
        DestroyWindow(hwnd);
    }

    let _ = worker_handle.join();
    let _ = timer_handle.join();
    drop(instance);
    0
}

fn visual_and_tip(enabled: bool, mode: AppMode) -> (TrayVisualState, String) {
    if !enabled {
        (
            TrayVisualState::Paused,
            format!("{APP_NAME} v{APP_VERSION} — พักชั่วคราว"),
        )
    } else if mode == AppMode::Manual {
        (
            TrayVisualState::Manual,
            format!("{APP_NAME} v{APP_VERSION} — Manual"),
        )
    } else {
        (
            TrayVisualState::Active,
            format!("{APP_NAME} v{APP_VERSION} — {}", mode.as_str()),
        )
    }
}

fn drain_ui_events(ctx: &mut AppCtx) {
    while let Ok(evt) = ctx.ui_rx.try_recv() {
        match evt {
            UiEvent::Osd { text, tone } => {
                let mode = ctx
                    .shared
                    .lock()
                    .map(|s| s.config.osd_mode)
                    .unwrap_or(OsdMode::Caret);
                if let Some(o) = &ctx.osd {
                    o.show(&text, tone, mode);
                }
            }
            UiEvent::RefreshTray => {
                if let Ok(st) = ctx.shared.lock() {
                    let (vis, tip) = visual_and_tip(st.enabled, st.config.mode);
                    ctx.tray.update(vis, &tip);
                }
            }
            UiEvent::RestartHook => {
                let hinst = unsafe { GetModuleHandleW(ptr::null()) };
                unsafe {
                    if !ctx.kb_hook.is_null() {
                        UnhookWindowsHookEx(ctx.kb_hook);
                    }
                    if !ctx.mouse_hook.is_null() {
                        UnhookWindowsHookEx(ctx.mouse_hook);
                    }
                    ctx.kb_hook =
                        SetWindowsHookExW(HOOK_KIND_KB, Some(keyboard_hook_proc), hinst, 0);
                    ctx.mouse_hook =
                        SetWindowsHookExW(HOOK_KIND_MOUSE, Some(mouse_hook_proc), hinst, 0);
                }
                if let Some(o) = &ctx.osd {
                    let mode = ctx
                        .shared
                        .lock()
                        .map(|s| s.config.osd_mode)
                        .unwrap_or(OsdMode::Caret);
                    o.show("Hook Restored", OsdTone::Info, mode);
                }
            }
            UiEvent::ReloadConfig => {
                reload_into_ctx(ctx);
            }
            UiEvent::Quit => unsafe {
                PostQuitMessage(0);
            },
        }
    }
}

fn reload_into_ctx(ctx: &mut AppCtx) {
    let (new_cfg, _) = AppConfig::load_or_create();
    let dir = config_dir();
    let usr_th = load_extra_words(&dir, "user_th.txt", false);
    let usr_en = load_extra_words(&dir, "user_en.txt", true);
    let (vis, tip, osd_mode) = if let Ok(mut st) = ctx.shared.lock() {
        st.detector.reload_config(&new_cfg);
        st.detector.dict.set_user_words(usr_th, usr_en);
        st.config = new_cfg;
        st.grave_is_toggle = crate::win32::layout::is_grave_toggle_key();
        st.context_cache.invalidate();
        let (v, t) = visual_and_tip(st.enabled, st.config.mode);
        (v, t, st.config.osd_mode)
    } else {
        return;
    };
    ctx.tray.update(vis, &tip);
    if let Some(o) = &ctx.osd {
        o.show("Config Reloaded", OsdTone::Info, osd_mode);
    }
}

fn handle_menu_command(ctx: &mut AppCtx, id: usize) {
    match id {
        ID_TOGGLE => {
            let (vis, tip, osd_mode, enabled) = if let Ok(mut st) = ctx.shared.lock() {
                st.enabled = !st.enabled;
                st.reset_sentence();
                let (v, t) = visual_and_tip(st.enabled, st.config.mode);
                (v, t, st.config.osd_mode, st.enabled)
            } else {
                return;
            };
            ctx.tray.update(vis, &tip);
            if let Some(o) = &ctx.osd {
                o.show(
                    if enabled { "Active" } else { "Paused" },
                    if enabled {
                        OsdTone::Green
                    } else {
                        OsdTone::Amber
                    },
                    osd_mode,
                );
            }
        }
        ID_MODE_ZERO | ID_MODE_EN | ID_MODE_TH | ID_MODE_MANUAL => {
            let new_mode = match id {
                ID_MODE_ZERO => AppMode::ZeroSwitch,
                ID_MODE_EN => AppMode::EnDefault,
                ID_MODE_TH => AppMode::ThDefault,
                _ => AppMode::Manual,
            };
            let (vis, tip) = if let Ok(mut st) = ctx.shared.lock() {
                st.config.mode = new_mode;
                st.reset_sentence();
                let _ = st.config.save();
                visual_and_tip(st.enabled, st.config.mode)
            } else {
                return;
            };
            ctx.tray.update(vis, &tip);
        }
        ID_TOGGLE_SHIELD => {
            if let Ok(mut st) = ctx.shared.lock() {
                st.config.sensitive_shield = !st.config.sensitive_shield;
                let cfg_clone = st.config.clone();
                st.detector.reload_config(&cfg_clone);
                let _ = st.config.save();
            }
        }
        ID_TOGGLE_OSD => {
            if let Ok(mut st) = ctx.shared.lock() {
                st.config.osd_mode = if st.config.osd_mode == OsdMode::Off {
                    OsdMode::Caret
                } else {
                    OsdMode::Off
                };
                let _ = st.config.save();
            }
            if let Some(o) = &ctx.osd {
                o.hide();
            }
        }
        ID_TOGGLE_TERMINALS => {
            let (enabled, osd_mode) = if let Ok(mut st) = ctx.shared.lock() {
                st.config.allow_in_terminals = !st.config.allow_in_terminals;
                st.context_cache.invalidate();
                st.reset_sentence();
                let _ = st.config.save();
                (st.config.allow_in_terminals, st.config.osd_mode)
            } else {
                return;
            };
            if let Some(o) = &ctx.osd {
                o.show(
                    if enabled {
                        "CLI / Terminal: ON"
                    } else {
                        "CLI / Terminal: OFF"
                    },
                    if enabled {
                        OsdTone::Green
                    } else {
                        OsdTone::Amber
                    },
                    osd_mode,
                );
            }
        }
        ID_TOGGLE_STARTUP => {
            if startup::is_enabled() {
                let _ = startup::uninstall();
            } else {
                let _ = startup::install();
            }
        }
        ID_OPEN_CONFIG => {
            let p = config_dir().join("config.toml");
            shell_open(&p.to_string_lossy());
        }
        ID_OPEN_DATA_DIR => {
            let d = config_dir();
            shell_open(&d.to_string_lossy());
        }
        ID_RELOAD_CONFIG => reload_into_ctx(ctx),
        ID_CHECK_UPDATE => shell_open(RELEASES_LATEST_URL),
        ID_REPORT_GITHUB => {
            let draft = if let Ok(st) = ctx.shared.lock() {
                st.last_feedback
                    .clone()
                    .unwrap_or_else(|| FeedbackDraft::empty(st.config.mode))
            } else {
                return;
            };
            let url = build_github_issue_url(&draft);
            shell_open(&url);
        }
        ID_REPORT_GOOGLE_FORM => {
            let (form_url, draft) = if let Ok(st) = ctx.shared.lock() {
                (
                    st.config.google_form_url.clone(),
                    st.last_feedback
                        .clone()
                        .unwrap_or_else(|| FeedbackDraft::empty(st.config.mode)),
                )
            } else {
                return;
            };
            if let Some(url) = build_google_form_url(&form_url, &draft) {
                shell_open(&url);
            }
        }
        ID_ABOUT => {
            let (th_tot, en_tot) = if let Ok(st) = ctx.shared.lock() {
                let (tb, tu, eb, eu) = st.detector.dict.stats();
                (tb + tu, eb + eu)
            } else {
                (0, 0)
            };
            show_about_box(ctx.hwnd, th_tot, en_tot, startup::is_enabled());
        }
        ID_QUIT => unsafe {
            PostQuitMessage(0);
        },
        _ => {}
    }
}

fn shell_open(target: &str) {
    let op = to_wide("open");
    let path = to_wide(target);
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op.as_ptr(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

unsafe extern "system" fn host_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if !APP_CTX_PTR.is_null() {
        let ctx = &mut *APP_CTX_PTR;
        match msg {
            WM_UI_EVENT => {
                drain_ui_events(ctx);
                return 0;
            }
            WM_TRAYICON => {
                if (lparam as u32) == WM_RBUTTONUP {
                    let (enabled, cfg_copy, last_fb) = if let Ok(st) = ctx.shared.lock() {
                        (st.enabled, st.config.clone(), st.last_feedback.clone())
                    } else {
                        return 0;
                    };
                    ctx.tray
                        .show_context_menu(enabled, &cfg_copy, last_fb.as_ref());
                }
                return 0;
            }
            WM_COMMAND => {
                let id = wparam & 0xFFFF;
                handle_menu_command(ctx, id);
                return 0;
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
