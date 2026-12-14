//! "Check for updates": what is needed to read a GitHub release, without network.
//!
//! The network part lives in `sc_platform::http`; this module decides whether a
//! release is newer, which files to fetch and whether a download is intact.

use serde::Deserialize;

/// GitHub API address of the newest published release.
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/wikischwemler-ops/ScreenCraft/releases/latest";

/// What a newer release offers for download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub installer_name: String,
    pub installer_url: String,
    pub sums_url: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

/// `v1.2.3` or `1.2.3` → `[1, 2, 3]`; missing parts count as 0, text after a
/// `-` or `+` is ignored.
pub fn parse_version(s: &str) -> Option<[u64; 3]> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next()?;
    let mut out = [0u64; 3];
    let mut n = 0;
    for (i, part) in core.split('.').enumerate() {
        if i >= 3 {
            break;
        }
        out[i] = part.parse().ok()?;
        n += 1;
    }
    (n > 0).then_some(out)
}

/// True if `tag` names a newer version than `current`.
pub fn is_newer(tag: &str, current: &str) -> bool {
    match (parse_version(tag), parse_version(current)) {
        (Some(t), Some(c)) => t > c,
        _ => false,
    }
}

/// Reads the API answer for the latest release. `Ok(None)`: nothing newer.
pub fn newer_release(json: &str, current: &str) -> anyhow::Result<Option<Release>> {
    let r: ApiRelease = serde_json::from_str(json)?;
    if r.draft || r.prerelease || !is_newer(&r.tag_name, current) {
        return Ok(None);
    }
    let installer = r
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("setup") && n.ends_with(".exe")
        })
        .ok_or_else(|| anyhow::anyhow!("the release has no installer"))?;
    let sums = r
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .ok_or_else(|| anyhow::anyhow!("the release has no SHA256SUMS.txt"))?;
    Ok(Some(Release {
        version: r.tag_name.trim_start_matches(['v', 'V']).to_string(),
        installer_name: installer.name.clone(),
        installer_url: installer.browser_download_url.clone(),
        sums_url: sums.browser_download_url.clone(),
    }))
}

/// Expected hash of `file` from a `sha256sum` list (`<hex> *name` or `<hex>  name`).
pub fn expected_hash(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let mut it = line.split_whitespace();
        let hash = it.next()?;
        let name = it.next()?.trim_start_matches('*');
        (name.eq_ignore_ascii_case(file) && hash.len() == 64).then(|| hash.to_ascii_lowercase())
    })
}

/// SHA-256 of `data` as lower-case hex (FIPS 180-4).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, c) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*c);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(is_newer("v0.6.10", "0.6.9"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("v0.6.5", "0.6.5"));
        assert!(!is_newer("v0.6.4", "0.6.5"));
        assert!(!is_newer("nonsense", "0.6.5"));
        assert_eq!(parse_version("v2.1"), Some([2, 1, 0]));
        assert_eq!(parse_version("1.2.3-beta"), Some([1, 2, 3]));
    }

    const JSON: &str = r#"{"tag_name":"v0.7.0","draft":false,"prerelease":false,
        "assets":[{"name":"ScreenCraft-Setup-0.7.0.exe","browser_download_url":"https://x/a.exe"},
                  {"name":"SHA256SUMS.txt","browser_download_url":"https://x/s.txt"}]}"#;

    #[test]
    fn newer_release_found() {
        let r = newer_release(JSON, "0.6.5").unwrap().unwrap();
        assert_eq!(r.version, "0.7.0");
        assert_eq!(r.installer_name, "ScreenCraft-Setup-0.7.0.exe");
        assert_eq!(r.installer_url, "https://x/a.exe");
        assert_eq!(r.sums_url, "https://x/s.txt");
        assert!(newer_release(JSON, "0.7.0").unwrap().is_none());
    }

    #[test]
    fn release_without_installer_is_an_error() {
        let json = r#"{"tag_name":"v9.0.0","assets":[]}"#;
        assert!(newer_release(json, "0.6.5").is_err());
    }

    #[test]
    fn sums_file_is_read() {
        let h = "5b88b21b685d96483724e102a62ea195ce06732590b680dab7755ada0e2309d0";
        let sums = format!("{h} *ScreenCraft-Setup-0.6.5.exe\n");
        assert_eq!(
            expected_hash(&sums, "ScreenCraft-Setup-0.6.5.exe").as_deref(),
            Some(h)
        );
        assert_eq!(expected_hash(&sums, "other.exe"), None);
        let two_spaces = format!("{}  a.exe", h.to_uppercase());
        assert_eq!(expected_hash(&two_spaces, "a.exe").as_deref(), Some(h));
    }

    #[test]
    fn sha256_known_values() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let long = vec![b'a'; 1_000_000];
        assert_eq!(
            sha256_hex(&long),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }
}
