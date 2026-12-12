//! Video playback and export for the built-in player (VREQ-11 to VREQ-14, VREQ-20).
//!
//! Frames and sound are decoded with the Media Foundation source reader; sound is
//! played through WASAPI. Saving re-encodes the part between two times as MP4 or
//! writes an animated GIF.

use anyhow::Result;
use sc_core::subtitles;
pub use sc_core::subtitles::Cue;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;

/// Basic facts about a video file.
#[derive(Clone, Copy, Debug, Default)]
pub struct Info {
    pub width: u32,
    pub height: u32,
    /// Length in seconds.
    pub duration: f64,
    pub fps: f64,
    pub has_audio: bool,
}

/// One decoded frame as RGBA, top-down.
#[derive(Clone)]
pub struct Frame {
    /// Start time in seconds.
    pub time: f64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// State shared between the UI and the decoding threads.
#[derive(Default)]
struct Shared {
    /// Position when the clock was last set.
    base: f64,
    /// Set while playing: the moment `base` was valid.
    started: Option<Instant>,
    /// Pending seek for the video thread.
    seek: Option<f64>,
    /// Changes on every play, pause or seek; the sound thread restarts then.
    generation: u64,
    frames: VecDeque<Frame>,
    eof: bool,
    quit: bool,
    error: Option<String>,
}

impl Shared {
    fn position(&self) -> f64 {
        self.base + self.started.map_or(0.0, |s| s.elapsed().as_secs_f64())
    }
}

/// A video opened for playback.
pub struct Player {
    info: Info,
    shared: Arc<Mutex<Shared>>,
    threads: Vec<JoinHandle<()>>,
}

impl Player {
    pub fn open(path: &Path) -> Result<Player> {
        let info = imp::probe(path)?;
        let shared = Arc::new(Mutex::new(Shared {
            seek: Some(0.0),
            ..Default::default()
        }));
        let mut threads = Vec::new();
        {
            let (p, s) = (path.to_path_buf(), shared.clone());
            threads.push(std::thread::spawn(move || imp::video_thread(&p, &s)));
        }
        if info.has_audio {
            let (p, s) = (path.to_path_buf(), shared.clone());
            threads.push(std::thread::spawn(move || imp::audio_thread(&p, &s)));
        }
        Ok(Player {
            info,
            shared,
            threads,
        })
    }

    pub fn info(&self) -> Info {
        self.info
    }

    fn with<R>(&self, f: impl FnOnce(&mut Shared) -> R) -> R {
        let mut g = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut g)
    }

    /// Current position in seconds.
    pub fn position(&self) -> f64 {
        self.with(|s| s.position()).clamp(0.0, self.info.duration)
    }

    pub fn is_playing(&self) -> bool {
        self.with(|s| s.started.is_some())
    }

    pub fn error(&self) -> Option<String> {
        self.with(|s| s.error.clone())
    }

    pub fn play(&self) {
        self.with(|s| {
            if s.started.is_none() {
                s.started = Some(Instant::now());
                s.generation += 1;
            }
        });
    }

    pub fn pause(&self) {
        self.with(|s| {
            if s.started.is_some() {
                s.base = s.position();
                s.started = None;
                s.generation += 1;
            }
        });
    }

    /// Jumps to `t` seconds; keeps playing if it was playing.
    pub fn seek(&self, t: f64) {
        let t = t.clamp(0.0, self.info.duration);
        self.with(|s| {
            s.base = t;
            if s.started.is_some() {
                s.started = Some(Instant::now());
            }
            s.seek = Some(t);
            s.frames.clear();
            s.generation += 1;
        });
    }

    /// The newest frame that is due now, if a new one is due.
    pub fn take_frame(&self) -> Option<Frame> {
        self.with(|s| {
            let pos = s.position();
            let mut out = None;
            while s.frames.front().is_some_and(|f| f.time <= pos + 0.005) {
                out = s.frames.pop_front();
            }
            out
        })
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.with(|s| s.quit = true);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// Progress of a running export in 0..=1000 and a cancel switch.
#[derive(Clone, Default)]
pub struct Progress {
    pub permille: Arc<AtomicU32>,
    pub cancel: Arc<AtomicBool>,
}

impl Progress {
    fn set(&self, done: f64, total: f64) {
        let v = if total > 0.0 {
            (done / total * 1000.0).clamp(0.0, 1000.0)
        } else {
            0.0
        };
        self.permille.store(v as u32, Ordering::Relaxed);
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

/// The frame shown at `t` seconds.
pub fn frame_at(path: &Path, t: f64) -> Result<Frame> {
    imp::frame_at(path, t)
}

/// Saves the part from `start` to `end` seconds as MP4. With `normalize` the
/// sound is made as loud as possible without clipping.
pub fn save_mp4(
    src: &Path,
    dst: &Path,
    start: f64,
    end: f64,
    normalize: bool,
    cues: &[Cue],
    progress: &Progress,
) -> Result<PathBuf> {
    imp::save_mp4(src, dst, start, end, normalize, cues, progress)?;
    Ok(dst.to_path_buf())
}

/// Saves the part from `start` to `end` seconds as an endless animated GIF with
/// `fps` frames per second, at most `max_width` pixels wide.
#[allow(clippy::too_many_arguments)]
pub fn save_gif(
    src: &Path,
    dst: &Path,
    start: f64,
    end: f64,
    fps: u32,
    max_width: u32,
    cues: &[Cue],
    progress: &Progress,
) -> Result<PathBuf> {
    use image::codecs::gif::{GifEncoder, Repeat};
    use image::{Delay, RgbaImage};
    let fps = fps.clamp(1, 30);
    let file = std::io::BufWriter::new(std::fs::File::create(dst)?);
    let mut enc = GifEncoder::new_with_speed(file, 10);
    enc.set_repeat(Repeat::Infinite)?;
    let step = 1.0 / fps as f64;
    let delay = Delay::from_numer_denom_ms(1000, fps);
    let mut next = start;
    let total = (end - start).max(0.001);
    imp::each_frame(src, start, end, &mut |f: &Frame| {
        if progress.cancelled() {
            anyhow::bail!("cancelled");
        }
        // take one frame per GIF step
        if f.time + 1e-6 < next {
            return Ok(());
        }
        // next step after this frame, counted from the start (no drift, no doubles)
        let k = ((f.time - start) / step + 1e-3).floor() + 1.0;
        next = start + k * step;
        let mut img = RgbaImage::from_raw(f.width, f.height, f.rgba.clone())
            .ok_or_else(|| anyhow::anyhow!("bad frame"))?;
        if let Some(text) = subtitles::active(cues, f.time) {
            subtitles::burn(&mut img, &text);
        }
        if f.width > max_width && max_width > 0 {
            let h = (f.height as u64 * max_width as u64 / f.width as u64).max(1) as u32;
            img =
                image::imageops::resize(&img, max_width, h, image::imageops::FilterType::Triangle);
        }
        enc.encode_frame(image::Frame::from_parts(img, 0, 0, delay))?;
        progress.set(f.time - start, total);
        Ok(())
    })?;
    drop(enc);
    Ok(dst.to_path_buf())
}

/// Gain that brings the loudest sample to about -1 dBFS, at most 10×.
pub fn normalize_gain(peak: f32) -> f32 {
    if peak <= 1e-4 {
        1.0
    } else {
        (0.89 / peak).clamp(0.1, 10.0)
    }
}

/// `0:00:05.40` style time.
pub fn clock(secs: f64) -> String {
    let cs = (secs.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}:{:02}.{:02}",
        cs / 360_000,
        cs / 6000 % 60,
        cs / 100 % 60,
        cs % 100
    )
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::video::audio::{CHANNELS, RATE};
    use anyhow::{bail, Context};
    use windows::core::PROPVARIANT;
    use windows::core::{GUID, HSTRING};
    use windows::Win32::Media::Audio::*;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    const FIRST_VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    const FIRST_AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
    const ALL_STREAMS: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
    const MEDIA_SOURCE: u32 = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
    const EOS: u32 = MF_SOURCE_READERF_ENDOFSTREAM.0 as u32;

    /// COM and Media Foundation for the current thread.
    struct Mf;
    impl Mf {
        fn start() -> Result<Mf> {
            // SAFETY: balanced by Drop on the same thread.
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                MFStartup(MF_VERSION, MFSTARTUP_FULL).context("Media Foundation not available")?;
            }
            Ok(Mf)
        }
    }
    impl Drop for Mf {
        fn drop(&mut self) {
            // SAFETY: matches start().
            unsafe {
                let _ = MFShutdown();
                CoUninitialize();
            }
        }
    }

    fn unpack(v: u64) -> (u32, u32) {
        ((v >> 32) as u32, v as u32)
    }

    struct VideoReader {
        reader: IMFSourceReader,
        /// Size of the decoded buffer and of the picture inside it.
        buf_w: u32,
        buf_h: u32,
        w: u32,
        h: u32,
        frame_dur: f64,
    }

    fn reader(path: &Path) -> Result<IMFSourceReader> {
        // SAFETY: Media Foundation calls with valid arguments.
        unsafe {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 1)?;
            let attrs = attrs.context("no attributes")?;
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
            let url = HSTRING::from(path.as_os_str());
            let r = MFCreateSourceReaderFromURL(&url, &attrs).context("cannot open the video")?;
            r.SetStreamSelection(ALL_STREAMS, false)?;
            Ok(r)
        }
    }

    fn seek(r: &IMFSourceReader, t: f64) -> Result<()> {
        let pv = PROPVARIANT::from((t.max(0.0) * 1e7) as i64);
        // SAFETY: GUID_NULL means a time in 100 ns units.
        unsafe { r.SetCurrentPosition(&GUID::zeroed(), &pv)? };
        Ok(())
    }

    impl VideoReader {
        fn open(path: &Path) -> Result<VideoReader> {
            let reader = reader(path)?;
            // SAFETY: media type calls on the selected stream.
            unsafe {
                reader.SetStreamSelection(FIRST_VIDEO, true)?;
                let native = reader.GetNativeMediaType(FIRST_VIDEO, 0)?;
                let (nw, nh) = unpack(native.GetUINT64(&MF_MT_FRAME_SIZE)?);
                // the visible picture may be smaller than the coded size (multiples of 16)
                let (mut w, mut h) = (nw, nh);
                let mut area = MFVideoArea::default();
                let mut got = 0u32;
                let bytes = std::slice::from_raw_parts_mut(
                    &mut area as *mut MFVideoArea as *mut u8,
                    std::mem::size_of::<MFVideoArea>(),
                );
                if native
                    .GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, bytes, Some(&mut got))
                    .is_ok()
                    && area.Area.cx > 0
                {
                    w = area.Area.cx as u32;
                    h = area.Area.cy as u32;
                }
                let fr = native
                    .GetUINT64(&MF_MT_FRAME_RATE)
                    .map(unpack)
                    .unwrap_or((30, 1));
                let fps = if fr.1 > 0 {
                    fr.0 as f64 / fr.1 as f64
                } else {
                    30.0
                };
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
                reader
                    .SetCurrentMediaType(FIRST_VIDEO, None, &t)
                    .context("cannot decode the video")?;
                let cur = reader.GetCurrentMediaType(FIRST_VIDEO)?;
                let (buf_w, buf_h) = unpack(cur.GetUINT64(&MF_MT_FRAME_SIZE)?);
                Ok(VideoReader {
                    reader,
                    buf_w,
                    buf_h,
                    w: w.min(buf_w),
                    h: h.min(buf_h),
                    frame_dur: 1.0 / fps.max(1.0),
                })
            }
        }

        /// Next frame, or None at the end.
        fn next(&self) -> Result<Option<Frame>> {
            // SAFETY: the sample buffer is locked while copying and unlocked afterwards.
            unsafe {
                loop {
                    let mut flags = 0u32;
                    let mut ts = 0i64;
                    let mut sample: Option<IMFSample> = None;
                    self.reader.ReadSample(
                        FIRST_VIDEO,
                        0,
                        None,
                        Some(&mut flags),
                        Some(&mut ts),
                        Some(&mut sample),
                    )?;
                    if flags & EOS != 0 {
                        return Ok(None);
                    }
                    let Some(sample) = sample else { continue };
                    let buf = sample.GetBufferByIndex(0)?;
                    let mut rgba = vec![0u8; (self.w * self.h * 4) as usize];
                    let row = (self.w * 4) as usize;
                    // The rows of the decoded buffer may be wider than the picture
                    // (aligned to 16 or 64 pixels): take the row length from the size
                    // of the buffer, not from the picture width.
                    let mut p: *mut u8 = std::ptr::null_mut();
                    let mut len = 0u32;
                    buf.Lock(&mut p, None, Some(&mut len))?;
                    let stride = stride_of(len as usize, self.buf_w as usize, self.h as usize);
                    if std::env::var_os("SC_PLAYER_DEBUG").is_some() {
                        eprintln!(
                            "buffer {}x{} picture {}x{} len {len} stride {stride}",
                            self.buf_w, self.buf_h, self.w, self.h
                        );
                    }
                    let rows = (len as usize / stride).min(self.h as usize);
                    for y in 0..rows {
                        let s = std::slice::from_raw_parts(p.add(y * stride), row);
                        rgba[y * row..(y + 1) * row].copy_from_slice(s);
                    }
                    buf.Unlock()?;
                    // BGRA to RGBA, opaque
                    for px in rgba.as_chunks_mut::<4>().0 {
                        px.swap(0, 2);
                        px[3] = 255;
                    }
                    return Ok(Some(Frame {
                        time: ts as f64 / 1e7,
                        width: self.w,
                        height: self.h,
                        rgba,
                    }));
                }
            }
        }

        /// The frame that covers `t` (decodes from the key frame before it).
        fn frame_covering(&self, t: f64) -> Result<Option<Frame>> {
            seek(&self.reader, t)?;
            let mut last = None;
            while let Some(f) = self.next()? {
                let done = f.time + self.frame_dur > t + 1e-6;
                last = Some(f);
                if done {
                    break;
                }
            }
            Ok(last)
        }
    }

    struct AudioReader {
        reader: IMFSourceReader,
    }

    impl AudioReader {
        fn open(path: &Path) -> Result<AudioReader> {
            let reader = reader(path)?;
            // SAFETY: media type calls on the selected stream.
            unsafe {
                reader.SetStreamSelection(FIRST_AUDIO, true)?;
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
                t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
                t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, CHANNELS as u32)?;
                reader
                    .SetCurrentMediaType(FIRST_AUDIO, None, &t)
                    .context("cannot decode the sound")?;
            }
            Ok(AudioReader { reader })
        }

        /// Next block: start time and interleaved PCM16 samples.
        fn next(&self) -> Result<Option<(f64, Vec<i16>)>> {
            // SAFETY: the buffer is locked while copying.
            unsafe {
                loop {
                    let mut flags = 0u32;
                    let mut ts = 0i64;
                    let mut sample: Option<IMFSample> = None;
                    self.reader.ReadSample(
                        FIRST_AUDIO,
                        0,
                        None,
                        Some(&mut flags),
                        Some(&mut ts),
                        Some(&mut sample),
                    )?;
                    if flags & EOS != 0 {
                        return Ok(None);
                    }
                    let Some(sample) = sample else { continue };
                    let buf = sample.ConvertToContiguousBuffer()?;
                    let mut p: *mut u8 = std::ptr::null_mut();
                    let mut len = 0u32;
                    buf.Lock(&mut p, None, Some(&mut len))?;
                    let s = std::slice::from_raw_parts(p as *const i16, len as usize / 2).to_vec();
                    buf.Unlock()?;
                    return Ok(Some((ts as f64 / 1e7, s)));
                }
            }
        }
    }

    /// Row length in bytes of a decoded BGRA buffer of `len` bytes: the width
    /// rounded up to 1, 16, 32 or 64 pixels, whichever gives whole rows (the
    /// decoder pads 554 × 414 to 560 × 416, for example).
    pub(super) fn stride_of(len: usize, w: usize, h: usize) -> usize {
        for align in [1, 16, 32, 64, 128] {
            let aw = w.div_ceil(align) * align;
            let s = aw * 4;
            if s > 0 && len.is_multiple_of(s) && (h..=h + 128).contains(&(len / s)) {
                return s;
            }
        }
        w * 4
    }

    /// Cuts a PCM block that starts at `t0` to the range `start..end`.
    fn clip(t0: f64, s: &[i16], start: f64, end: f64) -> &[i16] {
        let ch = CHANNELS as usize;
        let frames = s.len() / ch;
        let a = (((start - t0) * RATE as f64).round().max(0.0) as usize).min(frames);
        let b = (((end - t0) * RATE as f64).round().max(0.0) as usize).min(frames);
        if b <= a {
            &[]
        } else {
            &s[a * ch..b * ch]
        }
    }

    pub(super) fn probe(path: &Path) -> Result<Info> {
        let _mf = Mf::start()?;
        let v = VideoReader::open(path)?;
        // SAFETY: presentation attribute of the media source.
        let duration = unsafe {
            let pv = v
                .reader
                .GetPresentationAttribute(MEDIA_SOURCE, &MF_PD_DURATION)?;
            u64::try_from(&pv).unwrap_or(0) as f64 / 1e7
        };
        let has_audio = AudioReader::open(path).is_ok();
        Ok(Info {
            width: v.w,
            height: v.h,
            duration,
            fps: 1.0 / v.frame_dur,
            has_audio,
        })
    }

    fn lock(s: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
        s.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn video_thread(path: &Path, shared: &Mutex<Shared>) {
        let run = || -> Result<()> {
            let _mf = Mf::start()?;
            let v = VideoReader::open(path)?;
            loop {
                let (seek_to, want) = {
                    let mut s = lock(shared);
                    if s.quit {
                        return Ok(());
                    }
                    let seek_to = s.seek.take();
                    if seek_to.is_some() {
                        s.eof = false;
                    }
                    (seek_to, s.started.is_some() && s.frames.len() < 6 && !s.eof)
                };
                if let Some(t) = seek_to {
                    let f = v.frame_covering(t)?;
                    let mut s = lock(shared);
                    if s.seek.is_none() {
                        match f {
                            // shown at once, even though it may start a little before `t`
                            Some(mut f) => {
                                f.time = f.time.min(s.position());
                                s.frames.push_back(f);
                            }
                            None => s.eof = true,
                        }
                    }
                    continue;
                }
                if want {
                    let f = v.next()?;
                    let mut s = lock(shared);
                    if s.seek.is_some() {
                        continue;
                    }
                    match f {
                        Some(f) => s.frames.push_back(f),
                        None => s.eof = true,
                    }
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
        };
        if let Err(e) = run() {
            lock(shared).error = Some(format!("{e:#}"));
        }
    }

    pub(super) fn audio_thread(path: &Path, shared: &Mutex<Shared>) {
        if let Err(e) = play_audio(path, shared) {
            lock(shared).error = Some(format!("Sound: {e:#}"));
        }
    }

    fn play_audio(path: &Path, shared: &Mutex<Shared>) -> Result<()> {
        let _mf = Mf::start()?;
        let a = AudioReader::open(path)?;
        let ch = CHANNELS as usize;
        // SAFETY: WASAPI calls with valid arguments; the render buffer is written
        // only between GetBuffer and ReleaseBuffer.
        unsafe {
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let dev = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
            let fmt = WAVEFORMATEX {
                wFormatTag: 1, // PCM
                nChannels: CHANNELS,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * CHANNELS as u32 * 2,
                nBlockAlign: CHANNELS * 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                1_000_000, // 100 ms
                0,
                &fmt,
                None,
            )?;
            let render: IAudioRenderClient = client.GetService()?;
            let size = client.GetBufferSize()?;
            let mut generation = u64::MAX;
            let mut pending: VecDeque<i16> = VecDeque::new();
            let mut running = false;
            let mut eof = false;
            loop {
                let (quit, gen, playing, pos) = {
                    let s = lock(shared);
                    (s.quit, s.generation, s.started.is_some(), s.position())
                };
                if quit {
                    break;
                }
                if gen != generation {
                    generation = gen;
                    if running {
                        let _ = client.Stop();
                        let _ = client.Reset();
                        running = false;
                    }
                    pending.clear();
                    eof = false;
                    if playing {
                        seek(&a.reader, pos)?;
                        // skip what lies before the position
                        while let Some((t0, s)) = a.next()? {
                            let part = clip(t0, &s, pos, f64::MAX);
                            if !part.is_empty() {
                                pending.extend(part.iter().copied());
                                break;
                            }
                        }
                        client.Start()?;
                        running = true;
                    }
                }
                if !running {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    continue;
                }
                let free = size - client.GetCurrentPadding()?;
                if free > 0 {
                    while !eof && pending.len() < free as usize * ch {
                        match a.next()? {
                            Some((_, s)) => pending.extend(s),
                            None => eof = true,
                        }
                    }
                    let n = (pending.len() / ch).min(free as usize);
                    if n > 0 {
                        let p = render.GetBuffer(n as u32)? as *mut i16;
                        let out = std::slice::from_raw_parts_mut(p, n * ch);
                        for o in out.iter_mut() {
                            *o = pending.pop_front().unwrap_or(0);
                        }
                        render.ReleaseBuffer(n as u32, 0)?;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            let _ = client.Stop();
        }
        Ok(())
    }

    pub(super) fn frame_at(path: &Path, t: f64) -> Result<Frame> {
        let _mf = Mf::start()?;
        let v = VideoReader::open(path)?;
        v.frame_covering(t)?.context("no picture at this time")
    }

    pub(super) fn each_frame(
        path: &Path,
        start: f64,
        end: f64,
        f: &mut dyn FnMut(&Frame) -> Result<()>,
    ) -> Result<()> {
        let _mf = Mf::start()?;
        let v = VideoReader::open(path)?;
        seek(&v.reader, start)?;
        let mut prev: Option<Frame> = None;
        while let Some(fr) = v.next()? {
            if fr.time >= end {
                break;
            }
            if fr.time + v.frame_dur <= start + 1e-6 {
                prev = Some(fr);
                continue;
            }
            // the frame that is visible at `start` begins before it
            if let Some(mut p) = prev.take() {
                if fr.time > start + 1e-6 {
                    p.time = start;
                    f(&p)?;
                }
            }
            let mut fr = fr;
            fr.time = fr.time.max(start);
            f(&fr)?;
        }
        Ok(())
    }

    pub(super) fn save_mp4(
        src: &Path,
        dst: &Path,
        start: f64,
        end: f64,
        normalize: bool,
        cues: &[Cue],
        progress: &Progress,
    ) -> Result<()> {
        let info = probe(src)?;
        let _mf = Mf::start()?;
        let fps = info.fps.round().clamp(1.0, 120.0) as u32;
        let bitrate = sc_core::video::Quality::High.bitrate(info.width, info.height);
        let w = crate::video::imp::Writer::open_raw(
            dst,
            info.width,
            info.height,
            fps,
            bitrate,
            info.has_audio,
        )?;
        let total = (end - start).max(0.001);
        let result = (|| -> Result<()> {
            // The sink writer blocks when one stream runs far ahead of the other,
            // so sound and pictures are written in time order: the sound is decoded
            // first (it is small) and written in step with the frames.
            let mut sound: VecDeque<(i64, Vec<u8>, i64)> = VecDeque::new();
            if info.has_audio {
                let a = AudioReader::open(src)?;
                let gain = if normalize {
                    seek(&a.reader, start)?;
                    let mut peak = 0i32;
                    while let Some((t0, s)) = a.next()? {
                        if progress.cancelled() {
                            bail!("cancelled");
                        }
                        if t0 >= end {
                            break;
                        }
                        for v in clip(t0, &s, start, end) {
                            peak = peak.max((*v as i32).abs());
                        }
                    }
                    normalize_gain(peak as f32 / 32768.0)
                } else {
                    1.0
                };
                seek(&a.reader, start)?;
                let mut written = 0u64; // sample frames
                while let Some((t0, s)) = a.next()? {
                    if progress.cancelled() {
                        bail!("cancelled");
                    }
                    if t0 >= end {
                        break;
                    }
                    let part = clip(t0, &s, start, end);
                    if part.is_empty() {
                        continue;
                    }
                    let bytes: Vec<u8> = part
                        .iter()
                        .flat_map(|v| {
                            let x = (*v as f32 * gain).clamp(-32768.0, 32767.0) as i16;
                            x.to_le_bytes()
                        })
                        .collect();
                    let n = (part.len() / CHANNELS as usize) as u64;
                    let t = (written as f64 / RATE as f64 * 1e7) as i64;
                    let d = (n as f64 / RATE as f64 * 1e7) as i64;
                    sound.push_back((t, bytes, d));
                    written += n;
                }
            }
            let frame_dur = (1e7 / fps as f64) as i64;
            let mut bgra = Vec::new();
            each_frame(src, start, end, &mut |f: &Frame| {
                if progress.cancelled() {
                    bail!("cancelled");
                }
                let t = ((f.time - start) * 1e7) as i64;
                // sound up to a little past this frame
                while sound.front().is_some_and(|s| s.0 <= t + 2_000_000) {
                    if let Some((st, b, d)) = sound.pop_front() {
                        w.write_audio(&b, st, d)?;
                    }
                }
                bgra.clear();
                match subtitles::active(cues, f.time) {
                    Some(text) => {
                        let mut img = image::RgbaImage::from_raw(f.width, f.height, f.rgba.clone())
                            .context("bad frame")?;
                        subtitles::burn(&mut img, &text);
                        bgra.extend_from_slice(img.as_raw());
                    }
                    None => bgra.extend_from_slice(&f.rgba),
                }
                for px in bgra.as_chunks_mut::<4>().0 {
                    px.swap(0, 2);
                }
                w.write(&bgra, t, frame_dur)?;
                progress.set(f.time - start, total);
                Ok(())
            })?;
            for (st, b, d) in sound.drain(..) {
                w.write_audio(&b, st, d)?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => w.finish(),
            Err(e) => {
                drop(w);
                let _ = std::fs::remove_file(dst);
                Err(e)
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub(super) fn probe(_p: &Path) -> Result<Info> {
        anyhow::bail!("video playback needs Windows")
    }
    pub(super) fn video_thread(_p: &Path, _s: &Mutex<Shared>) {}
    pub(super) fn audio_thread(_p: &Path, _s: &Mutex<Shared>) {}
    pub(super) fn frame_at(_p: &Path, _t: f64) -> Result<Frame> {
        anyhow::bail!("video playback needs Windows")
    }
    pub(super) fn each_frame(
        _p: &Path,
        _a: f64,
        _b: f64,
        _f: &mut dyn FnMut(&Frame) -> Result<()>,
    ) -> Result<()> {
        anyhow::bail!("video playback needs Windows")
    }
    pub(super) fn save_mp4(
        _s: &Path,
        _d: &Path,
        _a: f64,
        _b: f64,
        _n: bool,
        _c: &[Cue],
        _p: &Progress,
    ) -> Result<()> {
        anyhow::bail!("video export needs Windows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn padded_rows() {
        assert_eq!(imp::stride_of(560 * 416 * 4, 554, 414), 560 * 4);
        assert_eq!(imp::stride_of(640 * 480 * 4, 640, 480), 640 * 4);
        assert_eq!(imp::stride_of(1920 * 1088 * 4, 1920, 1080), 1920 * 4);
    }

    #[test]
    fn clock_and_gain() {
        assert_eq!(clock(5.4), "0:00:05.40");
        assert_eq!(clock(3723.456), "1:02:03.46");
        assert_eq!(normalize_gain(0.0), 1.0);
        assert!((normalize_gain(0.5) - 1.78).abs() < 0.01);
        assert_eq!(normalize_gain(0.01), 10.0);
    }
}
