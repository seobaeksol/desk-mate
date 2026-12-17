use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;

use windows_sys::Win32::Foundation::{GlobalFree, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GetStockObject, SetBkColor, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, COLOR_BTNFACE, DEFAULT_CHARSET, DEFAULT_PITCH, FF_DONTCARE, HBRUSH, HFONT,
    OUT_DEFAULT_PRECIS, WHITE_BRUSH,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, VK_CONTROL, VK_ESCAPE,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetWindowLongPtrW, IsDialogMessageW, LoadCursorW, LoadIconW, MessageBoxW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, SetWindowTextW,
    ShowWindow, TranslateMessage, BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CREATESTRUCTW, ES_AUTOVSCROLL,
    ES_LEFT, ES_MULTILINE, ES_READONLY, GWLP_USERDATA, IDC_ARROW, IDNO, IDYES, MB_ICONINFORMATION,
    MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNOCANCEL, MSG,
    SW_SHOWNORMAL, WM_COMMAND, WM_CTLCOLORSTATIC, WM_DESTROY, WM_KEYDOWN, WM_NCCREATE, WM_QUIT,
    WM_SETFONT, WNDCLASSW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_EX_TOPMOST,
    WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

use crate::{primary_dpi_scale, primary_work_area, to_wide};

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

pub fn open_url(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("mailto:")) {
        return Err("Unsupported URL scheme".to_string());
    }
    let verb = to_wide("open");
    let target = to_wide(url);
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

pub fn copy_text_to_clipboard(text: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    let wide = to_wide(text);
    let bytes = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(hmem);
        let ok = !SetClipboardData(CF_UNICODETEXT, hmem as _).is_null();
        if !ok {
            GlobalFree(hmem);
        }
        CloseClipboard();
        ok
    }
}

pub struct AboutDialogOptions<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub github_url: &'a str,
    pub releases_url: &'a str,
    pub email: &'a str,
    pub btn_open_github: &'a str,
    pub btn_copy_email: &'a str,
    pub btn_copied: &'a str,
    pub btn_check_updates: &'a str,
    pub btn_close: &'a str,
}

const ID_ABOUT_EDIT: i32 = 100;
const ID_BTN_GITHUB: i32 = 101;
const ID_BTN_COPY_EMAIL: i32 = 102;
const ID_BTN_UPDATES: i32 = 103;
const ID_BTN_CLOSE: i32 = 104;

const EM_SETSEL: u32 = 0x00B1;
const EM_SETMARGINS: u32 = 0x00D3;
const EC_LEFTMARGIN: usize = 0x0001;
const EC_RIGHTMARGIN: usize = 0x0002;

struct AboutDialogState {
    closed: bool,
    font: HFONT,
    edit_hwnd: HWND,
    copy_btn_hwnd: HWND,
    github_url: String,
    releases_url: String,
    email: String,
    btn_copied: String,
}

static ABOUT_OPEN: AtomicBool = AtomicBool::new(false);
static ABOUT_CLASS_ONCE: Once = Once::new();

struct AboutOpenGuard;
impl Drop for AboutOpenGuard {
    fn drop(&mut self) {
        ABOUT_OPEN.store(false, Ordering::Release);
    }
}

pub fn show_about_dialog(opts: &AboutDialogOptions<'_>) {
    if ABOUT_OPEN.swap(true, Ordering::AcqRel) {
        return;
    }
    let _guard = AboutOpenGuard;

    let class_name = to_wide("DeskMateAboutDialog");
    let hinst: HINSTANCE = unsafe { GetModuleHandleW(std::ptr::null()) };

    ABOUT_CLASS_ONCE.call_once(|| unsafe {
        let icon = LoadIconW(hinst, 1usize as *const u16);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(about_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: icon,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE as usize + 1) as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let scale = primary_dpi_scale().max(1.0);
    let px = |logical: i32| -> i32 { (logical as f32 * scale).round() as i32 };

    let win_w = px(560);
    let win_h = px(420);
    let work = primary_work_area();
    let win_x = work.x + (work.width - win_w) / 2;
    let win_y = work.y + (work.height - win_h) / 2;

    let font_height = -px(15);
    let font_face = to_wide("Segoe UI");
    let font = unsafe {
        CreateFontW(
            font_height,
            0,
            0,
            0,
            400, // FW_NORMAL
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            font_face.as_ptr(),
        )
    };

    let mut state = Box::new(AboutDialogState {
        closed: false,
        font,
        edit_hwnd: std::ptr::null_mut(),
        copy_btn_hwnd: std::ptr::null_mut(),
        github_url: opts.github_url.to_string(),
        releases_url: opts.releases_url.to_string(),
        email: opts.email.to_string(),
        btn_copied: opts.btn_copied.to_string(),
    });
    let state_ptr: *mut AboutDialogState = &mut *state;

    let title_w = to_wide(opts.title);
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST,
            class_name.as_ptr(),
            title_w.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            win_x,
            win_y,
            win_w,
            win_h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            state_ptr as *const std::ffi::c_void,
        )
    };
    if hwnd.is_null() {
        if !font.is_null() {
            unsafe { DeleteObject(font as _) };
        }
        return;
    }

    let mut client_rect = windows_sys::Win32::Foundation::RECT {
        left: 0,
        top: 0,
        right: win_w,
        bottom: win_h,
    };
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client_rect);
    }
    let cw = client_rect.right - client_rect.left;
    let ch = client_rect.bottom - client_rect.top;
    let pad = px(14);
    let btn_h = px(32);
    let btn_gap = px(8);
    let edit_h = (ch - pad * 3 - btn_h).max(px(120));

    let normalized_body = opts.body.replace("\r\n", "\n").replace('\n', "\r\n");
    let body_w = to_wide(&normalized_body);
    let edit_cls = to_wide("EDIT");
    let btn_cls = to_wide("BUTTON");

    let edit_hwnd = unsafe {
        CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            body_w.as_ptr(),
            WS_CHILD
                | WS_VISIBLE
                | WS_BORDER
                | WS_VSCROLL
                | WS_TABSTOP
                | (ES_LEFT | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32,
            pad,
            pad,
            cw - pad * 2,
            edit_h,
            hwnd,
            ID_ABOUT_EDIT as isize as _,
            hinst,
            std::ptr::null(),
        )
    };
    state.edit_hwnd = edit_hwnd;

    let btn_y = pad * 2 + edit_h;
    let total_btn_w = cw - pad * 2;
    let close_w = px(82);
    let action_w = ((total_btn_w - close_w - btn_gap * 3) / 3).max(px(90));

    let gh_w = to_wide(opts.btn_open_github);
    let cp_w = to_wide(opts.btn_copy_email);
    let up_w = to_wide(opts.btn_check_updates);
    let cl_w = to_wide(opts.btn_close);

    let btn_github = unsafe {
        CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            gh_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            pad,
            btn_y,
            action_w,
            btn_h,
            hwnd,
            ID_BTN_GITHUB as isize as _,
            hinst,
            std::ptr::null(),
        )
    };
    let btn_copy = unsafe {
        CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            cp_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            pad + action_w + btn_gap,
            btn_y,
            action_w,
            btn_h,
            hwnd,
            ID_BTN_COPY_EMAIL as isize as _,
            hinst,
            std::ptr::null(),
        )
    };
    state.copy_btn_hwnd = btn_copy;

    let btn_updates = unsafe {
        CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            up_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            pad + (action_w + btn_gap) * 2,
            btn_y,
            action_w,
            btn_h,
            hwnd,
            ID_BTN_UPDATES as isize as _,
            hinst,
            std::ptr::null(),
        )
    };
    let btn_close = unsafe {
        CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            cl_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            cw - pad - close_w,
            btn_y,
            close_w,
            btn_h,
            hwnd,
            ID_BTN_CLOSE as isize as _,
            hinst,
            std::ptr::null(),
        )
    };

    unsafe {
        if !font.is_null() {
            for ctrl in [edit_hwnd, btn_github, btn_copy, btn_updates, btn_close] {
                if !ctrl.is_null() {
                    SendMessageW(ctrl, WM_SETFONT, font as usize, 1);
                }
            }
        }
        if !edit_hwnd.is_null() {
            let margin = px(10) as usize;
            SendMessageW(
                edit_hwnd,
                EM_SETMARGINS,
                EC_LEFTMARGIN | EC_RIGHTMARGIN,
                ((margin << 16) | margin) as isize,
            );
            SendMessageW(edit_hwnd, EM_SETSEL, 0, 0);
        }
        ShowWindow(hwnd, SW_SHOWNORMAL);
        SetForegroundWindow(hwnd);
        if !btn_close.is_null() {
            SetFocus(btn_close);
        }
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while !state.closed {
        let ret = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if ret <= 0 {
            if msg.message == WM_QUIT {
                unsafe { PostQuitMessage(msg.wParam as i32) };
            }
            break;
        }
        if msg.message == WM_KEYDOWN {
            let vk = msg.wParam as u16;
            if vk == VK_ESCAPE {
                unsafe { DestroyWindow(hwnd) };
                continue;
            }
            if vk == b'A' as u16
                && msg.hwnd == edit_hwnd
                && (unsafe { GetKeyState(VK_CONTROL as i32) } < 0)
            {
                unsafe { SendMessageW(edit_hwnd, EM_SETSEL, 0, -1) };
                continue;
            }
        }
        if unsafe { IsDialogMessageW(hwnd, &msg) } != 0 {
            continue;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn about_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutDialogState;
    if !ptr.is_null() {
        let state = &mut *ptr;
        match msg {
            WM_CTLCOLORSTATIC => {
                let ctrl = lparam as HWND;
                if ctrl == state.edit_hwnd {
                    let hdc = wparam as windows_sys::Win32::Graphics::Gdi::HDC;
                    SetBkColor(hdc, 0x00FF_FFFF);
                    SetTextColor(hdc, 0x001E_1E1E);
                    return GetStockObject(WHITE_BRUSH) as LRESULT;
                }
            }
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as i32;
                match id {
                    ID_BTN_GITHUB => {
                        let _ = open_url(&state.github_url);
                        return 0;
                    }
                    ID_BTN_COPY_EMAIL => {
                        if copy_text_to_clipboard(&state.email) && !state.copy_btn_hwnd.is_null() {
                            let copied_w = to_wide(&state.btn_copied);
                            SetWindowTextW(state.copy_btn_hwnd, copied_w.as_ptr());
                        }
                        return 0;
                    }
                    ID_BTN_UPDATES => {
                        let _ = open_url(&state.releases_url);
                        return 0;
                    }
                    ID_BTN_CLOSE => {
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    _ => {}
                }
            }
            WM_DESTROY => {
                if !state.font.is_null() {
                    DeleteObject(state.font as _);
                    state.font = std::ptr::null_mut();
                }
                state.closed = true;
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                return 0;
            }
            _ => {}
        }
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
