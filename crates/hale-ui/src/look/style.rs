//! The desktops of Hale. A design stands on one of them, and what this toolkit draws takes on its shapes.

use super::Design;
use std::sync::OnceLock;

/// Which desktop a page stands on: [`Env::style`](crate::Env::style). A page may arrange itself by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// The line with the ring on it, as Hale was before 1.0. Also every screen without a person's design.
    #[default]
    Line,
    /// A rail at the left, large calm surfaces.
    Tan,
    /// A bar at the top, glass, round buttons, coloured tiles.
    Ada,
    /// A bar at the bottom, windows with a list at the left and a bar at the chosen entry.
    Pano,
}

impl Style {
    /// All of them.
    pub const ALL: [Style; 4] = [Style::Line, Style::Tan, Style::Ada, Style::Pano];

    /// The name in `look.json` and for `hale-design`.
    pub fn name(self) -> &'static str {
        match self {
            Style::Line => "line",
            Style::Tan => "tan",
            Style::Ada => "ada",
            Style::Pano => "pano",
        }
    }

    /// The style with this name. An unknown one counts as [`Style::Line`].
    pub fn from_name(name: &str) -> Self {
        Self::ALL.into_iter().find(|s| s.name() == name).unwrap_or_default()
    }

    /// Whether it has surfaces: rails, cards and filled buttons instead of lines.
    pub fn has_surfaces(self) -> bool {
        self != Style::Line
    }

    pub(crate) fn shape(self) -> Shape {
        match self {
            // The parts of this one draw themselves as they always did.
            Style::Line => Shape { window: 5.0, button: 8.0, row: 8.0, card: 8.0, field: 5.0, high: 40.0, low: 32.0 },
            Style::Tan => {
                Shape { window: 22.0, button: 14.0, row: 14.0, card: 18.0, field: 16.0, high: 44.0, low: 36.0 }
            }
            Style::Ada => {
                Shape { window: 24.0, button: 99.0, row: 12.0, card: 18.0, field: 20.0, high: 36.0, low: 30.0 }
            }
            Style::Pano => Shape { window: 11.0, button: 8.0, row: 7.0, card: 10.0, field: 7.0, high: 36.0, low: 30.0 },
        }
    }
}

/// The measures of a style.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    /// The radius of windows that everything here belongs to. A design with another one changes the others alike.
    pub window: f32,
    pub button: f32,
    pub row: f32,
    pub card: f32,
    pub field: f32,
    /// The height of a button, and of a small one.
    pub high: f32,
    pub low: f32,
}

/// What is round in its own way: see [`Env::corner`](crate::Env::corner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// A button.
    Button,
    /// The ground of a row, a picture in a list.
    Row,
    /// A card, a message.
    Card,
    /// A field for text.
    Field,
}

impl Design {
    /// The design of a desktop as Hale brings it, for a program that never reads what a person chose:
    /// [`Cx::wear`](crate::Cx::wear).
    pub fn of(style: Style) -> Self {
        static ALL: OnceLock<[Design; 4]> = OnceLock::new();
        let read = |text: &str| Design::read(text).expect("the designs that are part of the program are whole");
        let all = ALL.get_or_init(|| {
            [
                Design::default(),
                read(include_str!("../../looks/tan.json")),
                read(include_str!("../../looks/ada.json")),
                read(include_str!("../../looks/pano.json")),
            ]
        });
        all[style as usize].clone()
    }

    /// The desktop it stands on.
    pub fn style(&self) -> Style {
        self.style
    }

    /// Its colours for the night or the day. An approval has none but those of Hale.
    pub fn palette(&self, mood: crate::Mood) -> &crate::Palette {
        match mood {
            crate::Mood::Night => &self.night,
            crate::Mood::Day => &self.day,
            crate::Mood::Approval => mood.palette(),
        }
    }

    /// The colours of its sky from top to bottom.
    pub fn sky(&self, mood: crate::Mood) -> [crate::Color; 3] {
        if mood == crate::Mood::Day { self.skies[1] } else { self.skies[0] }
    }

    /// The radius of the corners of something in this design.
    pub(crate) fn corner(&self, corner: Corner) -> f32 {
        let shape = self.style.shape();
        let own = match corner {
            Corner::Button => shape.button,
            Corner::Row => shape.row,
            Corner::Card => shape.card,
            Corner::Field => shape.field,
        };
        own * self.radius / shape.window
    }
}
