//! The editor in many window sizes: everything must be reachable.
use super::*;

/// The tool rail on the left and the designs in the bar above the picture.
fn rail(size: Vec2) -> Vec<(f32, f32)> {
    // the bar is shorter in narrow windows
    let designs = if size.x < 860.0 { 505.0 } else { 560.0 };
    vec![(30.0 / size.x, 0.6), (designs / size.x, 86.0 / size.y)]
}

fn audit(
    name: &str,
    front: bool,
    places: impl Fn(Vec2) -> Vec<(f32, f32)> + Sync,
    prepare: impl Fn(&mut Editor) + Sync,
) {
    let min = Vec2::new(700.0, 480.0);
    let list = if front {
        crate::layout_audit::heights(min)
    } else {
        crate::layout_audit::sizes(min)
    };
    crate::layout_audit::report(name, list, |size, scale| {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let (tx, _rx) = channel();
        let base = image::RgbaImage::from_pixel(900, 600, image::Rgba([240, 244, 250, 255]));
        let path = PathBuf::from("SC_2026-12-18_16-18-02.png");
        let mut ed = Editor::new(&ctx, path, Project::new(base), tx);
        prepare(&mut ed);
        let mut audit = crate::layout_audit::Audit::new(ctx, size, scale);
        if front {
            audit = audit.only_front();
        }
        audit.run(&places(size), &mut |ctx| {
            ed.ui(ctx);
        })
    });
}

#[test]
fn every_tool() {
    for (tool, label, _) in TOOLS {
        audit(label, false, rail, move |ed| ed.tool = tool);
    }
}

#[test]
fn options_of_every_tool() {
    for (tool, label, _) in TOOLS {
        // the options window lies at the right edge of the canvas
        audit(
            &format!("options of {label}"),
            true,
            |size| vec![((size.x - 120.0) / size.x, 0.5)],
            move |ed| {
                ed.tool = tool;
                ed.options_open = true;
            },
        );
    }
}

#[test]
fn unsaved_changes_question() {
    audit(
        "unsaved changes",
        true,
        |_| vec![],
        |ed| {
            ed.dirty = true;
            ed.confirm_close = true;
        },
    );
}

#[test]
#[ignore = "writes pictures to look at"]
fn pictures() {
    for (name, w, h) in [
        ("editor-small", 700.0, 480.0),
        ("editor-step", 700.0, 480.0),
        ("editor", 1280.0, 700.0),
    ] {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let (tx, _rx) = channel();
        let base = image::RgbaImage::from_pixel(900, 600, image::Rgba([240, 244, 250, 255]));
        let path = PathBuf::from("SC_2026-12-18_16-18-02.png");
        let mut ed = Editor::new(&ctx, path, Project::new(base), tx);
        ed.tool = if name == "editor-step" {
            Tool::Step
        } else {
            Tool::Arrow
        };
        let size = Vec2::new(w, h);
        let img = crate::layout_audit::picture(&ctx, size, 1.5, Pos2::ZERO, 0, &mut |ctx| {
            ed.ui(ctx);
        });
        img.save(crate::layout_audit::picture_dir().join(format!("{name}.png")))
            .unwrap();
    }
}
