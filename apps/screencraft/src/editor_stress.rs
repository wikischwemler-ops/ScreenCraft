//! Drives the real editor without a window: simulated mouse and keys go through the
//! same code as in the app, and every frame is laid out and tessellated.
use super::*;
use egui::{Event, Key, Modifiers, PointerButton, RawInput};

/// Small repeatable random numbers (no extra dependency).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 16) as usize % n
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (self.below(10_000) as f32 / 10_000.0)
    }
}

struct Rig {
    ctx: egui::Context,
    ed: Editor,
    time: f64,
    size: Vec2,
}

impl Rig {
    fn new(image: (u32, u32), size: Vec2) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let (tx, _rx) = channel();
        let base =
            image::RgbaImage::from_pixel(image.0, image.1, image::Rgba([240, 244, 250, 255]));
        let ed = Editor::new(&ctx, PathBuf::from("stress.png"), Project::new(base), tx);
        let mut rig = Self {
            ctx,
            ed,
            time: 0.0,
            size,
        };
        rig.frame(vec![]);
        rig.frame(vec![]);
        rig
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(ERect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        let ed = &mut self.ed;
        let out = self.ctx.run(input, |ctx| {
            ed.ui(ctx);
        });
        let _ = self.ctx.tessellate(out.shapes, out.pixels_per_point);
    }

    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }

    fn drag(&mut self, a: Pos2, b: Pos2, steps: usize) {
        self.frame(vec![Event::PointerMoved(a)]);
        self.button(a, PointerButton::Primary, true);
        for k in 1..=steps {
            let p = a + (b - a) * (k as f32 / steps as f32);
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.button(b, PointerButton::Primary, false);
        self.frame(vec![]);
    }

    fn click(&mut self, p: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.button(p, button, true);
        self.button(p, button, false);
        self.frame(vec![]);
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    /// Position of an image point in the window.
    fn at(&self, p: Pt) -> Pos2 {
        let (pl, pt, pr, pb) = self.ed.project.effects.padding();
        let full = Vec2::new(
            self.ed.project.width() as f32 + (pl + pr) as f32,
            self.ed.project.height() as f32 + (pt + pb) as f32,
        ) * self.ed.last_scale;
        self.canvas().center() - full / 2.0
            + Vec2::new(p.x + pl as f32, p.y + pt as f32) * self.ed.last_scale
    }

    /// Roughly the drawing area: right of the tools, below the header.
    fn canvas(&self) -> ERect {
        self.ctx.available_rect()
    }

    /// Random actions like those of a user. Header and copy keys stay out: they
    /// would open dialogs, write files or change the clipboard.
    fn random(&mut self, rng: &mut Rng, count: usize) {
        const KEYS: [Key; 6] = [
            Key::Escape,
            Key::Delete,
            Key::Enter,
            Key::Num1,
            Key::Num3,
            Key::Num5,
        ];
        for _ in 0..count {
            let any = |rng: &mut Rng, s: Vec2| {
                Pos2::new(rng.range(-20.0, s.x + 20.0), rng.range(112.0, s.y + 20.0))
            };
            match rng.below(27) {
                0..=2 => {
                    let t = TOOLS[rng.below(TOOLS.len())].0;
                    self.ed.set_tool(t);
                    self.frame(vec![]);
                }
                3..=7 => {
                    let (a, b) = (any(rng, self.size), any(rng, self.size));
                    let steps = 1 + rng.below(8);
                    self.drag(a, b, steps);
                }
                // grips of the selected object
                8..=12 => {
                    let grips = self
                        .ed
                        .selected
                        .and_then(|id| self.ed.project.annotations.get(id))
                        .map(|i| i.handles())
                        .unwrap_or_default();
                    if !grips.is_empty() {
                        let a = self.at(grips[rng.below(grips.len())].1);
                        let b = match rng.below(4) {
                            0 => a + Vec2::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0)),
                            // onto another grip: length or size zero
                            1 => self.at(grips[rng.below(grips.len())].1),
                            _ => any(rng, self.size),
                        };
                        if a.y > 112.0 {
                            self.drag(a, b, 1 + rng.below(6));
                        }
                    }
                }
                13 | 14 => {
                    let p = any(rng, self.size);
                    self.click(p, PointerButton::Primary);
                    if rng.below(2) == 0 {
                        self.click(p, PointerButton::Primary);
                    }
                }
                15 => {
                    let p = any(rng, self.size);
                    self.click(p, PointerButton::Secondary);
                }
                16 => self.key(KEYS[rng.below(KEYS.len())], Modifiers::NONE),
                17 => {
                    let k = [Key::Z, Key::Y][rng.below(2)];
                    self.key(k, Modifiers::COMMAND);
                }
                18 => {
                    if self.ed.selected.is_some() {
                        self.ed.copy_object();
                    }
                    let ctx = self.ctx.clone();
                    self.ed.paste_object(&ctx);
                    self.frame(vec![Event::Text("7a".into())]);
                }
                // the options window: every control in it, clicked or dragged
                19..=22 => {
                    let id = self.ed.id.0.with("drawing-options");
                    let at = self.ctx.memory(|m| m.area_rect(id));
                    if let Some(r) = at {
                        let p = Pos2::new(
                            rng.range(r.left(), r.right()),
                            rng.range(r.top(), r.bottom().min(self.size.y)),
                        );
                        match rng.below(4) {
                            0 => self.click(p, PointerButton::Primary),
                            1 => {
                                let up = -40.0 * rng.range(-2.0, 2.0);
                                self.frame(vec![
                                    Event::PointerMoved(p),
                                    Event::MouseWheel {
                                        unit: egui::MouseWheelUnit::Point,
                                        delta: Vec2::new(0.0, up),
                                        modifiers: Modifiers::NONE,
                                    },
                                ]);
                            }
                            2 => {
                                self.click(p, PointerButton::Primary);
                                self.frame(vec![Event::Text("9x".into())]);
                            }
                            _ => {
                                let q =
                                    p + Vec2::new(rng.range(-200.0, 200.0), rng.range(-9.0, 9.0));
                                self.drag(p, q, 3);
                            }
                        }
                    }
                }
                // keys, right click or a lost pointer in the middle of a drag
                23 | 24 => {
                    let grip = self
                        .ed
                        .selected
                        .and_then(|id| self.ed.project.annotations.get(id))
                        .and_then(|i| i.handles().first().map(|h| h.1))
                        .map(|h| self.at(h))
                        .filter(|p| p.y > 112.0);
                    let a = grip.unwrap_or_else(|| any(rng, self.size));
                    self.frame(vec![Event::PointerMoved(a)]);
                    self.button(a, PointerButton::Primary, true);
                    let b = any(rng, self.size);
                    self.frame(vec![Event::PointerMoved(b)]);
                    match rng.below(5) {
                        0 => self.key(Key::Delete, Modifiers::NONE),
                        1 => self.key(Key::Z, Modifiers::COMMAND),
                        2 => self.click(b, PointerButton::Secondary),
                        3 => self.frame(vec![Event::PointerGone]),
                        _ => self.key(Key::Escape, Modifiers::NONE),
                    }
                    let c = any(rng, self.size);
                    self.frame(vec![Event::PointerMoved(c)]);
                    self.button(c, PointerButton::Primary, false);
                }
                // rest on a tool icon, longer than its designs need to open
                25 => {
                    let p = Pos2::new(28.0, rng.range(60.0, self.size.y));
                    for k in 0..45 {
                        let p = p + Vec2::new((k % 2) as f32, 0.0);
                        self.frame(vec![Event::PointerMoved(p)]);
                    }
                    if rng.below(2) == 0 {
                        self.click(p, PointerButton::Primary);
                    }
                }
                _ => {
                    self.time += 1.5;
                    let zoom = [0.8, 1.0, 1.25, 1.5][rng.below(4)];
                    self.ctx.set_zoom_factor(zoom);
                    self.size = Vec2::new(rng.range(700.0, 1900.0), rng.range(480.0, 1050.0));
                    let p = any(rng, self.size);
                    self.frame(vec![
                        Event::PointerMoved(p),
                        Event::Zoom(rng.range(0.5, 2.0)),
                    ]);
                    self.frame(vec![]);
                }
            }
        }
    }
}

#[test]
fn random_use_of_all_tools() {
    // SC_STRESS_DESIGNS: also try a saved list of designs
    if let Ok(f) = std::env::var("SC_STRESS_DESIGNS") {
        set_designs_file(f.into());
    }
    let seeds: u64 = std::env::var("SC_STRESS_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let failed: Vec<u64> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4u64)
            .map(|t| {
                s.spawn(move || {
                    let mut bad = Vec::new();
                    for seed in (0..seeds).filter(|x| x % 4 == t) {
                        let ok = std::panic::catch_unwind(|| {
                            let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed + 1));
                            let sizes = [(800, 500), (300, 40), (60, 700), (1600, 900)];
                            let size = sizes[seed as usize % 4];
                            let mut rig = Rig::new(size, Vec2::new(1180.0, 780.0));
                            rig.random(&mut rng, 250);
                            // the same objects as they are saved
                            sc_core::render::render(&rig.ed.project);
                        })
                        .is_ok();
                        if !ok {
                            bad.push(seed);
                        }
                    }
                    bad
                })
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    assert!(failed.is_empty(), "editor panicked with seeds {failed:?}");
}

/// Several arrows are drawn, turned and resized by their ends, in every design.
#[test]
fn many_arrows_turned_and_resized() {
    // one thread per screen scale
    std::thread::scope(|s| {
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            s.spawn(move || arrows_at_scale(ppp));
        }
    });
}

fn arrows_at_scale(ppp: f32) {
    for design in 0..9 {
        let mut rig = Rig::new((1600, 900), Vec2::new(1180.0, 780.0));
        rig.ctx.set_pixels_per_point(ppp);
        rig.frame(vec![]);
        rig.frame(vec![]);
        let ctx = rig.ctx.clone();
        rig.ed.set_tool(Tool::Arrow);
        rig.ed.apply_design(&ctx, Group::Line, design);
        let mut rng = Rng(77 + design as u64);
        for n in 0..6 {
            let y = 150.0 + 100.0 * n as f32;
            let (a, b) = (Pt::new(200.0, y), Pt::new(600.0, y + 40.0));
            rig.drag(rig.at(a), rig.at(b), 6);
            // the start can lie on an older arrow or below the options window
            if rig.ed.project.annotations.items.len() < n + 1 {
                rig.ed.set_tool(Tool::Arrow);
                rig.ed.finish_shape(&ctx, a, b);
                rig.frame(vec![]);
            }
            // turn it all the way round its start, long and very short
            for k in 0..14 {
                let id = rig.ed.selected.expect("new arrow is selected");
                let item = rig.ed.project.annotations.get(id).unwrap().clone();
                let grips = item.handles();
                let from = grips[rng.below(2)].1;
                let ang = k as f32 * 0.7;
                let len = [300.0, 40.0, 3.0, 0.6, 0.0, 700.0][k % 6];
                let to = Pt::new(a.x + len * ang.cos(), a.y + len * ang.sin());
                rig.drag(rig.at(from), rig.at(to), 5);
                if rig.ed.selected.is_none() {
                    rig.ed.select(Some(id));
                }
            }
        }
        sc_core::render::render(&rig.ed.project);
    }
}

/// The simulated mouse really hits the objects and their grips.
#[test]
fn simulated_mouse_reaches_grips() {
    let mut rig = Rig::new((1600, 900), Vec2::new(1180.0, 780.0));
    rig.ed.set_tool(Tool::Arrow);
    rig.drag(
        rig.at(Pt::new(200.0, 300.0)),
        rig.at(Pt::new(500.0, 300.0)),
        5,
    );
    rig.drag(
        rig.at(Pt::new(500.0, 300.0)),
        rig.at(Pt::new(300.0, 600.0)),
        5,
    );
    let items = &rig.ed.project.annotations.items;
    assert_eq!(items.len(), 1);
    match items[0].shape {
        Shape::Arrow { from, to } => {
            assert!((from.x - 200.0).abs() < 2.0 && (from.y - 300.0).abs() < 2.0);
            assert!((to.x - 300.0).abs() < 2.0 && (to.y - 600.0).abs() < 2.0);
        }
        _ => panic!("arrow expected"),
    }
}

/// Resting on a tool icon opens its designs; staying there must not end the program.
#[test]
fn resting_on_every_tool_icon() {
    let mut rig = Rig::new((800, 500), Vec2::new(1180.0, 780.0));
    let mut opened = 0;
    let mut y = 60.0;
    while y < 780.0 {
        let p = Pos2::new(28.0, y);
        for k in 0..50 {
            // the hand is never quite still
            rig.frame(vec![Event::PointerMoved(
                p + Vec2::new((k % 2) as f32, 0.0),
            )]);
        }
        opened += usize::from(rig.ed.flyout.take().is_some());
        y += 12.0;
    }
    assert!(opened > 5, "the designs opened only {opened} times");
}

/// A very low window has no room for the options next to the object.
#[test]
fn options_in_a_very_low_window() {
    let mut rig = Rig::new((800, 500), Vec2::new(1180.0, 780.0));
    rig.ed.set_tool(Tool::Arrow);
    let ctx = rig.ctx.clone();
    rig.ed
        .finish_shape(&ctx, Pt::new(100.0, 100.0), Pt::new(400.0, 300.0));
    for h in [480.0, 320.0, 200.0, 100.0, 20.0] {
        rig.size.y = h;
        rig.frame(vec![]);
        rig.frame(vec![]);
    }
}
