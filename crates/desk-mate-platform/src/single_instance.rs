use std::thread::{self, JoinHandle};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE,
    INFINITE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use crate::to_wide;

pub struct SingleInstanceGuard {
    mutex: HANDLE,
    wake_event: HANDLE,
}

impl SingleInstanceGuard {
    /// Returns `Ok(None)` if another instance is already running (after signaling it to wake).
    pub fn acquire(mutex_name: &str, event_name: &str) -> Result<Option<Self>, String> {
        Self::acquire_inner(mutex_name, event_name, true)
    }

    /// Returns `Ok(None)` if another instance is already running, without triggering the wake tip.
    pub fn acquire_silent(mutex_name: &str, event_name: &str) -> Result<Option<Self>, String> {
        Self::acquire_inner(mutex_name, event_name, false)
    }

    fn acquire_inner(
        mutex_name: &str,
        event_name: &str,
        signal_if_exists: bool,
    ) -> Result<Option<Self>, String> {
        let mutex_w = to_wide(mutex_name);
        let event_w = to_wide(event_name);

        unsafe {
            let mutex = CreateMutexW(std::ptr::null(), 1, mutex_w.as_ptr());
            if mutex.is_null() {
                return Err("CreateMutexW failed".into());
            }
            let already_exists = GetLastError() == ERROR_ALREADY_EXISTS;
            if already_exists {
                if signal_if_exists {
                    let evt = OpenEventW(EVENT_MODIFY_STATE, 0, event_w.as_ptr());
                    if !evt.is_null() {
                        SetEvent(evt);
                        CloseHandle(evt);
                    }
                }
                CloseHandle(mutex);
                return Ok(None);
            }
            let wake_event = CreateEventW(std::ptr::null(), 0, 0, event_w.as_ptr());
            if wake_event.is_null() {
                CloseHandle(mutex);
                return Err("CreateEventW failed".into());
            }
            Ok(Some(Self { mutex, wake_event }))
        }
    }

    pub fn wake_event_raw(&self) -> isize {
        self.wake_event as isize
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.wake_event.is_null() {
                CloseHandle(self.wake_event);
            }
            if !self.mutex.is_null() {
                CloseHandle(self.mutex);
            }
        }
    }
}

pub struct WakeListener {
    shutdown_event: HANDLE,
    thread: Option<JoinHandle<()>>,
}

impl WakeListener {
    pub fn start(wake_event_raw: isize, notify_hwnd: isize, msg_id: u32) -> Option<Self> {
        let shutdown_event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if shutdown_event.is_null() {
            return None;
        }
        let shutdown_raw = shutdown_event as isize;
        let thread = thread::spawn(move || {
            let handles = [shutdown_raw as HANDLE, wake_event_raw as HANDLE];
            loop {
                let waited = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
                if waited == WAIT_OBJECT_0 {
                    break;
                }
                if waited == WAIT_OBJECT_0 + 1 {
                    unsafe {
                        PostMessageW(notify_hwnd as _, msg_id, 0, 0);
                    }
                } else {
                    break;
                }
            }
        });
        Some(Self {
            shutdown_event,
            thread: Some(thread),
        })
    }
}

impl Drop for WakeListener {
    fn drop(&mut self) {
        unsafe {
            if !self.shutdown_event.is_null() {
                SetEvent(self.shutdown_event);
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
        unsafe {
            if !self.shutdown_event.is_null() {
                CloseHandle(self.shutdown_event);
            }
        }
    }
}

pub fn find_and_focus_window(title: &str) -> bool {
    let title_w = to_wide(title);
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title_w.as_ptr());
        if hwnd.is_null() {
            return false;
        }
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
        true
    }
}
