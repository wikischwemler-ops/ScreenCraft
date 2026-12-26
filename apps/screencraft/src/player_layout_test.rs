//! The player in many window sizes: everything must be reachable.
use super::*;

fn window() -> PlayerWindow {
    let info = Info {
        width: 1920,
        height: 1080,
        duration: 754.0,
        fps: 30.0,
        has_audio: true,
    };
    PlayerWindow {
        path: std::env::temp_dir().join("SC_2026-12-18_16-18-02.mp4"),
        id: egui::ViewportId::ROOT,
        player: None,
        end: info.duration,
        info,
        tex: None,
        start: 0.0,
        original: false,
        normalize: false,
        job: None,
        message: None,
        last_saved: None,
        grab: None,
        focus: false,
        autoplay: false,
        subs: Vec::new(),
        subs_open: false,
        sub_sel: None,
    }
}

fn audit(name: &str, prepare: impl Fn(&mut PlayerWindow) + Sync) {
    crate::layout_audit::report(
        name,
        crate::layout_audit::sizes(Vec2::new(560.0, 360.0)),
        |size, scale| {
            let ctx = egui::Context::default();
            theme::install(&ctx);
            let mut w = window();
            prepare(&mut w);
            // over the list of subtitles
            let places = [((size.x - 200.0) / size.x, 0.35)];
            crate::layout_audit::Audit::new(ctx, size, scale).run(&places, &mut |ctx| {
                w.layout(ctx, &mut PlayerResult::default());
            })
        },
    );
}

#[test]
fn player() {
    audit("player", |_| {});
}

#[test]
fn player_with_a_selected_part() {
    audit("player, part", |w| {
        w.start = 10.0;
        w.end = 700.0;
    });
}

#[test]
fn player_after_saving() {
    audit("player, saved", |w| {
        w.message = Some(("Saved as SC_2026-12-18_16-20-02.mp4".into(), false));
        w.last_saved = Some(w.path.clone());
    });
}

#[test]
fn player_with_subtitles() {
    audit("player, subtitles", |w| {
        w.subs = (0..5)
            .map(|i| Cue::new(f64::from(i) * 5.0, f64::from(i) * 5.0 + 2.0, "Text"))
            .collect();
        w.subs_open = true;
        w.sub_sel = Some(1);
    });
}

#[test]
#[ignore = "writes pictures to look at"]
fn pictures() {
    for (name, w, h, subs) in [
        ("player", 1100.0, 640.0, false),
        ("player-small", 560.0, 420.0, false),
        ("player-subs", 900.0, 600.0, true),
    ] {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut p = window();
        p.start = 10.0;
        if subs {
            p.subs = vec![Cue::new(5.0, 7.0, "Text"), Cue::new(9.0, 12.0, "More text")];
            p.subs_open = true;
            p.sub_sel = Some(0);
        } else {
            p.message = Some(("Saved as SC_2026-12-18_16-20-02.mp4".into(), false));
            p.last_saved = Some(p.path.clone());
        }
        let size = Vec2::new(w, h);
        let img = crate::layout_audit::picture(&ctx, size, 1.5, Pos2::ZERO, 0, &mut |ctx| {
            p.layout(ctx, &mut PlayerResult::default());
        });
        img.save(crate::layout_audit::picture_dir().join(format!("{name}.png")))
            .unwrap();
    }
}
