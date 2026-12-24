use crate::win32::context::query_live_foreground;
use crate::win32::input::send_shortcut;
use crate::win32::to_wide;
use sls::config::{FallbackShortcut, Lang, SwitchMethod};
use std::ptr;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;

static LAYOUT_GEN: AtomicU64 = AtomicU64::new(0);
// 0 = none/cancelled, 1 = En, 2 = Th
static DESIRED_LANG: AtomicU8 = AtomicU8::new(0);

#[inline]
fn encode_lang(lang: Lang) -> u8 {
    match lang {
        Lang::En => 1,
        Lang::Th => 2,
    }
}

#[inline]
pub fn request_layout(target: Lang) -> u64 {
    DESIRED_LANG.store(encode_lang(target), Ordering::Release);
    LAYOUT_GEN.fetch_add(1, Ordering::AcqRel).wrapping_add(1)
}

#[inline]
pub fn cancel_pending_layout() {
    DESIRED_LANG.store(0, Ordering::Release);
    LAYOUT_GEN.fetch_add(1, Ordering::AcqRel);
}
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_SZ,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, LoadKeyboardLayoutW, HKL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_INPUTLANGCHANGEREQUEST};

/// Returns `true` when Windows is configured to use Grave Accent (`~` / `VK_OEM_3`)
/// as the input-language toggle key (`HKCU\Keyboard Layout\Toggle` -> `"4"`).
pub fn is_grave_toggle_key() -> bool {
    let key_path = to_wide("Keyboard Layout\\Toggle");
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            key_path.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    let found = query_reg_str(hkey, "Hotkey").as_deref() == Some("4")
        || query_reg_str(hkey, "Language Hotkey").as_deref() == Some("4");
    unsafe { RegCloseKey(hkey) };
    found
}

fn query_reg_str(hkey: HKEY, name: &str) -> Option<String> {
    let val_name = to_wide(name);
    let mut buf = [0u16; 32];
    let mut byte_len = (buf.len() * 2) as u32;
    let mut reg_type = 0u32;
    let res = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            ptr::null(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    if res != ERROR_SUCCESS || reg_type != REG_SZ {
        return None;
    }
    let chars = (byte_len as usize) / 2;
    let end = buf[..chars].iter().position(|&c| c == 0).unwrap_or(chars);
    Some(String::from_utf16_lossy(&buf[..end]).trim().to_string())
}

pub fn find_installed_hkl(target: Lang) -> Option<HKL> {
    let target_primary = match target {
        Lang::Th => 0x1Eusize,
        Lang::En => 0x09usize,
    };
    let count = unsafe { GetKeyboardLayoutList(0, ptr::null_mut()) };
    if count > 0 {
        let mut arr = vec![ptr::null_mut() as HKL; count as usize];
        let got = unsafe { GetKeyboardLayoutList(count, arr.as_mut_ptr()) };
        for &hkl in arr.iter().take(got.max(0) as usize) {
            if ((hkl as usize) & 0x03FF) == target_primary {
                return Some(hkl);
            }
        }
    }
    let lcid = match target {
        Lang::Th => "0000041E",
        Lang::En => "00000409",
    };
    let w = to_wide(lcid);
    let loaded = unsafe { LoadKeyboardLayoutW(w.as_ptr(), 1) };
    if loaded.is_null() {
        None
    } else {
        Some(loaded)
    }
}

pub fn switch_os_layout(target: Lang, method: SwitchMethod, fallback: FallbackShortcut) -> bool {
    let want = encode_lang(target);
    let my_gen = LAYOUT_GEN.load(Ordering::Acquire);
    let desired = DESIRED_LANG.load(Ordering::Acquire);
    // Abort immediately if the user cancelled or a newer layout switch superseded this one.
    if desired != 0 && desired != want {
        return false;
    }

    let (hwnd, focus_hwnd, curr_lang, _) = query_live_foreground();
    if curr_lang == Some(target) || hwnd.is_null() {
        return true;
    }

    let still_valid = || {
        LAYOUT_GEN.load(Ordering::Acquire) == my_gen
            && matches!(DESIRED_LANG.load(Ordering::Acquire), d if d == want || d == 0)
    };

    let poll_until_target = |max_ms: u64| -> Option<bool> {
        let steps = (max_ms / 8).max(1);
        for _ in 0..steps {
            thread::sleep(Duration::from_millis(8));
            if !still_valid() {
                return None; // cancelled / superseded
            }
            if query_live_foreground().2 == Some(target) {
                return Some(true);
            }
        }
        Some(false)
    };

    match method {
        SwitchMethod::Auto => {
            if !still_valid() {
                return false;
            }
            if let Some(hkl) = find_installed_hkl(target) {
                unsafe {
                    if !focus_hwnd.is_null() {
                        PostMessageW(focus_hwnd, WM_INPUTLANGCHANGEREQUEST, 0, hkl as isize);
                    }
                    if focus_hwnd != hwnd {
                        PostMessageW(hwnd, WM_INPUTLANGCHANGEREQUEST, 0, hkl as isize);
                    }
                }
            }
            match poll_until_target(120) {
                Some(true) => return true,
                None => return false,
                Some(false) => {}
            }
            if fallback != FallbackShortcut::None && still_valid() {
                if query_live_foreground().2 == Some(target) {
                    return true;
                }
                send_shortcut(fallback);
                return matches!(poll_until_target(80), Some(true));
            }
            false
        }
        SwitchMethod::Grave => {
            if !still_valid() {
                return false;
            }
            send_shortcut(FallbackShortcut::Grave);
            matches!(poll_until_target(80), Some(true))
        }
        SwitchMethod::AltShift => {
            if !still_valid() {
                return false;
            }
            send_shortcut(FallbackShortcut::AltShift);
            matches!(poll_until_target(80), Some(true))
        }
        SwitchMethod::WinSpace => {
            if !still_valid() {
                return false;
            }
            send_shortcut(FallbackShortcut::WinSpace);
            matches!(poll_until_target(80), Some(true))
        }
    }
}
