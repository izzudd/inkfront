fn main() {
    let dir = "/tmp/ink_audio";
    std::fs::create_dir_all(dir).unwrap();
    for s in inkfront::audio::synth::ALL_SFX {
        let w = inkfront::audio::synth::sfx_wav(s);
        std::fs::write(format!("{}/{:?}.wav", dir, s), &w).unwrap();
    }
    let m = inkfront::audio::synth::music_wav();
    std::fs::write(format!("{}/music.wav", dir), &m).unwrap();
    println!("wrote {} bytes music", m.len());
}
