use crate::{
    env::{Env, Id},
    lang::Words,
    look::{Corner, Style},
    make::{column, fade_down, row, space, spring, stack},
    node::{Align, FILL, Look, Node},
    parts::{Hue, icon, text, tile},
    raster::Icon,
    tokens::{Color, Ink, LINE_FOCUS, LINE_REST},
};

/// A place that a window can show, in the list at its side.
pub struct Entry<M> {
    id: Id,
    words: Words,
    icon: Icon,
    hue: Hue,
    chosen: bool,
    marked: bool,
    on: M,
}

/// An entry of a [`rail`]. `hue` is the colour of its sign, where the style has coloured ones.
pub fn entry<M>(id: impl Into<Id>, icon: Icon, hue: Hue, words: impl Into<Words>, on: M) -> Entry<M> {
    Entry { id: id.into(), words: words.into(), icon, hue, chosen: false, marked: false, on }
}

impl<M> Entry<M> {
    /// It is the one that is open.
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// Something there wants to be seen: a small dot at the end. Say what it is on the page itself.
    pub fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }
}

/// The places of a window, one below the other, at its left side.
pub struct Rail<M> {
    entries: Vec<Entry<M>>,
    head: Option<Node<M>>,
    foot: Option<Node<M>>,
    width: Option<f32>,
}

/// A list of places. Put it into a [`board`] together with what the open one shows.
pub fn rail<M>(entries: impl IntoIterator<Item = Entry<M>>) -> Rail<M> {
    Rail { entries: entries.into_iter().collect(), head: None, foot: None, width: None }
}

impl<M> Rail<M> {
    /// Something above the places, such as the name of the program.
    pub fn head(mut self, node: impl Into<Node<M>>) -> Self {
        self.head = Some(node.into());
        self
    }

    /// Something at the lower end.
    pub fn foot(mut self, node: impl Into<Node<M>>) -> Self {
        self.foot = Some(node.into());
        self
    }

    /// Another width than the one of the style.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// How wide a rail is in the style of this page.
    pub fn usual_width(env: &Env) -> f32 {
        let narrow = env.width < 900.0;
        match env.style {
            Style::Line => 148.0,
            Style::Tan => [232.0, 208.0][usize::from(narrow)],
            Style::Ada => [216.0, 200.0][usize::from(narrow)],
            Style::Pano => [212.0, 196.0][usize::from(narrow)],
        }
    }
}

impl<M: Clone + 'static> From<Rail<M>> for Node<M> {
    fn from(r: Rail<M>) -> Self {
        crate::part(move |look| {
            let env = look.env;
            let width = r.width.unwrap_or_else(|| Rail::<M>::usual_width(env));
            let (pad, gap) = match env.style {
                Style::Line => ([0.0, 0.0], 4.0),
                Style::Tan => ([16.0, 16.0], 6.0),
                Style::Ada => ([14.0, 16.0], 2.0),
                Style::Pano => ([8.0, 12.0], 2.0),
            };
            // In a low window everything still has to fit.
            let low = env.height < 560.0;
            let mut all: Vec<Node<M>> = r.head.into_iter().collect();
            all.push(column(r.entries.into_iter().map(|e| line(e, low))).gap(if low { 0.0 } else { gap }).width(FILL));
            if let Some(foot) = r.foot {
                all.push(spring());
                all.push(foot.width(FILL));
            }
            column(all).gap(if low { 8.0 } else { 14.0 }).width(width).pad_xy(pad[0], if low { 8.0 } else { pad[1] })
        })
    }
}

fn line<M: Clone + 'static>(e: Entry<M>, low: bool) -> Node<M> {
    let Entry { id, words, icon: sign, hue, chosen, marked, on } = e;
    crate::pressable(id, Some(on), move |look| match look.env.style {
        Style::Line => on_line(look, words, chosen, marked),
        _ => on_ground(look, words, (sign, hue), chosen, marked, low),
    })
    .width(FILL)
}

/// A word that stands on its line when it is open.
fn on_line<M: 'static>(look: &Look<'_>, words: Words, chosen: bool, marked: bool) -> Node<M> {
    let ink = if chosen || look.hovered || look.focused { Ink::Text } else { Ink::Text2 };
    let words = text(words).lines(1).ink(ink);
    let words: Node<M> = if chosen { words.strong() } else { words.medium() }.into();
    let words = if marked { row([words, dot(Ink::Accent)]).gap(8.0) } else { words };
    let weight = match (look.focused, chosen) {
        (true, _) => LINE_FOCUS,
        (false, true) => LINE_REST,
        _ => 0.0,
    };
    let under = space().width(FILL).height(weight).back(Ink::Accent).at(Align::Start, Align::End);
    row([stack([words.pad_each(0.0, 6.0, 0.0, 8.0), under])])
}

fn dot<M>(ink: Ink) -> Node<M> {
    space().width(8.0).height(8.0).radius(4.0).back(ink)
}

fn on_ground<M: 'static>(
    look: &Look<'_>,
    words: Words,
    (sign, hue): (Icon, Hue),
    chosen: bool,
    marked: bool,
    low: bool,
) -> Node<M> {
    let env = look.env;
    let (high, size, pad) = match env.style {
        Style::Tan => (46.0, 16.0, 14.0),
        Style::Ada => (40.0, 15.0, 8.0),
        _ => (38.0, 15.0, 12.0),
    };
    let high = if low { 34.0 } else { high };
    // Only Tan fills the open place; the others lay a quiet ground under it.
    let filled = chosen && env.style == Style::Tan;
    let ink = if filled { Ink::OnAction } else { Ink::Text };
    let label = text(words).size(size).lines(1).ink(ink);
    let label = if chosen { label.strong() } else { label.medium() };
    let mark = match env.style {
        Style::Tan => icon(sign, 21.0, 1.8, if filled { ink } else { Ink::Accent }),
        Style::Ada => tile(sign, 26.0, hue),
        _ => icon(sign, 20.0, 1.7, hue.ink()),
    };
    let mut parts = vec![mark, label.into()];
    if marked {
        parts.extend([spring().height(1.0), dot(if filled { ink } else { Ink::Accent })]);
    }
    let back = match (filled, chosen || look.pressed, look.hovered) {
        (true, ..) => Ink::Action,
        (_, true, _) => env.tint(),
        (.., true) => env.faint(),
        _ => Ink::Raw(Color::CLEAR),
    };
    let radius = env.corner(Corner::Row);
    let ring = match (look.focused, filled) {
        (true, true) => (Ink::OnAction, 3.0),
        (true, false) => (Ink::Accent, 0.0),
        _ => (Ink::Raw(Color::CLEAR), 0.0),
    };
    let mut layers = vec![
        row(parts)
            .gap(if env.style == Style::Ada { 10.0 } else { 12.0 })
            .height(high)
            .width(FILL)
            .pad_xy(pad, 0.0)
            .back(back)
            .radius(radius),
        stack([space().fill().edge(ring.0, [2.0; 4]).radius((radius - ring.1).max(1.0))]).fill().pad(ring.1),
    ];
    if chosen && env.style == Style::Pano {
        // The bar at the chosen entry.
        layers.push(space().width(3.0).height(18.0).radius(1.5).back(Ink::Accent).at(Align::Start, Align::Center));
    }
    stack(layers).width(FILL)
}

/// A whole window: the list of places at the left and what the open one shows, on the grounds that the style has for
/// both. `content` gets all the room that is left; a [`scroll`](crate::scroll) belongs inside it.
pub fn board<M: Clone + 'static>(rail: impl Into<Node<M>>, content: impl Into<Node<M>>) -> Node<M> {
    let (rail, content) = (rail.into(), content.into());
    crate::part(move |look| {
        let env = look.env;
        match env.style {
            Style::Line => row([rail.align(Align::Start), content.fill()]).fill().back(Ink::Panel),
            Style::Tan => row([rail.height(FILL).back(Ink::Base), content.fill().back(Ink::Sheet)]).fill(),
            Style::Pano => {
                let edge = [1.0, 0.0, 0.0, 0.0];
                row([rail.height(FILL).back(Ink::Base), content.fill().back(Ink::Sheet).edge(Ink::Hairline, edge)])
                    .fill()
            }
            Style::Ada => {
                let radius = env.corner(Corner::Card);
                let sheet = stack([content.fill()]).fill().back(Ink::Sheet).radius(radius).clip();
                let sheet = stack([sheet.shadow(18.0)]).fill().pad_each(0.0, 8.0, 8.0, 8.0);
                stack([glass(env), row([rail.height(FILL), sheet]).fill()]).fill()
            }
        }
    })
    .fill()
}

/// A ground as if the sky of the desktop shone through it, quiet enough to read on.
fn glass<M>(env: &Env) -> Node<M> {
    let palette = env.palette();
    let grounds = env.sky().map(|sky| {
        // The first colour on the way to the ground on which every ink can be read.
        let inks = [palette.text, palette.text2];
        let reads = |c: &Color| inks.iter().all(|i| i.contrast(*c) >= 4.5);
        (4..=16).map(|i| sky.mix(palette.base, i as f32 / 16.0)).find(reads).unwrap_or(palette.base)
    });
    fade_down(vec![(0.0, grounds[0]), (0.55, grounds[1]), (1.0, grounds[2])]).fill()
}
