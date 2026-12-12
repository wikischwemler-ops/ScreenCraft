//! Checks the player functions: `player IN.mp4 OUTDIR`.
use sc_platform::video::player::{self, Player, Progress};
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let src = PathBuf::from(&a[1]);
    let out = PathBuf::from(&a[2]);
    let p = Player::open(&src)?;
    let i = p.info();
    println!("info {i:?}");
    p.play();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let mut n = 0;
    while p.take_frame().is_some() {
        n += 1;
    }
    println!(
        "playing 1.5 s: pos {:.2}, last frames taken {n}, err {:?}",
        p.position(),
        p.error()
    );
    drop(p);
    let f = player::frame_at(&src, 2.0)?;
    println!("frame_at 2.0: {} {}x{}", f.time, f.width, f.height);
    image::RgbaImage::from_raw(f.width, f.height, f.rgba)
        .unwrap()
        .save(out.join("pl_frame.png"))?;
    let pr = Progress::default();
    let cues = vec![
        sc_platform::video::player::Cue::new(1.0, 2.5, "Subtitle test"),
        sc_platform::video::player::Cue {
            x: 0.3,
            y: 0.12,
            scale: 1.8,
            ..sc_platform::video::player::Cue::new(1.0, 2.5, "Top left, big")
        },
    ];
    let t0 = std::time::Instant::now();
    player::save_mp4(
        &src,
        &out.join("pl_cut.mp4"),
        0.0,
        i.duration,
        true,
        &cues,
        &pr,
    )?;
    println!("mp4 whole video in {:.1} s", t0.elapsed().as_secs_f64());
    println!("mp4 ok");
    player::save_gif(&src, &out.join("pl_cut.gif"), 1.0, 3.0, 10, 800, &cues, &pr)?;
    println!("gif ok");
    Ok(())
}
