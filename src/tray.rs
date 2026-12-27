use crate::{assets, config::Config};
use tray_icon::{menu::*, Icon, TrayIcon, TrayIconBuilder};
use windows_sys::Win32::System::Registry::*;

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

pub fn autostart() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide("Hangman").as_ptr(), RRF_RT_REG_SZ,
            std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) == 0
    }
}

pub fn set_autostart(on: bool) {
    let (key, name) = (wide(RUN), wide("Hangman"));
    unsafe {
        if !on { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()); return; }
        let Ok(exe) = std::env::current_exe() else { return };
        let v = wide(&format!("\"{}\" --hidden", exe.display()));
        RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32);
    }
}

fn menu(c: &Config, drag_anchor: bool) -> Menu {
    let item = |id: &str, text: &str| MenuItem::with_id(id, text, true, None);
    let check = |id: &str, text: &str, on: bool| CheckMenuItem::with_id(id, text, true, on, None);
    let m = Menu::new();
    let charms = Submenu::new("Switch Charm", true);
    for (id, name) in assets::BUILTINS {
        let _ = charms.append(&check(id, name, c.charm == id));
    }
    if let Some(n) = c.custom.as_ref().and_then(|p| p.file_name()) {
        let _ = charms.append(&check("custom", &n.to_string_lossy(), c.charm == "custom"));
    }
    let pos = Submenu::new("Position", true);
    for (id, t) in [("left", "Left"), ("center", "Center"), ("right", "Right")] { let _ = pos.append(&item(id, t)); }
    let _ = pos.append(&check("drag", "Drag Anchor Mode", drag_anchor));
    let size = Submenu::new("Size", true);
    for (id, t, v) in [("s", "Small (75%)", 0.75), ("m", "Medium (100%)", 1.0), ("l", "Large (130%)", 1.3)] {
        let _ = size.append(&check(id, t, c.scale == v));
    }
    let _ = m.append_items(&[&item("open", "Open Hangman"), &charms, &item("load", "Load Custom Charm (PNG/SVG)..."), &pos, &size,
        &check("startup", "Start with Windows", autostart()), &PredefinedMenuItem::separator(), &item("quit", "Quit")]);
    m
}

pub fn create(c: &Config) -> Option<TrayIcon> {
    let pm = assets::load("nazar", None, 32.0, 32.0)?;
    let (w, h) = (pm.width(), pm.height());
    let icon = Icon::from_rgba(pm.take(), w, h).ok()?;
    TrayIconBuilder::new().with_icon(icon).with_tooltip("Hangman").with_menu(Box::new(menu(c, false))).with_menu_on_left_click(false).build().ok()
}

pub fn refresh(t: &TrayIcon, c: &Config, drag_anchor: bool) { t.set_menu(Some(Box::new(menu(c, drag_anchor)))); }
