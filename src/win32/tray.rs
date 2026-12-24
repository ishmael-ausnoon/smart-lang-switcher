use crate::win32::startup;
use crate::win32::to_wide;
use sls::config::{AppConfig, AppMode, OsdMode, APP_AUTHOR, APP_NAME, APP_VERSION};
use sls::core::feedback::FeedbackDraft;
use std::ptr;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    MessageBoxW, PostMessageW, SetForegroundWindow, TrackPopupMenu, HICON, LR_DEFAULTCOLOR,
    MB_ICONINFORMATION, MB_OK, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP, WM_NULL,
};

pub const WM_TRAYICON: u32 = WM_APP + 1;

pub const ID_TOGGLE: usize = 1001;
pub const ID_MODE_ZERO: usize = 1010;
pub const ID_MODE_EN: usize = 1011;
pub const ID_MODE_TH: usize = 1012;
pub const ID_MODE_MANUAL: usize = 1013;
pub const ID_TOGGLE_SHIELD: usize = 1020;
pub const ID_TOGGLE_OSD: usize = 1021;
pub const ID_TOGGLE_STARTUP: usize = 1022;
pub const ID_TOGGLE_TERMINALS: usize = 1023;
pub const ID_OPEN_CONFIG: usize = 1030;
pub const ID_OPEN_DATA_DIR: usize = 1031;
pub const ID_RELOAD_CONFIG: usize = 1032;
pub const ID_REPORT_GITHUB: usize = 1035;
pub const ID_REPORT_GOOGLE_FORM: usize = 1036;
pub const ID_CHECK_UPDATE: usize = 1037;
pub const ID_ABOUT: usize = 1040;
pub const ID_QUIT: usize = 1099;

static ICON_ACTIVE_BYTES: &[u8] = include_bytes!("../../assets/sls_active.ico");
static ICON_MANUAL_BYTES: &[u8] = include_bytes!("../../assets/sls_manual.ico");
static ICON_PAUSED_BYTES: &[u8] = include_bytes!("../../assets/sls_paused.ico");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayVisualState {
    Active,
    Manual,
    Paused,
}

pub struct TrayIcon {
    hwnd: HWND,
    icon_active: HICON,
    icon_manual: HICON,
    icon_paused: HICON,
    added: bool,
}

impl TrayIcon {
    pub fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            icon_active: load_ico_bytes(ICON_ACTIVE_BYTES, 32),
            icon_manual: load_ico_bytes(ICON_MANUAL_BYTES, 32),
            icon_paused: load_ico_bytes(ICON_PAUSED_BYTES, 32),
            added: false,
        }
    }

    pub fn add(&mut self, state: TrayVisualState, tip: &str) {
        let nid = self.make_nid(state, tip);
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
        self.added = true;
    }

    pub fn update(&self, state: TrayVisualState, tip: &str) {
        if !self.added {
            return;
        }
        let nid = self.make_nid(state, tip);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn make_nid(&self, state: TrayVisualState, tip: &str) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = match state {
            TrayVisualState::Active => self.icon_active,
            TrayVisualState::Manual => self.icon_manual,
            TrayVisualState::Paused => self.icon_paused,
        };
        let tip_w: Vec<u16> = tip.encode_utf16().take(127).collect();
        for (i, &c) in tip_w.iter().enumerate() {
            nid.szTip[i] = c;
        }
        nid
    }

    pub fn show_context_menu(
        &self,
        enabled: bool,
        config: &AppConfig,
        last_feedback: Option<&FeedbackDraft>,
    ) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }

            let title = to_wide(&format!("{APP_NAME} v{APP_VERSION}"));
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, title.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            let toggle_txt = if enabled {
                format!("● กำลังทำงาน — พักชั่วคราว ({})", config.hotkey)
            } else {
                format!("○ พักชั่วคราว — เปิดทำงาน ({})", config.hotkey)
            };
            append_str(menu, MF_STRING, ID_TOGGLE, &toggle_txt);
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            append_check(
                menu,
                ID_MODE_ZERO,
                "โหมด: Zero-Switch (TH ↔ EN อัตโนมัติ)",
                config.mode == AppMode::ZeroSwitch,
            );
            append_check(
                menu,
                ID_MODE_EN,
                "โหมด: EN เป็นหลัก (ดีดกลับ EN)",
                config.mode == AppMode::EnDefault,
            );
            append_check(
                menu,
                ID_MODE_TH,
                "โหมด: TH เป็นหลัก (ดีดกลับ TH)",
                config.mode == AppMode::ThDefault,
            );
            append_check(
                menu,
                ID_MODE_MANUAL,
                "โหมด: Manual (เฉพาะปุ่มลัด)",
                config.mode == AppMode::Manual,
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            append_check(
                menu,
                ID_TOGGLE_SHIELD,
                "Pre-Screen Shield (กันคำเสี่ยงก่อนขึ้นจอ)",
                config.sensitive_shield,
            );
            append_check(
                menu,
                ID_TOGGLE_OSD,
                "แสดง Mini OSD",
                config.osd_mode != OsdMode::Off,
            );
            append_check(
                menu,
                ID_TOGGLE_TERMINALS,
                "ทำงานใน Terminal / CLI (WT, PS, CMD)",
                config.allow_in_terminals,
            );
            append_check(
                menu,
                ID_TOGGLE_STARTUP,
                "ทำงานอัตโนมัติพร้อม Windows",
                startup::is_enabled(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            append_str(menu, MF_STRING, ID_OPEN_CONFIG, "เปิดไฟล์ config.toml");
            append_str(menu, MF_STRING, ID_OPEN_DATA_DIR, "เปิดโฟลเดอร์คำศัพท์ / ตั้งค่า");
            append_str(menu, MF_STRING, ID_RELOAD_CONFIG, "Reload Config");
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            let gh_label = match last_feedback {
                Some(fb) if !fb.typed_text.is_empty() => {
                    format!("รายงานคำผิด (GitHub): {}", fb.preview_label())
                }
                _ => "รายงานคำผิด / แจ้งบั๊ก (GitHub Issue)...".to_string(),
            };
            append_str(menu, MF_STRING, ID_REPORT_GITHUB, &gh_label);
            let has_gform = config.google_form_url.trim().starts_with("https://");
            if has_gform {
                append_str(
                    menu,
                    MF_STRING,
                    ID_REPORT_GOOGLE_FORM,
                    "รายงานคำผิด (Google Form)...",
                );
            } else {
                append_str(
                    menu,
                    MF_STRING | MF_GRAYED,
                    ID_REPORT_GOOGLE_FORM,
                    "รายงานคำผิด (ตั้งค่า google_form_url ใน config.toml)",
                );
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

            append_str(
                menu,
                MF_STRING,
                ID_CHECK_UPDATE,
                &format!("ตรวจสอบเวอร์ชันใหม่ (ปัจจุบัน v{APP_VERSION})..."),
            );
            append_str(menu, MF_STRING, ID_ABOUT, "เกี่ยวกับ (About)");
            append_str(menu, MF_STRING, ID_QUIT, "ออกจากโปรแกรม");

            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            PostMessageW(self.hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            if self.added {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = self.hwnd;
                nid.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.icon_active.is_null() {
                DestroyIcon(self.icon_active);
            }
            if !self.icon_manual.is_null() {
                DestroyIcon(self.icon_manual);
            }
            if !self.icon_paused.is_null() {
                DestroyIcon(self.icon_paused);
            }
        }
    }
}

pub fn show_about_box(hwnd: HWND, th_words: usize, en_words: usize, startup_on: bool) {
    let text = format!(
        "{APP_NAME} v{APP_VERSION}\n\
         Zero-Switch TH ↔ EN + Pre-Screen Sensitive Shield\n\n\
         ผู้พัฒนา: {APP_AUTHOR}\n\n\
         คลังคำศัพท์ฝังตัว: TH {th_words} คำ | EN {en_words} คำ\n\
         Startup (HKCU\\Run): {}\n\
         ความเป็นส่วนตัว: Zero Network / ไม่บันทึกคีย์สโตรกลงดิสก์\n\n\
         หมายเหตุ UIPI: ในโหมดผู้ใช้ทั่วไป Windows ไม่อนุญาตให้แก้ไขข้อความ\n\
         ในหน้าต่างที่เปิดแบบ Run as Administrator\n\n\
         License: MIT © 2026 {APP_AUTHOR}\n\n\
         อัปเดต: คลิกขวาที่ไอคอน → ตรวจสอบเวอร์ชันใหม่ (เปิดหน้า GitHub Releases)",
        if startup_on {
            "เปิดอยู่"
        } else {
            "ปิดอยู่"
        }
    );
    let title = to_wide(&format!("เกี่ยวกับ {APP_NAME}"));
    let body = to_wide(&text);
    unsafe {
        MessageBoxW(
            hwnd,
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn append_str(
    menu: windows_sys::Win32::UI::WindowsAndMessaging::HMENU,
    flags: u32,
    id: usize,
    text: &str,
) {
    let w = to_wide(text);
    unsafe {
        AppendMenuW(menu, flags, id, w.as_ptr());
    }
}

fn append_check(
    menu: windows_sys::Win32::UI::WindowsAndMessaging::HMENU,
    id: usize,
    text: &str,
    checked: bool,
) {
    let flag = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    append_str(menu, flag, id, text);
}

/// Extract the best-matching image frame from a PNG-in-ICO byte slice.
fn load_ico_bytes(bytes: &[u8], target_size: u8) -> HICON {
    if bytes.len() < 6 {
        return ptr::null_mut();
    }
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    if bytes.len() < 6 + count * 16 || count == 0 {
        return ptr::null_mut();
    }
    let mut best_idx = 0usize;
    let mut best_diff = i32::MAX;
    for i in 0..count {
        let base = 6 + i * 16;
        let w = if bytes[base] == 0 {
            256i32
        } else {
            bytes[base] as i32
        };
        let diff = (w - target_size as i32).abs();
        if diff < best_diff {
            best_diff = diff;
            best_idx = i;
        }
    }
    let base = 6 + best_idx * 16;
    let size = u32::from_le_bytes([
        bytes[base + 8],
        bytes[base + 9],
        bytes[base + 10],
        bytes[base + 11],
    ]) as usize;
    let off = u32::from_le_bytes([
        bytes[base + 12],
        bytes[base + 13],
        bytes[base + 14],
        bytes[base + 15],
    ]) as usize;
    if off + size > bytes.len() {
        return ptr::null_mut();
    }
    unsafe {
        CreateIconFromResourceEx(
            bytes[off..off + size].as_ptr(),
            size as u32,
            1,
            0x0003_0000,
            target_size as i32,
            target_size as i32,
            LR_DEFAULTCOLOR,
        )
    }
}
