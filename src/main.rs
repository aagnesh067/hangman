#![windows_subsystem = "windows"]
mod assets;
mod config;
mod panel;
mod physics;
mod renderer;
mod tray;

use config::Config;
use physics::{Rope, DT, N};
use std::time::{Duration, Instant};
use tiny_skia::{Pixmap, Point};
use tray_icon::{menu::MenuEvent, MouseButton as TrayButton, TrayIcon, TrayIconEvent};
use windows_sys::Win32::{Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, POINT}, System::Threading::CreateMutexW, UI::WindowsAndMessaging::*};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    platform::windows::WindowAttributesExtWindows,
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::{Window, WindowId, WindowLevel},
};

struct App {
    panel: Option<std::process::Child>,
    seen: Option<std::time::SystemTime>,
    polled: Instant,
    hidden: bool,
    cfg: Config,
    window: Option<Window>,
    hwnd: HWND,
    tray: Option<TrayIcon>,
    surface: Option<renderer::Surface>,
    charm: Option<Pixmap>,
    rope: Rope,
    s: f32,                  // physical px per logical unit
    origin: (i32, i32),      // window top-left
    monitor: (i32, i32, f32, f32), // x, y, width, dpi
    cursor: Point,           // logical, window-relative
    drag: Option<Point>,     // grab offset from centre of mass
    drag_anchor: bool,
    moving_anchor: bool,
    hit: bool,
    dirty: bool,
    last: Instant,
    acc: f32,
}

impl App {
    fn place(&mut self) {
        let (mx, my, mw, _) = self.monitor;
        let w = self.surface.as_ref().map_or(0, |s| s.pm.width()) as f32;
        self.origin = ((mx as f32 + mw * self.cfg.anchor - w / 2.0) as i32, my);
        self.dirty = true;
    }

    fn rebuild(&mut self) {
        self.s = self.monitor.3 * self.cfg.scale;
        self.surface = renderer::Surface::new((400.0 * self.s) as u32, (450.0 * self.s) as u32);
        let (w, h) = (130.0 * self.s, 170.0 * self.s);
        self.charm = assets::load(&self.cfg.charm, self.cfg.custom.as_deref(), w, h).or_else(|| {
            self.cfg.charm = "nazar".into();
            assets::load("nazar", None, w, h)
        });
        let half = self.charm.as_ref().map_or(60.0, |c| c.height() as f32 / self.s / 2.0);
        self.rope = Rope::new(200.0, self.cfg.rope, half);
        self.drag = None;
        self.place();
    }

    fn over_charm(&self) -> bool {
        let Some(c) = &self.charm else { return false };
        let knot = self.rope.p[N - 2];
        let (dx, dy) = (self.cursor.x - knot.x, self.cursor.y - knot.y);
        let (sin, cos) = self.rope.angle.sin_cos();
        let (x, y) = (dx * cos + dy * sin, -dx * sin + dy * cos);
        x.abs() < c.width() as f32 / self.s / 2.0 && y > -8.0 && y < c.height() as f32 / self.s
    }

    fn set_hit(&mut self, hit: bool) {
        if hit == self.hit { return; }
        self.hit = hit;
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
            let ex = if hit { ex & !WS_EX_TRANSPARENT } else { ex | WS_EX_TRANSPARENT };
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex as isize);
        }
    }

    fn tick(&mut self) {
        let mut pt = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } == 0 { return; }
        let prev = self.cursor;
        self.cursor = Point::from_xy((pt.x - self.origin.0) as f32 / self.s, (pt.y - self.origin.1) as f32 / self.s);
        if self.moving_anchor {
            let (mx, _, mw, _) = self.monitor;
            self.cfg.anchor = ((pt.x - mx) as f32 / mw).clamp(0.05, 0.95);
            self.place();
        }
        let over = self.over_charm();
        self.set_hit(over || self.drag.is_some() || self.moving_anchor);
        let (vx, vy) = (self.cursor.x - prev.x, self.cursor.y - prev.y);
        if over && self.drag.is_none() && !self.moving_anchor && vx.hypot(vy) > 6.0 {
            self.rope.impulse(vx * 0.12, vy * 0.08);
        }

        let now = Instant::now();
        self.acc += (now - self.last).as_secs_f32().min(0.05);
        self.last = now;
        let target = self.drag.map(|o| Point::from_xy(self.cursor.x - o.x, self.cursor.y - o.y));
        while self.acc >= DT {
            self.acc -= DT;
            if !self.rope.asleep {
                self.rope.step(target); // Verlet keeps throw velocity on release
                self.dirty = true;
            }
        }
        if self.dirty {
            if let (Some(sf), Some(c)) = (&mut self.surface, &self.charm) {
                sf.draw(&self.rope, c, self.s);
                sf.present(self.hwnd, self.origin.0, self.origin.1);
            }
            self.dirty = false;
        }
    }

    fn open_panel(&mut self) {
        if let Some(c) = &mut self.panel {
            if matches!(c.try_wait(), Ok(None)) {
                let title: Vec<u16> = "Hangman\0".encode_utf16().collect();
                unsafe {
                    let w = FindWindowW(std::ptr::null(), title.as_ptr());
                    ShowWindow(w, SW_RESTORE);
                    SetForegroundWindow(w);
                }
                return;
            }
        }
        self.panel = std::env::current_exe().ok().and_then(|e| std::process::Command::new(e).arg("--panel").spawn().ok());
    }

    /// Pick up changes from the control window.
    fn sync(&mut self, el: &ActiveEventLoop) {
        if let Some(f) = config::dir().map(|d| d.join("show")) {
            if std::fs::remove_file(f).is_ok() { self.open_panel(); }
        }
        if let Some(Ok(Some(status))) = self.panel.as_mut().map(|c| c.try_wait()) {
            self.panel = None;
            if status.code() == Some(2) { el.exit(); }
        }
        let m = config::modified();
        if m == self.seen { return; }
        self.seen = m;
        let old = std::mem::replace(&mut self.cfg, Config::load());
        let c = &self.cfg;
        let look = old.charm != c.charm || old.scale != c.scale || old.stamp != c.stamp;
        if look || old.rope != c.rope { self.rebuild(); } else if old.anchor != c.anchor { self.place(); }
        if look {
            if let Some(t) = &self.tray { tray::refresh(t, &self.cfg, self.drag_anchor); }
        }
    }

    fn command(&mut self, id: &str, el: &ActiveEventLoop) {
        match id {
            "quit" => { el.exit(); return; }
            "open" => { self.open_panel(); return; }
            "left" => self.cfg.anchor = 0.05,
            "center" => self.cfg.anchor = 0.5,
            "right" => self.cfg.anchor = 0.95,
            "drag" => self.drag_anchor = !self.drag_anchor,
            "s" => self.cfg.scale = 0.75,
            "m" => self.cfg.scale = 1.0,
            "l" => self.cfg.scale = 1.3,
            "startup" => tray::set_autostart(!tray::autostart()),
            "load" => { self.open_panel(); return; } // uploads run in the control window
            other => self.cfg.charm = other.into(),
        }
        if matches!(id, "left" | "center" | "right") { self.place(); }
        else if !matches!(id, "drag" | "startup") { self.rebuild(); }
        self.cfg.save();
        if let Some(t) = &self.tray { tray::refresh(t, &self.cfg, self.drag_anchor); }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        let attrs = Window::default_attributes()
            .with_title("HangmanOverlay")
            .with_decorations(false)
            .with_resizable(false)
            .with_active(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_skip_taskbar(true);
        let window = el.create_window(attrs).expect("window");
        if let Ok(RawWindowHandle::Win32(h)) = window.window_handle().map(|h| h.as_raw()) {
            self.hwnd = h.hwnd.get() as HWND;
        }
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
            let ex = (ex & !WS_EX_APPWINDOW) | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex as isize);
        }
        if let Some(m) = el.primary_monitor().or_else(|| el.available_monitors().next()) {
            self.monitor = (m.position().x, m.position().y, m.size().width as f32, m.scale_factor() as f32);
        }
        self.window = Some(window);
        self.tray = tray::create(&self.cfg);
        self.rebuild();
        if !self.hidden { self.open_panel(); }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        if let WindowEvent::MouseInput { state, button: MouseButton::Left, .. } = e {
            if state == ElementState::Pressed {
                if self.drag_anchor {
                    self.moving_anchor = true;
                } else {
                    let c = self.rope.p[N - 1];
                    self.drag = Some(Point::from_xy(self.cursor.x - c.x, self.cursor.y - c.y));
                    self.rope.wake();
                }
            } else {
                if self.moving_anchor { self.cfg.save(); }
                self.moving_anchor = false;
                self.drag = None;
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        while let Ok(e) = MenuEvent::receiver().try_recv() {
            self.command(e.id.0.as_str(), el);
        }
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            if matches!(e, TrayIconEvent::Click { button: TrayButton::Left, .. }) { self.open_panel(); }
        }
        if self.window.is_some() && self.polled.elapsed() >= Duration::from_millis(100) {
            self.polled = Instant::now();
            self.sync(el);
        }
        // 60 Hz while moving; the same cheap cursor poll while asleep.
        if self.window.is_some() && self.last.elapsed() >= Duration::from_millis(15) {
            self.tick();
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.last + Duration::from_millis(16)));
    }
}

fn main() {
    if std::env::args().any(|a| a == "--panel") {
        std::process::exit(panel::run());
    }
    let name: Vec<u16> = "HangmanSingleInstance\0".encode_utf16().collect();
    unsafe {
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Some(d) = config::dir() { let _ = std::fs::write(d.join("show"), ""); }
            return;
        }
    }
    let cfg = Config::load();
    cfg.save();
    let mut app = App {
        panel: None, seen: config::modified(), polled: Instant::now(),
        hidden: std::env::args().any(|a| a == "--hidden"),
        rope: Rope::new(200.0, cfg.rope, 60.0), cfg, window: None, hwnd: std::ptr::null_mut(), tray: None,
        surface: None, charm: None, s: 1.0, origin: (0, 0), monitor: (0, 0, 1920.0, 1.0),
        cursor: Point::zero(), drag: None, drag_anchor: false, moving_anchor: false, hit: false,
        dirty: true, last: Instant::now(), acc: 0.0,
    };
    let el = EventLoop::new().expect("event loop");
    el.run_app(&mut app).expect("run");
    if let Some(c) = &mut app.panel { let _ = c.kill(); }
}
