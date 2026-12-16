use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::Once;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowExW, GetCursorPos,
    GetMessageW, KillTimer, PostMessageW, PostQuitMessage, RegisterClassW, SetTimer,
    TranslateMessage, HWND_MESSAGE, MSG, WM_APP, WM_COPYDATA, WM_LBUTTONDBLCLK, WM_RBUTTONUP,
    WM_TIMER, WNDCLASSW,
};

use crate::to_wide;

pub const WM_APP_TRAY: u32 = WM_APP + 1;
pub const WM_APP_BRING_BACK: u32 = WM_APP + 2;
pub const WM_APP_DEFERRED: u32 = WM_APP + 3;

const TIMER_ID: usize = 1;
const CLASS_NAME: &str = "DeskMateMessageHost";
static REGISTER: Once = Once::new();

pub enum HostEvent {
    Tick,
    TrayRightClick(i32, i32),
    TrayDoubleClick,
    BringAllBack,
    Deferred,
    Ipc { tag: u32, payload: String },
}

thread_local! {
    static HOST_HANDLER: RefCell<Option<Rc<dyn Fn(HostEvent)>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn host_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let handled = catch_unwind(AssertUnwindSafe(|| {
        let dispatch = |ev: HostEvent| {
            let cb = HOST_HANDLER.with(|cell| cell.borrow().clone());
            if let Some(cb) = cb {
                cb(ev);
            }
        };

        match msg {
            WM_TIMER if wparam == TIMER_ID => {
                dispatch(HostEvent::Tick);
                true
            }
            WM_APP_TRAY => {
                match lparam as u32 {
                    WM_RBUTTONUP => {
                        let mut pt = POINT { x: 0, y: 0 };
                        GetCursorPos(&mut pt);
                        dispatch(HostEvent::TrayRightClick(pt.x, pt.y));
                    }
                    WM_LBUTTONDBLCLK => {
                        dispatch(HostEvent::TrayDoubleClick);
                    }
                    _ => {}
                }
                true
            }
            WM_APP_BRING_BACK => {
                dispatch(HostEvent::BringAllBack);
                true
            }
            WM_APP_DEFERRED => {
                dispatch(HostEvent::Deferred);
                true
            }
            WM_COPYDATA => {
                let cds = &*(lparam as *const COPYDATASTRUCT);
                let payload = if !cds.lpData.is_null() && cds.cbData > 0 {
                    let slice =
                        std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                    String::from_utf8_lossy(slice).into_owned()
                } else {
                    String::new()
                };
                dispatch(HostEvent::Ipc {
                    tag: cds.dwData as u32,
                    payload,
                });
                true
            }
            _ => false,
        }
    }));

    if handled.unwrap_or(false) {
        0
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

pub struct MessageHost {
    hwnd: HWND,
}

impl MessageHost {
    pub fn new(interval_ms: u32) -> Option<Self> {
        REGISTER.call_once(|| {
            let class_w = to_wide(CLASS_NAME);
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(host_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: unsafe { GetModuleHandleW(std::ptr::null()) },
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_w.as_ptr(),
            };
            unsafe {
                RegisterClassW(&wc);
            }
        });
        let class_w = to_wide(CLASS_NAME);
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class_w.as_ptr(),
                class_w.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        unsafe {
            SetTimer(hwnd, TIMER_ID, interval_ms.max(8), None);
        }
        Some(Self { hwnd })
    }

    pub fn hwnd_raw(&self) -> isize {
        self.hwnd as isize
    }

    pub fn tray_callback_msg(&self) -> u32 {
        WM_APP_TRAY
    }

    pub fn set_handler(&self, handler: Box<dyn Fn(HostEvent)>) {
        HOST_HANDLER.with(|cell| {
            *cell.borrow_mut() = Some(Rc::from(handler));
        });
    }

    pub fn post_deferred(&self) {
        unsafe {
            PostMessageW(self.hwnd, WM_APP_DEFERRED, 0, 0);
        }
    }

    pub fn request_quit() {
        unsafe {
            PostQuitMessage(0);
        }
    }
}

impl Drop for MessageHost {
    fn drop(&mut self) {
        HOST_HANDLER.with(|cell| {
            *cell.borrow_mut() = None;
        });
        unsafe {
            if !self.hwnd.is_null() {
                KillTimer(self.hwnd, TIMER_ID);
                DestroyWindow(self.hwnd);
            }
        }
    }
}

pub fn find_running_host_hwnd() -> Option<isize> {
    let class_w = to_wide(CLASS_NAME);
    let hwnd = unsafe {
        FindWindowExW(
            HWND_MESSAGE,
            std::ptr::null_mut(),
            class_w.as_ptr(),
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd as isize)
    }
}

pub fn run_message_loop() {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    unsafe {
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
