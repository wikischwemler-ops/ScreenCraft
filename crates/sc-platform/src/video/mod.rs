//! Screen recording to MP4 (VREQ-04 to VREQ-07).
//!
//! Frames are copied from the screen with GDI on a recording thread and
//! encoded as H.264 in MP4 by the Media Foundation sink writer. The UI only
//! starts, pauses and stops the recorder and reads the elapsed time.

use anyhow::Result;
use sc_core::geometry::Rect;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub mod audio;
pub mod player;

/// What to record and where to.
#[derive(Debug, Clone)]
pub struct RecordOptions {
    /// Region in virtual desktop pixels; rounded down to even sizes.
    pub rect: Rect,
    pub fps: u32,
    /// Bits per second.
    pub bitrate: u32,
    pub with_cursor: bool,
    pub path: PathBuf,
    /// Record what the speakers play, with this volume (0.0 to 1.0).
    pub system_sound: Option<f32>,
    /// Record a microphone; empty id = default microphone.
    pub microphone: Option<String>,
}

/// Active recording time without pauses.
#[derive(Debug)]
struct Clock {
    /// Time already recorded before the current run.
    done: Duration,
    /// Start of the current run; `None` while paused.
    run: Option<Instant>,
}

impl Clock {
    fn elapsed(&self) -> Duration {
        self.done + self.run.map(|s| s.elapsed()).unwrap_or_default()
    }
}

/// A running recording. Dropping it stops the recording and keeps the file.
pub struct Recorder {
    stop: Arc<AtomicBool>,
    clock: Arc<Mutex<Clock>>,
    thread: Option<JoinHandle<Result<PathBuf>>>,
}

impl Recorder {
    /// Starts recording on a new thread. Errors from opening the encoder are
    /// returned here; later errors are returned by `stop`.
    pub fn start(opts: RecordOptions) -> Result<Recorder> {
        let stop = Arc::new(AtomicBool::new(false));
        let clock = Arc::new(Mutex::new(Clock {
            done: Duration::ZERO,
            run: None,
        }));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<()>>();
        let (s, c) = (stop.clone(), clock.clone());
        let thread = std::thread::Builder::new()
            .name("video-recorder".into())
            .spawn(move || imp::run(opts, s, c, ready_tx))?;
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Recorder {
                stop,
                clock,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => match thread.join() {
                Ok(Err(e)) => Err(e),
                _ => anyhow::bail!("recording thread ended unexpectedly"),
            },
        }
    }

    /// Recorded time without pauses.
    pub fn elapsed(&self) -> Duration {
        self.clock.lock().map(|c| c.elapsed()).unwrap_or_default()
    }

    pub fn is_paused(&self) -> bool {
        self.clock.lock().map(|c| c.run.is_none()).unwrap_or(false)
    }

    pub fn pause(&self) {
        if let Ok(mut c) = self.clock.lock() {
            if let Some(s) = c.run.take() {
                c.done += s.elapsed();
            }
        }
    }

    pub fn resume(&self) {
        if let Ok(mut c) = self.clock.lock() {
            if c.run.is_none() {
                c.run = Some(Instant::now());
            }
        }
    }

    /// True once the recording thread has ended by itself (an error).
    pub fn has_failed(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| t.is_finished())
    }

    /// Stops, finishes the file and returns its path.
    pub fn stop(mut self) -> Result<PathBuf> {
        self.finish()
    }

    fn finish(&mut self) -> Result<PathBuf> {
        self.pause();
        self.stop.store(true, Ordering::SeqCst);
        match self.thread.take() {
            Some(t) => t
                .join()
                .map_err(|_| anyhow::anyhow!("recording thread panicked"))?,
            None => anyhow::bail!("recording already stopped"),
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.finish();
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use anyhow::{bail, Context};
    use std::sync::mpsc::Sender;
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, HBITMAP,
        HDC, ROP_CODE, SRCCOPY,
    };
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    /// Screen copy into a reused top-down 32-bit DIB section.
    struct Grabber {
        screen: HDC,
        mem: HDC,
        bmp: HBITMAP,
        old: windows::Win32::Graphics::Gdi::HGDIOBJ,
        bits: *const u8,
        rect: Rect,
    }

    impl Grabber {
        fn new(rect: Rect) -> Result<Grabber> {
            // SAFETY: handles are released in Drop; `bits` lives as long as `bmp`.
            unsafe {
                let screen = GetDC(HWND::default());
                if screen.is_invalid() {
                    bail!("screen device context not available");
                }
                let mem = CreateCompatibleDC(screen);
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: rect.w as i32,
                        biHeight: -(rect.h as i32),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
                let bmp = match CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, None, 0) {
                    Ok(b) => b,
                    Err(e) => {
                        let _ = DeleteDC(mem);
                        ReleaseDC(HWND::default(), screen);
                        return Err(e.into());
                    }
                };
                let old = SelectObject(mem, bmp);
                Ok(Grabber {
                    screen,
                    mem,
                    bmp,
                    old,
                    bits: bits as *const u8,
                    rect,
                })
            }
        }

        /// Copies the region (and the pointer) and returns the BGRA pixels.
        fn grab(&mut self, with_cursor: bool) -> Result<&[u8]> {
            let r = self.rect;
            // SAFETY: DCs and bitmap are valid; the DIB has w*h*4 bytes.
            unsafe {
                BitBlt(
                    self.mem,
                    0,
                    0,
                    r.w as i32,
                    r.h as i32,
                    self.screen,
                    r.x,
                    r.y,
                    ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0),
                )?;
                if with_cursor {
                    crate::capture::draw_cursor(self.mem, r.x, r.y);
                }
                windows::Win32::Graphics::Gdi::GdiFlush().ok()?;
                Ok(std::slice::from_raw_parts(
                    self.bits,
                    (r.w * r.h * 4) as usize,
                ))
            }
        }
    }

    impl Drop for Grabber {
        fn drop(&mut self) {
            // SAFETY: handles were created in `new`.
            unsafe {
                SelectObject(self.mem, self.old);
                let _ = DeleteObject(self.bmp);
                let _ = DeleteDC(self.mem);
                ReleaseDC(HWND::default(), self.screen);
            }
        }
    }

    fn pack(hi: u32, lo: u32) -> u64 {
        ((hi as u64) << 32) | lo as u64
    }

    fn video_type(sub: &windows::core::GUID, w: u32, h: u32, fps: u32) -> Result<IMFMediaType> {
        // SAFETY: plain attribute setters on a fresh media type.
        unsafe {
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            t.SetGUID(&MF_MT_SUBTYPE, sub)?;
            t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            t.SetUINT64(&MF_MT_FRAME_SIZE, pack(w, h))?;
            t.SetUINT64(&MF_MT_FRAME_RATE, pack(fps, 1))?;
            t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            Ok(t)
        }
    }

    pub(super) struct Writer {
        sink: IMFSinkWriter,
        stream: u32,
        frame_len: u32,
        audio: Option<u32>,
    }

    fn audio_types() -> Result<(IMFMediaType, IMFMediaType)> {
        use super::audio::{CHANNELS, RATE};
        // SAFETY: attribute setters on fresh media types.
        unsafe {
            let out = MFCreateMediaType()?;
            out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            out.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
            out.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            out.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
            out.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, CHANNELS as u32)?;
            // 192 kbit/s
            out.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24_000)?;
            let input = MFCreateMediaType()?;
            input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
            input.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
            input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, CHANNELS as u32)?;
            input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, CHANNELS as u32 * 2)?;
            input.SetUINT32(
                &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
                RATE * CHANNELS as u32 * 2,
            )?;
            Ok((out, input))
        }
    }

    impl Writer {
        fn open(o: &RecordOptions, r: Rect, with_audio: bool) -> Result<Writer> {
            Writer::open_raw(&o.path, r.w, r.h, o.fps, o.bitrate, with_audio)
        }

        /// MP4 writer for BGRA frames (top-down) and optional PCM16 stereo sound.
        pub(super) fn open_raw(
            path: &std::path::Path,
            w: u32,
            h: u32,
            fps: u32,
            bitrate: u32,
            with_audio: bool,
        ) -> Result<Writer> {
            let r = Rect::new(0, 0, w, h);
            // SAFETY: Media Foundation calls with valid arguments; MFStartup done by caller.
            unsafe {
                let mut attrs: Option<IMFAttributes> = None;
                MFCreateAttributes(&mut attrs, 2)?;
                let attrs = attrs.context("no attributes")?;
                attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
                attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
                let path = HSTRING::from(path.as_os_str());
                let sink = MFCreateSinkWriterFromURL(&path, None, &attrs)
                    .context("cannot create the video file")?;
                let out = video_type(&MFVideoFormat_H264, r.w, r.h, fps)?;
                out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
                let stream = sink.AddStream(&out)?;
                let input = video_type(&MFVideoFormat_RGB32, r.w, r.h, fps)?;
                // positive stride: rows are top-down
                input.SetUINT32(&MF_MT_DEFAULT_STRIDE, r.w * 4)?;
                sink.SetInputMediaType(stream, &input, None)
                    .context("the H.264 encoder does not accept the input")?;
                let audio = if with_audio {
                    let (aout, ain) = audio_types()?;
                    let a = sink.AddStream(&aout)?;
                    sink.SetInputMediaType(a, &ain, None)
                        .context("the AAC encoder does not accept the sound")?;
                    Some(a)
                } else {
                    None
                };
                sink.BeginWriting()?;
                Ok(Writer {
                    sink,
                    stream,
                    frame_len: r.w * r.h * 4,
                    audio,
                })
            }
        }

        pub(super) fn write(&self, px: &[u8], time: i64, dur: i64) -> Result<()> {
            // SAFETY: the buffer is locked while copying exactly `frame_len` bytes.
            unsafe {
                let buf = MFCreateMemoryBuffer(self.frame_len)?;
                let mut p: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut p, None, None)?;
                std::ptr::copy_nonoverlapping(px.as_ptr(), p, self.frame_len as usize);
                buf.Unlock()?;
                buf.SetCurrentLength(self.frame_len)?;
                let s = MFCreateSample()?;
                s.AddBuffer(&buf)?;
                s.SetSampleTime(time)?;
                s.SetSampleDuration(dur)?;
                self.sink.WriteSample(self.stream, &s)?;
                Ok(())
            }
        }

        /// Writes PCM16 stereo samples starting at `time`.
        pub(super) fn write_audio(&self, pcm: &[u8], time: i64, dur: i64) -> Result<()> {
            let Some(stream) = self.audio else {
                return Ok(());
            };
            if pcm.is_empty() {
                return Ok(());
            }
            // SAFETY: the buffer is locked while copying exactly `pcm.len()` bytes.
            unsafe {
                let buf = MFCreateMemoryBuffer(pcm.len() as u32)?;
                let mut p: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut p, None, None)?;
                std::ptr::copy_nonoverlapping(pcm.as_ptr(), p, pcm.len());
                buf.Unlock()?;
                buf.SetCurrentLength(pcm.len() as u32)?;
                let s = MFCreateSample()?;
                s.AddBuffer(&buf)?;
                s.SetSampleTime(time)?;
                s.SetSampleDuration(dur)?;
                self.sink.WriteSample(stream, &s)?;
                Ok(())
            }
        }

        pub(super) fn finish(self) -> Result<()> {
            // SAFETY: finalizes the file; the writer is not used afterwards.
            unsafe { self.sink.Finalize().context("cannot finish the video file") }
        }
    }

    pub(super) fn run(
        o: RecordOptions,
        stop: Arc<AtomicBool>,
        clock: Arc<Mutex<Clock>>,
        ready: Sender<Result<()>>,
    ) -> Result<PathBuf> {
        // SAFETY: COM and Media Foundation are initialized and shut down on this thread.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
                let _ = ready.send(Err(anyhow::anyhow!("Media Foundation not available: {e}")));
                CoUninitialize();
                bail!("Media Foundation not available");
            }
        }
        let result = record(&o, &stop, &clock, &ready);
        // SAFETY: matching the startup calls above.
        unsafe {
            let _ = MFShutdown();
            CoUninitialize();
        }
        result.map(|()| o.path.clone())
    }

    fn record(
        o: &RecordOptions,
        stop: &AtomicBool,
        clock: &Mutex<Clock>,
        ready: &Sender<Result<()>>,
    ) -> Result<()> {
        let r = sc_core::video::even_size(o.rect);
        // sound sources first: a missing device is reported before recording starts
        let mut sources: Vec<(audio::Source, f32)> = Vec::new();
        let opened = (|| -> Result<()> {
            if let Some(g) = o.system_sound {
                let s = audio::Source::start(audio::Input::System)
                    .context("system sound cannot be recorded")?;
                sources.push((s, g));
            }
            if let Some(id) = &o.microphone {
                let s = audio::Source::start(audio::Input::Microphone(id.clone()))
                    .context("the microphone cannot be recorded")?;
                sources.push((s, 1.0));
            }
            Ok(())
        })();
        if let Err(e) = opened {
            let msg = format!("{e:#}");
            let _ = ready.send(Err(e));
            bail!(msg);
        }
        let with_audio = !sources.is_empty();
        let setup = Grabber::new(r).and_then(|g| Writer::open(o, r, with_audio).map(|w| (g, w)));
        let (mut grab, writer) = match setup {
            Ok(v) => v,
            Err(e) => {
                let msg = format!("{e:#}");
                let _ = ready.send(Err(e));
                bail!(msg);
            }
        };
        if let Ok(mut c) = clock.lock() {
            c.run = Some(Instant::now());
        }
        for (s, _) in &sources {
            s.clear();
        }
        let _ = ready.send(Ok(()));
        let ch = audio::CHANNELS as u64;
        let rate = audio::RATE as u64;
        // stereo frames already written
        let mut audio_frames: u64 = 0;
        let mut was_paused = false;
        let fps = o.fps.max(1);
        let step = Duration::from_secs_f64(1.0 / fps as f64);
        let dur = (10_000_000 / fps) as i64;
        let mut last: Option<i64> = None;
        let mut next = Instant::now();
        while !stop.load(Ordering::SeqCst) {
            let (t, paused) = match clock.lock() {
                Ok(c) => (c.elapsed(), c.run.is_none()),
                Err(_) => break,
            };
            if paused {
                // sound during a pause is thrown away
                for (s, _) in &sources {
                    s.clear();
                }
                was_paused = true;
                std::thread::sleep(Duration::from_millis(15));
                next = Instant::now();
                continue;
            }
            if was_paused {
                was_paused = false;
                for (s, _) in &sources {
                    s.clear();
                }
            }
            // 100 ns units, strictly increasing
            let mut ts = (t.as_nanos() / 100) as i64;
            if let Some(l) = last {
                ts = ts.max(l + 1);
            }
            let px = grab.grab(o.with_cursor)?;
            writer.write(px, ts, dur)?;
            last = Some(ts);
            if with_audio {
                // sound up to 100 ms behind the clock, so late packets still fit
                let want = ((t.as_secs_f64() - 0.1).max(0.0) * rate as f64) as u64;
                if want > audio_frames {
                    let mut n = ((want - audio_frames) * ch) as usize;
                    // a microphone that lags is waited for; loopback gaps are silence
                    for (s, _) in sources.iter().filter(|(s, _)| !s.fill_gaps) {
                        n = n.min(s.available());
                    }
                    let parts: Vec<(Vec<f32>, f32)> =
                        sources.iter().map(|(s, g)| (s.take(n), *g)).collect();
                    let frames = n as u64 / ch;
                    if frames > 0 {
                        let mixed = audio::mix(&parts, (frames * ch) as usize);
                        let at = (audio_frames * 10_000_000 / rate) as i64;
                        let len = (frames * 10_000_000 / rate) as i64;
                        writer.write_audio(&audio::to_pcm16(&mixed), at, len)?;
                        audio_frames += frames;
                    }
                }
            }
            next += step;
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else if now - next > step * 4 {
                // too slow: drop the backlog instead of catching up
                next = now;
            }
        }
        drop(grab);
        if with_audio {
            // the rest of the sound up to the end of the video, gaps as silence
            let end = clock.lock().map(|c| c.elapsed()).unwrap_or_default();
            let want = (end.as_secs_f64() * rate as f64) as u64;
            if want > audio_frames {
                let n = ((want - audio_frames) * ch) as usize;
                let parts: Vec<(Vec<f32>, f32)> =
                    sources.iter().map(|(s, g)| (s.take(n), *g)).collect();
                let mixed = audio::mix(&parts, n);
                let at = (audio_frames * 10_000_000 / rate) as i64;
                let len = ((want - audio_frames) * 10_000_000 / rate) as i64;
                writer.write_audio(&audio::to_pcm16(&mixed), at, len)?;
            }
        }
        drop(sources);
        if last.is_none() {
            bail!("no frame was recorded");
        }
        writer.finish()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub(super) fn run(
        _o: RecordOptions,
        _s: Arc<AtomicBool>,
        _c: Arc<Mutex<Clock>>,
        ready: std::sync::mpsc::Sender<Result<()>>,
    ) -> Result<PathBuf> {
        let _ = ready.send(Err(anyhow::anyhow!("recording needs Windows")));
        anyhow::bail!("recording needs Windows")
    }
}
