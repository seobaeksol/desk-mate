use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO,
};

use crate::to_wide;

struct OwnedIcon {
    hicon: HICON,
}

impl OwnedIcon {
    fn from_rgba(rgba: &[u8], size: u32) -> Option<Self> {
        let s = size as i32;
        if s <= 0 || rgba.len() < (s * s * 4) as usize {
            return None;
        }
        unsafe {
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: s,
                    biHeight: -s,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: (s * s * 4) as u32,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed(); 1],
            };
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let hcolor: HBITMAP = CreateDIBSection(
                std::ptr::null_mut(),
                &bmi,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            if hcolor.is_null() || bits.is_null() {
                if !hcolor.is_null() {
                    DeleteObject(hcolor as HGDIOBJ);
                }
                return None;
            }
            let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (s * s * 4) as usize);
            for (d, p) in dst.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
                d[0] = p[2]; // B
                d[1] = p[1]; // G
                d[2] = p[0]; // R
                d[3] = p[3]; // A
            }
            let hmask = CreateBitmap(s, s, 1, 1, std::ptr::null());
            let info = ICONINFO {
                fIcon: 1,
                xHotspot: 0,
                yHotspot: 0,
                hbmMask: hmask,
                hbmColor: hcolor,
            };
            let hicon = CreateIconIndirect(&info);
            DeleteObject(hcolor as HGDIOBJ);
            if !hmask.is_null() {
                DeleteObject(hmask as HGDIOBJ);
            }
            if hicon.is_null() {
                None
            } else {
                Some(Self { hicon })
            }
        }
    }
}

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        unsafe {
            if !self.hicon.is_null() {
                DestroyIcon(self.hicon);
            }
        }
    }
}

pub struct TrayIcon {
    hwnd: HWND,
    callback_msg: u32,
    icon: Option<OwnedIcon>,
}

impl TrayIcon {
    pub fn new(hwnd_raw: isize, callback_msg: u32, tooltip: &str, rgba_32: &[u8]) -> Self {
        let hwnd = hwnd_raw as HWND;
        let icon = OwnedIcon::from_rgba(rgba_32, 32);
        let mut nid = Self::base_nid(hwnd, callback_msg);
        nid.uFlags = NIF_MESSAGE | NIF_TIP;
        Self::write_tip(&mut nid.szTip, tooltip);
        if let Some(ref ic) = icon {
            nid.uFlags |= NIF_ICON;
            nid.hIcon = ic.hicon;
        }
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
        Self {
            hwnd,
            callback_msg,
            icon,
        }
    }

    pub fn update(&mut self, tooltip: &str, rgba_32: &[u8]) {
        let next_icon = OwnedIcon::from_rgba(rgba_32, 32);
        let mut nid = Self::base_nid(self.hwnd, self.callback_msg);
        nid.uFlags = NIF_TIP;
        Self::write_tip(&mut nid.szTip, tooltip);
        if let Some(ref ic) = next_icon {
            nid.uFlags |= NIF_ICON;
            nid.hIcon = ic.hicon;
        }
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
        self.icon = next_icon;
    }

    pub fn show_balloon(&self, title: &str, body: &str, timeout_ms: u32) {
        let mut nid = Self::base_nid(self.hwnd, self.callback_msg);
        nid.uFlags = NIF_INFO;
        nid.dwInfoFlags = NIIF_INFO;
        nid.Anonymous.uTimeout = timeout_ms;
        write_wide_fixed(&mut nid.szInfoTitle, title);
        write_wide_fixed(&mut nid.szInfo, body);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn base_nid(hwnd: HWND, callback_msg: u32) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uCallbackMessage = callback_msg;
        nid
    }

    fn write_tip(dst: &mut [u16], text: &str) {
        // Max 63 visible chars for tray tooltip consistency (FR-04.8)
        let clipped: String = text.chars().take(63).collect();
        let w = to_wide(&clipped);
        let n = w.len().min(dst.len());
        dst[..n].copy_from_slice(&w[..n]);
        if let Some(last) = dst.last_mut() {
            *last = 0;
        }
    }
}

fn write_wide_fixed(dst: &mut [u16], text: &str) {
    dst.fill(0);
    let w = to_wide(text);
    let n = w.len().min(dst.len());
    dst[..n].copy_from_slice(&w[..n]);
    if let Some(last) = dst.last_mut() {
        *last = 0;
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        let nid = Self::base_nid(self.hwnd, self.callback_msg);
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }
}
