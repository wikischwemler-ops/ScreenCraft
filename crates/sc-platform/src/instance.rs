//! Einzelinstanz (REQ-01): Eine zweite Instanz weckt die erste und beendet sich.

/// Ergebnis beim Start.
pub enum Instance {
    /// Diese Instanz ist die erste. Das Signal kommt, wenn eine weitere startet.
    First(ShowSignal),
    /// Eine Instanz läuft schon; sie wurde benachrichtigt.
    AlreadyRunning,
}

#[cfg(windows)]
pub use imp::{acquire, ShowSignal};

#[cfg(windows)]
mod imp {
    use super::Instance;
    use windows::core::PCWSTR;
    use windows::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE},
        System::Threading::{
            CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject,
            EVENT_MODIFY_STATE, INFINITE,
        },
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// Ereignis, mit dem weitere Instanzen die erste wecken.
    pub struct ShowSignal {
        event: isize,
        _mutex: isize,
    }

    impl ShowSignal {
        /// Blockiert, bis eine weitere Instanz startet. Für einen eigenen Thread gedacht.
        pub fn wait(&self) {
            // SAFETY: das Handle lebt so lange wie `self`.
            unsafe {
                WaitForSingleObject(HANDLE(self.event as *mut _), INFINITE);
            }
        }

        /// Rohwert für die Übergabe an einen Thread.
        pub fn into_waiter(self) -> impl Fn() + Send + 'static {
            let event = self.event;
            std::mem::forget(self);
            move || {
                // SAFETY: Handle wird nie geschlossen (lebt bis Prozessende).
                unsafe {
                    WaitForSingleObject(HANDLE(event as *mut _), INFINITE);
                }
            }
        }
    }

    impl Drop for ShowSignal {
        fn drop(&mut self) {
            // SAFETY: Handles stammen aus CreateEventW/CreateMutexW.
            unsafe {
                let _ = CloseHandle(HANDLE(self.event as *mut _));
                let _ = CloseHandle(HANDLE(self._mutex as *mut _));
            }
        }
    }

    /// Prüft, ob ScreenCraft schon läuft. `name` trennt z. B. Tests von der App.
    pub fn acquire(name: &str) -> Instance {
        let mutex_name = wide(&format!("Local\\{name}.Mutex"));
        let event_name = wide(&format!("Local\\{name}.Show"));
        // SAFETY: Namen sind nullterminiert und leben während der Aufrufe.
        unsafe {
            let mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
            let already = GetLastError() == ERROR_ALREADY_EXISTS;
            let Ok(mutex) = mutex else {
                // Ohne Mutex lieber normal starten als gar nicht.
                return first_without_signal();
            };
            if already {
                if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(event_name.as_ptr())) {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
                let _ = CloseHandle(mutex);
                return Instance::AlreadyRunning;
            }
            match CreateEventW(None, false, false, PCWSTR(event_name.as_ptr())) {
                Ok(ev) => Instance::First(ShowSignal {
                    event: ev.0 as isize,
                    _mutex: mutex.0 as isize,
                }),
                Err(_) => Instance::First(ShowSignal {
                    event: 0,
                    _mutex: mutex.0 as isize,
                }),
            }
        }
    }

    fn first_without_signal() -> Instance {
        Instance::First(ShowSignal {
            event: 0,
            _mutex: 0,
        })
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn zweite_instanz_wird_erkannt_und_weckt_die_erste() {
        let name = format!("ScreenCraftTest{}", std::process::id());
        let Instance::First(sig) = acquire(&name) else {
            panic!("erste Instanz erwartet");
        };
        let waiter = sig.into_waiter();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            waiter();
            let _ = tx.send(());
        });
        assert!(matches!(acquire(&name), Instance::AlreadyRunning));
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .expect("erste Instanz wurde nicht geweckt");
    }
}
