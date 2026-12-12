//! Sound capture with WASAPI (VREQ-09): loopback of the default output
//! ("system sound") and a microphone. Both deliver 48 kHz stereo float
//! samples into a shared buffer; the recorder mixes them.

use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub const RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;

/// A microphone that can be chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// Where a source takes its sound from.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// What the default output device plays.
    System,
    /// A microphone; empty id = default microphone.
    Microphone(String),
}

/// A running capture; samples (interleaved stereo) collect in `buffer`.
pub struct Source {
    pub buffer: Arc<Mutex<Vec<f32>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    /// Loopback delivers nothing while nothing plays; such gaps are silence.
    pub fill_gaps: bool,
}

impl Source {
    /// Starts capturing; fails if the device cannot be opened.
    pub fn start(input: Input) -> Result<Source> {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<Result<()>>();
        let (b, s, i) = (buffer.clone(), stop.clone(), input.clone());
        let thread = std::thread::Builder::new()
            .name("audio-capture".into())
            .spawn(move || imp::run(i, b, s, tx))?;
        match rx.recv() {
            Ok(Ok(())) => Ok(Source {
                buffer,
                stop,
                thread: Some(thread),
                fill_gaps: input == Input::System,
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                let _ = thread.join();
                anyhow::bail!("sound capture ended unexpectedly")
            }
        }
    }

    /// Takes up to `n` samples (not frames) from the buffer.
    pub fn take(&self, n: usize) -> Vec<f32> {
        match self.buffer.lock() {
            Ok(mut b) => {
                let k = n.min(b.len());
                b.drain(..k).collect()
            }
            Err(_) => Vec::new(),
        }
    }

    pub fn available(&self) -> usize {
        self.buffer.lock().map(|b| b.len()).unwrap_or(0)
    }

    pub fn clear(&self) {
        if let Ok(mut b) = self.buffer.lock() {
            b.clear();
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Lists the active microphones.
pub fn microphones() -> Vec<Device> {
    imp::microphones().unwrap_or_default()
}

/// Mixes sources sample by sample with gains, clamped to -1..1.
pub fn mix(parts: &[(Vec<f32>, f32)], n: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; n];
    for (p, g) in parts {
        for (o, s) in out.iter_mut().zip(p.iter()) {
            *o += s * g;
        }
    }
    for o in &mut out {
        *o = o.clamp(-1.0, 1.0);
    }
    out
}

/// Float samples to 16-bit little-endian PCM bytes.
pub fn to_pcm16(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::sync::mpsc::Sender;
    use windows::core::PCWSTR;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED, STGM_READ,
    };

    fn enumerator() -> Result<IMMDeviceEnumerator> {
        // SAFETY: COM is initialized on the calling thread.
        Ok(unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? })
    }

    pub(super) fn microphones() -> Result<Vec<Device>> {
        // SAFETY: COM calls on this thread; strings are freed after copying.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let list = (|| -> Result<Vec<Device>> {
                let col = enumerator()?.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
                let mut out = Vec::new();
                for i in 0..col.GetCount()? {
                    let dev = col.Item(i)?;
                    let idp = dev.GetId()?;
                    let id = idp.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(idp.0 as *const _));
                    let name = dev
                        .OpenPropertyStore(STGM_READ)
                        .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
                        .map(|v| v.to_string())
                        .unwrap_or_else(|_| id.clone());
                    out.push(Device { id, name });
                }
                Ok(out)
            })();
            CoUninitialize();
            list
        }
    }

    pub(super) fn run(
        input: Input,
        buffer: Arc<Mutex<Vec<f32>>>,
        stop: Arc<AtomicBool>,
        ready: Sender<Result<()>>,
    ) {
        // SAFETY: COM is initialized and released on this thread.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        if let Err(e) = capture(&input, &buffer, &stop, &ready) {
            let _ = ready.send(Err(e));
        }
        // SAFETY: matches CoInitializeEx above.
        unsafe { CoUninitialize() };
    }

    fn capture(
        input: &Input,
        buffer: &Mutex<Vec<f32>>,
        stop: &AtomicBool,
        ready: &Sender<Result<()>>,
    ) -> Result<()> {
        // SAFETY: WASAPI calls with valid arguments; the packet pointer is read
        // only between GetBuffer and ReleaseBuffer.
        unsafe {
            let en = enumerator()?;
            let (dev, loopback) = match input {
                Input::System => (en.GetDefaultAudioEndpoint(eRender, eConsole)?, true),
                Input::Microphone(id) if id.is_empty() => {
                    (en.GetDefaultAudioEndpoint(eCapture, eConsole)?, false)
                }
                Input::Microphone(id) => {
                    let w: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
                    (en.GetDevice(PCWSTR(w.as_ptr()))?, false)
                }
            };
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
            let fmt = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
                nChannels: CHANNELS,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * CHANNELS as u32 * 4,
                nBlockAlign: CHANNELS * 4,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            let mut flags =
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            if loopback {
                flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
            }
            // 200 ms buffer in 100 ns units
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, &fmt, None)?;
            let cap: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            let _ = ready.send(Ok(()));
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(10));
                loop {
                    let n = cap.GetNextPacketSize()?;
                    if n == 0 {
                        break;
                    }
                    let mut data: *mut u8 = std::ptr::null_mut();
                    let mut frames = 0u32;
                    let mut fl = 0u32;
                    cap.GetBuffer(&mut data, &mut frames, &mut fl, None, None)?;
                    let count = frames as usize * CHANNELS as usize;
                    if let Ok(mut b) = buffer.lock() {
                        if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                            b.extend(std::iter::repeat_n(0.0, count));
                        } else {
                            let s = std::slice::from_raw_parts(data as *const f32, count);
                            b.extend_from_slice(s);
                        }
                        // never keep more than 5 seconds if nobody reads
                        let max = RATE as usize * CHANNELS as usize * 5;
                        if b.len() > max {
                            let cut = b.len() - max;
                            b.drain(..cut);
                        }
                    }
                    cap.ReleaseBuffer(frames)?;
                }
            }
            let _ = client.Stop();
            Ok(())
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub(super) fn microphones() -> Result<Vec<Device>> {
        Ok(Vec::new())
    }
    pub(super) fn run(
        _i: Input,
        _b: Arc<Mutex<Vec<f32>>>,
        _s: Arc<AtomicBool>,
        ready: std::sync::mpsc::Sender<Result<()>>,
    ) {
        let _ = ready.send(Err(anyhow::anyhow!("sound capture needs Windows")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_and_pcm() {
        let m = mix(&[(vec![0.5, -0.5, 0.9], 1.0), (vec![0.25, 0.25], 2.0)], 4);
        assert_eq!(m, vec![1.0, 0.0, 0.9, 0.0]);
        assert_eq!(
            to_pcm16(&[1.0, -1.0, 0.0]),
            vec![0xff, 0x7f, 0x01, 0x80, 0, 0]
        );
    }
}
