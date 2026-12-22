//! Sound effects and background music.
//!
//! All audio is synthesised at startup (see `audio::synth`) and played through
//! macroquad's audio backend when the `audio` cargo feature is on (Android, web, and desktop
//! builds that have ALSA headers). Without the feature this becomes a silent no-op.
//!
//! Loading differs per platform: native decodes synchronously, while the browser decodes in
//! the background, so on wasm every sound is a future polled once per frame from `tick()`.

pub mod synth;

pub use synth::Sfx;

pub struct Audio {
    sound_on: bool,
    music_on: bool,
    #[cfg(feature = "audio")]
    engine: imp::Engine,
}

impl Audio {
    pub fn new(sound_on: bool, music_on: bool) -> Audio {
        #[cfg(feature = "audio")]
        let engine = imp::Engine::new();
        Audio {
            sound_on,
            music_on,
            #[cfg(feature = "audio")]
            engine,
        }
    }

    pub fn set_sound(&mut self, on: bool) {
        self.sound_on = on;
    }

    pub fn set_music(&mut self, on: bool) {
        self.music_on = on;
    }

    /// Play a sound effect if sound is enabled (rate-limited per effect internally).
    pub fn play(&mut self, sfx: Sfx) {
        if !self.sound_on {
            return;
        }
        #[cfg(feature = "audio")]
        self.engine.play(sfx);
        #[cfg(not(feature = "audio"))]
        let _ = sfx;
    }

    /// Call once per frame: advances pending loads and starts or stops the music loop to
    /// match the setting.
    pub fn update_music(&mut self) {
        #[cfg(feature = "audio")]
        self.engine.set_music(self.music_on);
        #[cfg(not(feature = "audio"))]
        let _ = self.music_on;
    }
}

#[cfg(feature = "audio")]
mod imp {
    use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    use super::synth::{self, Sfx, ALL_SFX};

    fn noop_waker() -> Waker {
        fn noop(_: *const ()) {}
        fn clone(p: *const ()) -> RawWaker {
            RawWaker::new(p, &VTABLE)
        }
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
        unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
    }

    /// Poll a future once. On native/Android `load_sound_from_bytes` resolves on the first
    /// poll, so no executor is needed.
    fn poll_ready<F: Future>(fut: &mut Pin<Box<F>>) -> Option<F::Output> {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => Some(v),
            Poll::Pending => None,
        }
    }

    pub struct Engine {
        sounds: Vec<Option<Sound>>,
        music: Option<Sound>,
        music_playing: bool,
        music_wanted: bool,
        last_play: [f64; 14],
        /// wasm only: sound loads that are waiting for the browser to finish decoding.
        #[cfg(target_arch = "wasm32")]
        pending: Vec<(usize, Pin<Box<dyn Future<Output = Option<Sound>>>>)>,
        #[cfg(target_arch = "wasm32")]
        music_pending: Option<Pin<Box<dyn Future<Output = Option<Sound>>>>>,
    }

    fn min_gap(sfx: Sfx) -> f64 {
        match sfx {
            Sfx::Hit => 0.045,
            Sfx::Heavy => 0.06,
            Sfx::Gold => 0.055,
            Sfx::Arrow => 0.055,
            Sfx::Tower => 0.05,
            Sfx::Click => 0.03,
            Sfx::Spawn => 0.04,
            _ => 0.03,
        }
    }

    impl Engine {
        pub fn new() -> Engine {
            let mut e = Engine {
                sounds: (0..ALL_SFX.len()).map(|_| None).collect(),
                music: None,
                music_playing: false,
                music_wanted: false,
                last_play: [-10.0; 14],
                #[cfg(target_arch = "wasm32")]
                pending: Vec::new(),
                #[cfg(target_arch = "wasm32")]
                music_pending: None,
            };
            #[cfg(not(target_arch = "wasm32"))]
            e.load_sync();
            #[cfg(target_arch = "wasm32")]
            e.start_async();
            e
        }

        /// Native / Android: decode every WAV right now.
        #[cfg(not(target_arch = "wasm32"))]
        fn load_sync(&mut self) {
            for (i, sfx) in ALL_SFX.iter().enumerate() {
                let wav = synth::sfx_wav(*sfx);
                let mut fut = Box::pin(load_sound_from_bytes(&wav));
                let sound = poll_ready(&mut fut).and_then(|r| r.ok());
                if sound.is_none() {
                    eprintln!("inkfront audio: could not load sfx {}", i);
                }
                self.sounds[i] = sound;
            }
            let wav = synth::music_wav();
            let mut fut = Box::pin(load_sound_from_bytes(&wav));
            self.music = poll_ready(&mut fut).and_then(|r| r.ok());
        }

        /// Web: hand the WAV bytes to the browser's Web Audio decoder and keep a future for
        /// each sound. `load_sound_from_bytes` holds on to its input slice across frames, so
        /// the buffers are leaked once (about 1.6 MB for the music loop plus the effects).
        #[cfg(target_arch = "wasm32")]
        fn start_async(&mut self) {
            for (i, sfx) in ALL_SFX.iter().enumerate() {
                let wav: &'static [u8] = Box::leak(synth::sfx_wav(*sfx).into_boxed_slice());
                self.pending.push((i, Box::pin(async move { load_sound_from_bytes(wav).await.ok() })));
            }
            let wav: &'static [u8] = Box::leak(synth::music_wav().into_boxed_slice());
            self.music_pending = Some(Box::pin(async move { load_sound_from_bytes(wav).await.ok() }));
        }

        /// Advance pending decode futures (wasm). A no-op on native.
        fn tick(&mut self) {
            #[cfg(target_arch = "wasm32")]
            {
                let waker = noop_waker();
                let mut cx = Context::from_waker(&waker);
                let mut i = 0;
                while i < self.pending.len() {
                    match self.pending[i].1.as_mut().poll(&mut cx) {
                        Poll::Ready(res) => {
                            let (idx, _) = self.pending.remove(i);
                            self.sounds[idx] = res;
                        }
                        Poll::Pending => i += 1,
                    }
                }
                if let Some(fut) = self.music_pending.as_mut() {
                    if let Poll::Ready(res) = fut.as_mut().poll(&mut cx) {
                        self.music_pending = None;
                        self.music = res;
                    }
                }
            }
        }

        pub fn play(&mut self, sfx: Sfx) {
            self.tick();
            let Some(idx) = ALL_SFX.iter().position(|s| *s == sfx) else {
                return;
            };
            let now = macroquad::time::get_time();
            if now - self.last_play[idx] < min_gap(sfx) {
                return;
            }
            if let Some(Some(sound)) = self.sounds.get(idx) {
                self.last_play[idx] = now;
                let volume = match sfx {
                    Sfx::Click => 0.45,
                    Sfx::Hit => 0.35,
                    Sfx::Arrow => 0.4,
                    Sfx::Gold => 0.5,
                    _ => 0.6,
                };
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume,
                    },
                );
            }
        }

        pub fn set_music(&mut self, on: bool) {
            self.music_wanted = on;
            self.tick();
            let Some(music) = self.music.clone() else {
                return;
            };
            if self.music_wanted && !self.music_playing {
                play_sound(
                    &music,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.34,
                    },
                );
                self.music_playing = true;
            } else if !self.music_wanted && self.music_playing {
                stop_sound(&music);
                self.music_playing = false;
            }
        }
    }
}

#[cfg(not(feature = "audio"))]
mod imp {
    /// Silent fallback used by desktop dev builds built without the `audio` feature.
    pub struct Engine;
    impl Engine {
        pub fn new() -> Engine {
            Engine
        }
        pub fn play(&mut self, _sfx: super::Sfx) {}
        pub fn set_music(&mut self, _on: bool) {}
    }
}
