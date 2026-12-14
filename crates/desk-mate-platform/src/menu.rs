use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, PostMessageW, SetForegroundWindow, TrackPopupMenu,
    HMENU, MF_CHECKED, MF_DISABLED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
};

use crate::to_wide;

pub enum MenuItem {
    Action {
        id: u32,
        label: String,
        checked: bool,
        enabled: bool,
    },
    Submenu {
        label: String,
        items: Vec<MenuItem>,
    },
    Separator,
}

pub fn show_popup_menu(owner_hwnd_raw: isize, x: i32, y: i32, items: &[MenuItem]) -> Option<u32> {
    let owner = owner_hwnd_raw as HWND;
    unsafe {
        let root = CreatePopupMenu();
        if root.is_null() {
            return None;
        }
        append_items(root, items);
        SetForegroundWindow(owner);
        let cmd = TrackPopupMenu(
            root,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
            x,
            y,
            0,
            owner,
            std::ptr::null(),
        );
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(root);
        if cmd == 0 {
            None
        } else {
            Some(cmd as u32)
        }
    }
}

unsafe fn append_items(menu: HMENU, items: &[MenuItem]) {
    for item in items {
        match item {
            MenuItem::Separator => {
                AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            }
            MenuItem::Action {
                id,
                label,
                checked,
                enabled,
            } => {
                let mut flags = MF_STRING;
                flags |= if *checked { MF_CHECKED } else { MF_UNCHECKED };
                if !*enabled {
                    flags |= MF_DISABLED | MF_GRAYED;
                }
                let w = to_wide(label);
                AppendMenuW(menu, flags, *id as usize, w.as_ptr());
            }
            MenuItem::Submenu { label, items: sub } => {
                let sub_menu = CreatePopupMenu();
                if !sub_menu.is_null() {
                    append_items(sub_menu, sub);
                    let w = to_wide(label);
                    AppendMenuW(menu, MF_POPUP, sub_menu as usize, w.as_ptr());
                }
            }
        }
    }
}
