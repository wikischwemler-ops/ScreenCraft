//! Icons of the shortcuts that start this program: Start menu, desktop and taskbar.
//! Only shortcuts to the running EXE are touched, and only while they show an icon from
//! its folder: an icon chosen by the user stays.

use std::path::{Path, PathBuf};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_UserPinned, IShellLinkW, SHChangeNotify,
    SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT, SHCNE_UPDATEITEM, SHCNF_PATHW, SLGP_RAWPATH,
};

/// Folders of the signed-in user in which Windows shows shortcuts.
pub fn folders() -> Vec<PathBuf> {
    [FOLDERID_Programs, FOLDERID_Desktop, FOLDERID_UserPinned]
        .iter()
        .filter_map(|id| {
            // SAFETY: the returned text ends with zero and is freed after it was copied.
            unsafe {
                let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
                let text = p.to_string().ok();
                CoTaskMemFree(Some(p.0.cast()));
                text.map(PathBuf::from)
            }
        })
        .collect()
}

/// Lets the shortcuts to `exe` show the icon that `icon` returns; it is only asked if there
/// is such a shortcut. Returns how many were changed. Starts COM: use a thread of its own.
pub fn set_icon(
    exe: &Path,
    folders: &[PathBuf],
    icon: impl FnOnce() -> anyhow::Result<PathBuf>,
) -> anyhow::Result<usize> {
    // SAFETY: balanced by CoUninitialize below; all interfaces are released before it.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let r = change(exe, folders, icon);
        CoUninitialize();
        r
    }
}

fn links(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if depth > 0 {
                links(&p, depth - 1, out);
            }
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
            out.push(p);
        }
    }
}

fn same(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

fn text(buf: &[u16]) -> PathBuf {
    let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n]).into()
}

type Link = (IShellLinkW, IPersistFile, PathBuf, PathBuf);

/// The shortcut with its target and icon file; None if it cannot be read.
///
/// # Safety
/// COM must be started on this thread.
unsafe fn open(path: &Path) -> anyhow::Result<Option<Link>> {
    let (mut target, mut icon, mut index) = ([0u16; 1024], [0u16; 1024], 0);
    // SAFETY: see above; Windows writes at most the length of the buffers.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let file: IPersistFile = link.cast()?;
        let read = file
            .Load(&HSTRING::from(path), STGM_READ)
            .and_then(|()| link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32))
            .and_then(|()| link.GetIconLocation(&mut icon, &mut index));
        Ok(read
            .is_ok()
            .then(|| (link, file, text(&target), text(&icon))))
    }
}

fn change(
    exe: &Path,
    folders: &[PathBuf],
    icon: impl FnOnce() -> anyhow::Result<PathBuf>,
) -> anyhow::Result<usize> {
    let mut all = Vec::new();
    for f in folders {
        // the desktop may hold large folders of the user: look only at its top
        let depth = if f.ends_with("Desktop") { 0 } else { 2 };
        links(f, depth, &mut all);
    }
    let mut own = Vec::new();
    for path in all {
        // SAFETY: COM is started by the caller; the buffers are longer than any path.
        let found = unsafe { open(&path) }?;
        let Some((link, file, target, now)) = found else {
            continue;
        };
        if !same(&target, exe) {
            continue;
        }
        let ours = match (now.parent(), exe.parent()) {
            (Some(a), Some(b)) => same(a, b),
            _ => now.as_os_str().is_empty(),
        };
        if ours {
            own.push((path, link, file, now));
        }
    }
    if own.is_empty() {
        return Ok(0);
    }
    let icon = icon()?;
    let mut changed = 0;
    for (path, link, file, now) in own {
        if same(&now, &icon) {
            continue;
        }
        let name = HSTRING::from(path.as_path());
        // SAFETY: COM as above; `name` lives longer than the calls that read it.
        unsafe {
            link.SetIconLocation(&HSTRING::from(icon.as_path()), 0)?;
            file.Save(PCWSTR(name.as_ptr()), true)?;
            // Explorer and the Start menu draw the shortcut again
            SHChangeNotify(
                SHCNE_UPDATEITEM,
                SHCNF_PATHW,
                Some(name.as_ptr().cast()),
                None,
            );
        }
        changed += 1;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(path: &Path, target: &Path, icon: &Path) {
        // SAFETY: COM is started for this thread by the test.
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(&HSTRING::from(target)).unwrap();
            link.SetArguments(&HSTRING::from("--show")).unwrap();
            link.SetIconLocation(&HSTRING::from(icon), 0).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Save(&HSTRING::from(path), true).unwrap();
        }
    }

    fn read(path: &Path) -> (PathBuf, PathBuf) {
        // SAFETY: as above; the buffers are longer than any path here.
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Load(&HSTRING::from(path), STGM_READ).unwrap();
            let (mut icon, mut args, mut n) = ([0u16; 1024], [0u16; 1024], 0);
            link.GetIconLocation(&mut icon, &mut n).unwrap();
            link.GetArguments(&mut args).unwrap();
            (text(&icon), text(&args))
        }
    }

    #[test]
    fn only_own_shortcuts_get_the_icon() {
        // SAFETY: balanced at the end of the test.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap() };
        let dir = std::env::temp_dir().join(format!("screencraft-links-{}", std::process::id()));
        let (app, menu) = (dir.join("app"), dir.join("Programs"));
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir_all(menu.join("ScreenCraft")).unwrap();
        let (exe, other) = (app.join("Tool.exe"), app.join("Other.exe"));
        std::fs::write(&exe, "").unwrap();
        std::fs::write(&other, "").unwrap();
        let (old, new, mine) = (app.join("a.ico"), app.join("b.ico"), dir.join("mine.ico"));
        let own = menu.join("ScreenCraft").join("own.lnk");
        let foreign = menu.join("foreign.lnk");
        let chosen = menu.join("chosen.lnk");
        make(&own, &exe, &old);
        make(&foreign, &other, &old);
        make(&chosen, &exe, &mine);
        let folders = [menu];
        assert_eq!(set_icon(&exe, &folders, || Ok(new.clone())).unwrap(), 1);
        assert_eq!(read(&own), (new.clone(), "--show".into()));
        assert_eq!(read(&foreign).0, old);
        assert_eq!(read(&chosen).0, mine);
        // nothing is written the second time, and nothing at all without a shortcut
        assert_eq!(set_icon(&exe, &folders, || Ok(new.clone())).unwrap(), 0);
        let none = set_icon(&dir.join("x.exe"), &folders, || panic!("not needed"));
        assert_eq!(none.unwrap(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
        unsafe { CoUninitialize() };
    }
}
