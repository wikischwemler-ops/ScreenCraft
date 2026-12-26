//! Looks for parts of a window that the user can never see whole: buttons and texts
//! that are cut off at an edge, or buttons that lie on top of each other. The window
//! is drawn without a screen in many sizes and scrolled through with the wheel.
use crate::egui::{
    self, Event, Id, Modifiers, MouseWheelUnit, Pos2, RawInput, Rect, Shape, Vec2, ViewportId,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Rounding that does not count as cut off.
const SLACK: f32 = 1.5;

pub struct Audit {
    ctx: egui::Context,
    size: Vec2,
    scale: f32,
    time: f64,
    /// Every text, and whether it was once visible as a whole.
    texts: BTreeMap<String, bool>,
    /// Every control with the text on it (or its place), and whether it was visible.
    controls: HashMap<Id, (String, bool)>,
    overlaps: BTreeSet<String>,
    /// Look only at windows in front (dialogs, bars), not at what lies behind them.
    front: bool,
}

fn collect(s: &Shape, clip: Rect, out: &mut Vec<(String, Rect, bool)>) {
    match s {
        Shape::Vec(v) => v.iter().for_each(|s| collect(s, clip, out)),
        Shape::Text(t) if !t.galley.text().trim().is_empty() => {
            let r = t.visual_bounding_rect();
            let whole = clip.expand(SLACK).contains_rect(r);
            out.push((t.galley.text().to_string(), r, whole));
        }
        _ => {}
    }
}

impl Audit {
    pub fn new(ctx: egui::Context, size: Vec2, scale: f32) -> Self {
        Self {
            ctx,
            size,
            scale,
            time: 0.0,
            texts: BTreeMap::new(),
            controls: HashMap::new(),
            overlaps: BTreeSet::new(),
            front: false,
        }
    }

    pub fn only_front(mut self) -> Self {
        self.front = true;
        self
    }

    fn frame(&mut self, events: Vec<Event>, look: bool, ui: &mut dyn FnMut(&egui::Context)) {
        self.time += 0.1;
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let mut input = RawInput {
            screen_rect: Some(screen),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        if let Some(v) = input.viewports.get_mut(&ViewportId::ROOT) {
            v.native_pixels_per_point = Some(self.scale);
        }
        let out = self.ctx.run(input, |ctx| ui(ctx));
        if !look {
            return;
        }
        let mut texts = Vec::new();
        for s in &out.shapes {
            collect(&s.shape, s.clip_rect.intersect(screen), &mut texts);
        }
        // plain texts say nothing about the window they belong to
        for (t, _, whole) in texts.iter().filter(|_| !self.front) {
            *self.texts.entry(t.clone()).or_default() |= whole;
        }
        let widgets = self.ctx.viewport(|v| v.prev_pass.widgets.clone());
        for (layer, list) in widgets.layers() {
            if self.front && layer.order < egui::Order::Foreground {
                continue;
            }
            let live: Vec<_> = list
                .iter()
                // up to 14 points: marks that only show under the pointer, and scroll bars
                .filter(|w| {
                    w.sense.senses_click() && w.rect.width() > 14.0 && w.rect.height() > 14.0
                })
                .collect();
            // the text on a control; the smallest one around it, if several overlap
            let name = |w: &egui::WidgetRect| {
                texts
                    .iter()
                    .filter(|(_, r, _)| w.rect.contains(r.center()))
                    .min_by_key(|(_, r, _)| (r.center() - w.rect.center()).length() as i32)
                    .map_or_else(
                        || format!("control {:.0} wide", w.rect.width()),
                        |(t, _, _)| format!("{t:?}"),
                    )
            };
            for (n, w) in live.iter().enumerate() {
                let seen = w.interact_rect;
                // large pictures may be taller than the visible part
                let tall = w.rect.height() > 120.0
                    && seen.width() + SLACK >= w.rect.width()
                    && seen.height() >= 0.5 * w.rect.height();
                let whole = (tall || seen.expand(SLACK).contains_rect(w.rect))
                    && screen.expand(SLACK).contains_rect(w.rect);
                let what = format!("{} {:.0?}", name(w), w.rect);
                let e = self.controls.entry(w.id).or_insert((what, false));
                e.1 |= whole;
                // the frame of a dialog or list lies behind everything in it
                let frame = |r: Rect| r.width() > 200.0 && r.height() > 100.0;
                for o in &live[n + 1..] {
                    if frame(w.rect) || frame(o.rect) {
                        continue;
                    }
                    let both = w.interact_rect.intersect(o.interact_rect);
                    let inside = w.rect.expand(SLACK).contains_rect(o.rect)
                        || o.rect.expand(SLACK).contains_rect(w.rect);
                    if both.width() > 4.0 && both.height() > 4.0 && !inside {
                        self.overlaps.insert(format!(
                            "{} {:.0?} and {} {:.0?}",
                            name(w),
                            w.rect,
                            name(o),
                            o.rect
                        ));
                    }
                }
            }
        }
    }

    /// Draws the window, turns the wheel down at each of `places` (parts of the
    /// window size) and returns what stayed hidden.
    pub fn run(mut self, places: &[(f32, f32)], ui: &mut dyn FnMut(&egui::Context)) -> Vec<String> {
        // let fonts, sizes and fade-ins settle
        for _ in 0..6 {
            self.frame(vec![], false, ui);
        }
        self.frame(vec![], true, ui);
        for (x, y) in places {
            // the row of designs shows only a few buttons at once: small steps
            let step = if *y < 0.2 { 25.0 } else { 70.0 };
            let at = Pos2::new(self.size.x * x, self.size.y * y);
            for _ in 0..40 {
                let wheel = Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -step),
                    modifiers: Modifiers::NONE,
                };
                self.frame(vec![Event::PointerMoved(at), wheel], true, ui);
                self.frame(vec![], true, ui);
            }
            self.frame(vec![Event::PointerGone], true, ui);
        }
        let mut out: Vec<String> = Vec::new();
        for (t, whole) in &self.texts {
            if !whole {
                out.push(format!("text cut off: {t:?}"));
            }
        }
        for (name, whole) in self.controls.values() {
            if !whole {
                out.push(format!("control cut off: {name}"));
            }
        }
        out.extend(self.overlaps.iter().map(|o| format!("overlap: {o}")));
        out.sort();
        out.dedup();
        out
    }
}

/// Window sizes from the smallest allowed to a large screen, in egui points.
pub fn sizes(min: Vec2) -> Vec<Vec2> {
    let mut v = Vec::new();
    for w in [
        min.x, 640.0, 700.0, 765.0, 859.0, 861.0, 958.0, 1100.0, 1280.0, 1920.0,
    ] {
        for h in [min.y, 480.0, 540.0, 589.0, 650.0, 700.0, 780.0, 1040.0] {
            if w >= min.x && h >= min.y {
                v.push(Vec2::new(w, h));
            }
        }
    }
    v.dedup();
    v
}

/// Every height, but only a narrow and a wide window: for windows of fixed width.
pub fn heights(min: Vec2) -> Vec<Vec2> {
    let mut v = sizes(min);
    v.retain(|s| s.x == min.x || s.x == 1280.0);
    v
}

/// Runs `one` for every size and scale on several threads and reports each problem
/// with the sizes at which it occurs.
pub fn report(name: &str, sizes: Vec<Vec2>, one: impl Fn(Vec2, f32) -> Vec<String> + Sync) {
    let jobs: Vec<(Vec2, f32)> = sizes
        .into_iter()
        .enumerate()
        // every size at 100 %, and the usual Windows scales in turn
        .flat_map(|(i, s)| [(s, 1.0), (s, [1.25, 1.5, 1.75, 2.0][i % 4])])
        .collect();
    let found = std::sync::Mutex::new(BTreeMap::<String, Vec<String>>::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((size, scale)) = jobs.get(n).copied() else {
                    break;
                };
                for p in one(size, scale) {
                    if let Ok(mut f) = found.lock() {
                        f.entry(p)
                            .or_default()
                            .push(format!("{}x{}@{scale}", size.x, size.y));
                    }
                }
            });
        }
    });
    let found = found.into_inner().unwrap_or_default();
    let text: Vec<String> = found
        .iter()
        .map(|(p, at)| format!("{p}  [{} times, e.g. {}]", at.len(), at[0]))
        .collect();
    assert!(found.is_empty(), "{name}:\n{}", text.join("\n"));
}

/// Draws a window into a picture without a screen, after `wheel` steps of the mouse
/// wheel at `at`. For looking at a layout; see the ignored `pictures` tests.
pub fn picture(
    ctx: &egui::Context,
    size: Vec2,
    scale: f32,
    at: Pos2,
    wheel: usize,
    ui: &mut dyn FnMut(&egui::Context),
) -> image::RgbaImage {
    let (w, h) = ((size.x * scale) as usize, (size.y * scale) as usize);
    let mut textures: HashMap<egui::TextureId, egui::ColorImage> = HashMap::new();
    let mut last = None;
    for n in 0..12 + wheel {
        let mut events = vec![Event::PointerMoved(at)];
        if n >= 8 && n < 8 + wheel {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(0.0, -70.0),
                modifiers: Modifiers::NONE,
            });
        }
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(n as f64 * 0.1),
            events,
            focused: true,
            ..Default::default()
        };
        if let Some(v) = input.viewports.get_mut(&ViewportId::ROOT) {
            v.native_pixels_per_point = Some(scale);
        }
        let out = ctx.run(input, |ctx| ui(ctx));
        for (id, d) in &out.textures_delta.set {
            let new = match &d.image {
                egui::ImageData::Color(c) => (**c).clone(),
                egui::ImageData::Font(f) => egui::ColorImage {
                    size: f.size,
                    pixels: f.srgba_pixels(None).collect(),
                },
            };
            match d.pos {
                None => {
                    textures.insert(*id, new);
                }
                Some([x, y]) => {
                    if let Some(t) = textures.get_mut(id) {
                        for row in 0..new.size[1] {
                            let to = (y + row) * t.size[0] + x;
                            let from = row * new.size[0];
                            t.pixels[to..to + new.size[0]]
                                .copy_from_slice(&new.pixels[from..from + new.size[0]]);
                        }
                    }
                }
            }
        }
        last = Some(out);
        // thumbnails are loaded in the background
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    let mut px = vec![[0.0_f32; 3]; w * h];
    let out = last.unwrap_or_default();
    for p in ctx.tessellate(out.shapes, scale) {
        let egui::epaint::Primitive::Mesh(m) = &p.primitive else {
            continue;
        };
        let Some(tex) = textures.get(&m.texture_id) else {
            continue;
        };
        let clip = p.clip_rect;
        let (cx0, cx1) = (
            (clip.left() * scale).round(),
            (clip.right() * scale).round(),
        );
        let (cy0, cy1) = (
            (clip.top() * scale).round(),
            (clip.bottom() * scale).round(),
        );
        for t in m.indices.as_chunks::<3>().0 {
            let v = [0, 1, 2].map(|i| m.vertices[t[i] as usize]);
            let q = v.map(|v| v.pos * scale);
            let area = (q[1] - q[0]).x * (q[2] - q[0]).y - (q[1] - q[0]).y * (q[2] - q[0]).x;
            if area.abs() < 1e-6 {
                continue;
            }
            let min = q[0].min(q[1]).min(q[2]);
            let max = q[0].max(q[1]).max(q[2]);
            let x0 = min.x.floor().max(cx0).max(0.0) as usize;
            let x1 = max.x.ceil().min(cx1).min(w as f32).max(0.0) as usize;
            let y0 = min.y.floor().max(cy0).max(0.0) as usize;
            let y1 = max.y.ceil().min(cy1).min(h as f32).max(0.0) as usize;
            for y in y0..y1 {
                for x in x0..x1 {
                    let c = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let e =
                        |a: Pos2, b: Pos2| ((b - a).x * (c - a).y - (b - a).y * (c - a).x) / area;
                    let k = [e(q[1], q[2]), e(q[2], q[0]), e(q[0], q[1])];
                    // an edge belongs to one of the two triangles beside it
                    if k.iter().any(|k| *k < 0.0) {
                        continue;
                    }
                    let (mut uv, mut col) = (Vec2::ZERO, [0.0_f32; 4]);
                    for i in 0..3 {
                        uv += v[i].uv.to_vec2() * k[i];
                        for (c, b) in col.iter_mut().zip(v[i].color.to_array()) {
                            *c += f32::from(b) / 255.0 * k[i];
                        }
                    }
                    let tx = (uv.x * tex.size[0] as f32) as usize;
                    let ty = (uv.y * tex.size[1] as f32) as usize;
                    let texel =
                        tex.pixels[ty.min(tex.size[1] - 1) * tex.size[0] + tx.min(tex.size[0] - 1)];
                    let s: Vec<f32> = texel
                        .to_array()
                        .iter()
                        .zip(col)
                        .map(|(t, c)| f32::from(*t) / 255.0 * c)
                        .collect();
                    for (d, s3) in px[y * w + x].iter_mut().zip(&s) {
                        *d = s3 + *d * (1.0 - s[3]);
                    }
                }
            }
        }
    }
    image::RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let p =
            px[y as usize * w + x as usize].map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8);
        image::Rgba([p[0], p[1], p[2], 255])
    })
}

/// Folder for the pictures of the ignored `pictures` tests.
pub fn picture_dir() -> std::path::PathBuf {
    let dir = std::env::var_os("LAYOUT_PICTURES").map_or_else(
        || std::env::temp_dir().join("screencraft-pictures"),
        Into::into,
    );
    let _ = std::fs::create_dir_all(&dir);
    dir
}
