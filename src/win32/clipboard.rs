use std::ptr;
use std::thread;
use std::time::Duration;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;

pub fn sequence_number() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

pub fn read_text() -> Option<String> {
    for _ in 0..5 {
        if unsafe { OpenClipboard(ptr::null_mut()) } != 0 {
            let result = unsafe {
                let handle = GetClipboardData(CF_UNICODETEXT);
                if handle.is_null() {
                    None
                } else {
                    let ptr = GlobalLock(handle) as *const u16;
                    if ptr.is_null() {
                        None
                    } else {
                        let mut len = 0usize;
                        while *ptr.add(len) != 0 {
                            len += 1;
                        }
                        let slice = std::slice::from_raw_parts(ptr, len);
                        let text = String::from_utf16_lossy(slice);
                        GlobalUnlock(handle);
                        Some(text)
                    }
                }
            };
            unsafe { CloseClipboard() };
            return result;
        }
        thread::sleep(Duration::from_millis(15));
    }
    None
}

pub fn write_text(text: &str) -> bool {
    let data: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = data.len() * 2;
    for _ in 0..5 {
        if unsafe { OpenClipboard(ptr::null_mut()) } != 0 {
            let ok = unsafe {
                EmptyClipboard();
                let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
                if hmem.is_null() {
                    false
                } else {
                    let ptr = GlobalLock(hmem) as *mut u16;
                    if ptr.is_null() {
                        false
                    } else {
                        ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
                        GlobalUnlock(hmem);
                        !SetClipboardData(CF_UNICODETEXT, hmem).is_null()
                    }
                }
            };
            unsafe { CloseClipboard() };
            return ok;
        }
        thread::sleep(Duration::from_millis(15));
    }
    false
}
