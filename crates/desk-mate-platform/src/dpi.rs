use windows_sys::Win32::UI::HiDpi::{
    GetDpiForSystem, GetDpiForWindow, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SetProcessDPIAware;

pub fn enable_per_monitor_v2_dpi() {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            SetProcessDPIAware();
        }
    }
}

pub fn primary_dpi_scale() -> f32 {
    let dpi = unsafe { GetDpiForSystem() };
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

pub fn window_dpi_scale(hwnd: isize) -> f32 {
    if hwnd == 0 {
        return primary_dpi_scale();
    }
    let dpi = unsafe { GetDpiForWindow(hwnd as _) };
    if dpi == 0 {
        primary_dpi_scale()
    } else {
        dpi as f32 / 96.0
    }
}
