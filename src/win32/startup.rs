use crate::win32::to_wide;
use std::ptr;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "SmartLangSwitcher";

pub fn install() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot locate executable: {e}"))?;
    let cmd = format!("\"{}\" --background", exe.display());
    let key_path = to_wide(RUN_KEY_PATH);
    let val_name = to_wide(VALUE_NAME);
    let val_data = to_wide(&cmd);

    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            key_path.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("RegOpenKeyExW failed: {status}"));
    }
    let bytes_len = (val_data.len() * 2) as u32;
    let res = unsafe {
        RegSetValueExW(
            hkey,
            val_name.as_ptr(),
            0,
            REG_SZ,
            val_data.as_ptr() as *const u8,
            bytes_len,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if res != ERROR_SUCCESS {
        return Err(format!("RegSetValueExW failed: {res}"));
    }
    Ok(cmd)
}

pub fn uninstall() -> Result<(), String> {
    let key_path = to_wide(RUN_KEY_PATH);
    let val_name = to_wide(VALUE_NAME);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            key_path.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("RegOpenKeyExW failed: {status}"));
    }
    let _ = unsafe { RegDeleteValueW(hkey, val_name.as_ptr()) };
    unsafe { RegCloseKey(hkey) };
    Ok(())
}

pub fn query() -> Option<String> {
    let key_path = to_wide(RUN_KEY_PATH);
    let val_name = to_wide(VALUE_NAME);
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
        return None;
    }
    let mut buf = vec![0u16; 1024];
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
    unsafe { RegCloseKey(hkey) };
    if res != ERROR_SUCCESS || reg_type != REG_SZ {
        return None;
    }
    let chars = (byte_len as usize) / 2;
    let end = buf[..chars].iter().position(|&c| c == 0).unwrap_or(chars);
    Some(String::from_utf16_lossy(&buf[..end]))
}

pub fn is_enabled() -> bool {
    query().is_some()
}
