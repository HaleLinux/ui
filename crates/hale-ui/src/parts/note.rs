use crate::{
    lang::Words,
    look::Corner,
    make::{row, space},
    node::{Align, FILL, Node},
    parts::{icon, text},
    raster::Icon,
    tokens::{Ink, LINE_FOCUS},
};

/// What kind of news a message is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Good to know.
    Plain,
    /// It is done.
    Good,
    /// Needs care.
    Care,
    /// It did not work.
    Bad,
}

impl Tone {
    /// The colour of this tone.
    pub fn ink(self) -> Ink {
        match self {
            Tone::Plain => Ink::Accent,
            Tone::Good => Ink::Green,
            Tone::Care => Ink::Orange,
            Tone::Bad => Ink::Red,
        }
    }
}

/// A short message with a heavy line at its side. An error says what did not happen, why, and what to
/// do next: give the first part as `title`.
pub fn note<M: Clone + 'static>(tone: Tone, title: impl Into<Words>, detail: impl Into<Words>) -> Node<M> {
    let (title, detail) = (title.into(), detail.into());
    let ink = if tone == Tone::Plain { Ink::Text } else { tone.ink() };
    let mut words = text(title).strong().ink(ink);
    if !detail.is_empty() {
        words = words.span(" ", None, None).span(detail, Some(crate::Face::Text), Some(Ink::Text2));
    }
    crate::part(move |look| {
        let words = Node::from(words).width(FILL);
        if !look.env.style.has_surfaces() {
            let bar = space().width(LINE_FOCUS).height(FILL).back(tone.ink());
            return crate::stack([bar, row([words]).width(FILL).pad_each(LINE_FOCUS + 14.0, 2.0, 0.0, 2.0)])
                .width(FILL);
        }
        let sign = match tone {
            Tone::Plain => Icon::Hale,
            Tone::Good => Icon::Check,
            Tone::Care => Icon::Bell,
            Tone::Bad => Icon::Close,
        };
        let ground = tone.ink().of(look.env.palette()).fade(0.13);
        let sign = icon(sign, 22.0, 1.8, tone.ink()).align(Align::Start);
        let all = row([sign, words]).gap(12.0).width(FILL).pad_xy(16.0, 13.0);
        all.back(Ink::Raw(ground)).radius(look.env.corner(Corner::Card).min(18.0))
    })
    .width(FILL)
}
