//! Times the point-by-point window map over the whole desktop and lists what it found.
fn main() {
    let mons = sc_platform::monitors();
    let x0 = mons.iter().map(|m| m.rect.x).min().unwrap_or(0);
    let y0 = mons.iter().map(|m| m.rect.y).min().unwrap_or(0);
    let x1 = mons.iter().map(|m| m.rect.right()).max().unwrap_or(1);
    let y1 = mons.iter().map(|m| m.rect.bottom()).max().unwrap_or(1);
    let desk = sc_core::geometry::Rect::new(x0, y0, (x1 - x0) as u32, (y1 - y0) as u32);
    let t = std::time::Instant::now();
    let m = sc_platform::windows_list::window_map(desk);
    println!(
        "{:?} for {:?}, {} windows",
        t.elapsed(),
        desk,
        m.windows.len()
    );
    if let Some((x, y)) = std::env::args().nth(1).and_then(|s| {
        let (a, b) = s.split_once(',')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    }) {
        println!("at {x},{y}: {:?}", m.at(x, y));
    }
}
