//! "Check for updates": asks GitHub for the newest release, downloads its
//! installer, checks it against SHA256SUMS.txt and starts the setup wizard.
//! Network is used only when the user clicks; nothing runs in the background.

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
}

impl Updater {
    pub fn state(&self) -> State {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn busy(&self) -> bool {
        matches!(self.state(), State::Checking | State::Downloading(_))
    }

    /// True once: the installer runs, ScreenCraft should quit now.
    pub fn take_quit(&self) -> bool {
        self.quit.swap(false, Ordering::SeqCst)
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
            let result =
                sc_platform::http::get(update::LATEST_RELEASE_URL, "application/vnd.github+json")
                    .and_then(|body| {
                        update::newer_release(&String::from_utf8_lossy(&body), &current_version())
                    });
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
    let sums = sc_platform::http::get(&r.sums_url, "application/octet-stream")?;
    let expected = update::expected_hash(&String::from_utf8_lossy(&sums), &r.installer_name)
        .context("SHA256SUMS.txt does not list the installer")?;
    let data = sc_platform::http::get(&r.installer_url, "application/octet-stream")?;
    let actual = update::sha256_hex(&data);
    if actual != expected {
        anyhow::bail!("the download is damaged (checksum does not match), nothing was installed");
    }
    // only a plain file name from the release, never a path
    let name = std::path::Path::new(&r.installer_name)
        .file_name()
        .context("bad installer name")?;
    let dir = std::env::temp_dir().join("ScreenCraft-update");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    std::fs::write(&path, &data).context("cannot save the installer")?;
    // the setup wizard opens normally; the user clicks through it
    std::process::Command::new(&path)
        .spawn()
        .context("cannot start the installer")?;
    Ok(())
}
