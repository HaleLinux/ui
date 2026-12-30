//! What stands on a desktop: its bars, the ring of the day, and a window or two.

use super::{
    Desk,
    canvas::{Canvas, Paint, circle, hex},
};
use crate::{
    look::Style,
    raster::Icon,
    tokens::{Color, Mood, Palette},
};

pub(super) fn paint(c: &mut Canvas, desk: &Desk, mood: Mood) {
    let p = desk.design.palette(mood);
    // The radius of a window, as this design has it.
    let round = desk.design.radius;
    let night = mood != Mood::Day;
    match desk.design.style() {
        Style::Line => line(c, desk, p, round),
        Style::Tan => tan(c, p, round, night),
        Style::Ada => ada(c, p, round, night),
        Style::Pano => pano(c, p, round, night),
    }
}

/// Words, as a bar.
fn words(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: Color) {
    c.block([x, y, w, h], h / 2.0, color);
}

/// Hale's sign: the ring over its line.
fn hale(c: &mut Canvas, x: f32, y: f32, size: f32, color: Color) {
    c.sign(Icon::Hale, x, y, size, 2.6, color);
}

fn tan(c: &mut Canvas, p: &Palette, round: f32, night: bool) {
    let fill = p.text.mix(p.accent, 0.45).fade(0.13);
    // The ring of the day, open where the day has not come yet.
    let (cx, cy, r) = (562.0, 376.0, 250.0);
    let ring = if night { (hex(0xFF_D0A0), hex(0xFF_7F8E)) } else { (hex(0xFF_FFFF), hex(0xFF_FFFF)) };
    c.line(&circle(cx, cy, r), 16.0, ring.0.fade(if night { 0.22 } else { 0.42 }));
    // The place of an hour: midnight is below, morning at the left.
    let at = |hour: f32| {
        let a = (hour * 15.0).to_radians();
        (cx - r * a.sin(), cy + r * a.cos())
    };
    let hour = if night { 21.8 } else { 10.4 };
    let ((x0, y0), (x, y)) = (at(0.0), at(hour));
    let arc = format!("M{x0} {y0}A{r} {r} 0 {} 1 {x} {y}", u8::from(hour > 12.0));
    c.line(&arc, 16.0, Paint::Way([cx - r, cy - r, cx + r, cy + r], ring.0, ring.1));
    c.disc(x, y, 22.0, hex(0xFF_FFFF));
    c.disc(x, y, 10.0, p.accent);
    let ink = if night { p.text } else { hex(0x34_101F) };
    figures(c, 414.0, 270.0, if night { "21.47" } else { "10.24" }, ink);
    words(c, 462.0, 398.0, 200.0, 17.0, ink.fade(0.85));
    // Memo's line.
    c.block([272.0, 800.0, 580.0, 72.0], round, p.base);
    hale(c, 290.0, 822.0, 28.0, p.accent);
    words(c, 336.0, 820.0, 170.0, 12.0, p.text);
    words(c, 336.0, 842.0, 210.0, 10.0, p.text3);
    c.block([700.0, 814.0, 134.0, 44.0], 14.0, p.action);
    // The rail.
    c.block([0.0, 0.0, 244.0, 900.0], 0.0, p.base);
    c.line(
        "M34 17h176a17 17 0 0 1 17 17v18a17 17 0 0 1-17 17h-176a17 17 0 0 1-17-17v-18a17 17 0 0 1 17-17z",
        3.0,
        p.accent,
    );
    hale(c, 32.0, 30.0, 26.0, p.accent);
    words(c, 70.0, 37.0, 92.0, 12.0, p.text);
    for (i, y) in [100.0, 232.0, 364.0].into_iter().enumerate() {
        let (ground, ink) = if i == 0 { (p.action, p.on_action) } else { (fill, p.text) };
        c.block([16.0, y, 212.0, 120.0], 18.0, ground);
        let halves: &[[f32; 4]] = match i {
            0 => &[[30.0, 14.0, 184.0, 38.0], [30.0, 58.0, 184.0, 16.0]],
            1 => &[[30.0, 14.0, 184.0, 38.0], [30.0, 58.0, 88.0, 16.0], [126.0, 58.0, 88.0, 16.0]],
            _ => &[[30.0, 14.0, 64.0, 60.0], [102.0, 14.0, 112.0, 60.0]],
        };
        halves.iter().for_each(|[x, dy, w, h]| c.block([*x, y + dy, *w, *h], 6.0, ink.fade(0.45)));
        words(c, 30.0, y + 90.0, 84.0, 12.0, ink);
    }
    for i in 0..8 {
        let (x, y) = (39.0 + 55.0 * (i % 4) as f32, 751.0 + 57.0 * (i / 4) as f32);
        c.disc(x, y, 23.0, fill);
        c.disc(x, y, 8.0, p.text2);
    }
    words(c, 18.0, 868.0, 74.0, 10.0, p.text2);
    words(c, 182.0, 867.0, 44.0, 12.0, p.text);
    // Two windows.
    for (area, name) in [([880.0, 28.0, 532.0, 540.0], 70.0), ([880.0, 580.0, 532.0, 292.0], 96.0)] {
        c.shadow(area, round, hex(0x28_0618).fade(0.4));
        c.block(area, round, p.sheet);
        c.block([900.0, area[1] + 18.0, 16.0, 16.0], 5.0, p.accent);
        words(c, 928.0, area[1] + 20.0, name, 12.0, p.text);
        (0..3).for_each(|i| c.disc(1294.0 + 46.0 * i as f32, area[1] + 26.0, 5.0, p.text2));
    }
    page(c, p, 924.0, 92.0, 444.0);
    for (i, y) in [630.0, 690.0, 750.0, 810.0].into_iter().enumerate() {
        if i == 0 {
            c.block([890.0, y, 512.0, 56.0], 14.0, fill);
        }
        scene(c, i, [902.0, y + 8.0, 56.0, 40.0], 9.0);
        words(c, 972.0, y + 13.0, [230.0, 200.0, 216.0, 110.0][i], 11.0, p.text);
        words(c, 972.0, y + 34.0, 110.0, 9.0, p.text3);
    }
}

/// The time, drawn with a round pen.
fn figures(c: &mut Canvas, mut x: f32, y: f32, time: &str, color: Color) {
    for f in time.chars() {
        let (path, wide) = match f {
            '0' => ("m0 45C0-14 56-14 56 45S0 104 0 45z", 56.0),
            '1' => ("m0 18L20 0V90", 22.0),
            '2' => ("m0 22C4-8 56-8 54 26C52 48 0 66 0 90H56", 56.0),
            '4' => ("m44 90V0L0 62H60", 60.0),
            '7' => ("m0 0H56L20 90", 56.0),
            _ => ("m0 88h1", 2.0),
        };
        // The paths are written from their own corner.
        c.line(&moved(path, x, y), 17.0, color);
        x += wide + 20.0;
    }
}

/// The same path of absolute commands with its corner at `(x, y)`.
fn moved(path: &str, x: f32, y: f32) -> String {
    let mut out = String::from("M");
    let (mut kind, mut second) = ('M', false);
    let mut number = String::new();
    let put = |number: &mut String, kind: char, second: &mut bool, out: &mut String| {
        if let Ok(v) = number.parse::<f32>() {
            let vertical = kind == 'V' || (kind != 'H' && *second);
            let moved = if kind == 'h' { v } else { v + if vertical { y } else { x } };
            out.push_str(&format!("{moved} "));
            *second = !*second;
        }
        number.clear();
    };
    for ch in path.chars().skip(1) {
        match ch {
            '0'..='9' | '.' => number.push(ch),
            '-' | ' ' => {
                put(&mut number, kind, &mut second, &mut out);
                if ch == '-' {
                    number.push(ch);
                }
            }
            letter => {
                put(&mut number, kind, &mut second, &mut out);
                out.push(letter);
                (kind, second) = (letter, false);
            }
        }
    }
    put(&mut number, kind, &mut second, &mut out);
    out
}

/// A written page.
fn page(c: &mut Canvas, p: &Palette, x: f32, y: f32, w: f32) {
    words(c, x, y, w * 0.72, 26.0, p.text);
    words(c, x, y + 44.0, w * 0.28, 10.0, p.text3);
    for (i, part) in [1.0, 0.94, 0.98, 0.62, 0.0, 0.96, 1.0, 0.90, 0.36, 0.0, 0.92, 0.7].into_iter().enumerate() {
        if part > 0.0 {
            words(c, x, y + 82.0 + 28.0 * i as f32, w * part, 11.0, p.text.fade(0.62));
        }
    }
}

/// A photo, very simple: a sky, a sun, a hill.
fn scene(c: &mut Canvas, i: usize, [x, y, w, h]: [f32; 4], r: f32) {
    const ALL: [(u32, u32, u32); 6] = [
        (0xF7_B58A, 0xFF_DDB0, 0xB4_5548),
        (0x8F_C7D6, 0xFB_EFD0, 0x2F_7F86),
        (0x2C_3A68, 0xF3_D3A6, 0x12_1C3C),
        (0xF1_C4BF, 0xFF_EED8, 0xC7_6C68),
        (0xBF_DAA6, 0xFF_F6CF, 0x5F_9158),
        (0xF0_A557, 0xFF_E3B6, 0x9A_4A2E),
    ];
    let (sky, sun, hill) = ALL[i % ALL.len()];
    c.block([x, y, w, h], r, hex(sky));
    c.disc(x + w * 0.68, y + h * 0.34, h * 0.09, hex(sun));
    c.block([x, y + h * 0.6, w, h * 0.4], r, hex(hill));
}

const TILES: [(u32, u32); 11] = [
    (0x1B_2A30, 0x07_1217),
    (0x5C_C8F2, 0x1C_7FC4),
    (0xFF_B067, 0xE4_572E),
    (0x7F_D6C4, 0x17_8B7E),
    (0xFF_FFFF, 0xDD_E5E8),
    (0xFF_D36B, 0xE9_8A1F),
    (0xFF_8E8A, 0xD3_364F),
    (0xFF_E59A, 0xF0_B93A),
    (0x4A_5560, 0x1B_2228),
    (0x86_B7FF, 0x2F_62D9),
    (0xC6_D0D6, 0x77_868F),
];

fn ada(c: &mut Canvas, p: &Palette, round: f32, night: bool) {
    let white = hex(0xFF_FFFF);
    let glass = p.base.fade(if night { 0.62 } else { 0.58 });
    let rim = white.fade(if night { 0.30 } else { 0.9 });
    // The bar at the top, and the island in its middle.
    c.block([0.0, 0.0, 1440.0, 40.0], 0.0, if night { hex(0x06_181E).fade(0.34) } else { white.fade(0.38) });
    hale(c, 22.0, 9.0, 21.0, p.text);
    for (x, w) in [(62.0, 62.0), (144.0, 44.0), (208.0, 64.0), (292.0, 24.0), (332.0, 60.0)] {
        words(c, x, 15.0, w, 10.0, p.text.fade(0.85));
    }
    for (x, w) in [(1176.0, 14.0), (1208.0, 16.0), (1240.0, 18.0), (1302.0, 74.0), (1390.0, 36.0)] {
        words(c, x, 15.0, w, 10.0, p.text.fade(0.85));
    }
    // Two windows of glass.
    for area in [[96.0, 124.0, 904.0, 556.0], [1024.0, 124.0, 320.0, 556.0]] {
        c.shadow(area, round, hex(0x00_161E).fade(if night { 0.4 } else { 0.2 }));
        c.block([area[0] - 1.5, area[1] - 1.5, area[2] + 3.0, area[3] + 3.0], round + 1.5, rim);
        c.block(area, round, p.base.fade(0.55));
        c.block(area, round, glass);
    }
    c.disc(125.0, 155.0, 11.0, p.accent);
    c.disc(151.0, 155.0, 8.0, p.text.fade(0.3));
    c.disc(177.0, 155.0, 8.0, p.text.fade(0.3));
    for i in 0..7 {
        let y = 188.0 + 38.0 * i as f32;
        if i == 3 {
            c.block([110.0, y, 168.0, 36.0], 12.0, p.text.fade(0.14));
        }
        c.block([121.0, y + 10.0, 16.0, 16.0], 5.0, p.accent);
        words(c, 148.0, y + 13.0, [24.0, 60.0, 72.0, 62.0, 40.0, 56.0, 22.0][i], 10.0, p.text);
    }
    c.block([292.0, 132.0, 700.0, 540.0], (round - 7.0).max(0.0), p.sheet.fade(0.9));
    words(c, 402.0, 157.0, 90.0, 16.0, p.text);
    c.block([750.0, 149.0, 180.0, 34.0], 17.0, p.text.fade(0.09));
    for i in 0..8 {
        let (x, y) = (312.0 + 168.6 * (i % 4) as f32, 202.0 + 176.0 * (i / 4) as f32);
        scene(c, i + i / 6, [x, y, 154.0, 112.0], 16.0);
        words(c, x, y + 124.0, [86.0, 70.0, 96.0, 104.0][i % 4], 10.0, p.text);
        words(c, x, y + 142.0, 58.0, 8.0, p.text3);
    }
    for i in 0..7 {
        scene(c, i * 5 + 3, [312.0 + 95.6 * i as f32, 580.0, 86.0, 58.0], 12.0);
    }
    // Memo.
    hale(c, 1042.0, 145.0, 23.0, p.accent);
    words(c, 1074.0, 150.0, 54.0, 13.0, p.text);
    c.block([1062.0, 186.0, 264.0, 58.0], 20.0, p.action);
    words(c, 1078.0, 201.0, 214.0, 9.0, p.on_action);
    words(c, 1078.0, 221.0, 50.0, 9.0, p.on_action);
    c.block([1042.0, 260.0, 284.0, 182.0], 20.0, p.sheet.fade(0.9));
    (0..3).for_each(|i| scene(c, i * 3, [1054.0 + 88.6 * i as f32, 272.0, 80.0, 62.0], 12.0));
    words(c, 1056.0, 348.0, 236.0, 9.0, p.text.fade(0.8));
    words(c, 1056.0, 368.0, 130.0, 9.0, p.text.fade(0.8));
    c.block([1054.0, 394.0, 100.0, 36.0], 18.0, p.action);
    c.block([1042.0, 616.0, 284.0, 46.0], 23.0, p.sheet.fade(0.9));
    c.disc(1303.0, 639.0, 17.0, p.accent);
    // The dock.
    c.block([296.5, 795.5, 847.0, 91.0], 32.0, rim);
    c.block([298.0, 797.0, 844.0, 88.0], 30.0, p.base.fade(0.55));
    c.block([298.0, 797.0, 844.0, 88.0], 30.0, glass);
    for (i, (a, b)) in TILES.into_iter().enumerate() {
        let x = 312.0 + 68.0 * i as f32;
        c.block([x, 810.0, 56.0, 56.0], 15.0, Paint::Way([x, 810.0, x + 18.0, 866.0], hex(a), hex(b)));
        let ink = match i {
            0 => hex(0xFF_C48C),
            4 => hex(0xD3_364F),
            7 => hex(0x6B_4A06),
            _ => white,
        };
        c.sign(DOCK[i], x + 13.0, 823.0, 30.0, 1.9, ink);
    }
    c.block(
        [1072.0, 810.0, 56.0, 56.0],
        15.0,
        Paint::Way([1072.0, 810.0, 1090.0, 866.0], hex(0xE9_F0F2), hex(0xB9_C6CB)),
    );
    c.sign(Icon::Trash, 1085.0, 823.0, 30.0, 1.9, hex(0x4A_5A62));
    c.block([530.0, 6.0, 380.0, 76.0], 38.0, hex(0x05_090B));
    scene(c, 5, [542.0, 18.0, 52.0, 52.0], 14.0);
    words(c, 608.0, 29.0, 94.0, 12.0, white);
    words(c, 608.0, 50.0, 124.0, 9.0, hex(0xB4_C2C6));
    for (i, h) in [8.0, 16.0, 24.0, 13.0, 20.0, 9.0].into_iter().enumerate() {
        words(c, 797.0 + 7.0 * i as f32, 44.0 - h / 2.0, 4.0, h, hex(0xFF_B68A));
    }
    c.disc(872.0, 44.0, 22.0, white.fade(0.16));
}

const DOCK: [Icon; 11] = [
    Icon::Hale,
    Icon::Folder,
    Icon::World,
    Icon::Mail,
    Icon::Calendar,
    Icon::Photo,
    Icon::Music,
    Icon::Note,
    Icon::Terminal,
    Icon::Shop,
    Icon::Settings,
];

fn pano(c: &mut Canvas, p: &Palette, round: f32, night: bool) {
    const APPS: [(Icon, u32); 12] = [
        (Icon::World, 0x2F_8CF0),
        (Icon::Folder, 0xF2_B233),
        (Icon::Mail, 0x2B_A7A0),
        (Icon::Photo, 0xE8_703A),
        (Icon::Music, 0xE0_457B),
        (Icon::Film, 0x8A_5BD6),
        (Icon::Note, 0xD9_A21B),
        (Icon::Calculator, 0x3B_9A62),
        (Icon::Shop, 0x3D_6FE0),
        (Icon::Settings, 0x7C_8A99),
        (Icon::Terminal, 0x7B_8794),
        (Icon::Calendar, 0xD9_443A),
    ];
    let white = hex(0xFF_FFFF);
    let fill = p.text.fade(0.08);
    let shade = hex(0x04_0E1C).fade(if night { 0.45 } else { 0.22 });
    let app = |c: &mut Canvas, i: usize, x: f32, y: f32, size: f32| {
        let (icon, color) = APPS[i];
        c.block([x, y, size, size], size * 0.21, hex(color));
        c.sign(icon, x + size * 0.19, y + size * 0.19, size * 0.62, 1.9, white);
    };
    for (i, (x, y)) in [(40.0, 32.0), (140.0, 32.0), (40.0, 138.0), (140.0, 138.0)].into_iter().enumerate() {
        app(c, [0, 8, 9, 3][i], x, y, 44.0);
        words(c, x - 6.0, y + 53.0, 56.0, 9.0, if night { white } else { hex(0x0B_2A40) });
    }
    // A window with its places at the left.
    let area = [690.0, 62.0, 716.0, 510.0];
    c.shadow(area, round, shade);
    c.block(area, round, p.base);
    c.block([700.0, 68.0, 128.0, 40.0], 9.0, p.sheet);
    c.block([690.0, 102.0, 716.0, 92.0], 0.0, p.sheet);
    c.block([714.0, 78.0, 15.0, 14.0], 3.0, hex(0xF2_B233));
    words(c, 740.0, 80.0, 52.0, 11.0, p.text);
    (0..3).for_each(|i| c.disc(1291.0 + 46.0 * i as f32, 83.0, 5.0, p.text2));
    c.block([822.0, 110.0, 396.0, 34.0], 7.0, fill);
    c.block([1224.0, 110.0, 170.0, 34.0], 7.0, fill);
    words(c, 858.0, 122.0, 130.0, 10.0, p.text2);
    for (i, x) in [712.0, 786.0, 884.0, 1036.0, 1098.0].into_iter().enumerate() {
        c.block([x, 162.0, 13.0, 13.0], 4.0, p.accent);
        words(c, x + 21.0, 164.0, [26.0, 50.0, 100.0, 16.0, 34.0][i], 9.0, p.text);
    }
    c.block([862.0, 194.0, 544.0, 378.0], round, p.sheet);
    c.block([862.0, 194.0, 24.0, 378.0], 0.0, p.sheet);
    c.block([862.0, 194.0, 544.0, 24.0], 0.0, p.sheet);
    c.block([690.0, 193.0, 716.0, 1.5], 0.0, p.text.fade(0.14));
    for i in 0..7 {
        let y = 206.0 + 36.0 * i as f32;
        if i == 2 {
            c.block([698.0, y, 156.0, 34.0], 7.0, fill);
            c.block([698.0, y + 5.0, 4.0, 24.0], 2.0, p.accent);
        }
        c.block([709.0, y + 9.0, 16.0, 16.0], 5.0, hex(APPS[[0, 9, 8, 2, 3, 4, 5][i]].1));
        words(c, 736.0, y + 12.0, [58.0, 62.0, 52.0, 64.0, 54.0, 36.0, 54.0][i], 10.0, p.text);
    }
    for i in 0..8 {
        let y = 228.0 + 38.0 * i as f32;
        if i == 2 {
            c.block([874.0, y, 520.0, 38.0], 7.0, fill);
        }
        c.block(
            [888.0, y + 10.0, 16.0, 18.0],
            4.0,
            hex([0xF2_B233, 0xF2_B233, 0x3D_7BE0, 0x3D_7BE0, 0x3B_9A62, 0x3D_7BE0, 0x8A_5BD6, 0xE8_703A][i]),
        );
        words(c, 916.0, y + 14.0, [56.0, 30.0, 122.0, 92.0, 126.0, 120.0, 124.0, 110.0][i], 10.0, p.text);
        words(c, 1206.0, y + 14.0, 72.0, 9.0, p.text3);
    }
    // The start menu.
    let menu = [10.0, 246.0, 652.0, 590.0];
    c.shadow(menu, round, shade);
    c.block(menu, round + 3.0, p.base);
    c.block([28.0, 262.0, 616.0, 46.0], 10.0, p.accent);
    c.block([28.0, 262.0, 616.0, 43.0], 10.0, p.sheet);
    words(c, 74.0, 279.0, 300.0, 10.0, p.text3);
    hale(c, 607.0, 273.0, 22.0, p.accent);
    words(c, 28.0, 331.0, 88.0, 13.0, p.text);
    for i in 0..12 {
        let (x, y) = (53.0 + 97.3 * (i % 4) as f32, 367.0 + 88.0 * (i / 4) as f32);
        app(c, i, x, y, 44.0);
        words(c, x - 2.0, y + 54.0, 48.0, 9.0, p.text.fade(0.85));
    }
    for i in 0..4 {
        let (x, y) = (32.0 + 198.0 * (i % 2) as f32, 668.0 + 46.0 * (i / 2) as f32);
        c.block([x, y, 18.0, 22.0], 4.0, hex([0x3D_7BE0, 0x3B_9A62, 0x3D_7BE0, 0xE8_703A][i]));
        words(c, x + 30.0, y - 2.0, 106.0, 9.0, p.text);
        words(c, x + 30.0, y + 15.0, 66.0, 8.0, p.text3);
    }
    c.block([432.0, 324.0, 212.0, 440.0], round, p.sheet);
    words(c, 446.0, 342.0, 88.0, 12.0, p.text);
    for i in 1..32 {
        let (x, y) = (460.0 + 26.3 * (i % 7) as f32, 400.0 + 27.0 * (i / 7) as f32);
        if i == 30 {
            c.block([x - 13.0, y - 12.0, 26.0, 25.0], 7.0, p.accent);
        }
        words(c, x - 6.0, y - 4.0, 12.0, 8.0, if i == 30 { p.on_action } else { p.text.fade(0.75) });
    }
    c.block([10.0, 780.0, 652.0, 56.0], round + 3.0, fill);
    c.disc(44.0, 808.0, 16.0, p.accent);
    words(c, 70.0, 803.0, 50.0, 11.0, p.text);
    // The bar at the bottom.
    c.block([0.0, 848.0, 1440.0, 52.0], 0.0, p.base);
    c.block([0.0, 848.0, 113.0, 52.0], 0.0, p.action);
    hale(c, 18.0, 862.0, 24.0, p.on_action);
    words(c, 51.0, 869.0, 44.0, 11.0, p.on_action);
    c.block([123.0, 857.0, 250.0, 36.0], 9.0, fill);
    words(c, 164.0, 870.0, 140.0, 10.0, p.text3);
    for i in 0..6 {
        let x = 392.0 + 52.0 * i as f32;
        app(c, [0, 1, 2, 4, 3, 8][i], x, 858.0, 34.0);
        if [0, 1, 3].contains(&i) {
            c.block([x + 7.0, 896.0, 20.0, 4.0], 2.0, p.accent);
        }
    }
    [1224.0, 1258.0, 1291.0].into_iter().for_each(|x| words(c, x, 868.0, 16.0, 12.0, p.text));
    words(c, 1354.0, 861.0, 34.0, 9.0, p.text);
    words(c, 1324.0, 879.0, 64.0, 9.0, p.text);
    c.sign(Icon::Bell, 1405.0, 865.0, 19.0, 1.8, p.text);
}

fn line(c: &mut Canvas, desk: &Desk, p: &Palette, round: f32) {
    let s = desk.strip;
    // The strip is a little larger than it would be, or nothing could be told on it.
    let tall = s.height * 1.55;
    let wide = if s.compact { 900.0 } else { 1440.0 };
    let away = if s.floating { 22.0 } else { 0.0 };
    let (x, y) = ((1440.0 - wide) / 2.0, if s.top { away } else { 900.0 - tall - away });
    let shift = if s.top { tall * 0.7 } else { 0.0 };
    let area = [390.0, 190.0 + shift, 660.0, 430.0];
    c.shadow(area, round, p.shadow);
    c.block([area[0] - 1.5, area[1] - 1.5, area[2] + 3.0, area[3] + 3.0], round + 1.5, p.text.fade(0.16));
    c.block(area, round, p.panel);
    c.block([area[0], area[1] + 62.0, area[2], area[3] - 62.0], round, p.sheet);
    c.block([area[0], area[1] + 62.0, area[2], 40.0], 0.0, p.sheet);
    words(c, area[0] + 28.0, area[1] + 25.0, 170.0, 13.0, p.text);
    for (dy, w, color) in
        [(120.0, 420.0, p.text), (176.0, 560.0, p.text3), (218.0, 500.0, p.text3), (260.0, 380.0, p.text3)]
    {
        words(c, area[0] + 40.0, area[1] + dy, w, 13.0, color);
    }
    c.block([area[0] + 40.0, area[1] + 326.0, 150.0, 50.0], round.min(12.0), p.accent);
    // The line, with the ring that stands on it.
    if s.floating || s.compact {
        c.block([x, y, wide, tall], if s.floating { round.max(6.0) } else { 0.0 }, p.panel);
    } else {
        c.block([x, y, wide, tall], 0.0, p.sky.fade(0.82));
    }
    let ground = y + tall - 20.0;
    c.block([x + wide * 0.26, ground, wide * 0.48, 4.0], 0.0, p.ring);
    c.line(&circle(x + wide * 0.29, ground - 22.0, 19.0), 5.0, p.ring);
    words(c, x + wide * 0.32, ground - 30.0, wide * 0.15, 11.0, p.text2);
    for i in 0..4 {
        let color = if i == 0 { p.accent } else { p.text3 };
        c.block([x + wide * 0.56 + 44.0 * i as f32, ground - 38.0, 26.0, 26.0], 6.0, color);
    }
    words(c, x + 32.0, ground - 30.0, wide * 0.07, 12.0, p.text);
    words(c, x + wide - 32.0 - wide * 0.08, ground - 30.0, wide * 0.08, 12.0, p.text2);
}
