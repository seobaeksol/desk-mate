use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

use desk_mate_core::KeyKind;
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_SYSKEYDOWN,
};

thread_local! {
    static KEY_CALLBACK: RefCell<Option<Box<dyn FnMut(KeyKind)>>> = RefCell::new(None);
    static ACTIVE_HOOK: RefCell<isize> = const { RefCell::new(0) };
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if code >= 0 && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN) {
            let info = &*(lparam as *const KBDLLHOOKSTRUCT);
            // Classify immediately inside hook callback; raw vkCode never leaves this boundary.
            let kind = KeyKind::from_vk(info.vkCode as i32);
            KEY_CALLBACK.with(|cb| {
                if let Ok(mut guard) = cb.try_borrow_mut() {
                    if let Some(ref mut f) = *guard {
                        f(kind);
                    }
                }
            });
        }
    }));
    let hook = ACTIVE_HOOK.with(|h| *h.borrow()) as HHOOK;
    CallNextHookEx(hook, code, wparam, lparam)
}

pub struct GlobalKeyHook {
    hook: HHOOK,
}

impl GlobalKeyHook {
    pub fn start(callback: Box<dyn FnMut(KeyKind)>) -> Option<Self> {
        KEY_CALLBACK.with(|cb| {
            *cb.borrow_mut() = Some(callback);
        });
        let hook = unsafe {
            let hmod = GetModuleHandleW(std::ptr::null());
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hmod, 0)
        };
        if hook.is_null() {
            KEY_CALLBACK.with(|cb| {
                *cb.borrow_mut() = None;
            });
            return None;
        }
        ACTIVE_HOOK.with(|h| {
            *h.borrow_mut() = hook as isize;
        });
        Some(Self { hook })
    }
}

impl Drop for GlobalKeyHook {
    fn drop(&mut self) {
        unsafe {
            if !self.hook.is_null() {
                UnhookWindowsHookEx(self.hook);
            }
        }
        ACTIVE_HOOK.with(|h| {
            *h.borrow_mut() = 0;
        });
        KEY_CALLBACK.with(|cb| {
            *cb.borrow_mut() = None;
        });
    }
}
