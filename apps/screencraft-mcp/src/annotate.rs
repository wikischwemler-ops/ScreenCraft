//! Turns the simple objects an AI describes into annotations of ScreenCraft.
use sc_core::document::{Color, Project, Pt, Shape, Style};
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, String>;

pub fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "type": {
                "type": "string",
                "enum": ["arrow", "line", "rectangle", "ellipse", "text", "step", "highlight", "pixelate", "blur", "spotlight", "magnify", "callout", "freehand", "marker"],
                "description": "pixelate and blur hide the area; spotlight darkens everything else; step is a numbered circle; magnify enlarges what is below it; callout is a speech bubble."
            },
            "x1": {"type": "number", "description": "Start of an arrow (the head is at x2, y2) or line, corner of an area, top left of a text, centre of a step."},
            "y1": {"type": "number"},
            "x2": {"type": "number", "description": "End, or the opposite corner. Not for text and step."},
            "y2": {"type": "number"},
            "points": {"type": "array", "items": {"type": "array", "items": {"type": "number"}}, "description": "Only freehand and marker: [[x, y], …]."},
            "text": {"type": "string", "description": "Only text and callout."},
            "size": {"type": "number", "description": "Height of the text in pixels. Default: fits the image."},
            "tail_x": {"type": "number", "description": "Only callout: where the bubble points to."},
            "tail_y": {"type": "number"},
            "number": {"type": "integer", "description": "Only step. Default: the next one."},
            "color": {"type": "string", "description": "#rrggbb. Default red, yellow for highlight and marker."},
            "fill": {"type": "string", "description": "#rrggbb inside rectangle and ellipse, or behind a text. Default none; a text then stands in white or black on a box in its colour."},
            "width": {"type": "number", "description": "Line width in pixels, 1 to 100. Default: fits the image."}
        },
        "required": ["type"]
    })
}

fn color(v: &Value) -> Result<Option<Color>> {
    let Some(s) = v.as_str() else { return Ok(None) };
    let hex = s.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii());
    let part = |i: usize| hex.and_then(|h| u8::from_str_radix(&h[i..i + 2], 16).ok());
    match (part(0), part(2), part(4)) {
        (Some(r), Some(g), Some(b)) => Ok(Some(Color::rgb(r, g, b))),
        _ => Err(format!("{s:?} is not a colour like #dc2626")),
    }
}

pub fn add(p: &mut Project, v: &Value) -> Result<u64> {
    let props = schema();
    for k in v.as_object().ok_or("must be an object")?.keys() {
        if props["properties"][k].is_null() {
            return Err(format!("unknown field {k:?}"));
        }
    }
    let (w, h) = (p.width() as f32, p.height() as f32);
    let longer = w.max(h);
    let num = |k: &str| v[k].as_f64().map(|n| n as f32).filter(|n| n.is_finite());
    let need = |k: &str| num(k).ok_or(format!("{k} is missing"));
    // Places may lie a little outside, but not where nobody would see the object.
    let inside = |q: Pt| {
        if (-w..=2.0 * w).contains(&q.x) && (-h..=2.0 * h).contains(&q.y) {
            Ok(q)
        } else {
            Err(format!(
                "{}, {} is far outside of the image ({w} x {h})",
                q.x, q.y
            ))
        }
    };
    let first = || inside(Pt::new(need("x1")?, need("y1")?));
    let second = || inside(Pt::new(need("x2")?, need("y2")?));
    let corners = || -> Result<(Pt, Pt)> {
        let (a, b) = (first()?, second()?);
        if a.x == b.x || a.y == b.y {
            return Err("the area is empty".into());
        }
        Ok((
            Pt::new(a.x.min(b.x), a.y.min(b.y)),
            Pt::new(a.x.max(b.x), a.y.max(b.y)),
        ))
    };
    let points = || -> Result<Vec<Pt>> {
        let list: Option<Vec<Pt>> = v["points"].as_array().and_then(|l| {
            l.iter()
                .map(|q| Some(Pt::new(q[0].as_f64()? as f32, q[1].as_f64()? as f32)))
                .collect()
        });
        let list = list
            .filter(|l| l.len() > 1)
            .ok_or("points needs at least two [x, y]")?;
        list.into_iter().map(inside).collect()
    };
    let text = || {
        let t = v["text"].as_str().unwrap_or_default().trim_end();
        if t.is_empty() {
            Err("text is missing".to_string())
        } else {
            Ok(t.to_string())
        }
    };
    let kind = v["type"].as_str().unwrap_or_default();
    let size = num("size")
        .unwrap_or((longer / 60.0).max(16.0))
        .clamp(6.0, 1000.0);
    let fill = color(&v["fill"])?;
    let shape = match kind {
        "arrow" | "line" => {
            let (from, to) = (first()?, second()?);
            if from == to {
                return Err("start and end are the same".into());
            }
            if kind == "arrow" {
                Shape::Arrow { from, to }
            } else {
                Shape::Line { from, to }
            }
        }
        "text" => Shape::Text {
            pos: first()?,
            text: text()?,
            size,
            background: true,
        },
        "step" => Shape::Step {
            center: first()?,
            number: match v["number"].as_u64() {
                Some(n) => u32::try_from(n).map_err(|_| "number is too large")?,
                None => p.annotations.next_step_number(),
            },
        },
        "freehand" => Shape::Freehand { points: points()? },
        "marker" => Shape::Marker { points: points()? },
        _ => {
            let (a, b) = corners()?;
            match kind {
                "rectangle" => Shape::Rect { a, b },
                "ellipse" => Shape::Ellipse { a, b },
                "highlight" => Shape::Highlight { a, b },
                "pixelate" => Shape::Blur { a, b },
                "blur" => Shape::SoftBlur { a, b },
                "spotlight" => Shape::Spotlight { a, b, round: false },
                "magnify" => Shape::Magnify { a, b, zoom: 2.0 },
                "callout" => Shape::Callout {
                    a,
                    b,
                    tail: inside(Pt::new(need("tail_x")?, need("tail_y")?))?,
                    text: text()?,
                    size,
                },
                _ => return Err(format!("unknown type {kind:?}")),
            }
        }
    };
    let default = if matches!(kind, "highlight" | "marker") {
        Color::YELLOW
    } else {
        Color::RED
    };
    let width = num("width")
        .unwrap_or((longer / 400.0).clamp(3.0, 12.0) * if kind == "marker" { 4.0 } else { 1.0 });
    let style = Style {
        fill,
        ..Default::default()
    };
    Ok(p.annotations.add_styled(
        shape,
        color(&v["color"])?.unwrap_or(default),
        width.clamp(1.0, 100.0),
        style,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use sc_core::render::render;

    fn blank() -> Project {
        Project::new(RgbaImage::from_pixel(400, 300, Rgba([255; 4])))
    }

    #[test]
    fn every_type_draws_something() {
        let base = RgbaImage::from_fn(400, 300, |x, y| {
            if (x / 7 + y / 7) % 2 == 0 {
                Rgba([255; 4])
            } else {
                Rgba([90, 120, 160, 255])
            }
        });
        let types = schema()["properties"]["type"]["enum"]
            .as_array()
            .unwrap()
            .clone();
        for t in types {
            let mut p = Project::new(base.clone());
            let mut v = json!({"type": t, "x1": 60, "y1": 50, "x2": 260, "y2": 200, "text": "Hello", "tail_x": 300, "tail_y": 280, "points": [[20, 20], [200, 150]]});
            add(&mut p, &v).unwrap();
            assert!(render(&p) != base, "{t} is invisible");
            v["colour"] = json!("#ff0000");
            assert!(add(&mut p, &v).is_err());
        }
    }

    #[test]
    fn steps_count_and_colours_apply() {
        let mut p = blank();
        for x in [50, 150] {
            add(
                &mut p,
                &json!({"type": "step", "x1": x, "y1": 50, "color": "#0000ff"}),
            )
            .unwrap();
        }
        let numbers: Vec<_> = p
            .annotations
            .items
            .iter()
            .map(|i| match i.shape {
                Shape::Step { number, .. } => number,
                _ => 0,
            })
            .collect();
        assert_eq!(numbers, [1, 2]);
        add(&mut p, &json!({"type": "rectangle", "x1": 300, "y1": 200, "x2": 200, "y2": 100, "fill": "#00ff00"})).unwrap();
        assert_eq!(render(&p).get_pixel(250, 150).0, [0, 255, 0, 255]);
    }

    #[test]
    fn wrong_objects_are_refused() {
        for v in [
            json!({"type": "arrow", "x1": 1, "y1": 1, "x2": 5}),
            json!({"type": "arrow", "x1": 1, "y1": 1, "x2": 1, "y2": 1}),
            json!({"type": "rectangle", "x1": 1, "y1": 1, "x2": 1, "y2": 9}),
            json!({"type": "text", "x1": 1, "y1": 1}),
            json!({"type": "step", "x1": 9000, "y1": 1}),
            json!({"type": "step", "x1": 9, "y1": 1, "color": "red"}),
            json!({"type": "step", "x1": 9, "y1": 1, "color": "#äöü"}),
            json!({"type": "marker", "points": [[1, 2]]}),
            json!({"type": "star", "x1": 1, "y1": 1, "x2": 9, "y2": 9}),
            json!("arrow"),
        ] {
            assert!(add(&mut blank(), &v).is_err(), "{v}");
        }
    }
}
