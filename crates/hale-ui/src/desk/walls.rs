//! What is behind the windows: the pictures of the desktops, as the brand draws them.

use super::{
    Desk, Wall,
    canvas::{Canvas, Paint, circle, down, hex},
};
use crate::{
    look::Style,
    tokens::{Color, Mood},
};

const ALL: [f32; 4] = [0.0, 0.0, 1440.0, 900.0];

pub(super) fn paint(c: &mut Canvas, desk: &Desk, mood: Mood) {
    let night = mood != Mood::Day;
    match (desk.wall, desk.design.style()) {
        (Wall::Plain(color), _) => c.block(ALL, 0.0, color),
        (Wall::Own, Style::Tan) => dawn(c, night),
        (Wall::Own, Style::Ada) => ribbons(c, night),
        (Wall::Own, Style::Pano) => lake(c, night),
        _ => sky(c, desk.design.sky(mood), desk.design.palette(mood).ring),
    }
}

/// Hale's own sky with its ring.
fn sky(c: &mut Canvas, [top, middle, bottom]: [Color; 3], ring: Color) {
    c.block([0.0, 0.0, 1440.0, 460.0], 0.0, down(0.0, 450.0, top, middle));
    c.block([0.0, 450.0, 1440.0, 450.0], 0.0, down(450.0, 900.0, middle, bottom));
    let glow = Paint::Glow([720.0, 450.0], [190.0, 330.0, 520.0], ring.fade(0.2));
    c.disc(720.0, 450.0, 520.0, glow);
    c.line(&circle(720.0, 450.0, 330.0), 6.0, ring.fade(0.7));
}

/// Tan: the sky over the sea just before the sun, and the ring of the day.
fn dawn(c: &mut Canvas, night: bool) {
    let pick = |n: u32, d: u32| hex(if night { n } else { d });
    let middle = pick(0x3B_1830, 0xFF_C6A0);
    c.block([0.0, 0.0, 1440.0, 374.0], 0.0, down(0.0, 364.0, pick(0x16_0C1C, 0xFF_E9D2), middle));
    c.block([0.0, 364.0, 1440.0, 308.0], 0.0, down(364.0, 662.0, middle, pick(0xA8_485A, 0xF5_8E78)));
    let glow = pick(0xFF_9E7A, 0xFF_F3DC).fade(if night { 0.42 } else { 0.85 });
    c.disc(562.0, 376.0, 372.0, Paint::Glow([562.0, 376.0], [186.0, 253.0, 372.0], glow));
    c.block(
        [0.0, 660.0, 1440.0, 240.0],
        0.0,
        down(660.0, 900.0, pick(0x5A_2338, 0xEE_8573), pick(0x12_0914, 0xA6_3F58)),
    );
    for (y, w) in [(672.0, 430.0), (690.0, 300.0), (710.0, 360.0), (734.0, 220.0), (760.0, 270.0)] {
        let light = pick(0xFF_C9A8, 0xFF_E9D2).fade(if night { 0.42 } else { 0.7 });
        c.block([562.0 - w / 2.0, y, w, 5.0], 2.5, light);
    }
    let land = "M0 662V640c60-14 120-20 190-6s120 22 210 28zM1440 662v-40c-90-24-170-10-250 10s-130 26-210 30z";
    c.area(land, pick(0x0D_0610, 0x7E_2A48).fade(if night { 1.0 } else { 0.8 }));
}

/// Ada: broad ribbons of silk.
fn ribbons(c: &mut Canvas, night: bool) {
    const PATHS: [&str; 6] = [
        "M-60 330C220 120 430 420 760 260S1240 40 1500 210",
        "M-60 470C240 250 470 560 800 380S1260 190 1500 330",
        "M-60 610C200 420 520 690 840 500S1300 330 1500 450",
        "M-60 690C230 520 540 760 880 590S1300 450 1500 560",
        "M-60 760C260 610 580 830 920 680S1330 580 1500 660",
        "M-60 850C260 720 620 900 960 780S1340 700 1500 760",
    ];
    const NIGHT: [(u32, u32); 6] = [
        (0x0E_5563, 0x0A_2E3A),
        (0x1C_8A8F, 0x0C_4552),
        (0xF0_8A5D, 0x7C_2F3C),
        (0xFF_C48C, 0xD9_604C),
        (0x2B_A6A0, 0x0B_3F4D),
        (0x0A_2B36, 0x05_1820),
    ];
    const DAY: [(u32, u32); 6] = [
        (0xA9_DCE3, 0xDD_F1EE),
        (0x6C_C3CC, 0xBD_E6E4),
        (0xFF_B38A, 0xFF_D9BD),
        (0xFF_8B6B, 0xFF_C49E),
        (0x8F_D6D3, 0xE4_F6F1),
        (0xF7_FBFA, 0xD3_ECEE),
    ];
    let (a, b) = if night { (0x04_161D, 0x0B_3440) } else { (0xCF_EAF0, 0xFB_F3E9) };
    c.block(ALL, 0.0, down(0.0, 900.0, hex(a), hex(b)));
    let edge = if night { hex(0xFF_E2C2).fade(0.34) } else { hex(0xFF_FFFF).fade(0.85) };
    for (i, (path, (a, b))) in PATHS.iter().zip(if night { NIGHT } else { DAY }).enumerate() {
        // Every second one is lit from the other side.
        let (from, to) = if i % 2 == 0 { (1500.0, 330.0) } else { (-60.0, 1110.0) };
        let top = 180.0 + 110.0 * i as f32;
        let way = Paint::Way([from, top, to, top + 320.0], hex(a), hex(b));
        c.area(&format!("{path}V900H-60z"), way);
        c.line(path, 1.6, edge);
    }
}

/// Pano: a lake between mountains, with the ring around the moon or the sun.
fn lake(c: &mut Canvas, night: bool) {
    let pick = |n: u32, d: u32| hex(if night { n } else { d });
    let middle = pick(0x2D_5E8E, 0xA9_DAF2);
    c.block([0.0, 0.0, 1440.0, 382.0], 0.0, down(0.0, 372.0, pick(0x0B_1E3F, 0x5F_B0E8), middle));
    c.block([0.0, 372.0, 1440.0, 258.0], 0.0, down(372.0, 620.0, middle, pick(0x9C_C3D6, 0xF6_F3DF)));
    let (halo, moon) = (pick(0xCF_E6EE, 0xFF_FFFF), pick(0xF4_F7F2, 0xFF_F6D2));
    c.disc(980.0, 214.0, 150.0, halo.fade(if night { 0.10 } else { 0.3 }));
    c.line(&circle(980.0, 214.0, 112.0), 3.0, halo.fade(if night { 0.55 } else { 0.9 }));
    c.disc(980.0, 214.0, 52.0, moon);
    let hills = [
        (
            "M0 470L150 380 260 430 420 300 560 410 700 330 860 440 1010 350 1160 430 1300 340 1440 420V640H0z",
            0x6F_9DBB,
            0xB7_D5E4,
        ),
        (
            "M0 540L120 470 300 520 460 400 620 510 800 440 980 530 1130 450 1290 520 1440 460V640H0z",
            0x3E_6F95,
            0x86_B4CF,
        ),
        ("M0 590L200 520 380 580 560 500 760 588 960 540 1180 596 1440 530V640H0z", 0x21_4A70, 0x4F_8DB0),
    ];
    hills.into_iter().for_each(|(path, n, d)| c.area(path, pick(n, d)));
    c.block(
        [0.0, 618.0, 1440.0, 282.0],
        0.0,
        down(618.0, 900.0, pick(0x5E_8FAF, 0xCB_E6EC), pick(0x0C_2140, 0x4E_9BB8)),
    );
    for (x, y, w) in [(930.0, 632.0, 100.0), (900.0, 660.0, 160.0), (946.0, 690.0, 70.0), (880.0, 724.0, 196.0)] {
        c.block([x, y, w, 5.0], 0.0, moon.fade(0.55));
    }
    let shore = "M0 618h330c70 0 60 26 0 32s-90 34-180 40S0 700 0 700zM1440 618h-250c-60 0-70 22 0 34s80 40 250 56z";
    c.area(shore, pick(0x10_294A, 0x2C_6C86));
    let trees =
        [(30, 640, 22, 120), (84, 672, 18, 100), (1400, 610, 26, 150), (1340, 650, 20, 124), (1284, 690, 16, 96)];
    for (x, y, w, h) in trees {
        c.area(&format!("M{x} {y}l-{w} {h}h{}z", 2 * w), pick(0x06_111F, 0x17_464C));
    }
    let near =
        "M0 764C190 738 330 796 470 850S560 900 560 900H0zM1440 780C1300 760 1180 800 1090 850S1020 900 1020 900h420z";
    c.area(near, pick(0x08_172E, 0x1F_5560));
}
