//! Starts a program with `front::start_in_front` and reports which window got the foreground.
fn main() {
    let path = std::env::args().nth(1).expect("program path");
    let t = std::time::Instant::now();
    sc_platform::front::start_in_front(
        std::path::Path::new(&path),
        std::time::Duration::from_secs(20),
    )
    .expect("start");
    println!("returned after {:?}", t.elapsed());
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};
        let h = GetForegroundWindow();
        let mut b = [0u16; 256];
        let n = GetWindowTextW(h, &mut b) as usize;
        println!("foreground: {:?}", String::from_utf16_lossy(&b[..n]));
    }
}
