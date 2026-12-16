use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_COPYDATA};

pub const IPC_SKIN_SAVED: u32 = 1;
pub const IPC_APPLY_SKIN: u32 = 2;
pub const IPC_ADD_CHARACTER: u32 = 3;
pub const IPC_LANG_CHANGED: u32 = 4;
pub const IPC_IMPORT_PATH: u32 = 5;
pub const IPC_SKIN_DELETED: u32 = 6;

pub fn send_ipc_message(target_hwnd: isize, tag: u32, payload: &str) {
    if target_hwnd == 0 {
        return;
    }
    let bytes = payload.as_bytes();
    let cds = COPYDATASTRUCT {
        dwData: tag as usize,
        cbData: bytes.len() as u32,
        lpData: bytes.as_ptr() as *mut _,
    };
    unsafe {
        SendMessageW(
            target_hwnd as HWND,
            WM_COPYDATA,
            0 as WPARAM,
            &cds as *const COPYDATASTRUCT as LPARAM,
        );
    }
}
