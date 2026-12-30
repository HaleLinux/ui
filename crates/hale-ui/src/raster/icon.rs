//! The few signs Hale's screens need, drawn with a 1.5 line on a 24 grid like the desktop's.

use crate::text::{Mask, Pixels};
use std::{collections::HashMap, rc::Rc};
use swash::zeno::{Cap, Fill, Join, Mask as Raster, Stroke, Transform};

macro_rules! icons {
    ($($(#[$doc:meta])* $name:ident $lines:literal $(solid $solid:literal)?,)*
     --- $($(#[$more_doc:meta])* $more:ident $more_lines:literal,)*) => {
        /// A small sign.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Icon { $($(#[$doc])* $name,)* $($(#[$more_doc])* $more,)* }

        impl Icon {
            /// The signs of the screens that Hale draws alone, for the demo.
            pub const ALL: &'static [Icon] = &[$(Icon::$name,)*];
            /// The signs for places, applications and windows on the desktop.
            pub const MORE: &'static [Icon] = &[$(Icon::$more,)*];

            /// Its lines, on a square of 24.
            pub(crate) fn lines(self) -> &'static str {
                self.paths().0
            }

            fn paths(self) -> (&'static str, &'static str) {
                match self {
                    $(Icon::$name => ($lines, concat!($($solid)?)),)*
                    $(Icon::$more => ($more_lines, ""),)*
                }
            }
        }
    };
}

icons! {
    /// A tick: chosen or done.
    Check "m5 12.5 4.6 4.6L19 7.4",
    /// A cross.
    Close "m7 7 10 10M17 7 7 17",
    /// Points right: opens something, or goes on.
    Right "M9.5 5.5 16 12l-6.5 6.500",
    /// Points left: back.
    Left "M14.500 5.500 8 12l6.500 6.500",
    /// Points down.
    Down "m6.500 9.500 5.500 5.500 5.500-5.500",
    /// The return key.
    Return "M19 6.500v5.500a2 2 0 0 1-2 2H5.500M9.500 10l-4 4 4 4",
    /// Show what is written.
    Eye "M3 12c2.300-4 5.300-6 9-6s6.700 2 9 6c-2.300 4-5.300 6-9 6s-6.700-2-9-6zM14.700 12a2.700 2.700 0 1 1-5.400 0a2.700 2.700 0 1 1 5.400 0",
    /// Hide what is written.
    EyeOff "M3 12c2.300-4 5.300-6 9-6s6.700 2 9 6c-2.300 4-5.300 6-9 6s-6.700-2-9-6zM5 19 19 5",
    /// Capital letters are locked.
    Caps "M12 4.500 5 12h3.500v4h7v-4H19zM8.500 19.500h7",
    /// A keyboard.
    Keyboard "M3 7h18v10.500H3zM6.500 10.300h.1M10.200 10.300h.1M13.900 10.300h.1M17.500 10.300h.1M8 14.300h8",
    /// Wireless network.
    Wifi "M3.200 9.800a12.600 12.600 0 0 1 17.600 0M6.300 13.200a8.200 8.200 0 0 1 11.400 0M9.400 16.500a3.800 3.800 0 0 1 5.200 0" solid "M12.900 19.300a.9.9 0 1 1-1.800 0a.9.9 0 1 1 1.800 0z",
    /// A cable.
    Wired "M9.500 4h5v4.500h-5zM4 15.500h5V20H4zM15 15.500h5V20h-5zM12 8.500V12M6.500 15.500V12h11v3.500",
    /// A disk.
    Disk "M4 14.500h16v4.500H4zM4 14.500l2.500-9h11l2.500 9M16.500 16.800h.8",
    /// A padlock.
    Lock "M6 11h12v8.500H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3",
    /// Turn the computer off.
    Power "M12 4v7.500M7.500 7a7 7 0 1 0 9 0",
    /// Start again.
    Restart "M18.500 9.500A7 7 0 1 0 19 13M19 5v4.500h-4.500",
    /// The world: language, region.
    World "M20.400 12a8.400 8.400 0 1 1-16.800 0a8.400 8.400 0 1 1 16.800 0M3.600 12h16.800M12 3.600c2.400 2.300 3.600 5.100 3.600 8.400s-1.200 6.100-3.600 8.400c-2.400-2.300-3.600-5.100-3.600-8.400s1.200-6.100 3.600-8.400z",
    /// Look for something.
    Search "M16.400 10.600a5.800 5.800 0 1 1-11.600 0a5.800 5.800 0 1 1 11.600 0M15 15l5 5",
    /// A battery.
    Battery "M4.600 7.800h12.400a1.800 1.800 0 0 1 1.800 1.800v4.800a1.800 1.800 0 0 1-1.800 1.800H4.600a1.800 1.800 0 0 1-1.800-1.800V9.600a1.800 1.800 0 0 1 1.800-1.800zM21.400 10.700v2.600" solid "M5.200 10.200h8.800v3.600H5.200z",
    /// A folder.
    Folder "M3.400 7.200c0-.9.7-1.600 1.600-1.600h4.300l2.100 2.300H19c.9 0 1.600.7 1.600 1.600v7.900c0 .9-.7 1.600-1.600 1.600H5c-.9 0-1.600-.7-1.600-1.600z",
    /// A person.
    Person "M15.700 8.200a3.700 3.700 0 1 1-7.400 0a3.700 3.700 0 1 1 7.400 0M4.500 19.500c.6-3.700 3.300-5.600 7.500-5.600s6.900 1.900 7.500 5.600",
    ---
    /// Letters.
    Mail "M5.5 5h13a2.5 2.5 0 0 1 2.5 2.5v9a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-9a2.5 2.5 0 0 1 2.5-2.5zM4 7.5l8 6 8-6",
    /// Music.
    Music "M9 18V6.5l10-2V16M9 18a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0zM19 16a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0z",
    /// Pictures.
    Photo "M5.5 4h13a2.5 2.5 0 0 1 2.5 2.5v11a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-11a2.5 2.5 0 0 1 2.5-2.5zM10.1 9.3a1.6 1.6 0 1 1-3.2 0a1.6 1.6 0 1 1 3.2 0zM4 18l5-5 4 4 3-3 4.500 4.500",
    /// A terminal.
    Terminal "M5.5 4h13a2.5 2.5 0 0 1 2.5 2.5v11a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-11a2.5 2.5 0 0 1 2.5-2.5zM7 9l3 3-3 3M13 15h4",
    /// Settings.
    Settings "M4 7h9.500M18.500 7H20M4 17h1.500M10.500 17H20M18.4 7a2.4 2.4 0 1 1-4.8 0a2.4 2.4 0 1 1 4.8 0zM10.4 17a2.4 2.4 0 1 1-4.8 0a2.4 2.4 0 1 1 4.8 0z",
    /// Days and dates.
    Calendar "M5.5 5h13a2.5 2.5 0 0 1 2.5 2.5v11a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-11a2.5 2.5 0 0 1 2.5-2.5zM3 10h18M8 3v4M16 3v4",
    /// A bag: where applications come from.
    Shop "M5 8h14l-1 12.500H6zM9 8V6.500a3 3 0 0 1 6 0V8",
    /// A sheet with writing on it.
    Note "M6 3h9l4 4v14H6zM9.500 11h6M9.500 15h6",
    /// Thrown away.
    Trash "M4 7h16M9 7V4h6v3M6 7l1 13.500h10L18 7",
    /// Sound.
    Sound "M4 10v4h3l5 4V6l-5 4zM15.500 9a4.200 4.200 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11",
    /// The ring over the line: Hale itself.
    Hale "M19.5 10.5a7.5 7.5 0 1 1-15 0a7.5 7.5 0 1 1 15 0zM2 20.500h20",
    /// Points up.
    Up "M12 20V5M6 11l6-6 6 6",
    /// Puts a window away.
    Minimize "M5 12h14",
    /// Makes a window as large as the screen.
    Maximize "M7.5 5.5h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z",
    /// One more.
    Plus "M12 5v14M5 12h14",
    /// Where everything begins.
    Home "M4 11l8-7 8 7v9h-5.500v-6h-5v6H4z",
    /// What came from the network.
    Download "M12 4v11M7 10.500l5 5 5-5M5 20h14",
    /// A sheet of paper.
    Document "M6 3h8l5 5v13H6zM14 3v5h5",
    /// Something to watch.
    Film "M5.5 5h13a2.5 2.5 0 0 1 2.5 2.5v9a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-9a2.5 2.5 0 0 1 2.5-2.5zM10 9.500v5l4.500-2.500z",
    /// All of them, side by side.
    Grid "M4 4h6.500v6.500H4zM13.500 4H20v6.500h-6.500zM4 13.500h6.500V20H4zM13.500 13.500H20V20h-6.500z",
    /// One below the other.
    List "M4 6h16M4 12h16M4 18h16",
    /// A computer.
    Computer "M5 4h14a2 2 0 0 1 2 2v8.5a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-8.5a2 2 0 0 1 2-2zM8.500 20.500h7M12 16.500v4",
    /// A calculator.
    Calculator "M7.5 3h9a2.5 2.5 0 0 1 2.5 2.5v13a2.5 2.5 0 0 1-2.5 2.5h-9a2.5 2.5 0 0 1-2.5-2.5v-13a2.5 2.5 0 0 1 2.5-2.5zM8.500 7.500h7M9 12h.01M12 12h.01M15 12h.01M9 16h.01M12 16h.01M15 16h.01",
    /// Something that was said.
    Chat "M4 5h16v11.500h-9L6.500 20v-3.500H4z",
    /// Something wants to be known.
    Bell "M6 16.500V11a6 6 0 0 1 12 0v5.500l1.500 1.500h-15zM10 21h4",
    /// Protection.
    Shield "M12 3.200l7.500 2.800v5.500c0 4.600-3 7.800-7.500 9.300-4.500-1.500-7.500-4.700-7.500-9.300V6zM8.700 12l2.500 2.500 4.300-4.600",
    /// What was done before.
    History "M4.500 9.500A8 8 0 1 1 4 12.500M4 5v4.700h4.700M12 8v4.500l3 2",
    /// Colours: how everything looks.
    Palette "M12 3.500a8.500 8.500 0 1 0 0 17c1.500 0 2-1 1.600-2.200-.5-1.400.4-2.600 1.900-2.600h2c1.900 0 3-1.300 3-3.200 0-5-3.800-9-8.500-9zM7.900 12.300h.01M9.700 8.200h.01M14.300 8.200h.01",
    /// The night.
    Moon "M19.500 14.300A8 8 0 0 1 9.700 4.500a8 8 0 1 0 9.800 9.800z",
    /// The day.
    Sun "M16 12a4 4 0 1 1-8 0a4 4 0 1 1 8 0zM12 3v1.800M12 19.200V21M3 12h1.800M19.200 12H21M5.700 5.700l1.200 1.200M17.100 17.100l1.200 1.200M18.300 5.700l-1.200 1.200M6.900 17.100l-1.200 1.200",
    /// The time.
    Clock "M20.500 12a8.500 8.500 0 1 1-17 0a8.500 8.500 0 1 1 17 0zM12 7v5.300l3.500 2",
    /// Takes something back.
    Undo "M8 5.500 4 9.500l4 4M4.300 9.500H14a5 5 0 0 1 0 10h-3",
    /// Writes something anew.
    Pencil "M4.500 19.500l1-4.200L15.800 5a2.200 2.200 0 0 1 3.200 3.200L8.700 18.500z",
    /// Where help is.
    Help "M20.500 12a8.500 8.500 0 1 1-17 0a8.500 8.500 0 1 1 17 0zM9.500 9.700a2.500 2.500 0 1 1 3.600 2.300c-.8.400-1.100.9-1.100 1.700M12 16.800h.01",
}

pub(crate) struct Icons {
    kept: HashMap<(Icon, u32), Rc<Mask>>,
}

impl Icons {
    pub fn new() -> Self {
        Self { kept: HashMap::new() }
    }

    /// The sign at `size` device pixels; the line keeps the weight it has at 24.
    pub fn get(&mut self, icon: Icon, size: f32, stroke: f32) -> Rc<Mask> {
        let key = (icon, (size * 16.0) as u32 ^ ((stroke * 16.0) as u32) << 16);
        self.kept.entry(key).or_insert_with(|| Rc::new(draw(icon, size, stroke))).clone()
    }
}

fn draw(icon: Icon, size: f32, stroke: f32) -> Mask {
    let side = size.ceil() as u32;
    let (lines, solid) = icon.paths();
    let to = Some(Transform::scale(size / 24.0, size / 24.0));
    let mut line = Stroke::new(stroke * 24.0 / size);
    line.cap(Cap::Round).join(Join::Round);
    let mut cover = vec![0u8; (side * side) as usize];
    Raster::new(lines).style(line).transform(to).size(side, side).render_into(&mut cover, None);
    if !solid.is_empty() {
        let mut more = vec![0u8; cover.len()];
        Raster::new(solid).style(Fill::NonZero).transform(to).size(side, side).render_into(&mut more, None);
        cover.iter_mut().zip(more).for_each(|(a, b)| *a = (*a).max(b));
    }
    Mask { left: 0, top: 0, w: side as i32, h: side as i32, pixels: Pixels::Cover(cover) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_draws_something_inside_its_box() {
        for icon in Icon::ALL.iter().chain(Icon::MORE) {
            let m = draw(*icon, 48.0, 3.0);
            let Pixels::Cover(p) = &m.pixels else { panic!() };
            let used = p.iter().filter(|v| **v > 0).count();
            assert!(used > 100 && used < 1500, "{icon:?} covers {used} pixels");
            let edge =
                (0..48).filter(|i| p[*i] > 40 || p[47 * 48 + i] > 40 || p[i * 48] > 40 || p[i * 48 + 47] > 40).count();
            assert_eq!(edge, 0, "{icon:?} is cut off");
        }
    }
}
