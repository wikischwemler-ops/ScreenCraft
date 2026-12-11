//! Single instance (REQ-01): a second instance wakes the first one and exits.

/// Result at startup.
pub enum Instance {
    /// This instance is the first one. The signal arrives when another one starts.
    First(ShowSignal),
    /// An instance is already running; it has been notified.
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

    /// Event with which further instances wake the first one.
    pub struct ShowSignal {
        event: isize,
        _mutex: isize,
    }

    impl ShowSignal {
        /// Blocks until another instance starts. Meant for a dedicated thread.
        pub fn wait(&self) {
            // SAFETY: the handle lives as long as `self`.
            unsafe {
                WaitForSingleObject(HANDLE(self.event as *mut _), INFINITE);
            }
        }

        /// Raw value for handing over to a thread.
        pub fn into_waiter(self) -> impl Fn() + Send + 'static {
            let event = self.event;
            std::mem::forget(self);
            move || {
                // SAFETY: the handle is never closed (lives until the process ends).
                unsafe {
                    WaitForSingleObject(HANDLE(event as *mut _), INFINITE);
                }
            }
        }
    }

    impl Drop for ShowSignal {
        fn drop(&mut self) {
            // SAFETY: handles come from CreateEventW/CreateMutexW.
            unsafe {
                let _ = CloseHandle(HANDLE(self.event as *mut _));
                let _ = CloseHandle(HANDLE(self._mutex as *mut _));
            }
        }
    }

    /// Checks whether ScreenCraft is already running. `name` separates e.g. tests from the app.
    pub fn acquire(name: &str) -> Instance {
        let mutex_name = wide(&format!("Local\\{name}.Mutex"));
        let event_name = wide(&format!("Local\\{name}.Show"));
        // SAFETY: names are null-terminated and live during the calls.
        unsafe {
            let mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
            let already = GetLastError() == ERROR_ALREADY_EXISTS;
            let Ok(mutex) = mutex else {
                // Without a mutex, better to start normally than not at all.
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
    fn second_instance_is_detected_and_wakes_the_first() {
        let name = format!("ScreenCraftTest{}", std::process::id());
        let Instance::First(sig) = acquire(&name) else {
            panic!("first instance expected");
        };
        let waiter = sig.into_waiter();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            waiter();
            let _ = tx.send(());
        });
        assert!(matches!(acquire(&name), Instance::AlreadyRunning));
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .expect("first instance was not woken");
    }
}
