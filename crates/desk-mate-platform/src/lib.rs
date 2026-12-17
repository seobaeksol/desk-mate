pub mod autostart;
pub mod dialog;
pub mod dpi;
pub mod host;
pub mod ipc;
pub mod key_hook;
pub mod locale;
pub mod menu;
pub mod monitor;
pub mod single_instance;
pub mod surface;
pub mod timer;
pub mod tray;
pub mod window;

pub use autostart::{is_autostart_enabled, set_autostart_enabled};
pub use dialog::{
    copy_text_to_clipboard, open_path_in_explorer, open_url, show_about_dialog,
    show_conflict_dialog, show_info_dialog, show_warning_dialog, AboutDialogOptions,
    ConflictChoice,
};
pub use dpi::{enable_per_monitor_v2_dpi, primary_dpi_scale, window_dpi_scale};
pub use host::{
    find_running_host_hwnd, run_message_loop, HostEvent, MessageHost, WM_APP_BRING_BACK,
};
pub use ipc::{
    send_ipc_message, IPC_ADD_CHARACTER, IPC_APPLY_SKIN, IPC_IMPORT_PATH, IPC_LANG_CHANGED,
    IPC_SKIN_DELETED, IPC_SKIN_SAVED,
};
pub use key_hook::GlobalKeyHook;
pub use locale::detect_system_locale;
pub use menu::{show_popup_menu, MenuItem};
pub use monitor::{enumerate_monitors, monitor_work_area_for_point, primary_work_area};
pub use single_instance::{find_and_focus_window, SingleInstanceGuard, WakeListener};
pub use surface::LayeredSurface;
pub use timer::TimerResolutionGuard;
pub use tray::TrayIcon;
pub use window::{
    clear_window_event_handler, set_window_event_handler, LayeredWindow, WindowEventCallback,
    WindowEventKind,
};

pub(crate) fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
