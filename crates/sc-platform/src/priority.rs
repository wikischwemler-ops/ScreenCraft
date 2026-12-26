//! Thread priorities, so a shortcut is answered at once even when other programs
//! use all of the processor.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// Above ordinary threads: the user interface.
    Raised,
    /// Work the user is waiting for right now.
    High,
    /// Short answers only (keyboard hook).
    Critical,
}

/// Sets the priority of the calling thread.
#[cfg(windows)]
pub fn set_current(p: Priority) {
    use windows::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_HIGHEST,
        THREAD_PRIORITY_TIME_CRITICAL,
    };
    let v = match p {
        Priority::Raised => THREAD_PRIORITY_ABOVE_NORMAL,
        Priority::High => THREAD_PRIORITY_HIGHEST,
        Priority::Critical => THREAD_PRIORITY_TIME_CRITICAL,
    };
    // SAFETY: the pseudo handle of the calling thread is always valid.
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), v);
    }
}

#[cfg(not(windows))]
pub fn set_current(_p: Priority) {}
