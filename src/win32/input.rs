use sls::config::FallbackShortcut;
use sls::core::keymap::{
    VK_BACK, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_OEM_3, VK_RETURN, VK_RSHIFT, VK_SPACE,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE,
};

pub const MAGIC_EXTRA_INFO: usize = 0x51A7_74A2;

#[inline]
fn make_vk_input(vk: u32, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk as u16,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: MAGIC_EXTRA_INFO,
            },
        },
    }
}

#[inline]
fn make_unicode_unit(unit: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: unit,
                dwFlags: KEYEVENTF_UNICODE | if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: MAGIC_EXTRA_INFO,
            },
        },
    }
}

fn send_atomic(seq: &[INPUT]) {
    if seq.is_empty() {
        return;
    }
    unsafe {
        SendInput(
            seq.len() as u32,
            seq.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

fn shift_release_guard() -> (Vec<INPUT>, Vec<INPUT>) {
    let mut ups = Vec::with_capacity(2);
    let mut downs = Vec::with_capacity(2);
    for vk in [VK_LSHIFT, VK_RSHIFT] {
        let down = unsafe { GetAsyncKeyState(vk as i32) as u16 & 0x8000 } != 0;
        if down {
            ups.push(make_vk_input(vk, true));
            downs.push(make_vk_input(vk, false));
        }
    }
    (ups, downs)
}

pub fn send_replace_and_optional_key(backspaces: usize, text: &str, trailing_vk: Option<u32>) {
    let (ups, downs) = shift_release_guard();
    let mut seq = Vec::with_capacity(ups.len() + backspaces * 2 + text.len() * 2 + downs.len() + 2);
    seq.extend(ups);
    for _ in 0..backspaces {
        seq.push(make_vk_input(VK_BACK, false));
        seq.push(make_vk_input(VK_BACK, true));
    }
    for unit in text.encode_utf16() {
        seq.push(make_unicode_unit(unit, false));
        seq.push(make_unicode_unit(unit, true));
    }
    if let Some(vk) = trailing_vk {
        seq.push(make_vk_input(vk, false));
        seq.push(make_vk_input(vk, true));
    }
    seq.extend(downs);
    send_atomic(&seq);
}

pub fn send_unicode_chars(text: &str) {
    let mut seq = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        seq.push(make_unicode_unit(unit, false));
        seq.push(make_unicode_unit(unit, true));
    }
    send_atomic(&seq);
}

pub fn send_single_vk(vk: u32) {
    let (ups, downs) = if vk == VK_BACK || vk == VK_RETURN {
        shift_release_guard()
    } else {
        (Vec::new(), Vec::new())
    };
    let mut seq = Vec::with_capacity(ups.len() + 2 + downs.len());
    seq.extend(ups);
    seq.push(make_vk_input(vk, false));
    seq.push(make_vk_input(vk, true));
    seq.extend(downs);
    send_atomic(&seq);
}

pub fn send_ctrl_combo(vk: u32) {
    let (ups, _) = shift_release_guard();
    let mut seq = Vec::with_capacity(ups.len() + 4);
    seq.extend(ups);
    seq.push(make_vk_input(VK_LCONTROL, false));
    seq.push(make_vk_input(vk, false));
    seq.push(make_vk_input(vk, true));
    seq.push(make_vk_input(VK_LCONTROL, true));
    send_atomic(&seq);
}

pub fn send_shortcut(shortcut: FallbackShortcut) {
    match shortcut {
        FallbackShortcut::WinSpace => send_atomic(&[
            make_vk_input(VK_LWIN, false),
            make_vk_input(VK_SPACE, false),
            make_vk_input(VK_SPACE, true),
            make_vk_input(VK_LWIN, true),
        ]),
        FallbackShortcut::AltShift => send_atomic(&[
            make_vk_input(VK_LMENU, false),
            make_vk_input(VK_LSHIFT, false),
            make_vk_input(VK_LSHIFT, true),
            make_vk_input(VK_LMENU, true),
        ]),
        FallbackShortcut::Grave => send_atomic(&[
            make_vk_input(VK_OEM_3, false),
            make_vk_input(VK_OEM_3, true),
        ]),
        FallbackShortcut::None => {}
    }
}
