use crate::physics::{Rope, N};
use tiny_skia::*;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

/// Per-pixel-alpha presentation through UpdateLayeredWindow.
pub struct Surface { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, bits: *mut u8, pub pm: Pixmap }

impl Surface {
    pub fn new(w: u32, h: u32) -> Option<Self> {
        let pm = Pixmap::new(w, h)?;
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w as i32;
            bi.bmiHeader.biHeight = -(h as i32);
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() { DeleteDC(dc); return None; }
            let old = SelectObject(dc, bmp);
            Some(Self { dc, bmp, old, bits: bits.cast(), pm })
        }
    }

    pub fn draw(&mut self, rope: &Rope, charm: &Pixmap, s: f32) {
        self.pm.fill(Color::TRANSPARENT);
        let mut pb = PathBuilder::new();
        pb.move_to(rope.p[0].x, rope.p[0].y);
        for i in 1..N - 2 {
            let (a, b) = (rope.p[i], rope.p[i + 1]);
            pb.quad_to(a.x, a.y, (a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        }
        let knot = rope.p[N - 2];
        pb.line_to(knot.x, knot.y);
        pb.push_circle(rope.p[0].x, 3.0, 3.0);
        pb.push_circle(knot.x, knot.y, 3.0);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color_rgba8(150, 40, 40, 255);
            let stroke = Stroke { width: 2.5, ..Default::default() };
            self.pm.stroke_path(&path, &paint, &stroke, Transform::from_scale(s, s), None);
        }
        let t = Transform::from_translate(-(charm.width() as f32) / 2.0, 0.0)
            .post_concat(Transform::from_rotate(rope.angle.to_degrees()))
            .post_translate(knot.x * s, knot.y * s);
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        self.pm.draw_pixmap(0, 0, charm.as_ref(), &paint, t, None);
    }

    pub fn present(&mut self, hwnd: HWND, x: i32, y: i32) {
        unsafe {
            let src = self.pm.data();
            let dst = std::slice::from_raw_parts_mut(self.bits, src.len());
            for (d, p) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                d.copy_from_slice(&[p[2], p[1], p[0], p[3]]);
            }
            let size = SIZE { cx: self.pm.width() as i32, cy: self.pm.height() as i32 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(hwnd, std::ptr::null_mut(), &POINT { x, y }, &size, self.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe { SelectObject(self.dc, self.old); DeleteObject(self.bmp); DeleteDC(self.dc); }
    }
}
