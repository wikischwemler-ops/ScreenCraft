//! Manual check of the update path against the real GitHub release:
//! `cargo run -p sc-platform --example update_check -- 0.6.0`
//! (pretends to be the given version, downloads and verifies, installs nothing).

fn main() -> anyhow::Result<()> {
    use sc_core::update;
    let current = std::env::args()
        .nth(1)
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    let t = std::time::Instant::now();
    let location = sc_platform::http::redirect_target(update::LATEST_RELEASE_URL)?;
    println!("latest: {location} in {:?}", t.elapsed());
    match update::newer_release(&location, &current)? {
        None => println!("{current}: up to date"),
        Some(r) => {
            println!("{current}: newer {}", r.version);
            let sums = sc_platform::http::get(&r.sums_url(), "application/octet-stream")?;
            let (name, want) = update::installer_in_sums(&String::from_utf8_lossy(&sums))
                .ok_or_else(|| anyhow::anyhow!("no installer in sums"))?;
            let t = std::time::Instant::now();
            let url = update::asset_url(&r.tag, &name);
            let data = sc_platform::http::get(&url, "application/octet-stream")?;
            println!("{name}: {} bytes in {:?}", data.len(), t.elapsed());
            println!("sha256 match: {}", update::sha256_hex(&data) == want);
        }
    }
    Ok(())
}
