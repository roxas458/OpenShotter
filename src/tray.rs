use std::{process::{Child, Command}, thread, time::Duration};
use tray_icon::{TrayIconBuilder, Icon, menu::{Menu, MenuItem, MenuEvent}};
use windows_sys::Win32::UI::{WindowsAndMessaging::{PeekMessageW, TranslateMessage, DispatchMessageW, MSG, PM_REMOVE, WM_HOTKEY, WM_QUIT}, Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_SNAPSHOT}};

struct Hotkey;
impl Drop for Hotkey {
    fn drop(&mut self) { unsafe { UnregisterHotKey(std::ptr::null_mut(), 1); } }
}

fn capture(child: &mut Option<Child>) {
    if let Some(p) = child.as_mut() {
        match p.try_wait() { Ok(Some(_)) => {}, _ => return }
    }
    match std::env::current_exe().and_then(|exe| Command::new(exe).arg("--capture").spawn()) {
        Ok(p) => *child = Some(p),
        Err(e) => crate::platform::show_error(&format!("Cannot launch capture: {e}")),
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
    let _hotkey = registered.then_some(Hotkey);
    if !registered { crate::platform::show_error("Print Screen is unavailable. Use the tray menu or disable the conflicting screenshot shortcut."); }
    let mut child = None;
    let mut settings_child: Option<Child> = None;
    'event_loop: loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { PeekMessageW(&mut msg,std::ptr::null_mut(),0,0,PM_REMOVE) } != 0 {
            if msg.message == WM_QUIT { break 'event_loop; }
            if msg.message == WM_HOTKEY && msg.wParam == 1 { capture(&mut child); }
            unsafe { TranslateMessage(&msg); DispatchMessageW(&msg); }
        }
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == *exit.id() { break 'event_loop; }
            if event.id == *settings.id() {
                if settings_child.is_none() {
                    match std::env::current_exe().and_then(|exe| Command::new(exe).arg("--settings").spawn()) {
                        Ok(p) => settings_child = Some(p),
                        Err(e) => crate::platform::show_error(&e.to_string()),
                    }
                }
            }
            if event.id == *snap.id() { capture(&mut child); }
        }
        if let Some(p) = child.as_mut() {
            if matches!(p.try_wait(), Ok(Some(_))) { child = None; }
        }
        if let Some(p) = settings_child.as_mut() {
            if matches!(p.try_wait(), Ok(Some(_))) { settings_child = None; }
        }
        thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}
