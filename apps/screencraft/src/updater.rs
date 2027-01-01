//! "Check for updates": asks GitHub for the newest release, downloads its
//! installer, checks it against SHA256SUMS.txt and starts the setup wizard.
//! Besides the button, at most one quiet check a day only looks whether a newer
//! release exists (a red badge on About); it never downloads or installs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::egui;
use sc_core::update::{self, Release};

use crate::settings_ui::APP_VERSION;

#[derive(Clone, Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading(String),
    Failed(String),
}

#[derive(Default)]
pub struct Updater {
    state: Arc<Mutex<State>>,
    /// Set once the installer has started: the app must end so it can be replaced.
    quit: Arc<AtomicBool>,
    /// When the daily check last looked at the clock (not more than hourly).
    looked: Mutex<Option<std::time::Instant>>,
}

/// Time between two quiet checks.
const DAY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// File with the time of the last quiet check (seconds since 1970).
fn stamp_path() -> std::path::PathBuf {
    sc_core::config::default_config_path().with_file_name("last-update-check.txt")
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Updater {
    pub fn state(&self) -> State {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// A newer release is known: About shows a red badge.
    pub fn has_update(&self) -> bool {
        matches!(self.state(), State::Available(_))
    }

    /// Quiet check at most once a day: only finds out whether a newer release
    /// exists; failures are not shown. Call it often, it looks at the clock
    /// at most once an hour.
    pub fn daily_check(&self, ctx: &egui::Context) {
        let now = std::time::Instant::now();
        if let Ok(mut l) = self.looked.lock() {
            if l.is_some_and(|t| now.duration_since(t) < std::time::Duration::from_secs(3600)) {
                return;
            }
            *l = Some(now);
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(3600));
        if crate::wikihub::updates_us() || !matches!(self.state(), State::Idle | State::UpToDate) {
            return;
        }
        let last = std::fs::read_to_string(stamp_path())
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        if now_secs().saturating_sub(last) < DAY.as_secs() {
            return;
        }
        let _ = std::fs::write(stamp_path(), now_secs().to_string());
        let state = self.state.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = sc_platform::http::redirect_target(update::LATEST_RELEASE_URL)
                .and_then(|location| update::newer_release(&location, &current_version()));
            if let Ok(Some(r)) = result {
                // only if the user has not started something meanwhile
                if let Ok(mut g) = state.lock() {
                    if matches!(*g, State::Idle | State::UpToDate) {
                        *g = State::Available(r);
                    }
                }
                ctx.request_repaint();
            }
        });
    }

    pub fn busy(&self) -> bool {
        matches!(self.state(), State::Checking | State::Downloading(_))
    }

    /// True once: the installer runs, ScreenCraft should quit now.
    pub fn take_quit(&self) -> bool {
        self.quit.swap(false, Ordering::SeqCst)
    }

    #[cfg(test)]
    pub fn force(&self, s: State) {
        if let Ok(mut g) = self.state.lock() {
            *g = s;
        }
    }

    fn set(state: &Arc<Mutex<State>>, s: State, ctx: &egui::Context) {
        if let Ok(mut g) = state.lock() {
            *g = s;
        }
        ctx.request_repaint();
    }

    pub fn check(&self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let state = self.state.clone();
        let ctx = ctx.clone();
        Self::set(&state, State::Checking, &ctx);
        std::thread::spawn(move || {
            let result = sc_platform::http::redirect_target(update::LATEST_RELEASE_URL)
                .and_then(|location| update::newer_release(&location, &current_version()));
            let s = match result {
                Ok(Some(r)) => State::Available(r),
                Ok(None) => State::UpToDate,
                Err(e) => State::Failed(format!("Could not check for updates: {e:#}")),
            };
            Self::set(&state, s, &ctx);
        });
    }

    pub fn install(&self, ctx: &egui::Context, release: Release) {
        if self.busy() {
            return;
        }
        let state = self.state.clone();
        let quit = self.quit.clone();
        let ctx = ctx.clone();
        Self::set(&state, State::Downloading(release.version.clone()), &ctx);
        std::thread::spawn(move || match download_and_start(&release) {
            Ok(()) => {
                quit.store(true, Ordering::SeqCst);
                Self::set(&state, State::Idle, &ctx);
            }
            Err(e) => Self::set(&state, State::Failed(format!("Update failed: {e:#}")), &ctx),
        });
    }
}

/// Own version; `SC_UPDATE_AS_VERSION` pretends an older one (for testing the
/// update path without a new release).
pub fn current_version() -> String {
    std::env::var("SC_UPDATE_AS_VERSION").unwrap_or_else(|_| APP_VERSION.to_string())
}

fn download_and_start(r: &Release) -> anyhow::Result<()> {
    use anyhow::Context;
    let sums = sc_platform::http::get(&r.sums_url(), "application/octet-stream")?;
    let (installer, expected) = update::installer_in_sums(&String::from_utf8_lossy(&sums))
        .context("SHA256SUMS.txt does not list an installer")?;
    let data = sc_platform::http::get(
        &update::asset_url(&r.tag, &installer),
        "application/octet-stream",
    )?;
    let actual = update::sha256_hex(&data);
    if actual != expected {
        anyhow::bail!("the download is damaged (checksum does not match), nothing was installed");
    }
    // only a plain file name from the release, never a path
    let name = std::path::Path::new(&installer)
        .file_name()
        .context("bad installer name")?;
    let dir = std::env::temp_dir().join("ScreenCraft-update");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    std::fs::write(&path, &data).context("cannot save the installer")?;
    // the setup wizard opens on top of all windows; the user clicks through it
    sc_platform::front::start_in_front(&path, std::time::Duration::from_secs(20))
        .context("cannot start the installer")?;
    Ok(())
}
