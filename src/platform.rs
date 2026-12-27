#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    fn GetThreadDpiAwarenessContext() -> isize;
    fn AreDpiAwarenessContextsEqual(a: isize, b: isize) -> i32;
    fn MessageBoxW(hwnd: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
}

pub fn init_dpi() -> bool {
    #[cfg(windows)]
    unsafe {
        const PER_MONITOR_V2: isize = -4;
        SetProcessDpiAwarenessContext(PER_MONITOR_V2);
        AreDpiAwarenessContextsEqual(GetThreadDpiAwarenessContext(), PER_MONITOR_V2) != 0
    }
    #[cfg(not(windows))]
    { true }
}

pub fn show_error(message: &str) {
    eprintln!("{message}");
    #[cfg(windows)]
    {
        let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
        let title: Vec<u16> = "OpenShotter".encode_utf16().chain(Some(0)).collect();
        unsafe { MessageBoxW(0, text.as_ptr(), title.as_ptr(), 0x10); }
    }
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
}

pub fn position(frame: &eframe::Frame, desktop: &crate::capture::Desktop) -> bool {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = frame.window_handle() else { return false; };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else { return false; };
        let Ok(width) = i32::try_from(desktop.pixels.width()) else { return false; };
        let Ok(height) = i32::try_from(desktop.pixels.height()) else { return false; };
        if width == 0 || height == 0 { return false; }
        unsafe { SetWindowPos(handle.hwnd.get(), -1, desktop.x, desktop.y, width, height, 0x0010) != 0 }
    }
    #[cfg(not(windows))]
    { let _ = (frame, desktop); true }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attributes: *const std::ffi::c_void, owner: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn CloseHandle(handle: isize) -> i32;
}
#[cfg(windows)]
pub struct Instance(isize);
#[cfg(windows)]
impl Instance {
    pub fn acquire(name: &str) -> std::io::Result<Option<Self>> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            let error = GetLastError();
            if handle == 0 { return Err(std::io::Error::from_raw_os_error(error as i32)); }
            if error == 183 { CloseHandle(handle); return Ok(None); }
            Ok(Some(Self(handle)))
        }
    }
}
#[cfg(windows)]
impl Drop for Instance {
    fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}
