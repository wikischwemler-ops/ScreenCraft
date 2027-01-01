//! The main window and its dialogs in many sizes: everything must be reachable.
use super::*;
use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, RawInput, Shape};

const ENTRIES: [&str; 5] = ["Paste image", "Open folder", "Design", "Settings", "About"];

struct Rig {
    ctx: egui::Context,
    ws: WorkspaceUi,
    time: f64,
    size: Vec2,
}

impl Rig {
    fn new(size: Vec2) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let (tx, _rx) = channel();
        let dir = std::env::temp_dir().join("screencraft-sidebar-test");
        let mut rig = Self {
            ws: WorkspaceUi::new(dir, tx, ctx.clone()),
            ctx,
            time: 0.0,
            size,
        };
        rig.frame(vec![]);
        rig.frame(vec![]);
        rig
    }

    /// One frame: what was clicked, and every text with its visible part.
    fn frame(&mut self, events: Vec<Event>) -> (Vec<UiAction>, Vec<(String, egui::Rect, bool)>) {
        self.time += 1.0 / 60.0;
        let screen = egui::Rect::from_min_size(Pos2::ZERO, self.size);
        let input = RawInput {
            screen_rect: Some(screen),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        let ws = &mut self.ws;
        let mut actions = Vec::new();
        let out = self
            .ctx
            .run(input, |ctx| ws.sidebar(ctx, &mut actions, false));
        let mut texts = Vec::new();
        for s in &out.shapes {
            collect(&s.shape, s.clip_rect.intersect(screen), &mut texts);
        }
        (actions, texts)
    }

    fn whole(&mut self, text: &str) -> Option<egui::Rect> {
        let (_, texts) = self.frame(vec![]);
        texts
            .into_iter()
            .find(|(t, _, whole)| t == text && *whole)
            .map(|(_, r, _)| r)
    }

    fn wheel(&mut self, y: f32) {
        let at = Pos2::new(120.0, self.size.y / 2.0);
        self.frame(vec![
            Event::PointerMoved(at),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(0.0, y),
                modifiers: Modifiers::NONE,
            },
        ]);
        // the wheel is smoothed over some frames
        for _ in 0..40 {
            self.frame(vec![]);
        }
    }

    fn click(&mut self, pos: Pos2) -> Vec<UiAction> {
        self.frame(vec![Event::PointerMoved(pos)]);
        let mut all = Vec::new();
        for pressed in [true, false] {
            let e = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            all.extend(self.frame(vec![e]).0);
        }
        all
    }
}

fn collect(s: &Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect, bool)>) {
    match s {
        Shape::Vec(v) => v.iter().for_each(|s| collect(s, clip, out)),
        Shape::Text(t) => {
            let r = t.visual_bounding_rect();
            out.push((t.galley.text().to_string(), r, clip.contains_rect(r)));
        }
        _ => {}
    }
}

#[test]
fn every_entry_is_reachable_in_every_height() {
    for h in (420..=900).step_by(60) {
        for entry in ENTRIES {
            let mut rig = Rig::new(Vec2::new(958.0, h as f32));
            let mut seen = rig.whole(entry);
            for _ in 0..12 {
                if seen.is_some() {
                    break;
                }
                rig.wheel(-60.0);
                seen = rig.whole(entry);
            }
            let r = seen.unwrap_or_else(|| panic!("{entry} not reachable, height {h}"));
            let got = rig.click(r.center());
            if entry == "Design" {
                // the menu opens and fits also into a low window; a click chooses
                for name in ["Like Windows", "Graphite", "ScreenCraft", "Next design"] {
                    assert!(rig.whole(name).is_some(), "{name} is cut off, height {h}");
                }
                let gold = rig.whole("Gold").unwrap();
                let got = rig.click(gold.center());
                let ok = |a: &UiAction| matches!(a, UiAction::SetDesign(d) if d.theme == "gold");
                assert!(got.iter().any(ok), "Gold does not react, height {h}");
                continue;
            }
            let ok = got.iter().any(|a| {
                matches!(
                    (entry, a),
                    ("Paste image", UiAction::Paste)
                        | ("Open folder", UiAction::OpenFolder)
                        | ("Settings", UiAction::OpenSettings)
                        | ("About", UiAction::OpenAbout)
                )
            });
            assert!(ok, "{entry} does not react, height {h}");
        }
    }
}

/// A library with captures, as a user has it.
fn library() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("screencraft-layout-{}", std::process::id()));
    let images = dir.join(workspace::IMAGES_DIR);
    std::fs::create_dir_all(&images).unwrap();
    for i in 0..6 {
        let p = images.join(format!("SC_2026-12-{:02}_16-18-0{i}.png", 10 + i));
        if !p.exists() {
            image::RgbaImage::from_pixel(64, 40, image::Rgba([90, 120, 200, 255]))
                .save(&p)
                .unwrap();
        }
    }
    dir
}

const SIDE: (f32, f32) = (0.05, 0.6);
const GRID: (f32, f32) = (0.7, 0.6);
const DIALOG: (f32, f32) = (0.5, 0.5);

fn hidden(
    dir: &std::path::Path,
    size: Vec2,
    scale: f32,
    places: &[(f32, f32)],
    front: bool,
    prepare: &dyn Fn(&mut WorkspaceUi),
) -> Vec<String> {
    let (ctx, mut ws) = window(dir);
    prepare(&mut ws);
    let mut audit = crate::layout_audit::Audit::new(ctx, size, scale);
    if front {
        audit = audit.only_front();
    }
    audit.run(places, &mut |ctx| {
        ws.ui(ctx, &mut Vec::new());
    })
}

fn window(dir: &std::path::Path) -> (egui::Context, WorkspaceUi) {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let (tx, _rx) = channel();
    let mut ws = WorkspaceUi::new(dir.to_path_buf(), tx, ctx.clone());
    ws.config_path = dir.join("config.toml");
    ws.shortcuts = [
        "PrintScreen".into(),
        "Ctrl+PrintScreen".into(),
        "Shift+PrintScreen".into(),
        "Ctrl+Alt+S".into(),
    ];
    ws.video_shortcut = "Ctrl+Shift+PrintScreen".into();
    ws.delay_seconds = 3;
    ws.refresh();
    (ctx, ws)
}

fn audit(name: &str, places: &[(f32, f32)], prepare: impl Fn(&mut WorkspaceUi) + Sync) {
    let dir = library();
    crate::layout_audit::report(
        name,
        crate::layout_audit::sizes(Vec2::new(560.0, 420.0)),
        |size, scale| hidden(&dir, size, scale, places, false, &prepare),
    );
}

/// Only what the dialog adds: the window behind it is not scrolled meanwhile.
fn audit_dialog(name: &str, prepare: impl Fn(&mut WorkspaceUi) + Sync) {
    let dir = library();
    crate::layout_audit::report(
        name,
        crate::layout_audit::sizes(Vec2::new(560.0, 420.0)),
        |size, scale| {
            let behind = hidden(&dir, size, scale, &[], true, &|_| {});
            let mut all = hidden(&dir, size, scale, &[DIALOG], true, &prepare);
            all.retain(|p| !behind.contains(p));
            all
        },
    );
}

#[test]
fn main_window() {
    audit("main window", &[SIDE, GRID], |_| {});
}

#[test]
fn main_window_with_notice_and_update() {
    audit("main window, notice", &[SIDE, GRID], |ws| {
        ws.notices
            .push("Keyboard shortcuts not available: another program uses them".into());
        ws.about
            .updater
            .force(crate::updater::State::Available(release()));
    });
}

fn release() -> sc_core::update::Release {
    sc_core::update::Release {
        version: "9.9.9".into(),
        tag: "v9.9.9".into(),
    }
}

#[test]
fn selection_of_one_and_of_many() {
    for n in [1, 3] {
        audit_dialog("selection bar", move |ws| {
            ws.selected = ws.entries.iter().take(n).map(|e| e.path.clone()).collect();
        });
    }
}

#[test]
fn settings_window() {
    for chapter in crate::settings_ui::Chapter::ALL {
        audit_dialog(&format!("settings, {chapter:?}"), |ws| {
            ws.settings.open_with(&sc_core::config::Config::default());
            ws.settings.chapter = chapter;
        });
    }
}

#[test]
fn about_window() {
    audit_dialog("about", |ws| ws.about.open());
    audit_dialog("about, update", |ws| {
        ws.about.open();
        ws.about
            .updater
            .force(crate::updater::State::Available(release()));
    });
}

#[test]
fn small_dialogs() {
    audit_dialog("rename", |ws| {
        ws.rename = Some((ws.entries[0].path.clone(), "name.png".into(), false));
    });
    audit_dialog("document", |ws| {
        ws.doc_title = Some("Title".into());
    });
    audit_dialog("qr", |ws| {
        ws.qr = Some(
            (0..6)
                .map(|i| format!("https://example.com/{i}/{}", "long/".repeat(30)))
                .collect(),
        );
    });
}

#[test]
fn large_preview() {
    audit_dialog("preview", |ws| {
        ws.large = Some((ws.entries[2].path.clone(), None));
    });
}

type Prepare<'a> = &'a dyn Fn(&mut WorkspaceUi);

fn shot(dir: &std::path::Path, name: &str, w: f32, h: f32, wheel: usize, prepare: Prepare) {
    let (ctx, mut ws) = window(dir);
    prepare(&mut ws);
    if name.starts_with("design") {
        ctx.memory_mut(|m| m.open_popup(egui::Id::new("design-menu")));
    }
    let at = if name.starts_with("side") {
        Pos2::new(40.0, h - 60.0)
    } else {
        Pos2::new(w / 2.0, h / 2.0)
    };
    let img = crate::layout_audit::picture(&ctx, Vec2::new(w, h), 1.5, at, wheel, &mut |ctx| {
        ws.ui(ctx, &mut Vec::new());
    });
    img.save(crate::layout_audit::picture_dir().join(format!("{name}.png")))
        .unwrap();
}

#[test]
#[ignore = "writes pictures to look at"]
fn pictures_of_editor_looks() {
    let dir = library();
    let shot = |name: &str, w: f32, h: f32, wheel: usize, prepare: Prepare| {
        self::shot(&dir, name, w, h, wheel, prepare);
    };
    for (look, dark) in ["onedarkpro", "harbor", "islands", "flow", "mint", "nova"]
        .into_iter()
        .flat_map(|look| [(look, false), (look, true)])
    {
        let cfg = sc_core::config::Config {
            theme: look.into(),
            dark_mode: dark,
            ..Default::default()
        };
        theme::follow(&egui::Context::default(), &cfg);
        let name =
            |part: &str| format!("look-{look}-{}-{part}", if dark { "dark" } else { "light" });
        shot(&name("main"), 958.0, 589.0, 0, &|_| {});
        shot(&name("settings"), 958.0, 589.0, 0, &|ws| {
            ws.settings.open_with(&cfg);
            ws.settings.chapter = crate::settings_ui::Chapter::Appearance;
        });
    }
}

#[test]
#[ignore = "writes pictures to look at"]
fn pictures() {
    let dir = library();
    let shot = |name: &str, w: f32, h: f32, wheel: usize, prepare: Prepare| {
        self::shot(&dir, name, w, h, wheel, prepare);
    };
    shot("side-top", 958.0, 589.0, 0, &|_| {});
    shot("side-end", 958.0, 589.0, 12, &|_| {});
    shot("side-tall", 1280.0, 860.0, 0, &|_| {});
    shot("side-small", 560.0, 420.0, 0, &|_| {});
    shot("design-menu", 958.0, 589.0, 0, &|_| {});
    shot("design-menu-small", 560.0, 420.0, 0, &|_| {});
    shot("select", 560.0, 420.0, 0, &|ws| {
        ws.selected = vec![ws.entries[0].path.clone()];
    });
    for (look, dark) in [("petrol", false), ("windows11", true)] {
        let cfg = sc_core::config::Config {
            theme: look.into(),
            dark_mode: dark,
            ..Default::default()
        };
        // the look holds for every window made after this
        theme::follow(&egui::Context::default(), &cfg);
        for chapter in crate::settings_ui::Chapter::ALL {
            for (w, h) in [(560.0, 480.0), (958.0, 589.0)] {
                // the narrow window only once
                if dark && w < 600.0 {
                    continue;
                }
                let name = format!("settings-{look}-{chapter:?}-{w}");
                shot(&name, w, h, 0, &|ws| {
                    ws.settings.open_with(&cfg);
                    ws.settings.chapter = chapter;
                });
            }
        }
    }
    theme::follow(
        &egui::Context::default(),
        &sc_core::config::Config::default(),
    );
    shot("about", 958.0, 589.0, 0, &|ws| ws.about.open());
    shot("preview", 560.0, 420.0, 0, &|ws| {
        ws.large = Some((ws.entries[2].path.clone(), None));
    });
}
