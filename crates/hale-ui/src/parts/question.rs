use crate::{
    lang::Words,
    look::{Corner, Style},
    make::{column, row, space, stack},
    node::{Align, FILL, Justify, Node},
    parts::text,
    tokens::{Color, Ink, LINE_HAIRLINE, MOTION_QUICK},
};

/// A small question that lies over a page.
pub struct Question<M> {
    title: Words,
    more: Vec<Node<M>>,
    buttons: Vec<Node<M>>,
}

/// A question in the middle of the window. Put it above the page, as the last part of a
/// [`stack`](crate::stack()): as long as it is there, nothing below it can be reached. The program closes it, also for
/// Escape.
pub fn question<M>(title: impl Into<Words>) -> Question<M> {
    Question { title: title.into(), more: Vec::new(), buttons: Vec::new() }
}

impl<M> Question<M> {
    /// What one has to know to answer it.
    pub fn detail(mut self, words: impl Into<Words>) -> Self {
        self.more.push(text(words).ink(Ink::Text2).into());
        self
    }

    /// Something to fill in, or anything else between the words and the buttons.
    pub fn with(mut self, node: impl Into<Node<M>>) -> Self {
        self.more.push(node.into());
        self
    }

    /// A button. The one that changes something comes last.
    pub fn button(mut self, node: impl Into<Node<M>>) -> Self {
        self.buttons.push(node.into());
        self
    }
}

impl<M: Clone + 'static> From<Question<M>> for Node<M> {
    fn from(q: Question<M>) -> Self {
        crate::part(move |look| {
            let env = look.env;
            let up = env.ease("question", 0.0, 1.0, MOTION_QUICK);
            let title = crate::heading(q.title).size(22.0);
            let mut all = vec![title.into()];
            all.extend(q.more.into_iter().map(|n| n.width(FILL)));
            let end = if env.style == Style::Ada { Justify::Center } else { Justify::End };
            all.push(row(q.buttons).gap(10.0).justify(end).width(FILL).pad_each(0.0, 10.0, 0.0, 0.0));
            let body = column(all).gap(12.0).width((env.width - 48.0).min(440.0)).pad_xy(26.0, 24.0);
            let body = body.back(Ink::Sheet).radius(env.corner(Corner::Card)).shadow(36.0);
            let body = body.edge(Ink::Hairline, [LINE_HAIRLINE; 4]).at(Align::Center, Align::Center);
            let dark = space().fill().back(Ink::Raw(Color::rgba(0, 0, 0, 110)));
            stack([dark, body.shift(0.0, (1.0 - up) * 12.0)]).fill().opacity(up)
        })
        .fill()
        .alone()
    }
}
