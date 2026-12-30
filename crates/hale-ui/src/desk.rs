//! Small true pictures of the desktops of Hale, to choose one by. They are painted from lines and surfaces, so they
//! need no file, and are kept as long as they are the ones that were shown last.

mod canvas;
mod walls;
mod windows;

use crate::{
    look::{Design, Style},
    make::picture,
    node::Node,
    picture::Picture,
    tokens::{Color, Mood},
};
use canvas::Canvas;
use serde::Deserialize;
use std::{cell::RefCell, rc::Rc};

/// How high a picture is for its width.
pub const DESK_SHAPE: f32 = 0.625;
/// So many pictures are kept.
const KEPT: usize = 40;

/// The strip of the line, which people can move.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strip {
    top: bool,
    compact: bool,
    floating: bool,
    height: f32,
}

/// What is behind the windows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wall {
    /// The picture that belongs to the desktop.
    Own,
    /// Hale's sky, in the colours of the design.
    Sky,
    Plain(Color),
}

/// A desktop to draw a small picture of.
#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    design: Design,
    strip: Strip,
    wall: Wall,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Raw {
    strip: RawStrip,
    wallpaper: RawWall,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawStrip {
    position: String,
    width: String,
    floating: bool,
    height: Option<f32>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawWall {
    kind: String,
    color: String,
}

impl Desk {
    /// The desktop as Hale brings it.
    pub fn of(style: Style) -> Self {
        let strip = Strip { top: false, compact: false, floating: false, height: 56.0 };
        let wall = if style == Style::Line { Wall::Sky } else { Wall::Own };
        Self { design: Design::of(style), strip, wall }
    }

    /// The one that this `look.json` describes, such as a `preview` of `hale-design list`. `None` when it is no such
    /// file; a value in it that makes no sense is replaced by Hale's own.
    pub fn read(look: &str) -> Option<Self> {
        let design = Design::read(look)?;
        // Wrong kinds of values in these two leave the rest of the picture as it is.
        let raw: Raw = serde_json::from_str(look).unwrap_or_default();
        let wall = match raw.wallpaper.kind.as_str() {
            "color" => crate::look::color(&raw.wallpaper.color.into()).map_or(Wall::Sky, Wall::Plain),
            "picture" if design.style() != Style::Line => Wall::Own,
            _ => Wall::Sky,
        };
        let strip = Strip {
            top: raw.strip.position == "top",
            compact: raw.strip.width == "compact",
            floating: raw.strip.floating,
            height: raw.strip.height.filter(|h| h.is_finite()).unwrap_or(56.0).clamp(40.0, 96.0),
        };
        Some(Self { design, strip, wall })
    }

    /// What windows and words look like there.
    pub fn design(&self) -> &Design {
        &self.design
    }

    fn paint(&self, mood: Mood, width: u32) -> Picture {
        let height = (width as f32 * DESK_SHAPE).round() as u32;
        let mut c = Canvas::new(width, height);
        walls::paint(&mut c, self, mood);
        windows::paint(&mut c, self, mood);
        c.finish()
    }

    /// Paints it, or gives the one that was painted before.
    fn picture(&self, mood: Mood, width: u32) -> Rc<Picture> {
        type Kept = Vec<(Desk, Mood, u32, Rc<Picture>)>;
        thread_local!(static ALL: RefCell<Kept> = const { RefCell::new(Vec::new()) });
        ALL.with_borrow_mut(|all| {
            let one = match all.iter().position(|(d, m, w, _)| (*m, *w) == (mood, width) && d == self) {
                Some(i) => all.remove(i),
                None => (self.clone(), mood, width, Rc::new(self.paint(mood, width))),
            };
            let picture = one.3.clone();
            all.push(one);
            if all.len() > KEPT {
                all.remove(0);
            }
            picture
        })
    }
}

/// A picture of a desktop at night or by day, `width` wide and [`DESK_SHAPE`] of that high. Round its corners and give
/// it an edge where it stands.
pub fn desktop<M: 'static>(desk: &Desk, mood: Mood, width: f32) -> Node<M> {
    let desk = desk.clone();
    crate::part(move |look| {
        let pixels = (width * look.env.scale).round().clamp(16.0, 4096.0);
        picture(&desk.picture(mood, pixels as u32))
    })
    .width(width)
    .height((width * DESK_SHAPE).round())
    .clip()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(p: &Picture, x: f32, y: f32) -> u32 {
        let mut one = [0];
        p.row((x * p.width() as f32) as u32, (y * p.height() as f32) as u32, &mut one);
        one[0]
    }

    fn solid(c: Color) -> u32 {
        u32::from_be_bytes([255, c.r, c.g, c.b])
    }

    #[test]
    fn each_desktop_has_its_bar_where_it_belongs() {
        for mood in [Mood::Night, Mood::Day] {
            let paint = |style| Desk::of(style).paint(mood, 720);
            let base = |style| solid(Design::of(style).palette(mood).base);
            assert_eq!(pixel(&paint(Style::Tan), 0.005, 0.7), base(Style::Tan), "a rail at the left");
            assert_eq!(pixel(&paint(Style::Pano), 0.6, 0.985), base(Style::Pano), "a bar at the bottom");
            let ada = paint(Style::Ada);
            assert_eq!(pixel(&ada, 0.5, 0.012), 0xFF05_090B, "an island at the top");
            assert!((0..ada.height()).all(|y| pixel(&ada, 0.3, y as f32 / ada.height() as f32) >> 24 == 255));
        }
    }

    #[test]
    fn a_design_shows_its_own_colours_and_strip() {
        let read = |text: &str| Desk::read(text).unwrap();
        assert!(Desk::read("half {").is_none());
        let plain =
            read(r##"{"wallpaper":{"kind":"color","color":"#102030"},"strip":{"position":"top","height":9000}}"##);
        assert_eq!((plain.strip.top, plain.strip.height), (true, 96.0));
        assert_eq!(pixel(&plain.paint(Mood::Night, 300), 0.02, 0.9), 0xFF10_2030);
        assert_eq!(read(r#"{"strip":5}"#), Desk::of(Style::Line));
        assert_eq!(read(include_str!("../looks/tan.json")), Desk::of(Style::Tan));
        assert_eq!(read(r##"{"wallpaper":{"kind":"color","color":"red"}}"##).wall, Wall::Sky);
    }

    #[test]
    fn a_picture_is_painted_once() {
        let desk = Desk::of(Style::Ada);
        let first = desk.picture(Mood::Day, 200);
        assert_eq!(desk.picture(Mood::Day, 200).id(), first.id());
        assert_ne!(desk.picture(Mood::Night, 200).id(), first.id());
        (100..200).for_each(|w| drop(desk.picture(Mood::Day, w)));
        assert_ne!(desk.picture(Mood::Day, 200).id(), first.id(), "the oldest ones go");
    }
}
