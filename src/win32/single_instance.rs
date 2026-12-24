use crate::win32::to_wide;
use std::ptr;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, EVENT_MODIFY_STATE,
};

const MUTEX_NAME: &str = "Local\\SmartLangSwitcher_SingleInstance";
const RELOAD_EVENT: &str = "Local\\SmartLangSwitcher_ReloadEvent";
const QUIT_EVENT: &str = "Local\\SmartLangSwitcher_QuitEvent";

pub struct InstanceGuard {
    mutex: HANDLE,
    pub reload_event: HANDLE,
    pub quit_event: HANDLE,
}

unsafe impl Send for InstanceGuard {}
unsafe impl Sync for InstanceGuard {}

impl InstanceGuard {
    pub fn acquire() -> Result<Self, ()> {
        let name = to_wide(MUTEX_NAME);
        let mutex = unsafe { CreateMutexW(ptr::null(), 0, name.as_ptr()) };
        if mutex.is_null() {
            return Err(());
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(mutex) };
            return Err(());
        }
        let reload_name = to_wide(RELOAD_EVENT);
        let quit_name = to_wide(QUIT_EVENT);
        let reload_event = unsafe { CreateEventW(ptr::null(), 0, 0, reload_name.as_ptr()) };
        let quit_event = unsafe { CreateEventW(ptr::null(), 0, 0, quit_name.as_ptr()) };
        Ok(Self {
            mutex,
            reload_event,
            quit_event,
        })
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.reload_event.is_null() {
                CloseHandle(self.reload_event);
            }
            if !self.quit_event.is_null() {
                CloseHandle(self.quit_event);
            }
            if !self.mutex.is_null() {
                CloseHandle(self.mutex);
            }
        }
    }
}

pub fn is_running() -> bool {
    let name = to_wide(MUTEX_NAME);
    let h = unsafe { CreateMutexW(ptr::null(), 0, name.as_ptr()) };
    if h.is_null() {
        return false;
    }
    let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    unsafe { CloseHandle(h) };
    exists
}

pub fn signal_reload() -> bool {
    signal_named_event(RELOAD_EVENT)
}

pub fn signal_quit() -> bool {
    signal_named_event(QUIT_EVENT)
}

fn signal_named_event(name_str: &str) -> bool {
    let name = to_wide(name_str);
    let h = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
    if h.is_null() {
        return false;
    }
    let ok = unsafe { SetEvent(h) } != 0;
    unsafe { CloseHandle(h) };
    ok
}
