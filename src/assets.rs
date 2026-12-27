use resvg::{tiny_skia::{IntSize, Pixmap, Transform}, usvg};
use image::{imageops::FilterType, GrayImage, ImageDecoder, RgbaImage};
use ort::{session::Session, value::Tensor};
use std::{io::Read, path::Path};

pub const BUILTINS: [(&str, &str); 17] = [("nazar", "Nazar"), ("nimbu", "Nimbu"), ("cat", "Cute Cat"), ("ghost", "Ghost"), ("skull", "Cyber Skull"), ("pendant", "Pendant"), ("moon", "Moon"), ("star", "Star"), ("lotus", "Lotus"), ("crystal", "Crystal"), ("lantern", "Lantern"), ("heart", "Heart"), ("rocket", "Rocket"), ("comet", "Comet"), ("crown", "Crown"), ("sword", "Sword"), ("planet", "Planet")];

/// Rasterize a charm to fit inside a w x h pixel box.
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
            return if p.extension()?.eq_ignore_ascii_case("svg") {
                svg(&std::fs::read(p).ok()?, w, h)
            } else {
                raster(image::open(p).ok()?, w, h)
            };
        }
    };
    svg(text.as_bytes(), w, h)
}

/// Copy an upload into the app folder, removing a solid background from opaque pictures.
pub fn import(src: &Path) -> Option<std::path::PathBuf> {
    let dir = crate::config::dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    if src.extension()?.eq_ignore_ascii_case("svg") {
        svg(&std::fs::read(src).ok()?, 64.0, 64.0)?;
        let out = dir.join("custom.svg");
        std::fs::copy(src, &out).ok()?;
        return Some(out);
    }
    let mut reader = image::ImageReader::open(src).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let turn = reader.orientation().ok(); // phone photos are often stored sideways
    let mut full = image::DynamicImage::from_decoder(reader).ok()?;
    if let Some(o) = turn { full.apply_orientation(o); }
    let full = full.into_rgba8();

    let cut = if full.pixels().all(|p| p[3] == 255) {
        ai_cutout(&full).and_then(|i| crop(&i)).or_else(|_| {
            let mut i = full.clone();
            flood_fill(&mut i);
            crop(&i)
        })
    } else {
        crop(&full)
    };
    let out = dir.join("custom.png");
    // The charm is drawn small, so cap the stored size.
    image::DynamicImage::ImageRgba8(cut.ok()?).thumbnail(600, 600).save(&out).ok()?;
    Some(out)
}

const MODEL_URL: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx";
type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub fn model_path() -> Option<std::path::PathBuf> { Some(crate::config::dir()?.join("u2netp.onnx")) }

fn download_model(path: &Path) -> Res<()> {
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(60)).build();
    let mut bytes = Vec::new();
    agent.get(MODEL_URL).call()?.into_reader().take(20_000_000).read_to_end(&mut bytes)?;
    if bytes.len() < 4_000_000 { return Err("incomplete model download".into()); }
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

fn ai_cutout(src: &RgbaImage) -> Res<RgbaImage> {
    let path = model_path().ok_or("no app folder")?;
    if !path.exists() { download_model(&path)?; }

    let small = image::imageops::resize(src, 320, 320, FilterType::Triangle);
    let (mean, std) = ([0.485f32, 0.456, 0.406], [0.229f32, 0.224, 0.225]);
    let mut data = vec![0f32; 3 * 320 * 320];
    for (i, p) in small.pixels().enumerate() {
        for c in 0..3 { data[c * 320 * 320 + i] = (p[c] as f32 / 255.0 - mean[c]) / std[c]; }
    }
    let env = ort::init().build()?; let mut session = Session::builder(&env)?.commit_from_file(&path).map_err(|e| {
        let _ = std::fs::remove_file(&path); // damaged file: fetch again next time
        e
    })?;
    let input = Tensor::from_array(([1usize, 3, 320, 320], data))?;
    let outputs = session.run(ort::inputs![input])?;
    let (_, mask) = outputs[0].try_extract_tensor::<f32>()?;
    if mask.len() != 320 * 320 { return Err("unexpected mask size".into()); }

    let (lo, hi) = mask.iter().fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
    if hi - lo < 1e-6 { return Err("empty mask".into()); }
    let gray = GrayImage::from_fn(320, 320, |x, y| {
        image::Luma([((mask[(y * 320 + x) as usize] - lo) / (hi - lo) * 255.0) as u8])
    });
    let alpha = image::imageops::resize(&gray, src.width(), src.height(), FilterType::Triangle);
    let mut out = src.clone();
    for (p, a) in out.pixels_mut().zip(alpha.pixels()) { p[3] = a[0]; }
    Ok(out)
}

/// Crop to pixels with alpha above 15, keeping 4 px of padding.
fn crop(img: &RgbaImage) -> Res<RgbaImage> {
    let (w, h) = img.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > 15 { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y); }
    }
    if x0 > x1 { return Err("nothing left after cutout".into()); }
    let (x0, y0) = (x0.saturating_sub(4), y0.saturating_sub(4));
    let (x1, y1) = ((x1 + 4).min(w - 1), (y1 + 4).min(h - 1));
    Ok(image::imageops::crop_imm(img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image())
}

fn flood_fill(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    let bg = *img.get_pixel(0, 0);
    let mut stack: Vec<(u32, u32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect();
    while let Some((x, y)) = stack.pop() {
        let p = img.get_pixel_mut(x, y);
        if p[3] == 0 || (0..3).map(|c| (p[c] as i32 - bg[c] as i32).abs()).sum::<i32>() > 60 { continue; }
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

