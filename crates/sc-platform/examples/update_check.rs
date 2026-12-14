//! Manual check of the update path against the real GitHub release:
//! `cargo run -p sc-platform --example update_check -- 0.6.0`
//! (pretends to be the given version, downloads and verifies, installs nothing).

fn main() -> anyhow::Result<()> {
    use sc_core::update;
    let current = std::env::args()
        .nth(1)
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    let t = std::time::Instant::now();
    let body = sc_platform::http::get(update::LATEST_RELEASE_URL, "application/vnd.github+json")?;
    println!("api: {} bytes in {:?}", body.len(), t.elapsed());
    match update::newer_release(&String::from_utf8_lossy(&body), &current)? {
        None => println!("{current}: up to date"),
        Some(r) => {
            println!("{current}: newer {} -> {}", r.version, r.installer_name);
            let sums = sc_platform::http::get(&r.sums_url, "application/octet-stream")?;
            let want = update::expected_hash(&String::from_utf8_lossy(&sums), &r.installer_name)
                .ok_or_else(|| anyhow::anyhow!("not in sums"))?;
            let t = std::time::Instant::now();
            let data = sc_platform::http::get(&r.installer_url, "application/octet-stream")?;
            let got = update::sha256_hex(&data);
            println!("installer: {} bytes in {:?}", data.len(), t.elapsed());
            println!("sha256 match: {}", got == want);
        }
    }
    Ok(())
}
