use crate::{
    look::Style,
    make::{fade_down, stack},
    node::{Align, Node},
    parts::icon,
    raster::Icon,
    tokens::{Color, Ink},
};

/// The colour of a sign: things of one kind have the same one everywhere on the desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Hue {
    Blue,
    Indigo,
    Teal,
    Green,
    Yellow,
    Orange,
    Red,
    Pink,
    Purple,
    Grey,
    /// The dark ground on which Hale's own ring stands.
    Hale,
}

const fn hex(n: u32) -> Color {
    let [_, r, g, b] = n.to_be_bytes();
    Color::rgba(r, g, b, 255)
}

impl Hue {
    /// The upper and the lower colour of its tile, and the one of a sign without a tile.
    fn colors(self) -> [Color; 3] {
        let [a, b, c] = match self {
            Hue::Blue => [0x5C_C8F2, 0x1C_7FC4, 0x2F_8CF0],
            Hue::Indigo => [0x86_B7FF, 0x2F_62D9, 0x3D_6FE0],
            Hue::Teal => [0x7F_D6C4, 0x17_8B7E, 0x2B_A7A0],
            Hue::Green => [0x8F_D6A0, 0x2E_8B57, 0x3B_9A62],
            Hue::Yellow => [0xFF_D36B, 0xE9_8A1F, 0xD9_A21B],
            Hue::Orange => [0xFF_B067, 0xE4_572E, 0xE8_703A],
            Hue::Red => [0xFF_8E8A, 0xD3_364F, 0xD9_443A],
            Hue::Pink => [0xFF_9EC0, 0xC9_3F78, 0xE0_457B],
            Hue::Purple => [0xC3_A6FF, 0x7A_4AD0, 0x8A_5BD6],
            Hue::Grey => [0xC6_D0D6, 0x77_868F, 0x7C_8A99],
            Hue::Hale => [0x1B_2A30, 0x07_1217, 0x7C_8A99],
        };
        [hex(a), hex(b), hex(c)]
    }

    /// The colour of a sign that stands on a quiet ground.
    pub fn ink(self) -> Ink {
        Ink::Raw(self.colors()[2])
    }
}

/// A sign on a coloured tile, `size` wide: as Ada shows applications.
pub fn tile<M>(sign: Icon, size: f32, hue: Hue) -> Node<M> {
    let [top, bottom, _] = hue.colors();
    let ink = if hue == Hue::Hale { hex(0xFF_C48C) } else { Color::rgba(255, 255, 255, 255) };
    let glyph = (size * 0.56).round();
    let glyph = icon(sign, glyph, 1.8 * glyph / 24.0, Ink::Raw(ink)).at(Align::Center, Align::Center);
    stack([fade_down(vec![(0.0, top), (1.0, bottom)]).fill(), glyph])
        .width(size)
        .height(size)
        .radius((size * 0.27).max(9.0))
        .clip()
}

/// A sign as the style shows it at the head of a row: a coloured tile in Ada, a coloured sign in Pano, a quiet one
/// on a round ground in Tan, and only the sign on the line.
pub fn sign<M: 'static>(sign: Icon, hue: Hue) -> Node<M> {
    crate::part(move |look| {
        let round = |ground: Ink, ink: Ink| {
            let glyph = icon(sign, 21.0, 1.7, ink).at(Align::Center, Align::Center);
            stack([glyph]).width(42.0).height(42.0).radius(21.0).back(ground)
        };
        match look.env.style {
            Style::Line => icon(sign, 24.0, 1.5, Ink::Text2),
            Style::Tan => round(look.env.tint(), Ink::Text),
            Style::Ada => tile(sign, 34.0, hue),
            Style::Pano => icon(sign, 26.0, 1.7, hue.ink()),
        }
    })
}
