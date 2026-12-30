use crate::{
    env::Id,
    lang::Words,
    look::{Corner, Style},
    make::{row, space, stack},
    node::{Align, FILL, Look, Node},
    parts::{icon, text},
    raster::Icon,
    tokens::{Color, Ink, LINE_FOCUS, LINE_REST},
};

/// A few choices side by side, of which one is taken.
pub struct Segmented<M> {
    id: String,
    all: Vec<(Words, Option<Icon>, Option<M>)>,
    chosen: Option<usize>,
}

/// Choices side by side; add them with [`or`](Segmented::or). Each of them has the name `id` with its number: `mood 0`.
pub fn segmented<M>(id: &str, chosen: Option<usize>) -> Segmented<M> {
    Segmented { id: id.to_owned(), all: Vec::new(), chosen }
}

impl<M> Segmented<M> {
    /// One more. Without a message it cannot be taken now.
    pub fn or(mut self, words: impl Into<Words>, on: Option<M>) -> Self {
        self.all.push((words.into(), None, on));
        self
    }

    /// One more, with a sign that is shown where the style has signs.
    pub fn or_sign(mut self, icon: Icon, words: impl Into<Words>, on: Option<M>) -> Self {
        self.all.push((words.into(), Some(icon), on));
        self
    }
}

impl<M: Clone + 'static> From<Segmented<M>> for Node<M> {
    fn from(s: Segmented<M>) -> Self {
        crate::part(move |look| {
            let line = look.env.style == Style::Line;
            let pieces = s.all.into_iter().enumerate().map(|(i, (words, sign, on))| {
                let chosen = s.chosen == Some(i);
                let id = Id::new(&format!("{} {i}", s.id));
                crate::pressable(id, on, move |look| {
                    if line { on_line(look, words, chosen) } else { piece(look, words, sign, chosen) }
                })
            });
            if line {
                return row(pieces).gap(28.0);
            }
            let round = look.env.corner(Corner::Button);
            let high = look.env.style.shape().high;
            row(pieces).gap(2.0).pad(3.0).back(look.env.tint()).radius(round.min(high / 2.0))
        })
    }
}

fn on_line<M: 'static>(look: &Look<'_>, words: Words, chosen: bool) -> Node<M> {
    let words = text(words).ink(if chosen || look.hovered || look.focused { Ink::Text } else { Ink::Text2 });
    let words = if chosen { words.strong() } else { words.medium() };
    let weight = match (look.focused, chosen) {
        (true, _) => LINE_FOCUS,
        (_, true) => LINE_REST,
        _ => 0.0,
    };
    let under = space().width(FILL).height(weight).back(Ink::Accent).at(Align::Start, Align::End);
    stack([Node::from(words).pad_each(0.0, 4.0, 0.0, 8.0), under])
}

fn piece<M: 'static>(look: &Look<'_>, words: Words, sign: Option<Icon>, chosen: bool) -> Node<M> {
    let env = look.env;
    let high = env.style.shape().high - 6.0;
    let filled = chosen && env.style != Style::Pano;
    let ink = match (filled, chosen || look.hovered) {
        (true, _) => Ink::OnAction,
        (_, true) => Ink::Text,
        _ => Ink::Text2,
    };
    let back = match (filled, chosen, look.hovered) {
        (true, ..) => Ink::Action,
        (_, true, _) => Ink::Sheet,
        (.., true) => env.faint(),
        _ => Ink::Raw(Color::CLEAR),
    };
    let words = text(words).size(15.0).lines(1).ink(ink);
    let words = if chosen { words.strong() } else { words.medium() };
    let mut parts: Vec<Node<M>> = Vec::new();
    parts.extend(sign.map(|s| icon(s, 18.0, 1.7, ink)));
    parts.push(words.into());
    let radius = (env.corner(Corner::Button) - 3.0).clamp(2.0, high / 2.0);
    let ring = if look.focused { if filled { Ink::OnAction } else { Ink::Accent } } else { Ink::Raw(Color::CLEAR) };
    let line = space().fill().edge(ring, [2.0; 4]).radius((radius - 2.0).max(1.0));
    stack([row(parts).gap(8.0).height(high).pad_xy(16.0, 0.0).back(back).radius(radius), stack([line]).fill().pad(2.0)])
}
