use crate::win32::context::query_live_foreground;
use crate::win32::input::send_shortcut;
use crate::win32::to_wide;
use sls::config::{FallbackShortcut, Lang, SwitchMethod};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_SZ,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, LoadKeyboardLayoutW, HKL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_INPUTLANGCHANGEREQUEST};

// Packed state: bits 2..63 = monotonic generation, bits 0..1 = desired lang (0 = none, 1 = En, 2 = Th).
static LAYOUT_STATE: AtomicU64 = AtomicU64::new(0);

#[inline]
fn encode_lang(lang: Lang) -> u8 {
    match lang {
        Lang::En => 1,
        Lang::Th => 2,
    }
}

#[inline]
fn bump_state(desired: u8) -> u64 {
    let mut cur = LAYOUT_STATE.load(Ordering::Acquire);
    loop {
        let next_gen = (cur >> 2).wrapping_add(1);
        let next = (next_gen << 2) | (desired as u64 & 0b11);
        match LAYOUT_STATE.compare_exchange_weak(cur, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return next,
            Err(actual) => cur = actual,
        }
    }
}

#[inline]
pub fn request_layout(target: Lang) -> u64 {
    bump_state(encode_lang(target))
}

#[inline]
pub fn cancel_pending_layout() {
    bump_state(0);
}

#[inline]
fn finish_layout(my_state: u64) {
    let cleared = my_state & !0b11;
    let _ = LAYOUT_STATE.compare_exchange(my_state, cleared, Ordering::AcqRel, Ordering::Acquire);
}

struct LayoutGuard(u64);

impl Drop for LayoutGuard {
    fn drop(&mut self) {
        finish_layout(self.0);
    }
}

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
    let my_state = LAYOUT_STATE.load(Ordering::Acquire);
    let desired = (my_state & 0b11) as u8;
    // Abort immediately if a newer layout switch for another language superseded this one.
    if desired != 0 && desired != want {
        return false;
    }
    let _guard = LayoutGuard(my_state);

    let (hwnd, focus_hwnd, curr_lang, _) = query_live_foreground();
    if curr_lang == Some(target) || hwnd.is_null() {
        return true;
    }

    let still_valid = || LAYOUT_STATE.load(Ordering::Acquire) == my_state;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_state_transitions_are_atomic_and_non_stale() {
        let th_state = request_layout(Lang::Th);
        assert_eq!((LAYOUT_STATE.load(Ordering::Acquire) & 0b11) as u8, 2);

        // Finishing the current request clears the desired language to 0.
        finish_layout(th_state);
        assert_eq!((LAYOUT_STATE.load(Ordering::Acquire) & 0b11) as u8, 0);

        // A stale finish must not clear a newer request.
        let old_th = request_layout(Lang::Th);
        let new_en = request_layout(Lang::En);
        assert_ne!(old_th, new_en);
        finish_layout(old_th);
        assert_eq!(LAYOUT_STATE.load(Ordering::Acquire), new_en);

        finish_layout(new_en);
        assert_eq!((LAYOUT_STATE.load(Ordering::Acquire) & 0b11) as u8, 0);

        // Cancel invalidates the previous state and leaves desired lang at 0.
        let en_state = request_layout(Lang::En);
        cancel_pending_layout();
        let cur = LAYOUT_STATE.load(Ordering::Acquire);
        assert_ne!(cur, en_state);
        assert_eq!((cur & 0b11) as u8, 0);
    }
}
