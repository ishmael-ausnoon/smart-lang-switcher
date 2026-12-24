use sls::config::Lang;
use std::path::Path;
use std::ptr;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, GUITHREADINFO, GWL_STYLE, WS_CAPTION,
};

const ES_PASSWORD: isize = 0x0020;

#[derive(Debug, Clone)]
pub struct ForegroundInfo {
    pub hwnd: isize,
    pub lang: Option<Lang>,
    pub exe_name: String,
    pub is_fullscreen: bool,
    pub is_password: bool,
}

#[derive(Default)]
pub struct ContextCache {
    last_hwnd: isize,
    last_exe: String,
    last_fullscreen: bool,
}

impl ContextCache {
    pub fn query(&mut self) -> ForegroundInfo {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return ForegroundInfo {
                hwnd: 0,
                lang: None,
                exe_name: String::new(),
                is_fullscreen: false,
                is_password: false,
            };
        }

        let mut pid = 0u32;
        let tid = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        let mut focus_hwnd = hwnd;

        let mut gti: GUITHREADINFO = unsafe { std::mem::zeroed() };
        gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if tid != 0 && unsafe { GetGUIThreadInfo(tid, &mut gti) } != 0 && !gti.hwndFocus.is_null() {
            focus_hwnd = gti.hwndFocus;
        }

        let hkl = unsafe {
            let focus_tid = if !focus_hwnd.is_null() {
                GetWindowThreadProcessId(focus_hwnd, ptr::null_mut())
            } else {
                tid
            };
            GetKeyboardLayout(if focus_tid != 0 { focus_tid } else { tid })
        } as usize;
        let primary = (hkl & 0xFFFF) & 0x03FF;
        let lang = match primary {
            0x1E => Some(Lang::Th),
            0x09 => Some(Lang::En),
            _ => None,
        };

        let hwnd_val = hwnd as isize;
        if hwnd_val != self.last_hwnd {
            self.last_hwnd = hwnd_val;
            self.last_exe = query_exe_name(pid);
            self.last_fullscreen = is_fullscreen_window(hwnd);
        }

        let is_password = is_password_control(focus_hwnd);

        ForegroundInfo {
            hwnd: hwnd_val,
            lang,
            exe_name: self.last_exe.clone(),
            is_fullscreen: self.last_fullscreen,
            is_password,
        }
    }

    pub fn invalidate(&mut self) {
        self.last_hwnd = 0;
    }
}

pub fn query_live_foreground() -> (HWND, HWND, Option<Lang>, String) {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return (ptr::null_mut(), ptr::null_mut(), None, String::new());
    }
    let mut pid = 0u32;
    let tid = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    let mut focus_hwnd = hwnd;
    let mut gti: GUITHREADINFO = unsafe { std::mem::zeroed() };
    gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
    if tid != 0 && unsafe { GetGUIThreadInfo(tid, &mut gti) } != 0 && !gti.hwndFocus.is_null() {
        focus_hwnd = gti.hwndFocus;
    }
    let hkl = unsafe {
        let focus_tid = if !focus_hwnd.is_null() {
            GetWindowThreadProcessId(focus_hwnd, ptr::null_mut())
        } else {
            tid
        };
        GetKeyboardLayout(if focus_tid != 0 { focus_tid } else { tid })
    } as usize;
    let primary = (hkl & 0xFFFF) & 0x03FF;
    let lang = match primary {
        0x1E => Some(Lang::Th),
        0x09 => Some(Lang::En),
        _ => None,
    };
    let exe_name = query_exe_name(pid);
    (hwnd, focus_hwnd, lang, exe_name)
}

fn query_exe_name(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    let hproc = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if hproc.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(hproc) };
    if ok == 0 {
        return String::new();
    }
    let full = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&full)
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

fn is_password_control(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    let mut cls = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32) };
    if n <= 0 {
        return false;
    }
    let class_name = String::from_utf16_lossy(&cls[..n as usize]).to_ascii_lowercase();
    if class_name.contains("edit") || class_name.contains("textbox") {
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
        if (style & ES_PASSWORD) != 0 {
            return true;
        }
    }
    class_name.contains("password")
}

pub fn is_fullscreen_window(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    let mut cls = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32) };
    if n > 0 {
        let name = String::from_utf16_lossy(&cls[..n as usize]);
        if matches!(
            name.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
    }
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    if (style & WS_CAPTION) != 0 {
        return false;
    }
    let mut wrect: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetWindowRect(hwnd, &mut wrect) } == 0 {
        return false;
    }
    let mon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if mon.is_null() {
        return false;
    }
    let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(mon, &mut mi) } == 0 {
        return false;
    }
    let mr = mi.rcMonitor;
    wrect.left <= mr.left
        && wrect.top <= mr.top
        && wrect.right >= mr.right
        && wrect.bottom >= mr.bottom
}

pub fn get_caret_screen_pos() -> Option<(i32, i32)> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    let mut pid = 0u32;
    let tid = unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if tid == 0 {
        return None;
    }
    let mut gti: GUITHREADINFO = unsafe { std::mem::zeroed() };
    gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
    if unsafe { GetGUIThreadInfo(tid, &mut gti) } != 0 && !gti.hwndCaret.is_null() {
        let mut pt = POINT {
            x: gti.rcCaret.right,
            y: gti.rcCaret.bottom,
        };
        if unsafe { ClientToScreen(gti.hwndCaret, &mut pt) } != 0 && pt.x > 0 && pt.y > 0 {
            return Some((pt.x, pt.y));
        }
    }
    None
}
