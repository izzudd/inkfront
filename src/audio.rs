//! Sound effects and background music.
//!
//! All audio is synthesised at startup (see `audio::synth`) and played through
//! macroquad's audio backend when the `audio` cargo feature is on. Desktop dev builds
//! (and `cargo test`) compile without the feature, where this becomes a silent no-op.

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

    /// Call once per frame: starts or stops the music loop to match the setting.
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

    /// `load_sound_from_bytes` is async, but on Android/native it resolves on the first
    /// poll. Drive it with a no-op waker instead of pulling in an executor crate.
    fn poll_ready<F: Future>(fut: F) -> Option<F::Output> {
        fn noop(_: *const ()) {}
        fn clone(p: *const ()) -> RawWaker {
            RawWaker::new(p, &VTABLE)
        }
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
        let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
        let mut cx = Context::from_waker(&waker);
        let mut fut: Pin<Box<F>> = Box::pin(fut);
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => Some(v),
            Poll::Pending => None,
        }
    }

    pub struct Engine {
        sounds: Vec<Option<Sound>>,
        music: Option<Sound>,
        music_playing: bool,
        last_play: [f64; 14],
        ready: bool,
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
                sounds: Vec::new(),
                music: None,
                music_playing: false,
                last_play: [-10.0; 14],
                ready: false,
            };
            e.load();
            e
        }

        fn load(&mut self) {
            let mut loaded: Vec<Option<Sound>> = Vec::with_capacity(ALL_SFX.len());
            for (i, sfx) in ALL_SFX.iter().enumerate() {
                let wav = synth::sfx_wav(*sfx);
                let s = poll_ready(load_sound_from_bytes(&wav)).and_then(|r| r.ok());
                if s.is_none() {
                    eprintln!("inkfront audio: could not load sfx {}", i);
                }
                loaded.push(s);
            }
            self.sounds = loaded;
            let wav = synth::music_wav();
            self.music = poll_ready(load_sound_from_bytes(&wav)).and_then(|r| r.ok());
            self.ready = true;
        }

        pub fn play(&mut self, sfx: Sfx) {
            if !self.ready {
                return;
            }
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
            let Some(music) = self.music.as_ref() else {
                return;
            };
            if on && !self.music_playing {
                play_sound(
                    music,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.34,
                    },
                );
                self.music_playing = true;
            } else if !on && self.music_playing {
                stop_sound(music);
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
