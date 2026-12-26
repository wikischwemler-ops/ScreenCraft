//! Talks to the server like an AI client: as a separate program, one JSON message per line.

use image::{Rgba, RgbaImage};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Client(Child, ChildStdin, BufReader<ChildStdout>);

impl Client {
    /// With a library of its own, so the test never touches the user's.
    fn new(config: &Path) -> Client {
        let mut c = Command::new(env!("CARGO_BIN_EXE_screencraft-mcp"))
            .env("SCREENCRAFT_CONFIG", config)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (i, o) = (c.stdin.take().unwrap(), c.stdout.take().unwrap());
        Client(c, i, BufReader::new(o))
    }
    fn ask(&mut self, method: &str, params: Value) -> Value {
        let m = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        writeln!(self.1, "{m}").unwrap();
        let mut s = String::new();
        self.2.read_line(&mut s).unwrap();
        serde_json::from_str::<Value>(&s).unwrap()["result"].take()
    }
    /// The values; `picture` is true if an image came with them.
    fn call(&mut self, tool: &str, args: Value) -> Result<Value, String> {
        let r = self.ask("tools/call", json!({"name": tool, "arguments": args}));
        if r["isError"] == true {
            return Err(r["content"][0]["text"].as_str().unwrap().into());
        }
        let mut v = r["structuredContent"].clone();
        v["picture"] = r["content"][1]["data"].is_string().into();
        Ok(v)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

/// A client with an empty library in a folder of its own.
fn setup(name: &str) -> (Client, PathBuf) {
    let dir = std::env::temp_dir().join(format!("screencraft-mcp-{}-{name}", std::process::id()));
    let images = dir.join("library").join("Images");
    std::fs::create_dir_all(&images).unwrap();
    let config = dir.join("config.toml");
    let folder = dir.join("library");
    std::fs::write(
        &config,
        format!("capture_folder = '{}'\n", folder.display()),
    )
    .unwrap();
    (Client::new(&config), dir)
}

fn pixel(path: &Path, x: u32, y: u32) -> [u8; 4] {
    image::open(path).unwrap().to_rgba8().get_pixel(x, y).0
}

#[test]
fn library_and_annotations() {
    let (mut c, dir) = setup("library");
    let images = dir.join("library").join("Images");
    let white = RgbaImage::from_pixel(400, 300, Rgba([255; 4]));
    let shot = images.join("shot.png");
    white.save(&shot).unwrap();
    let foreign = dir.join("foreign.png");
    white.save(&foreign).unwrap();

    let hello = c.ask("initialize", json!({"protocolVersion": "2025-06-18"}));
    assert_eq!(hello["protocolVersion"], "2025-06-18");
    assert_eq!(
        c.ask("tools/list", json!({}))["tools"]
            .as_array()
            .unwrap()
            .len(),
        9
    );

    let r = c.call("list_captures", json!({"kind": "images"})).unwrap();
    assert_eq!(
        (&r["total"], &r["captures"][0]["path"]),
        (&json!(1), &json!(shot)),
        "{r}"
    );
    assert_eq!(
        c.call("list_captures", json!({"kind": "videos"})).unwrap()["total"],
        0
    );

    // A filled box is in the file, can be listed, and goes away again.
    let fill =
        json!({"type": "rectangle", "x1": 100, "y1": 100, "x2": 200, "y2": 200, "fill": "#0000ff"});
    let r = c
        .call(
            "annotate",
            json!({"path": shot, "add": [fill, {"type": "step", "x1": 300, "y1": 50}]}),
        )
        .unwrap();
    assert_eq!((&r["path"], &r["picture"]), (&json!(shot), &json!(true)));
    assert_eq!(pixel(&shot, 150, 150), [0, 0, 255, 255]);
    let r = c
        .call("view_image", json!({"path": shot, "max_size": 100}))
        .unwrap();
    assert_eq!(
        (&r["width"], &r["shown_scale"]),
        (&json!(400), &json!(0.25))
    );
    let ids: Vec<_> = r["annotations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].clone())
        .collect();
    assert_eq!(ids.len(), 2);
    c.call("annotate", json!({"path": shot, "remove": [ids[0]]}))
        .unwrap();
    assert_eq!(pixel(&shot, 150, 150), [255; 4]);
    c.call("annotate", json!({"path": shot, "remove_all": true}))
        .unwrap();
    assert_eq!(image::open(&shot).unwrap().to_rgba8(), white);

    // A wrong object changes nothing.
    let bad = json!({"path": shot, "add": [fill, {"type": "arrow", "x1": 1}]});
    assert!(c.call("annotate", bad).unwrap_err().contains("object 2"));
    assert_eq!(image::open(&shot).unwrap().to_rgba8(), white);

    // Copies and images from elsewhere become new captures.
    let r = c.call("annotate", json!({"path": shot, "copy": true, "crop": {"x": 0, "y": 0, "width": 50, "height": 40}})).unwrap();
    assert_eq!((&r["width"], &r["height"]), (&json!(50), &json!(40)));
    let r = c
        .call("annotate", json!({"path": foreign, "add": [fill]}))
        .unwrap();
    assert_ne!(r["path"], json!(foreign));
    assert_eq!(image::open(&foreign).unwrap().to_rgba8(), white);
    assert_eq!(c.call("list_captures", json!({})).unwrap()["total"], 3);

    let jpg = dir.join("out.jpg");
    c.call("convert_image", json!({"path": shot, "to": jpg}))
        .unwrap();
    assert!(c
        .call("convert_image", json!({"path": shot, "to": jpg}))
        .unwrap_err()
        .contains("exists"));
    assert_eq!(
        c.call("read_qr", json!({"path": shot})).unwrap()["codes"],
        json!([])
    );

    let r = c
        .call("rename_capture", json!({"path": shot, "name": "new"}))
        .unwrap();
    assert_eq!(r["path"], json!(images.join("new.png")));
    for (tool, args) in [
        (
            "rename_capture",
            json!({"path": images.join("new.png"), "name": "x.txt"}),
        ),
        (
            "rename_capture",
            json!({"path": images.join("new.png"), "name": "../x"}),
        ),
        ("rename_capture", json!({"path": foreign, "name": "x"})),
        ("delete_capture", json!({"path": foreign})),
        ("delete_capture", json!({"path": dir.join("config.toml")})),
        ("view_image", json!({"path": dir.join("config.toml")})),
        (
            "view_image",
            json!({"path": images.join("new.png"), "area": {"x": 900, "y": 0, "width": 5, "height": 5}}),
        ),
        ("capture", json!({"monitor": "all", "window": "x"})),
    ] {
        assert!(c.call(tool, args.clone()).is_err(), "{tool} {args}");
    }
    assert!(foreign.exists());
    drop(c);
    let _ = std::fs::remove_dir_all(dir);
}

/// Needs a desktop, which the build machines have.
#[test]
fn captures_the_screen() {
    let (mut c, dir) = setup("capture");
    let r = c.call("list_screens", json!({})).unwrap();
    let screen = &r["monitors"][0]["area"];
    let r = c
        .call(
            "capture",
            json!({"monitor": "1", "save": true, "cursor": true}),
        )
        .unwrap();
    assert_eq!(
        (&r["width"], &r["height"], &r["picture"]),
        (&screen["width"], &screen["height"], &json!(true))
    );
    let path = r["path"].clone();
    assert!(Path::new(path.as_str().unwrap()).starts_with(dir.join("library")));
    let (x, y) = (screen["x"].as_i64().unwrap(), screen["y"].as_i64().unwrap());
    let r = c
        .call(
            "capture",
            json!({"area": {"x": x + 10, "y": y + 10, "width": 80, "height": 60}}),
        )
        .unwrap();
    assert_eq!(
        (&r["width"], &r["height"], &r["path"]),
        (&json!(80), &json!(60), &Value::Null)
    );
    assert!(c.call("capture", json!({"monitor": "99"})).is_err());
    assert!(c
        .call(
            "capture",
            json!({"window": "no window has this title 4711"})
        )
        .is_err());
    c.call("delete_capture", json!({"path": path})).unwrap();
    assert_eq!(c.call("list_captures", json!({})).unwrap()["total"], 0);
    drop(c);
    let _ = std::fs::remove_dir_all(dir);
}
