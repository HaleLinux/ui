use crate::{
    look::{Corner, Style},
    make::{column, space, stack},
    node::{Align, FILL, Node},
    tokens::{Color, Ink, LINE_HAIRLINE},
};

/// A quiet surface around things that belong together.
pub struct Card<M> {
    children: Vec<Node<M>>,
    gap: f32,
    pad: Option<(f32, f32)>,
    tone: Option<Ink>,
}

/// A card with these children one below the other, as wide as its place.
pub fn card<M>(children: impl IntoIterator<Item = Node<M>>) -> Card<M> {
    Card { children: children.into_iter().collect(), gap: 12.0, pad: None, tone: None }
}

impl<M> Card<M> {
    /// Space between the children.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Space between the edge and the children, when the usual one does not fit.
    pub fn pad(mut self, x: f32, y: f32) -> Self {
        self.pad = Some((x, y));
        self
    }

    /// Coloured by this ink, for something that is good, bad or going on.
    pub fn tone(mut self, ink: Ink) -> Self {
        self.tone = Some(ink);
        self
    }
}

impl<M: 'static> From<Card<M>> for Node<M> {
    fn from(c: Card<M>) -> Self {
        let Card { children, gap, pad, tone } = c;
        crate::part(move |look| {
            let env = look.env;
            let usual = match env.style {
                Style::Line => (20.0, 18.0),
                Style::Tan => (22.0, 20.0),
                Style::Ada => (18.0, 16.0),
                Style::Pano => (18.0, 16.0),
            };
            let (x, y) = pad.unwrap_or(usual);
            let body = column(children).gap(gap).width(FILL).pad_xy(x, y).radius(env.corner(Corner::Card));
            let tinted = tone.map(|ink| Ink::Raw(ink.of(env.palette()).fade(0.13)));
            match env.style {
                Style::Line => {
                    body.back(tinted.unwrap_or(Ink::Raw(Color::CLEAR))).edge(Ink::Hairline, [LINE_HAIRLINE; 4])
                }
                _ => body.back(tinted.unwrap_or(env.faint())),
            }
        })
        .width(FILL)
    }
}

/// Rows of one group, one below the other on a common ground, with thin lines between them. Each row has to bring the
/// space around its words; [`REACH`](crate::REACH) at the sides fits everything else.
pub fn group<M: Clone + 'static>(rows: impl IntoIterator<Item = Node<M>>) -> Node<M> {
    let rows: Vec<Node<M>> = rows.into_iter().collect();
    crate::part(move |look| {
        let last = rows.len().saturating_sub(1);
        let lined = rows.into_iter().enumerate().map(|(i, r)| {
            let line = space().width(FILL).height(LINE_HAIRLINE).back(Ink::Hairline);
            let line = stack([line]).width(FILL).pad_xy(crate::REACH, 0.0).at(Align::Start, Align::End);
            if i == last { r.width(FILL) } else { stack([r.width(FILL), line]).width(FILL) }
        });
        let all = column(lined).width(FILL);
        if look.env.style == Style::Line {
            return all;
        }
        all.pad(4.0).back(look.env.faint()).radius(look.env.corner(Corner::Card))
    })
    .width(FILL)
}
