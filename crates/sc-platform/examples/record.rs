//! Records a region of the screen for a few seconds: `record OUT.mp4 X Y W H SECONDS`.
use sc_core::geometry::Rect;
use sc_platform::video::{RecordOptions, Recorder};

fn main() -> anyhow::Result<()> {
    sc_platform::enable_dpi_awareness();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: i64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let rect = Rect::new(
        n(1, 0) as i32,
        n(2, 0) as i32,
        n(3, 641) as u32,
        n(4, 481) as u32,
    );
    let q = sc_core::video::Quality::Normal;
    let rec = Recorder::start(RecordOptions {
        rect,
        fps: q.fps(),
        bitrate: q.bitrate(rect.w, rect.h),
        with_cursor: true,
        system_sound: std::env::var("SYS").ok().map(|_| 1.0),
        microphone: std::env::var("MIC").ok(),
        path: a.first().cloned().unwrap_or("record.mp4".into()).into(),
    })?;
    std::thread::sleep(std::time::Duration::from_secs_f64(n(5, 3) as f64 / 2.0));
    rec.pause();
    std::thread::sleep(std::time::Duration::from_millis(700));
    rec.resume();
    std::thread::sleep(std::time::Duration::from_secs_f64(n(5, 3) as f64 / 2.0));
    println!("elapsed {:?}", rec.elapsed());
    println!("{}", rec.stop()?.display());
    Ok(())
}
