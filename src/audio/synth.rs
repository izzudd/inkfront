//! Procedural audio: every sound effect and the background music loop are synthesised
//! at startup as 16-bit mono WAV bytes. No asset files, no decoder, works the same on
//! Android and desktop.
//!
//! This module is pure math (no macroquad) so it can be unit-tested on any host.

use std::f32::consts::TAU;

pub const SR: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Click,
    Spawn,
    Hit,
    Heavy,
    Gold,
    Arrow,
    Shell,
    Tower,
    Buy,
    Error,
    Statue,
    Frenzy,
    Win,
    Lose,
}

pub const ALL_SFX: [Sfx; 14] = [
    Sfx::Click,
    Sfx::Spawn,
    Sfx::Hit,
    Sfx::Heavy,
    Sfx::Gold,
    Sfx::Arrow,
    Sfx::Shell,
    Sfx::Tower,
    Sfx::Buy,
    Sfx::Error,
    Sfx::Statue,
    Sfx::Frenzy,
    Sfx::Win,
    Sfx::Lose,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Saw,
}

#[inline]
fn wave_value(w: Wave, p: f32) -> f32 {
    match w {
        Wave::Sine => (p * TAU).sin(),
        Wave::Square => {
            if p < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Triangle => 4.0 * (p - 0.5).abs() - 1.0,
        Wave::Saw => 2.0 * p - 1.0,
    }
}

/// Add a swept tone into `out`. When `wrap` is true, samples past the end fold back to
/// the start so loops stay seamless.
#[allow(clippy::too_many_arguments)]
fn tone(
    out: &mut [f32],
    start: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    wave: Wave,
    vol: f32,
    decay: f32,
    vibrato_hz: f32,
    vibrato_depth: f32,
    wrap: bool,
) {
    let len = out.len();
    if len == 0 || dur <= 0.0 {
        return;
    }
    let s0 = (start * SR as f32) as i64;
    let n = ((dur * SR as f32) as i64).max(1);
    let mut phase = 0.0f32;
    for i in 0..n {
        let idx = s0 + i;
        let idx = if wrap {
            idx.rem_euclid(len as i64) as usize
        } else if idx < 0 || idx >= len as i64 {
            continue;
        } else {
            idx as usize
        };
        let t = i as f32 / n as f32;
        let tt = i as f32 / SR as f32;
        let mut f = f0 + (f1 - f0) * t;
        if vibrato_depth > 0.0 {
            f *= 1.0 + (tt * vibrato_hz * TAU).sin() * vibrato_depth;
        }
        phase = (phase + f / SR as f32).fract();
        let attack = (tt / 0.006).min(1.0);
        let release = ((dur - tt) / 0.015).clamp(0.0, 1.0);
        let env = attack * release * (-tt * decay).exp();
        out[idx] += wave_value(wave, phase) * vol * env;
    }
}

/// Add filtered noise (one-pole low-pass with a sweep from `lp0` to `lp1`).
#[allow(clippy::too_many_arguments)]
fn noise(out: &mut [f32], seed: u32, start: f32, dur: f32, vol: f32, decay: f32, lp0: f32, lp1: f32, wrap: bool) {
    let len = out.len();
    if len == 0 || dur <= 0.0 {
        return;
    }
    let s0 = (start * SR as f32) as i64;
    let n = ((dur * SR as f32) as i64).max(1);
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(1) | 1;
    let mut lp = 0.0f32;
    for i in 0..n {
        let idx = s0 + i;
        let idx = if wrap {
            idx.rem_euclid(len as i64) as usize
        } else if idx < 0 || idx >= len as i64 {
            continue;
        } else {
            idx as usize
        };
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let white = (state as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let t = i as f32 / n as f32;
        let c = (lp0 + (lp1 - lp0) * t).clamp(0.01, 0.99);
        lp += c * (white - lp);
        let tt = i as f32 / SR as f32;
        let attack = (tt / 0.002).min(1.0);
        let release = ((dur - tt) / 0.02).clamp(0.0, 1.0);
        out[idx] += lp * vol * attack * release * (-tt * decay).exp();
    }
}

fn make(dur: f32) -> Vec<f32> {
    vec![0.0; (dur * SR as f32).ceil() as usize]
}

/// Render one sound effect into a WAV byte buffer.
pub fn sfx_wav(sfx: Sfx) -> Vec<u8> {
    let mut out: Vec<f32> = match sfx {
        Sfx::Click => {
            let mut o = make(0.05);
            tone(&mut o, 0.0, 0.05, 1250.0, 900.0, Wave::Sine, 0.35, 70.0, 0.0, 0.0, false);
            noise(&mut o, 11, 0.0, 0.02, 0.12, 120.0, 0.5, 0.5, false);
            o
        }
        Sfx::Spawn => {
            let mut o = make(0.18);
            tone(&mut o, 0.0, 0.16, 420.0, 860.0, Wave::Sine, 0.34, 16.0, 0.0, 0.0, false);
            tone(&mut o, 0.0, 0.10, 210.0, 430.0, Wave::Triangle, 0.16, 22.0, 0.0, 0.0, false);
            o
        }
        Sfx::Hit => {
            let mut o = make(0.10);
            noise(&mut o, 3, 0.0, 0.09, 0.26, 42.0, 0.35, 0.2, false);
            tone(&mut o, 0.0, 0.08, 200.0, 130.0, Wave::Sine, 0.22, 45.0, 0.0, 0.0, false);
            o
        }
        Sfx::Heavy => {
            let mut o = make(0.20);
            tone(&mut o, 0.0, 0.18, 150.0, 65.0, Wave::Sine, 0.42, 16.0, 0.0, 0.0, false);
            noise(&mut o, 7, 0.0, 0.14, 0.2, 26.0, 0.18, 0.1, false);
            o
        }
        Sfx::Gold => {
            let mut o = make(0.22);
            tone(&mut o, 0.0, 0.09, 1046.5, 1046.5, Wave::Triangle, 0.28, 24.0, 0.0, 0.0, false);
            tone(&mut o, 0.07, 0.14, 1568.0, 1568.0, Wave::Triangle, 0.26, 20.0, 0.0, 0.0, false);
            o
        }
        Sfx::Arrow => {
            let mut o = make(0.12);
            noise(&mut o, 17, 0.0, 0.11, 0.22, 34.0, 0.12, 0.55, false);
            tone(&mut o, 0.0, 0.08, 950.0, 1500.0, Wave::Sine, 0.10, 40.0, 0.0, 0.0, false);
            o
        }
        Sfx::Shell => {
            let mut o = make(0.34);
            tone(&mut o, 0.0, 0.32, 115.0, 42.0, Wave::Sine, 0.48, 9.0, 0.0, 0.0, false);
            noise(&mut o, 23, 0.0, 0.28, 0.28, 13.0, 0.1, 0.06, false);
            o
        }
        Sfx::Tower => {
            let mut o = make(0.24);
            tone(&mut o, 0.0, 0.22, 222.0, 208.0, Wave::Square, 0.2, 18.0, 0.0, 0.0, false);
            tone(&mut o, 0.0, 0.2, 333.0, 310.0, Wave::Square, 0.14, 20.0, 0.0, 0.0, false);
            noise(&mut o, 29, 0.0, 0.12, 0.18, 40.0, 0.5, 0.3, false);
            o
        }
        Sfx::Buy => {
            let mut o = make(0.30);
            for (i, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() {
                tone(&mut o, i as f32 * 0.055, 0.12, *f, *f, Wave::Triangle, 0.26, 20.0, 0.0, 0.0, false);
            }
            o
        }
        Sfx::Error => {
            let mut o = make(0.22);
            tone(&mut o, 0.0, 0.1, 155.0, 145.0, Wave::Square, 0.26, 12.0, 0.0, 0.0, false);
            tone(&mut o, 0.1, 0.12, 130.0, 120.0, Wave::Square, 0.24, 12.0, 0.0, 0.0, false);
            o
        }
        Sfx::Statue => {
            let mut o = make(0.42);
            for (i, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() {
                tone(&mut o, i as f32 * 0.07, 0.2, *f, *f, Wave::Sine, 0.22, 14.0, 5.0, 0.004, false);
            }
            noise(&mut o, 31, 0.2, 0.2, 0.08, 18.0, 0.7, 0.3, false);
            o
        }
        Sfx::Frenzy => {
            let mut o = make(0.7);
            tone(&mut o, 0.0, 0.65, 98.0, 130.0, Wave::Saw, 0.28, 4.0, 5.5, 0.02, false);
            tone(&mut o, 0.02, 0.6, 147.0, 196.0, Wave::Saw, 0.16, 4.5, 5.5, 0.02, false);
            noise(&mut o, 37, 0.0, 0.5, 0.14, 6.0, 0.08, 0.2, false);
            o
        }
        Sfx::Win => {
            let mut o = make(1.05);
            for (i, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() {
                let t0 = i as f32 * 0.11;
                tone(&mut o, t0, 0.3, *f, *f, Wave::Triangle, 0.24, 8.0, 0.0, 0.0, false);
                tone(&mut o, t0, 0.3, *f * 0.5, *f * 0.5, Wave::Sine, 0.1, 8.0, 0.0, 0.0, false);
            }
            // final chord
            for f in [523.25f32, 659.25, 783.99, 1046.5] {
                tone(&mut o, 0.46, 0.56, f, f, Wave::Triangle, 0.16, 3.6, 4.0, 0.003, false);
            }
            o
        }
        Sfx::Lose => {
            let mut o = make(1.0);
            for (i, f) in [392.0f32, 311.13, 261.63, 196.0].iter().enumerate() {
                let t0 = i as f32 * 0.16;
                tone(&mut o, t0, 0.45, *f, *f * 0.98, Wave::Saw, 0.2, 4.2, 3.0, 0.004, false);
                tone(&mut o, t0, 0.45, *f * 0.5, *f * 0.5, Wave::Sine, 0.14, 4.2, 0.0, 0.0, false);
            }
            o
        }
    };
    // Soft clip so layered voices never crackle, then convert.
    for s in out.iter_mut() {
        *s = s.clamp(-1.0, 1.0);
    }
    wav_mono16(&out, SR)
}

fn normalize(samples: &mut [f32], peak: f32) {
    let max = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if max > 1e-6 {
        let k = peak / max;
        for s in samples.iter_mut() {
            *s *= k;
        }
    }
}

/// Background music: a 16-bar doodle-march loop in A minor at 108 BPM. Notes that run
/// past the end wrap around, so the loop is seamless.
pub fn music_wav() -> Vec<u8> {
    const BPM: f32 = 108.0;
    let beat = 60.0 / BPM;
    let bars = 16usize;
    let beats_total = bars * 4;
    let total = beat * beats_total as f32;
    let mut out = make(total);
    let len = out.len();
    let wrap = true;

    // Chords (two bars each): Am, F, C, G -> repeated twice.
    // Root, third, fifth as MIDI note numbers relative to the bass octave.
    let progression: [(f32, [f32; 3]); 4] = [
        (55.0, [69.0, 72.0, 76.0]),  // Am: A2 bass, A4 C5 E5
        (41.0, [65.0, 69.0, 72.0]),  // F : F2 bass, F4 A4 C5
        (48.0, [64.0, 67.0, 72.0]),  // C : C3 bass, E4 G4 C5
        (43.0, [67.0, 71.0, 74.0]),  // G : G2 bass, G4 B4 D5
    ];
    let midi = |n: f32| 440.0 * 2.0f32.powf((n - 69.0) / 12.0);

    // Melody: scale degrees per bar (A minor pentatonic: A C D E G). 0 = rest.
    let melody: [[f32; 8]; 16] = [
        [76.0, 0.0, 72.0, 76.0, 79.0, 0.0, 76.0, 0.0],
        [74.0, 72.0, 69.0, 0.0, 72.0, 0.0, 0.0, 0.0],
        [72.0, 0.0, 69.0, 72.0, 76.0, 0.0, 74.0, 0.0],
        [71.0, 69.0, 67.0, 0.0, 69.0, 0.0, 0.0, 0.0],
        [76.0, 0.0, 79.0, 0.0, 81.0, 0.0, 79.0, 76.0],
        [74.0, 0.0, 72.0, 0.0, 69.0, 0.0, 0.0, 0.0],
        [72.0, 74.0, 76.0, 0.0, 72.0, 0.0, 69.0, 0.0],
        [67.0, 69.0, 71.0, 0.0, 72.0, 0.0, 0.0, 0.0],
        [79.0, 0.0, 76.0, 79.0, 84.0, 0.0, 81.0, 0.0],
        [79.0, 76.0, 72.0, 0.0, 76.0, 0.0, 0.0, 0.0],
        [76.0, 0.0, 72.0, 0.0, 69.0, 0.0, 72.0, 0.0],
        [74.0, 72.0, 69.0, 0.0, 67.0, 0.0, 0.0, 0.0],
        [72.0, 0.0, 76.0, 0.0, 79.0, 0.0, 76.0, 0.0],
        [74.0, 0.0, 72.0, 0.0, 69.0, 0.0, 72.0, 0.0],
        [69.0, 0.0, 72.0, 0.0, 74.0, 0.0, 72.0, 0.0],
        [69.0, 0.0, 76.0, 0.0, 69.0, 0.0, 0.0, 0.0],
    ];

    for bar in 0..bars {
        let chord_idx = (bar / 2) % 4;
        let (bass_midi, chord) = progression[chord_idx];
        let bar_start = bar as f32 * 4.0 * beat;

        // Bass: root on beat 1 (long), root again on beat 3, passing fifth on 4-and.
        tone(&mut out, bar_start, beat * 1.4, midi(bass_midi), midi(bass_midi), Wave::Triangle, 0.23, 1.8, 0.0, 0.0, wrap);
        tone(&mut out, bar_start + beat * 2.0, beat * 0.9, midi(bass_midi), midi(bass_midi), Wave::Triangle, 0.19, 2.4, 0.0, 0.0, wrap);
        tone(&mut out, bar_start + beat * 3.0, beat * 0.45, midi(bass_midi + 7.0), midi(bass_midi + 7.0), Wave::Triangle, 0.15, 3.0, 0.0, 0.0, wrap);
        tone(&mut out, bar_start + beat * 3.5, beat * 0.45, midi(bass_midi + 12.0), midi(bass_midi + 12.0), Wave::Triangle, 0.12, 3.0, 0.0, 0.0, wrap);

        // Pad: soft chord held for the bar.
        for n in chord {
            tone(&mut out, bar_start, beat * 4.0, midi(n), midi(n), Wave::Sine, 0.055, 0.5, 3.0, 0.002, wrap);
            tone(&mut out, bar_start, beat * 4.0, midi(n + 0.08), midi(n + 0.08), Wave::Sine, 0.035, 0.5, 3.5, 0.002, wrap);
        }

        // Percussion: kick on 1 and 3, soft snare on 2 and 4, hats on eighths.
        for b in [0, 2] {
            let t0 = bar_start + b as f32 * beat;
            tone(&mut out, t0, 0.16, 95.0, 42.0, Wave::Sine, 0.26, 26.0, 0.0, 0.0, wrap);
        }
        for b in [1, 3] {
            let t0 = bar_start + b as f32 * beat;
            noise(&mut out, 101 + bar as u32, t0, 0.11, 0.12, 34.0, 0.55, 0.35, wrap);
        }
        for e in 0..8 {
            let t0 = bar_start + e as f32 * 0.5 * beat;
            let v = if e % 2 == 0 { 0.055 } else { 0.035 };
            noise(&mut out, 211 + bar as u32 * 7 + e as u32, t0, 0.045, v, 90.0, 0.85, 0.75, wrap);
        }

        // Melody: eighth notes for this bar.
        for (step, note) in melody[bar].iter().enumerate() {
            if *note <= 0.0 {
                continue;
            }
            let t0 = bar_start + step as f32 * 0.5 * beat;
            let f = midi(*note);
            let dur = if step % 2 == 0 { beat * 0.46 } else { beat * 0.4 };
            tone(&mut out, t0, dur, f, f, Wave::Sine, 0.18, 2.2, 4.5, 0.004, wrap);
            tone(&mut out, t0, dur * 0.8, f * 2.0, f * 2.0, Wave::Sine, 0.035, 4.0, 4.5, 0.004, wrap);
        }
    }

    normalize(&mut out, 0.82);
    wav_mono16(&out, SR)
}

/// 16-bit mono PCM WAV container.
pub fn wav_mono16(samples: &[f32], sr: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVE");
    v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&sr.to_le_bytes());
    v.extend_from_slice(&(sr * 2).to_le_bytes()); // byte rate
    v.extend_from_slice(&2u16.to_le_bytes()); // block align
    v.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(wav: &[u8]) -> Vec<i16> {
        wav[44..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect()
    }

    #[test]
    fn wav_header_is_valid() {
        let w = sfx_wav(Sfx::Click);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(&w[36..40], b"data");
        let data_len = u32::from_le_bytes([w[40], w[41], w[42], w[43]]) as usize;
        assert_eq!(data_len, w.len() - 44);
        assert_eq!(data_len % 2, 0);
    }

    #[test]
    fn every_sfx_is_audible_and_bounded() {
        for s in ALL_SFX {
            let w = sfx_wav(s);
            let pcm = samples(&w);
            assert!(pcm.len() > SR as usize / 30, "{:?} is too short", s);
            let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 3000, "{:?} is nearly silent (peak {})", s, peak);
            assert!(peak < 32767, "{:?} clips (peak {})", s, peak);
            let rms = (pcm.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / pcm.len() as f64).sqrt();
            assert!(rms > 500.0, "{:?} has almost no energy (rms {:.0})", s, rms);
        }
    }

    #[test]
    fn music_loop_is_long_and_seamless() {
        let w = music_wav();
        let pcm = samples(&w);
        let beat = 60.0 / 108.0;
        let expected = (beat * 64.0 * SR as f32) as usize;
        assert!((pcm.len() as i64 - expected as i64).abs() <= 4, "len {} vs {}", pcm.len(), expected);
        // seam continuity: the last and first samples should be close (no click)
        let diff = (pcm[0] as i32 - pcm[pcm.len() - 1] as i32).abs();
        assert!(diff < 2500, "loop seam click: {}", diff);
        let peak = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 8000 && peak < 32767);
        // loop is long enough to not feel repetitive: > 30 s
        assert!(pcm.len() as f32 / SR as f32 > 30.0);
    }
}
