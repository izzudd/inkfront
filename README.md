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
cargo run --release --example balance_report    # campaign curve with the ReferenceBot
cargo run --release --example sweep             # wall stage for maxed profiles
cargo run --release --example duel_matrix       # bot-vs-bot tactic matrix (balance evidence)
cargo run --release --example tune 80           # hp/damage multiplier search (1+4 ES)

# screenshot a screen under Xvfb (software GL)
scripts/shoot.sh battle              # -> shots/ink_battle.png

# Web (wasm32 -> docs/, served by GitHub Pages)
scripts/build_web.sh

# Android APK (NDK + SDK + JDK in $HOME/android-toolchain by default; builds with --features audio)
JAVA_HOME=$HOME/android-toolchain/jdk scripts/build_apk.sh
# -> dist/inkfront-1.0.4.apk  (arm64-v8a + armeabi-v7a, minSdk 24, targetSdk 34)
```

The APK is assembled by hand: Rust cdylib (`crate-type = ["cdylib", "rlib"]`, entry `quad_main` in
`src/android_entry.rs`) → NDK clang link with 16 KB page alignment → miniquad's `MainActivity.java`
and `QuadNative.java` plus our `InkBridge.java` (passes `filesDir` to the Rust save layer) → javac →
d8 → aapt2 link → zipalign → apksigner with a local keystore.

## Strategy (why one-class spam no longer wins)

Eight classes, three jobs each way round; every class has an answer:

- **Tank** (Golem, 426 hp at L1) soaks; put **damage** (Gunner, Wizard, Cannon, Angel, Goblin) behind him.
- **Area** (Wizard, Cannon) deletes cheap screens (Warrior, Ninja floods).
- **Abilities** by form: Ninja blades **burn**; Cannon -> Mortar shells and Wizard -> Archwizard
  meteors **burn** with splash; Black Wizard ice orbs **slow**, White Wizard wind orbs **shove**;
  Angel **scythes** cut through 2-4 enemies; Goblin lobs burning flasks (x0.55 vs keeps);
  the Archwizard and every Angel form **fly** (hover above a shadow, wing flap, and melee hits on
  them do 25% less). Burning/chilled units show flame ticks or an ice ring above their heads.
- **Raiders** (Ninja, Angel) ignore the front line and dive past tanks at your ranged units, so a
  tank without a screen or area protection gets its backline eaten.
- **Single-target bruiser** (Goblin) shreds tanks and castles but has no area damage and loses to
  swarms.
- The Color Tribe AI also picks counters to the board it sees from stage 20 (area vs clumps, raiders
  vs ranged lines, sustained dps vs walls).

Balance is verified with **bot-vs-bot duels** (`src/sim/duel.rs`): eight single-class spam tactics
and five compositions fight on a symmetric arena, producing a win-rate matrix. Targets: no spam
tactic beats the field, every spam is beaten by a composition >= 65% of the time, and no composition
is unbeatable. Before the rebalance one-class spam won 0.73-1.00 of its matchups; after it, every
class's spam is countered and the top compositions counter each other. `examples/tune.rs` is the
hyperparameter search (1+4 evolution strategy over hp/damage multipliers) that found the numbers.

| Harness metric | Before | After |
|---|---|---|
| Best single-class spam (level 5 / 10) | 0.73 / 0.92 (Ninja) | 0.65 / 0.66 (Dark Angel) |
| Every spam has a composition counter | no | yes (>= 65%) |
| Campaign, ReferenceBot | 1-74, avg attempts 1.12 | 40/40 stages at 8 attempts, avg 1.22, wall 66 |
| Bow share of player damage | ~21% | ~21% |

Full numbers and the research notes: `spec.md` §14; raw output: `cargo run --release --example
duel_matrix` and `balance_report`.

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
examples/                           balance_report, sweep, playtrace, duel_matrix, tune, dump_audio
tests/                              rules, progression, balance
```

## Controls & displays

- **Wide screens / tablets (v1.1.1):** the logical canvas follows the window (16:9 or wider grows
  sideways, narrower grows taller), so there are no dark side bars: the HUD stretches to the edges
  and the lane shows more of the 2048 px field at once.
- **Panning:** swipe / drag the lane, drag the minimap, tap the `<` `>` arrows (one tap = ~half a
  screen), or use Left/Right keys (they aim instead while the bow is in MANUAL mode). Desktop also
  supports A/D and the mouse wheel.

![Wide screen battle (20:9)](shots/ink_wide_clash.png)
