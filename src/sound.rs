//! A short keypad click. Audio is initialized only on the first audible key.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const CLICK: &[u8] = include_bytes!("../assets/key.wav");

#[cfg(windows)]
pub fn play() {
    use windows_sys::Win32::Media::Audio::{PlaySoundA, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

    // SAFETY: the embedded WAV remains valid throughout asynchronous playback.
    unsafe {
        PlaySoundA(
            CLICK.as_ptr(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[cfg(target_os = "macos")]
pub fn play() {
    use objc2::{rc::Retained, AnyThread};
    use objc2_app_kit::NSSound;
    use objc2_foundation::NSData;

    thread_local! {
        static SOUND: Option<Retained<NSSound>> =
            NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(CLICK));
    }
    SOUND.with(|sound| {
        if let Some(sound) = sound {
            sound.stop();
            sound.play();
        }
    });
}

#[cfg(target_os = "linux")]
pub fn play() {
    use std::sync::{mpsc, OnceLock};

    // Opening and draining the device can block. Keep at most one pending
    // click so rapid typing or an unavailable device never delays the UI.
    static PLAYER: OnceLock<mpsc::SyncSender<()>> = OnceLock::new();
    let player = PLAYER.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(1);
        let _ = std::thread::Builder::new()
            .name("key-sounds".into())
            .spawn(move || play_linux(rx));
        tx
    });
    let _ = player.try_send(());
}

#[cfg(target_os = "linux")]
fn play_linux(rx: std::sync::mpsc::Receiver<()>) -> Option<()> {
    use std::ffi::{c_char, c_int, c_uint, c_void};
    type Pcm = *mut c_void;
    type Open = unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int;
    type Configure =
        unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
    type Write = unsafe extern "C" fn(Pcm, *const c_void, usize) -> isize;
    type Control = unsafe extern "C" fn(Pcm) -> c_int;

    // The bundled PCM WAV has a 44-byte header and mono 16-bit LE samples.
    let samples = &CLICK[44..];
    const S16_LE: c_int = 2;
    const RW_INTERLEAVED: c_int = 3;
    // SAFETY: resolve the stable ALSA ABI before opening a device. All handles
    // stay on this thread, are closed after use, and never outlive the library.
    unsafe {
        let alsa = libloading::Library::new("libasound.so.2").ok()?;
        let open = alsa.get::<Open>(b"snd_pcm_open").ok()?;
        let configure = alsa.get::<Configure>(b"snd_pcm_set_params").ok()?;
        let write = alsa.get::<Write>(b"snd_pcm_writei").ok()?;
        let drain = alsa.get::<Control>(b"snd_pcm_drain").ok()?;
        let close = alsa.get::<Control>(b"snd_pcm_close").ok()?;
        while rx.recv().is_ok() {
            let mut pcm = std::ptr::null_mut();
            if open(&mut pcm, c"default".as_ptr(), 0, 0) < 0 {
                continue;
            }
            if configure(pcm, S16_LE, RW_INTERLEAVED, 1, 48_000, 1, 40_000) >= 0 {
                write(pcm, samples.as_ptr().cast(), samples.len() / 2);
                drain(pcm);
            }
            close(pcm);
        }
    }
    Some(())
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn play() {}
