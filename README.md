# INKFRONT

**INKFRONT — Endless Doodle War** is an endless, one-thumb lane-push tower defense game for Android
written in Rust with [macroquad](https://macroquad.rs). It is a loving tribute to **Cartoon Wars 1**
(Gamevil, 2010): your Black & White doodle tribe marches from its castle on the left against the
Color Tribe on the right, while you spend mana on unit cards and fire the tower bow.

**No ads, no in-app purchases, no energy timers, no loot boxes.** Gems come only from clearing new
stages; everything is earnable by playing.

## What's in the game

- **8 unit classes × 3 tier forms** (Warrior → Veteran Warrior → Robin Hood, Ninja → Shadow → Storm,
  Gunner → Rifleman → Gatling, Cannon → Mortar → Siege Mortar, Black Wizard → White Wizard →
  Archwizard, Dark Angel → White Angel → Sky Angel, Stone Golem → Veteran → Colossus,
  Green Goblin → Hobgoblin → Goblin King). Levels 1–10, tier changes at 5 and 19→10 "ascension".
- **Mana economy**: regenerating mana, per-card cooldowns, and the in-battle **Mana Statue** that
  trades mana for higher regen/cap.
- **Tower bow**: auto-aim by default, or tap AUTO and drag the aim slider to lob arrows manually.
- **Endless ladder**: every stage scales enemy HP/damage/tower/mana and cycles four enemy tempos
  (Balanced, Swarm, Siege, Elite). From 150 s into a battle the Color Tribe goes **enraged** and hits
  harder, so stalled fights resolve.
- **Meta progression**: 8 permanent lines (bow power/speed/range, castle HP, mana max/regen, gold
  gain, cooldown) to level 20, unit levels with gold, unlocks and tier-3 ascensions with gems.
- **Loadout**: pick 6 of your unlocked units to bring into battle.
- **Save**: one JSON profile, autosaved, atomic writes, corrupt files are backed up not lost.
- **Audio**: 14 synthesised sound effects (deploy, hits, arrows, cannon blasts, loot, statue, frenzy,
  victory/defeat) and a 35 s looping chiptune soundtrack, all generated on-device at startup as WAV
  bytes (no asset files, no downloads).
- **Settings** (title screen → SETTINGS): toggle **Sound Effects**, **Music** and **Screen Shake**;
  saved to the profile and respected everywhere (shake is skipped in the renderer, audio is gated in
  the mixer).

## Controls (touch / mouse)

- Tap a unit card to spend mana and deploy it (desktop shortcut: keys 1–6).
- Tap the bow panel to switch AUTO / MANUAL; in MANUAL drag the slider to aim.
- Tap MANA STATUE to buy the next temporary level.
- 1x/2x speed and pause at the top-right. Pause offers RETREAT (counts as a defeat, keeps looted gold).
- Esc pauses / goes back on desktop.
- Title screen: PLAY, UPGRADES, SETTINGS, HOW TO PLAY.

## Play in the browser

**https://izzudd.github.io/inkfront/** (repo: https://github.com/izzudd/inkfront) — the same game
compiled to WebAssembly: synthesised sound effects and music, and progress saved in the browser's
`localStorage` (survives a page refresh; append `?reset=1` to the URL to wipe the save).

Keyboard shortcuts (web only, the matching key tabs are drawn on the HUD controls):

- `1`–`6` — deploy the unit in that loadout slot
- `A` — toggle the bow between AUTO and MANUAL
- `Left` / `Right` — nudge the aim angle while in MANUAL
- `U` — buy the next Mana Statue level
- `F` — toggle 1x / 2x speed
- `P` or `Esc` — pause / resume


Everything is self-contained; no Android Studio or Gradle is used.

```bash
# native developer build + tests (needs a linker; this box uses Zig as `zigcc`, see .cargo/config.toml)
cargo test
cargo run --release            # silent: the `audio` feature is off on desktop (needs ALSA headers)
cargo build --release --features audio   # desktop with sound, if alsa-lib dev headers exist

# balance evidence
cargo run --release --example balance_report
cargo run --release --example sweep

# screenshot a screen under Xvfb (software GL)
scripts/shoot.sh battle              # -> shots/ink_battle.png

# Web (wasm32 -> docs/, served by GitHub Pages)
scripts/build_web.sh

# Android APK (NDK + SDK + JDK in $HOME/android-toolchain by default; builds with --features audio)
JAVA_HOME=$HOME/android-toolchain/jdk scripts/build_apk.sh
# -> dist/inkfront-1.0.2.apk  (arm64-v8a + armeabi-v7a, minSdk 24, targetSdk 34)
```

The APK is assembled by hand: Rust cdylib (`crate-type = ["cdylib", "rlib"]`, entry `quad_main` in
`src/android_entry.rs`) → NDK clang link with 16 KB page alignment → miniquad's `MainActivity.java`
and `QuadNative.java` plus our `InkBridge.java` (passes `filesDir` to the Rust save layer) → javac →
d8 → aapt2 link → zipalign → apksigner with a local keystore.

## Balance snapshot (ReferenceBot, no replays)

| Metric | Value |
|---|---|
| Cleared stages | 1–74 (first-try 69/74, avg attempts 1.12 for stages 4–60) |
| Battle time through stage 50 | 2.2 h (battles 60–140 s) |
| Bow share of player damage | ~21% |
| Everything maxed at | ~stage 65–70 |
| Unit efficiency spread | 1.39× (all 8 within ±18% of mean) |

Full numbers: `spec.md` §13 and the `balance_report` output.

## Screenshots

`shots/ink_title.png`, `shots/ink_stage.png`, `shots/ink_shop.png`, `shots/ink_shop2.png`,
`shots/ink_battle.png`, `shots/ink_pause.png`, `shots/ink_result.png`, `shots/ink_defeat.png`,
`shots/ink_help.png`, `shots/ink_settings.png`.

## Layout

```
spec.md  plan.md  tasks.md          design, architecture, task board
src/data/                           balance tables, stage ladder, save profile
src/sim/                            deterministic 60 Hz battle sim, enemy AI, ReferenceBot
src/app/                            screen state machine, battle session, UI helpers
src/render/                         theme, hand-drawn primitives, doodle art, HUD, screens, shop
src/audio.rs, src/audio/synth.rs    procedural SFX + music synthesis and playback (feature `audio`)
src/storage.rs                      profile persistence (desktop + Android JNI bridge)
src/android_entry.rs                Android entry (`quad_main`) + JNI bridge symbol
src/web_entry.rs, src/platform.rs   wasm entry (`main`) and the shared Android/web frame loop
web/, docs/                         page template, vendored macroquad JS loader, built web game
android/                            manifest, Java bridge, launcher icons
scripts/                            build_apk.sh, shoot.sh, make_icon.py
examples/                           balance_report, sweep, playtrace
tests/                              rules, progression, balance
```
