use crate::win32::context::get_caret_screen_pos;
use crate::win32::to_wide;
use sls::config::OsdMode;
use std::ptr;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    FrameRect, GetDC, GetMonitorInfoW, GetTextExtentPoint32W, InvalidateRect, MonitorFromPoint,
    ReleaseDC, SelectObject, SetBkMode, SetTextColor, DT_CENTER, DT_NOCLIP, DT_SINGLELINE,
    DT_VCENTER, FW_BOLD, HFONT, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, KillTimer, RegisterClassW,
    SetLayeredWindowAttributes, SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW,
    HWND_TOPMOST, LWA_ALPHA, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SW_HIDE,
    SW_SHOWNOACTIVATE, WM_DESTROY, WM_ERASEBKGND, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const OSD_CLASS: &str = "SLS_MiniOSD_Wnd";
const TIMER_HIDE: usize = 1;

const BG_COLOR: COLORREF = rgb(0x0F, 0x17, 0x2A);
const GREEN_COLOR: COLORREF = rgb(0x10, 0xB9, 0x81);
const AMBER_COLOR: COLORREF = rgb(0xF5, 0x9E, 0x0B);
const INFO_COLOR: COLORREF = rgb(0x38, 0xBD, 0xF8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsdTone {
    Green,
    Amber,
    Info,
}

impl OsdTone {
    fn color(self) -> COLORREF {
        match self {
            OsdTone::Green => GREEN_COLOR,
            OsdTone::Amber => AMBER_COLOR,
            OsdTone::Info => INFO_COLOR,
        }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

struct OsdState {
    text: String,
    tone: OsdTone,
    font: isize,
}

static OSD_STATE: Mutex<Option<OsdState>> = Mutex::new(None);

pub struct MiniOsd {
    hwnd: HWND,
    font: HFONT,
}

impl MiniOsd {
    pub fn create() -> Option<Self> {
        let hinst = unsafe { GetModuleHandleW(ptr::null()) };
        let cls = to_wide(OSD_CLASS);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(osd_wnd_proc),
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

        let ex_style =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                cls.as_ptr(),
                cls.as_ptr(),
                WS_POPUP,
                0,
                0,
                160,
                32,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, 236, LWA_ALPHA);
        }

        let face = to_wide("Leelawadee UI");
        let font = unsafe {
            CreateFontW(
                -15,
                0,
                0,
                0,
                FW_BOLD as i32,
                0,
                0,
                0,
                1, // DEFAULT_CHARSET
                0,
                0,
                5, // CLEARTYPE_QUALITY
                0,
                face.as_ptr(),
            )
        };
        if let Ok(mut guard) = OSD_STATE.lock() {
            *guard = Some(OsdState {
                text: String::new(),
                tone: OsdTone::Info,
                font: font as isize,
            });
        }
        Some(Self { hwnd, font })
    }

    pub fn show(&self, text: &str, tone: OsdTone, mode: OsdMode) {
        if mode == OsdMode::Off || self.hwnd.is_null() {
            return;
        }
        if let Ok(mut guard) = OSD_STATE.lock() {
            if let Some(st) = guard.as_mut() {
                st.text = text.to_string();
                st.tone = tone;
            }
        }

        let wide = to_wide(text);
        let text_len = wide.len().saturating_sub(1) as i32;
        let (w, h) = unsafe {
            let hdc = GetDC(self.hwnd);
            let old = if !self.font.is_null() {
                SelectObject(hdc, self.font as _)
            } else {
                ptr::null_mut()
            };
            let mut sz: SIZE = std::mem::zeroed();
            GetTextExtentPoint32W(hdc, wide.as_ptr(), text_len, &mut sz);
            if !old.is_null() {
                SelectObject(hdc, old);
            }
            ReleaseDC(self.hwnd, hdc);
            ((sz.cx + 26).max(96), (sz.cy + 14).max(30))
        };

        let (x, y) = compute_position(w, h, mode);
        unsafe {
            SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
            InvalidateRect(self.hwnd, ptr::null(), 1);
            ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            KillTimer(self.hwnd, TIMER_HIDE);
            SetTimer(self.hwnd, TIMER_HIDE, 1650, None);
        }
    }

    pub fn hide(&self) {
        if !self.hwnd.is_null() {
            unsafe {
                KillTimer(self.hwnd, TIMER_HIDE);
                ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }
}

impl Drop for MiniOsd {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_null() {
                DestroyWindow(self.hwnd);
            }
            if !self.font.is_null() {
                DeleteObject(self.font as _);
            }
        }
    }
}

fn compute_position(w: i32, h: i32, mode: OsdMode) -> (i32, i32) {
    let mut work: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as _, 0);
    }

    if mode == OsdMode::Caret {
        if let Some((cx, cy)) = get_caret_screen_pos() {
            let pt = POINT { x: cx, y: cy };
            let mon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
            let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if !mon.is_null() && unsafe { GetMonitorInfoW(mon, &mut mi) } != 0 {
                let wr = mi.rcWork;
                let x = (cx + 10).clamp(wr.left + 8, (wr.right - w - 8).max(wr.left + 8));
                let y = (cy + 10).clamp(wr.top + 8, (wr.bottom - h - 8).max(wr.top + 8));
                return (x, y);
            }
        }
    }

    let x = (work.right - w - 20).max(work.left + 8);
    let y = (work.bottom - h - 20).max(work.top + 8);
    (x, y)
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            if wparam == TIMER_HIDE {
                KillTimer(hwnd, TIMER_HIDE);
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);

            let bg_brush = CreateSolidBrush(BG_COLOR);
            FillRect(hdc, &rc, bg_brush);
            DeleteObject(bg_brush as _);

            if let Ok(guard) = OSD_STATE.lock() {
                if let Some(st) = guard.as_ref() {
                    let accent = st.tone.color();
                    let border_brush = CreateSolidBrush(accent);
                    FrameRect(hdc, &rc, border_brush);
                    DeleteObject(border_brush as _);

                    SetBkMode(hdc, TRANSPARENT as i32);
                    SetTextColor(hdc, accent);
                    let font = st.font as HFONT;
                    let old_font = if !font.is_null() {
                        SelectObject(hdc, font as _)
                    } else {
                        ptr::null_mut()
                    };
                    let mut wide = to_wide(&st.text);
                    let len = wide.len().saturating_sub(1) as i32;
                    DrawTextW(
                        hdc,
                        wide.as_mut_ptr(),
                        len,
                        &mut rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                    );
                    if !old_font.is_null() {
                        SelectObject(hdc, old_font);
                    }
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => 0,
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[allow(dead_code)]
pub fn hide_osd_window(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
        SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}
