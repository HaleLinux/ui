//! Surfaces and lines on a screen of 1440 by 900, painted at the size of a small picture.

use crate::{
    picture::Picture,
    raster::{Icon, over, premultiplied, scale},
    tokens::Color,
};
use swash::zeno::{Cap, Fill, Join, Mask, Stroke, Style, Transform};

/// The width of the screen that everything is measured on.
const WIDE: f32 = 1440.0;

/// The colour of a surface.
#[derive(Clone, Copy)]
pub(super) enum Paint {
    Flat(Color),
    /// From one place to another: the points and the colours at both.
    Way([f32; 4], Color, Color),
    /// Around a point: the radii at which the colour begins, is strongest and ends.
    Glow([f32; 2], [f32; 3], Color),
}

impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Paint::Flat(c)
    }
}

/// From the upper to the lower edge of `[y0, y1]`.
pub(super) fn down(y0: f32, y1: f32, a: Color, b: Color) -> Paint {
    Paint::Way([0.0, y0, 0.0, y1], a, b)
}

pub(super) const fn hex(n: u32) -> Color {
    let [_, r, g, b] = n.to_be_bytes();
    Color::rgba(r, g, b, 255)
}

pub(super) struct Canvas {
    w: u32,
    h: u32,
    zoom: f32,
    pixels: Vec<u32>,
    cover: Vec<u8>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        let size = (w * h) as usize;
        Self { w, h, zoom: w as f32 / WIDE, pixels: vec![0xFF00_0000; size], cover: vec![0; size] }
    }

    pub fn finish(self) -> Picture {
        let rgba: Vec<u8> = self.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]).collect();
        Picture::from_rgba(self.w, self.h, &rgba).expect("a canvas has its size")
    }

    fn put<'a>(&mut self, path: &str, style: impl Into<Style<'a>>, to: Transform, paint: Paint) {
        self.cover.fill(0);
        Mask::new(path).style(style).transform(Some(to)).size(self.w, self.h).render_into(&mut self.cover, None);
        let flat = if let Paint::Flat(c) = paint { Some(premultiplied(c)) } else { None };
        for (i, (p, c)) in self.pixels.iter_mut().zip(&self.cover).enumerate().filter(|(_, (_, c))| **c > 0) {
            let at = || {
                let (x, y) = (i as u32 % self.w, i as u32 / self.w);
                ((x as f32 + 0.5) / self.zoom, (y as f32 + 0.5) / self.zoom)
            };
            let src = flat.unwrap_or_else(|| premultiplied(paint.color(at())));
            *p = over(*p, scale(src, u32::from(*c)));
        }
    }

    fn whole(&self) -> Transform {
        Transform::scale(self.zoom, self.zoom)
    }

    /// The surface inside a path.
    pub fn area(&mut self, path: &str, paint: impl Into<Paint>) {
        self.put(path, Fill::NonZero, self.whole(), paint.into());
    }

    /// The path itself, `width` thick.
    pub fn line(&mut self, path: &str, width: f32, paint: impl Into<Paint>) {
        // What is thinner than half a pixel would only be a haze.
        let mut line = Stroke::new(width.max(0.5 / self.zoom));
        line.cap(Cap::Round).join(Join::Round);
        self.put(path, line, self.whole(), paint.into());
    }

    /// A box with round corners.
    pub fn block(&mut self, [x, y, w, h]: [f32; 4], radius: f32, paint: impl Into<Paint>) {
        let r = radius.min(w / 2.0).min(h / 2.0);
        let (iw, ih) = (w - 2.0 * r, h - 2.0 * r);
        let path = if r <= 0.0 {
            format!("M{x} {y}h{w}v{h}h{}z", -w)
        } else {
            format!(
                "M{} {y}h{iw}a{r} {r} 0 0 1 {r} {r}v{ih}a{r} {r} 0 0 1 {} {r}h{}a{r} {r} 0 0 1 {} {}v{}a{r} {r} 0 0 1 {r} {}z",
                x + r,
                -r,
                -iw,
                -r,
                -r,
                -ih,
                -r
            )
        };
        self.area(&path, paint);
    }

    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, paint: impl Into<Paint>) {
        self.area(&circle(cx, cy, r), paint);
    }

    /// A sign with its upper left corner at `(x, y)`.
    pub fn sign(&mut self, icon: Icon, x: f32, y: f32, size: f32, stroke: f32, color: Color) {
        let k = size / 24.0 * self.zoom;
        let mut line = Stroke::new(stroke);
        line.cap(Cap::Round).join(Join::Round);
        let to = Transform::new(k, 0.0, 0.0, k, x * self.zoom, y * self.zoom);
        self.put(icon.lines(), line, to, Paint::Flat(color));
    }

    /// The soft shadow below a window.
    pub fn shadow(&mut self, [x, y, w, h]: [f32; 4], radius: f32, color: Color) {
        for i in 0..4 {
            let far = 4.0 + 7.0 * i as f32;
            self.block([x - far, y - far + 12.0, w + 2.0 * far, h + 2.0 * far], radius + far, color.fade(0.24));
        }
    }
}

pub(super) fn circle(cx: f32, cy: f32, r: f32) -> String {
    format!("M{} {cy}a{r} {r} 0 1 1 {} 0a{r} {r} 0 1 1 {} 0z", cx - r, 2.0 * r, -2.0 * r)
}

impl Paint {
    fn color(self, (x, y): (f32, f32)) -> Color {
        match self {
            Paint::Flat(c) => c,
            Paint::Way([x0, y0, x1, y1], a, b) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let share = ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6);
                a.mix(b, share.clamp(0.0, 1.0))
            }
            Paint::Glow([cx, cy], [from, most, to], c) => {
                let r = (x - cx).hypot(y - cy);
                let share = if r < most { (r - from) / (most - from) } else { (to - r) / (to - most) };
                c.fade(share.clamp(0.0, 1.0))
            }
        }
    }
}
