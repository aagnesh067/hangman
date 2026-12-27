use crate::{assets, config, config::Config, tray};
use eframe::egui::{self, vec2};

struct Panel {
    cfg: Config,
    seen: Option<std::time::SystemTime>,
    thumbs: Vec<(&'static str, &'static str, egui::TextureHandle)>,
    custom: Option<egui::TextureHandle>,
    startup: bool,
    note: &'static str,
    job: Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>,
    first_time: bool,
}

fn texture(ctx: &egui::Context, id: &str, c: &Config) -> Option<egui::TextureHandle> {
    let p = assets::load(id, c.custom.as_deref(), 96.0, 96.0)?;
    let img = egui::ColorImage::from_rgba_premultiplied([p.width() as usize, p.height() as usize], p.data());
    Some(ctx.load_texture(id, img, Default::default()))
}

fn card(ui: &mut egui::Ui, t: &egui::TextureHandle, name: &str, on: bool) -> bool {
    let size = t.size_vec2() * (56.0 / t.size_vec2().max_elem());
    ui.vertical_centered(|ui| {
        let b = egui::ImageButton::new(egui::load::SizedTexture::new(t.id(), size)).selected(on);
        let hit = ui.add_sized([80.0, 68.0], b).clicked();
        ui.small(name);
        hit
    }).inner
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let m = config::modified();
        if m != self.seen {
            self.seen = m;
            self.cfg = Config::load();
            self.custom = texture(ctx, "custom", &self.cfg);
        }
        let mut changed = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            let upload = egui::Button::new("Upload Custom Photo (PNG / JPG / SVG / WEBP)")
                .min_size(vec2(ui.available_width(), 40.0));
            if ui.add_enabled(self.job.is_none(), upload).clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg", "webp", "svg"]).pick_file() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let repaint = ctx.clone();
                    self.first_time = assets::model_path().is_some_and(|m| !m.exists());
                    self.note = "";
                    self.job = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(assets::import(&p));
                        repaint.request_repaint();
                    });
                }
            }
            if let Some(result) = self.job.as_ref().map(|rx| rx.try_recv()) {
                match result {
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(if self.first_time {
                                "Removing background (first-time AI model download ~4.5 MB)..."
                            } else {
                                "Removing background..."
                            });
                        });
                    }
                    Ok(Some(out)) => {
                        self.job = None;
                        self.cfg.custom = Some(out);
                        self.cfg.charm = "custom".into();
                        self.cfg.stamp += 1;
                        self.custom = texture(ctx, "custom", &self.cfg);
                        changed = true;
                    }
                    _ => {
                        self.job = None;
                        self.note = "That image couldn’t be used.";
                    }
                }
            }
            if !self.note.is_empty() { ui.label(self.note); }
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                egui::Grid::new("charms").num_columns(4).show(ui, |ui| {
                    let mine = self.custom.iter().map(|t| ("custom", "Upload", t));
                    for (i, (id, name, t)) in mine.chain(self.thumbs.iter().map(|(i, n, t)| (*i, *n, t))).enumerate() {
                        if card(ui, t, name, self.cfg.charm == id) {
                            self.cfg.charm = id.into();
                            changed = true;
                        }
                        if i % 4 == 3 { ui.end_row(); }
                    }
                });
            });
            ui.separator();
            changed |= ui.add(egui::Slider::new(&mut self.cfg.anchor, 0.05..=0.95).text("Position")).changed();
            changed |= ui.add(egui::Slider::new(&mut self.cfg.rope, 60.0..=200.0).suffix(" px").text("Rope length")).changed();
            let mut percent = self.cfg.scale * 100.0;
            if ui.add(egui::Slider::new(&mut percent, 75.0..=130.0).suffix("%").fixed_decimals(0).text("Charm size")).changed() {
                self.cfg.scale = percent / 100.0;
                changed = true;
            }
            if ui.checkbox(&mut self.startup, "Start with Windows").changed() {
                tray::set_autostart(self.startup);
                self.startup = tray::autostart();
            }
            ui.horizontal(|ui| {
                if ui.button("Hide to Tray").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                if ui.button("Quit App").clicked() { std::process::exit(2); }
            });
        });
        if changed {
            self.cfg.save();
            self.seen = config::modified();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

/// Uses Chinese Rocks when assets/chinese_rocks.ttf was present at build time.
fn set_fonts(_ctx: &egui::Context) {
    #[cfg(has_rocks_font)]
    {
        let mut fonts = egui::FontDefinitions::default();
        let data = egui::FontData::from_static(include_bytes!("../assets/chinese_rocks.ttf"));
        fonts.font_data.insert("chinese_rocks".into(), data);
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, "chinese_rocks".into());
        }
        _ctx.set_fonts(fonts);
    }
}

/// Runs in its own process, so closing the window frees all of its memory.
pub fn run() -> i32 {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(vec2(420.0, 560.0)).with_resizable(false),
        ..Default::default()
    };
    let result = eframe::run_native("Hangman", options, Box::new(|cc| {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        set_fonts(&cc.egui_ctx);
        let cfg = Config::load();
        let thumbs = assets::BUILTINS.iter().filter_map(|&(i, n)| Some((i, n, texture(&cc.egui_ctx, i, &cfg)?))).collect();
        let custom = texture(&cc.egui_ctx, "custom", &cfg);
        Ok(Box::new(Panel { thumbs, custom, cfg, seen: config::modified(), startup: tray::autostart(), note: "", job: None, first_time: false }))
    }));
    if result.is_ok() { 0 } else { 1 }
}
