use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Once;

use desk_mate_core::Rect;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    GetDC, ReleaseDC, AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetWindowLongPtrW, GetWindowRect,
    IsWindowVisible, RegisterClassW, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    UpdateLayeredWindow, GWLP_USERDATA, HTCAPTION, HTCLIENT, HWND_NOTOPMOST, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNA, ULW_ALPHA, WM_CLOSE,
    WM_CONTEXTMENU, WM_DROPFILES, WM_MOUSEWHEEL, WM_MOVE, WM_NCHITTEST, WM_NCRBUTTONUP,
    WM_RBUTTONUP, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};

use crate::dpi::window_dpi_scale;
use crate::surface::LayeredSurface;
use crate::to_wide;

pub enum WindowEventKind {
    Moved(i32, i32),
    RightClick(i32, i32),
    CtrlWheel(i32),
    DroppedFiles(Vec<PathBuf>),
    CloseRequested,
}

pub type WindowEventCallback = Box<dyn Fn(usize, WindowEventKind)>;

struct WindowUserData {
    id: usize,
    fixed: bool,
}

thread_local! {
    static WINDOW_HANDLER: RefCell<Option<Rc<dyn Fn(usize, WindowEventKind)>>> =
        const { RefCell::new(None) };
}

pub fn set_window_event_handler(cb: WindowEventCallback) {
    WINDOW_HANDLER.with(|cell| {
        *cell.borrow_mut() = Some(Rc::from(cb));
    });
}

pub fn clear_window_event_handler() {
    WINDOW_HANDLER.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

fn emit_window_event(id: usize, kind: WindowEventKind) {
    let cb = WINDOW_HANDLER.with(|cell| cell.borrow().clone());
    if let Some(cb) = cb {
        cb(id, kind);
    }
}

static REGISTER_CLASS: Once = Once::new();
const CLASS_NAME: &str = "DeskMateCharacterWindow";

fn ensure_class_registered() {
    REGISTER_CLASS.call_once(|| {
        let name_w = to_wide(CLASS_NAME);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: unsafe { GetModuleHandleW(std::ptr::null()) },
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: name_w.as_ptr(),
        };
        unsafe {
            RegisterClassW(&wc);
        }
    });
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowUserData;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let data = &mut *ptr;
        match msg {
            WM_NCHITTEST => {
                if data.fixed {
                    HTCLIENT as LRESULT
                } else {
                    HTCAPTION as LRESULT
                }
            }
            WM_NCRBUTTONUP | WM_RBUTTONUP | WM_CONTEXTMENU => {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                emit_window_event(data.id, WindowEventKind::RightClick(pt.x, pt.y));
                0
            }
            WM_MOVE => {
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetWindowRect(hwnd, &mut rc) != 0 {
                    emit_window_event(data.id, WindowEventKind::Moved(rc.left, rc.top));
                }
                0
            }
            WM_MOUSEWHEEL => {
                // MK_CONTROL == 0x0008
                if (wparam & 0x0008) != 0 {
                    let delta = ((wparam >> 16) as i16) as i32;
                    emit_window_event(data.id, WindowEventKind::CtrlWheel(delta));
                    0
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            }
            WM_DROPFILES => {
                let hdrop = wparam as HDROP;
                let count = DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0);
                let mut dropped = Vec::new();
                for idx in 0..count.min(256) {
                    let len = DragQueryFileW(hdrop, idx, std::ptr::null_mut(), 0);
                    if len > 0 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        let copied = DragQueryFileW(hdrop, idx, buf.as_mut_ptr(), len + 1);
                        if copied > 0 {
                            let s = String::from_utf16_lossy(&buf[..copied as usize]);
                            dropped.push(PathBuf::from(s));
                        }
                    }
                }
                DragFinish(hdrop);
                if !dropped.is_empty() {
                    emit_window_event(data.id, WindowEventKind::DroppedFiles(dropped));
                }
                0
            }
            WM_CLOSE => {
                emit_window_event(data.id, WindowEventKind::CloseRequested);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }));
    result.unwrap_or_else(|_| DefWindowProcW(hwnd, msg, wparam, lparam))
}

pub struct LayeredWindow {
    hwnd: HWND,
    user_data: Box<WindowUserData>,
    surface: LayeredSurface,
    x: i32,
    y: i32,
}

impl LayeredWindow {
    pub fn new(
        id: usize,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        on_top: bool,
        fixed: bool,
    ) -> Option<Self> {
        ensure_class_registered();
        let class_w = to_wide(CLASS_NAME);
        let title_w = to_wide("Desk Mate");
        let mut ex_style = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        if on_top {
            ex_style |= WS_EX_TOPMOST;
        }
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                class_w.as_ptr(),
                title_w.as_ptr(),
                WS_POPUP,
                x,
                y,
                width.max(1),
                height.max(1),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        let mut user_data = Box::new(WindowUserData { id, fixed });
        unsafe {
            SetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
                user_data.as_mut() as *mut WindowUserData as isize,
            );
            DragAcceptFiles(hwnd, 1);
        }
        let surface = LayeredSurface::new(width, height)?;
        Some(Self {
            hwnd,
            user_data,
            surface,
            x,
            y,
        })
    }

    pub fn hwnd_raw(&self) -> isize {
        self.hwnd as isize
    }

    pub fn dpi_scale(&self) -> f32 {
        window_dpi_scale(self.hwnd as isize)
    }

    pub fn rect(&self) -> Rect {
        let mut rc = RECT {
            left: self.x,
            top: self.y,
            right: self.x + self.surface.width,
            bottom: self.y + self.surface.height,
        };
        unsafe {
            GetWindowRect(self.hwnd, &mut rc);
        }
        Rect::new(rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top)
    }

    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }

    pub fn show(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_SHOWNA);
        }
    }

    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn set_topmost(&self, on_top: bool) {
        unsafe {
            let insert = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(
                self.hwnd,
                insert,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_fixed(&mut self, fixed: bool) {
        self.user_data.fixed = fixed;
    }

    pub fn set_pos(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
        unsafe {
            SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.surface.width != w || self.surface.height != h {
            if let Some(new_surface) = LayeredSurface::new(w, h) {
                self.surface = new_surface;
            }
        }
    }

    pub fn present_with<F: FnOnce(u32, u32, &mut [u8])>(&mut self, render: F) {
        let r = self.rect();
        self.x = r.x;
        self.y = r.y;
        let w = self.surface.width as u32;
        let h = self.surface.height as u32;
        render(w, h, self.surface.pixels_mut());

        let dst = POINT {
            x: self.x,
            y: self.y,
        };
        let src = POINT { x: 0, y: 0 };
        let size = SIZE {
            cx: self.surface.width,
            cy: self.surface.height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            UpdateLayeredWindow(
                self.hwnd,
                screen_dc,
                &dst,
                &size,
                self.surface.mem_dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(std::ptr::null_mut(), screen_dc);
        }
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_null() {
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                DestroyWindow(self.hwnd);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reentrant_window_events_are_not_dropped() {
        let log: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
        let log_cb = log.clone();
        set_window_event_handler(Box::new(move |id, kind| {
            log_cb.borrow_mut().push(id);
            if matches!(kind, WindowEventKind::DroppedFiles(_)) {
                emit_window_event(2, WindowEventKind::RightClick(10, 20));
            }
        }));

        emit_window_event(
            1,
            WindowEventKind::DroppedFiles(vec![PathBuf::from("skin.zip")]),
        );
        clear_window_event_handler();

        assert_eq!(*log.borrow(), vec![1, 2]);
    }
}
