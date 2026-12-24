pub mod app;
pub mod clipboard;
pub mod context;
pub mod hook;
pub mod input;
pub mod layout;
pub mod osd;
pub mod single_instance;
pub mod startup;
pub mod tray;
pub mod worker;

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
