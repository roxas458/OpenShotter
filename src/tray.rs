use std::process::{Child, Command};
use tray_icon::{TrayIconBuilder, Icon, menu::{Menu, MenuItem, MenuEvent}};
use windows_sys::Win32::UI::{WindowsAndMessaging::{GetMessageW, TranslateMessage, DispatchMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_APP}, Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_SNAPSHOT}};

struct Hotkey;
impl Drop for Hotkey {
    fn drop(&mut self) { unsafe { UnregisterHotKey(std::ptr::null_mut(), 1); } }
}

fn launch(child: &mut Option<Child>, mode: &str) {
    if let Some(p) = child.as_mut() {
        match p.try_wait() {
            Ok(Some(_)) => {},
            Ok(None) => return,
            Err(e) => { crate::platform::show_error(&format!("Cannot query child process: {e}")); return; }
        }
    }
    *child = None;
    match std::env::current_exe().and_then(|exe| Command::new(exe).arg(mode).spawn()) {
        Ok(p) => *child = Some(p),
        Err(e) => crate::platform::show_error(&format!("Cannot launch OpenShotter: {e}")),
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(_instance) = crate::platform::Instance::acquire("Local\\OpenShotter.Tray")? else { return Ok(()); };
    let menu = Menu::new();
    let snap = MenuItem::new("Take screenshot (Print Screen)", true, None);
    let exit = MenuItem::new("Exit OpenShotter", true, None);
    let settings = MenuItem::new("Settings: screenshot folder", true, None);
    menu.append(&snap)?;
    menu.append(&settings)?;
    menu.append(&exit)?;
    let mut rgba = vec![0u8; 32*32*4];
    for y in 4..28 { for x in 4..28 {
        if x < 7 || x >= 25 || y < 7 || y >= 25 || (x >= 13 && x < 19 && y >= 13 && y < 19) {
            let i = (y*32+x)*4;
            rgba[i..i+4].copy_from_slice(&[80,160,245,255]);
        }
    }}
    let _tray = TrayIconBuilder::new().with_menu(Box::new(menu))
        .with_tooltip("OpenShotter").with_icon(Icon::from_rgba(rgba,32,32)?).build()?;
    let registered = unsafe { RegisterHotKey(std::ptr::null_mut(),1,MOD_NOREPEAT,VK_SNAPSHOT as u32) } != 0;
    let _hotkey = registered.then(|| Hotkey);
    if !registered { crate::platform::show_error("Print Screen is unavailable. Use the tray menu or disable the conflicting screenshot shortcut."); }
    // Wake the blocking message loop even when a menu event is delivered
    // inside a nested native menu loop.
    let thread_id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let (menu_tx, menu_rx) = std::sync::mpsc::channel();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if menu_tx.send(event).is_ok() {
            unsafe { PostThreadMessageW(thread_id, WM_APP + 1, 0, 0); }
        }
    }));
    let mut child = None;
    let mut settings_child: Option<Child> = None;
    'event_loop: loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        let result = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if result == -1 { return Err(std::io::Error::last_os_error().into()); }
        if result == 0 { break 'event_loop; }
        if msg.message == WM_HOTKEY && msg.wParam == 1 {
            launch(&mut child, "--capture");
        } else {
            unsafe { TranslateMessage(&msg); DispatchMessageW(&msg); }
        }
        while let Ok(event) = menu_rx.try_recv() {
            if event.id == *exit.id() { break 'event_loop; }
            if event.id == *settings.id() {
                launch(&mut settings_child, "--settings");
            }
            if event.id == *snap.id() { launch(&mut child, "--capture"); }
        }
        if let Some(p) = child.as_mut() {
            if matches!(p.try_wait(), Ok(Some(_))) { child = None; }
        }
        if let Some(p) = settings_child.as_mut() {
            if matches!(p.try_wait(), Ok(Some(_))) { settings_child = None; }
        }

    }
    Ok(())
}
