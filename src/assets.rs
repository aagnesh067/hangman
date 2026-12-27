use resvg::{tiny_skia::{IntSize, Pixmap, Transform}, usvg};
use image::{ImageDecoder, RgbaImage};
use std::path::Path;

pub const BUILTINS: [(&str, &str); 22] = [
    ("webmask", "Web Mask"),
    ("visorhelm", "Cyber Helm"),
    ("hoodmask", "Iron Hood"),
    ("splitmask", "Merc Mask"),
    ("cowl", "Night Cowl"),
    ("nazar", "Nazar"),
    ("nimbu", "Nimbu"),
    ("cat", "Cute Cat"),
    ("ghost", "Ghost"),
    ("skull", "Cyber Skull"),
    ("pendant", "Pendant"),
    ("moon", "Moon"),
    ("star", "Star"),
    ("lotus", "Lotus"),
    ("crystal", "Crystal"),
    ("lantern", "Lantern"),
    ("heart", "Heart"),
    ("rocket", "Rocket"),
    ("comet", "Comet"),
    ("crown", "Crown"),
    ("sword", "Sword"),
    ("planet", "Planet"),
];

pub fn load(id: &str, custom: Option<&Path>, w: f32, h: f32) -> Option<Pixmap> {
    let text: &str = match id {
        "nazar" => include_str!("../assets/nazar.svg"),
        "nimbu" => include_str!("../assets/nimbu.svg"),
        "cat" => include_str!("../assets/cat.svg"),
        "ghost" => include_str!("../assets/ghost.svg"),
        "skull" => include_str!("../assets/skull.svg"),
        "pendant" => include_str!("../assets/pendant.svg"),
        "moon" => include_str!("../assets/moon.svg"),
        "star" => include_str!("../assets/star.svg"),
        "lotus" => include_str!("../assets/lotus.svg"),
        "crystal" => include_str!("../assets/crystal.svg"),
        "lantern" => include_str!("../assets/lantern.svg"),
        "heart" => include_str!("../assets/heart.svg"),
        "rocket" => include_str!("../assets/rocket.svg"),
        "comet" => include_str!("../assets/comet.svg"),
        "crown" => include_str!("../assets/crown.svg"),
        "sword" => include_str!("../assets/sword.svg"),
        "planet" => include_str!("../assets/planet.svg"),
        _ => {
            let p = custom?;
            return if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
                svg(&std::fs::read(p).ok()?, w, h)
            } else {
                raster(image::open(p).ok()?, w, h)
            };
        }
    };
    svg(text.as_bytes(), w, h)
}

/// Instant pure-Rust import: preserves transparent PNGs/SVGs and strips solid outer backgrounds on opaque images.
pub fn import(src: &Path) -> Option<std::path::PathBuf> {
    let dir = crate::config::dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    if src.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
        svg(&std::fs::read(src).ok()?, 64.0, 64.0)?;
        let out = dir.join("custom.svg");
        std::fs::copy(src, &out).ok()?;
        return Some(out);
    }

    let mut reader = image::ImageReader::open(src).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let turn = reader.orientation().ok();
    let mut full = image::DynamicImage::from_decoder(reader).ok()?;
    if let Some(o) = turn { full.apply_orientation(o); }
    let orig = full.thumbnail(600, 600).into_rgba8();
    let mut img = orig.clone();

    if img.pixels().all(|p| p[3] >= 250) {
        flood_fill(&mut img);
    }

    let final_img = crop(&img).unwrap_or(orig);
    let out = dir.join("custom.png");
    final_img.save(&out).ok()?;
    Some(out)
}

fn crop(img: &RgbaImage) -> Option<RgbaImage> {
    let (w, h) = img.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > 15 { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y); }
    }
    if x0 > x1 { return None; }
    let (x0, y0) = (x0.saturating_sub(4), y0.saturating_sub(4));
    let (x1, y1) = ((x1 + 4).min(w - 1), (y1 + 4).min(h - 1));
    Some(image::imageops::crop_imm(img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image())
}

fn flood_fill(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 { return; }
    let bg = *img.get_pixel(0, 0);
    let mut stack: Vec<(u32, u32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect();
    while let Some((x, y)) = stack.pop() {
        let p = img.get_pixel_mut(x, y);
        if p[3] == 0 || (0..3).map(|c| (p[c] as i32 - bg[c] as i32).abs()).sum::<i32>() > 65 { continue; }
        p[3] = 0;
        if x > 0 { stack.push((x - 1, y)); }
        if y > 0 { stack.push((x, y - 1)); }
        if x + 1 < w { stack.push((x + 1, y)); }
        if y + 1 < h { stack.push((x, y + 1)); }
    }
}

fn svg(data: &[u8], w: f32, h: f32) -> Option<Pixmap> {
    let tree = usvg::Tree::from_data(data, &usvg::Options::default()).ok()?;
    let s = (w / tree.size().width()).min(h / tree.size().height());
    let mut pm = Pixmap::new((tree.size().width() * s).ceil() as u32, (tree.size().height() * s).ceil() as u32)?;
    resvg::render(&tree, Transform::from_scale(s, s), &mut pm.as_mut());
    Some(pm)
}

fn raster(img: image::DynamicImage, w: f32, h: f32) -> Option<Pixmap> {
    let mut rgba = img.resize(w as u32, h as u32, image::imageops::FilterType::Triangle).into_rgba8();
    for p in rgba.pixels_mut() {
        let a = p[3] as u16;
        for c in 0..3 { p[c] = (p[c] as u16 * a / 255) as u8; }
    }
    let size = IntSize::from_wh(rgba.width(), rgba.height())?;
    Pixmap::from_vec(rgba.into_raw(), size)
}

