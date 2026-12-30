//! The parts of a window on every desktop of Hale: pictures to compare with, and that everything can be reached.

use hale_ui::{Corner, Design, Desk, Hue, REACH, ROUNDED, desktop, prelude::*, tile};
use std::path::Path;

struct Window {
    asked: bool,
    wear: Option<Style>,
}

impl App for Window {
    type Msg = &'static str;

    fn start(&mut self, cx: &mut Cx<&'static str>) {
        if let Some(style) = self.wear {
            cx.wear(Design::of(style));
        }
    }

    fn view(&self, env: &Env) -> Node<&'static str> {
        let places = [
            ("home", Icon::Home, Hue::Teal, "Durum"),
            ("look", Icon::Palette, Hue::Pink, "Temalar"),
            ("new", Icon::Download, Hue::Blue, "Güncellemeler"),
            ("back", Icon::History, Hue::Grey, "Geçmiş"),
        ];
        let places = places.map(|(id, i, hue, w)| entry(id, i, hue, w, id).chosen(id == "look").marked(id == "new"));
        let rows = vec![item("Masa").detail("İki pencere").right("4 GB"), item("Ev").detail("Üç pencere")];
        let list = choice("list", rows, Some(0), |_| "list").flush();
        let wide = |n: Node<&'static str>| stack([n]).width(FILL).pad_each(-REACH, 0.0, -REACH, 0.0);
        let mood = segmented("mood", Some(1)).or_sign(Icon::Sun, "Gündüz", Some("day"));
        let buttons = row([
            action("Kullan", "use").whole().node(),
            link("Geri dön", "return").framed().id("return").node(),
            link("Küçük", "small").framed().icon(Icon::Undo).size(15.0).id("small").node(),
            link("Kapalı", "off").framed().enabled(false).node(),
        ]);
        let left = col![
            heading("Temalar"),
            card(col![text("Tan").strong(), text("Masaüstü solda").ink(Ink::Text2)].then_some()).tone(Ink::Accent),
            mood.or_sign(Icon::Moon, "Gece", Some("night")).or("Saate göre", None),
            buttons.gap(10.0),
            progress(0.4).words("İndiriliyor").bytes(1 << 20, 5 << 20),
        ];
        let right = col![
            field("name", "Adı", "Kendi tasarımım", |_| "name").hint("Sonra değiştirebilirsin.").autofocus(),
            note(Tone::Good, "Görünüm değişti.", "Geri alabilirsin."),
            group([row([sign(Icon::Bell, Hue::Red), text("Bildirimler").node()]).gap(12.0).pad_xy(REACH, 8.0)]),
            wide(list.node()),
            wide(toggle("on", "Gölgeler", true, "on").detail("Pencerelerin altında").flush().node()),
            row([tile(Icon::Folder, 48.0, Hue::Blue), tile(Icon::Hale, 48.0, Hue::Hale)]).gap(10.0),
        ];
        let all = row([left.gap(20.0).width(FILL), right.gap(16.0).width(FILL)]).gap(36.0).items(Align::Start);
        let page = board(rail(places).head(heading("Hale").size(18.0)), scroll("page", all.pad(28.0)));
        if !self.asked {
            return page;
        }
        let ask = question("Silinsin mi?").detail("Geri getirilemez.").button(link("Vazgeç", "no").framed().id("no"));
        assert!(env.corner(Corner::Card) > 0.0);
        stack([page, ask.button(action("Sil", "yes").whole().id("yes")).into()])
    }

    fn update(&mut self, msg: &'static str, cx: &mut Cx<&'static str>) {
        match msg {
            "yes" => cx.quit(1),
            "return" => cx.quit(2),
            _ => {}
        }
    }
}

/// One node as the children of a card.
trait Alone: Sized {
    fn then_some(self) -> [Self; 1] {
        [self]
    }
}

impl<M> Alone for Node<M> {}

fn open(style: Style, mood: Mood, asked: bool) -> Stage<Window> {
    let options = Options { mood, still: true, ..Options::default() };
    Stage::new(Window { asked, wear: Some(style) }, 1100, 640, 1.0, options)
}

#[test]
fn every_desktop_has_its_shapes() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/styles");
    let mut wrong = Vec::new();
    for style in Style::ALL {
        for (mood, name) in [(Mood::Night, "night"), (Mood::Day, "day")] {
            let mut stage = open(style, mood, false);
            assert!(stage.is_consistent());
            assert_eq!(stage.broken(), [""; 0], "{style:?}");
            if let Some(out) = std::env::var_os("HALE_UI_OUT") {
                stage.save(Path::new(&out).join(format!("style-{}-{name}.png", style.name()))).unwrap();
            }
            wrong.extend(stage.compare(folder.join(format!("{}-{name}.png", style.name()))).err());
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_question_is_answered_first() {
    for style in Style::ALL {
        let mut stage = open(style, Mood::Night, true);
        let all: Vec<_> = stage.reach().iter().map(|r| r.id).collect();
        assert_eq!(all, ["no".into(), "yes".into()], "{style:?}: nothing else can be reached");
        if let Some(out) = std::env::var_os("HALE_UI_OUT") {
            stage.save(Path::new(&out).join(format!("question-{}.png", style.name()))).unwrap();
        }
        assert!(!stage.click("return"));
        stage.press(Code::Enter);
        assert_eq!(stage.ended(), Some(1));
        assert_eq!(open(style, Mood::Night, false).reach().iter().filter(|r| r.id == "yes".into()).count(), 0);
    }
}

#[test]
fn the_line_is_as_without_a_design() {
    let options = Options { still: true, ..Options::default() };
    let plain = Stage::new(Window { asked: false, wear: None }, 1100, 640, 1.0, options);
    assert!(plain.pixels() == open(Style::Line, Mood::Night, false).pixels());
}

#[test]
fn an_approval_has_no_style() {
    struct Ground;
    impl App for Ground {
        type Msg = ();
        fn view(&self, env: &Env) -> Node<()> {
            assert_eq!(env.style, Style::Line);
            assert_eq!(env.corner(Corner::Card).round(), ROUNDED);
            space().fill().back(Ink::Panel)
        }
        fn start(&mut self, cx: &mut Cx<()>) {
            cx.wear(Design::of(Style::Ada));
        }
        fn update(&mut self, (): (), _: &mut Cx<()>) {}
    }
    let stage = Stage::new(Ground, 40, 40, 1.0, Options { mood: Mood::Approval, ..Options::default() });
    let c = Mood::Approval.palette().panel;
    assert_eq!(stage.pixels()[0], u32::from_be_bytes([255, c.r, c.g, c.b]));
}

/// All desktops small and large, at night and by day.
struct Desks;

impl App for Desks {
    type Msg = ();

    fn view(&self, _: &Env) -> Node<()> {
        let line = |mood, width: f32| {
            row(Style::ALL.map(|s| stack([desktop(&Desk::of(s), mood, width)]).radius(10.0).clip())).gap(12.0)
        };
        let all = [line(Mood::Night, 480.0), line(Mood::Day, 480.0), line(Mood::Night, 160.0), line(Mood::Day, 220.0)];
        column(all).gap(12.0).pad(12.0).fill().back(Ink::Panel)
    }

    fn update(&mut self, (): (), _: &mut Cx<()>) {}
}

#[test]
fn small_pictures_show_the_desktops() {
    let stage = Stage::new(Desks, 1980, 880, 1.0, Options { still: true, ..Options::default() });
    if let Some(out) = std::env::var_os("HALE_UI_OUT") {
        stage.save(Path::new(&out).join("desks.png")).unwrap();
    }
    stage.compare(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/styles/desks.png")).unwrap();
}
