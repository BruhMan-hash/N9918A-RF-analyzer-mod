use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, Rect,
    SpreadMode, Stroke, StrokeDash, Transform,
};

#[derive(Clone, Copy, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn to_color(self, a: u8) -> Color {
        Color::from_rgba8(self.0, self.1, self.2, a)
    }
}

struct CachedGlyph {
    width: usize,
    height: usize,
    xmin: i32,
    ymin: i32,
    advance: f32,
    bitmap: Vec<u8>,
}

pub struct Canvas2D {
    pub width: u32,
    pub height: u32,
    pixmap: Pixmap,
    font: Font,
    glyph_cache: HashMap<(char, u32), CachedGlyph>,
}

impl Canvas2D {
    pub fn new(width: u32, height: u32) -> Self {
        let font_bytes = include_bytes!("../assets/LiberationMono-Regular.ttf");
        let font = Font::from_bytes(font_bytes as &[u8], FontSettings::default())
            .expect("Failed to load LiberationMono-Regular.ttf");
        let pixmap = Pixmap::new(width, height).expect("Failed to create Pixmap");
        Self {
            width,
            height,
            pixmap,
            font,
            glyph_cache: HashMap::new(),
        }
    }

    pub fn clear(&mut self, c: Rgb) {
        self.pixmap.fill(c.to_color(255));
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let data = self.pixmap.data_mut();
        data[idx] = c.0;
        data[idx + 1] = c.1;
        data[idx + 2] = c.2;
        data[idx + 3] = 255;
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        self.fill_rect_alpha(x, y, w, h, c, 255);
    }

    pub fn fill_rect_alpha(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, alpha: u8) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, alpha);
            paint.anti_alias = false;
            self.pixmap
                .fill_rect(rect, &paint, Transform::identity(), None);
        }
    }

    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, stroke_w: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(x + 0.5, y + 0.5);
        pb.line_to(x + w - 0.5, y + 0.5);
        pb.line_to(x + w - 0.5, y + h - 0.5);
        pb.line_to(x + 0.5, y + h - 0.5);
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = false;
            let stroke = Stroke {
                width: stroke_w,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn fill_gradient_v(&mut self, x: f32, y: f32, w: f32, h: f32, top: Rgb, bottom: Rgb) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            let stops = vec![
                GradientStop::new(0.0, top.to_color(255)),
                GradientStop::new(1.0, bottom.to_color(255)),
            ];
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(x, y),
                Point::from_xy(x, y + h),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint {
                    shader,
                    anti_alias: false,
                    ..Default::default()
                };
                self.pixmap
                    .fill_rect(rect, &paint, Transform::identity(), None);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            self.pixmap.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
        }
    }

    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, c: Rgb, width: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(x1, y1);
        pb.line_to(x2, y2);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            let stroke = Stroke {
                width,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn draw_dashed_line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        c: Rgb,
        width: f32,
        dash_on: f32,
        dash_off: f32,
    ) {
        let mut pb = PathBuilder::new();
        pb.move_to(x1, y1);
        pb.line_to(x2, y2);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = false;
            let stroke = Stroke {
                width,
                dash: StrokeDash::new(vec![dash_on, dash_off], 0.0),
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn draw_polyline(&mut self, pts: &[(f32, f32)], c: Rgb, width: f32) {
        if pts.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            pb.line_to(x, y);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            let stroke = Stroke {
                width,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, width: f32) {
        if r <= 0.0 {
            return;
        }
        let mut pb = PathBuilder::new();
        let steps = 72;
        for i in 0..=steps {
            let ang = (i as f32 / steps as f32) * std::f32::consts::TAU;
            let x = cx + r * ang.cos();
            let y = cy + r * ang.sin();
            if i == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            let stroke = Stroke {
                width,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn draw_arc_band(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        end_deg: f32,
        c: Rgb,
        width: f32,
    ) {
        let steps = 48;
        let mut pb = PathBuilder::new();
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let deg = start_deg + t * (end_deg - start_deg);
            let rad = deg.to_radians();
            let x = cx + r * rad.cos();
            let y = cy + r * rad.sin();
            if i == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            let stroke = Stroke {
                width,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn fill_diamond(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let mut pb = PathBuilder::new();
        pb.move_to(cx, cy - r);
        pb.line_to(cx + r, cy);
        pb.line_to(cx, cy + r);
        pb.line_to(cx - r, cy);
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color_rgba8(c.0, c.1, c.2, 255);
            paint.anti_alias = true;
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn get_glyph(&mut self, ch: char, px_key: u32) -> &CachedGlyph {
        let key = (ch, px_key);
        if !self.glyph_cache.contains_key(&key) {
            let (metrics, bitmap) = self.font.rasterize(ch, px_key as f32);
            self.glyph_cache.insert(
                key,
                CachedGlyph {
                    width: metrics.width,
                    height: metrics.height,
                    xmin: metrics.xmin,
                    ymin: metrics.ymin,
                    advance: metrics.advance_width,
                    bitmap,
                },
            );
        }
        &self.glyph_cache[&key]
    }

    #[inline]
    fn scaled_font_px(size: f32) -> f32 {
        if size <= 14.0 { (size + 3.0).min(17.0) } else { size }
    }

    pub fn measure_text(&mut self, text: &str, size: f32) -> f32 {
        let size = Self::scaled_font_px(size);
        let px_key = size.round().max(6.0) as u32;
        let mut w = 0.0_f32;
        for ch in text.chars() {
            w += self.get_glyph(ch, px_key).advance;
        }
        w
    }

    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, size: f32, c: Rgb) {
        let size = Self::scaled_font_px(size);
        let px_key = size.round().max(6.0) as u32;
        let baseline = y + size * 0.82;
        let mut cursor_x = x;

        let pw = self.width as i32;
        let ph = self.height as i32;

        for ch in text.chars() {
            let (gw, gh, xmin, ymin, adv, bitmap_ptr_len) = {
                let g = self.get_glyph(ch, px_key);
                (g.width, g.height, g.xmin, g.ymin, g.advance, g.bitmap.len())
            };

            if gw > 0 && gh > 0 && bitmap_ptr_len == gw * gh {
                let gx0 = (cursor_x + xmin as f32).round() as i32;
                let gy0 = (baseline - gh as f32 - ymin as f32).round() as i32;
                let data = self.pixmap.data_mut();
                let glyph_bitmap = &self.glyph_cache[&(ch, px_key)].bitmap;

                for row in 0..gh {
                    let py = gy0 + row as i32;
                    if py < 0 || py >= ph {
                        continue;
                    }
                    for col in 0..gw {
                        let px = gx0 + col as i32;
                        if px < 0 || px >= pw {
                            continue;
                        }
                        let alpha = glyph_bitmap[row * gw + col];
                        if alpha == 0 {
                            continue;
                        }
                        let idx = ((py as u32 * self.width + px as u32) * 4) as usize;
                        if alpha == 255 {
                            data[idx] = c.0;
                            data[idx + 1] = c.1;
                            data[idx + 2] = c.2;
                            data[idx + 3] = 255;
                        } else {
                            let a = alpha as u16;
                            let inv = 255 - a;
                            data[idx] = ((c.0 as u16 * a + data[idx] as u16 * inv) / 255) as u8;
                            data[idx + 1] =
                                ((c.1 as u16 * a + data[idx + 1] as u16 * inv) / 255) as u8;
                            data[idx + 2] =
                                ((c.2 as u16 * a + data[idx + 2] as u16 * inv) / 255) as u8;
                            data[idx + 3] = 255;
                        }
                    }
                }
            }
            cursor_x += adv;
        }
    }

    pub fn draw_text_centered(&mut self, text: &str, cx: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure_text(text, size);
        self.draw_text(text, cx - w * 0.5, y, size, c);
    }

    pub fn draw_text_right(&mut self, text: &str, right_x: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure_text(text, size);
        self.draw_text(text, right_x - w, y, size, c);
    }

    pub fn rgba_bytes(&self) -> &[u8] {
        self.pixmap.data()
    }
}
