use std::path::Path;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDNO, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK,
    MB_SETFOREGROUND, MB_TOPMOST, MB_YESNOCANCEL, SW_SHOWNORMAL,
};

use crate::to_wide;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictChoice {
    Overwrite,
    KeepBoth,
    Cancel,
}

pub fn show_conflict_dialog(title: &str, body: &str) -> ConflictChoice {
    let t = to_wide(title);
    let b = to_wide(body);
    let res = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            b.as_ptr(),
            t.as_ptr(),
            MB_YESNOCANCEL | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST,
        )
    };
    match res {
        IDYES => ConflictChoice::Overwrite,
        IDNO => ConflictChoice::KeepBoth,
        _ => ConflictChoice::Cancel,
    }
}

pub fn show_info_dialog(title: &str, body: &str) {
    let t = to_wide(title);
    let b = to_wide(body);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            b.as_ptr(),
            t.as_ptr(),
            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

pub fn show_warning_dialog(title: &str, body: &str) {
    let t = to_wide(title);
    let b = to_wide(body);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            b.as_ptr(),
            t.as_ptr(),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

pub fn open_path_in_explorer(path: &Path) -> Result<(), String> {
    let verb = to_wide("open");
    let target = to_wide(&path.to_string_lossy());
    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (res as isize) <= 32 {
        Err(format!("ShellExecuteW failed with code {}", res as isize))
    } else {
        Ok(())
    }
}
