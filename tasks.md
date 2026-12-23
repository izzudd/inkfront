# INKFRONT — Task Board

Legend: `[ ]` todo · `[~]` in progress · `[x]` done & verified

## P0 — Toolchain
- [x] Install Zig 0.17.1 under ~/.local/opt for native linking (cargo test / desktop build)
- [x] Install rustup + stable + android targets (aarch64, armv7, x86_64)
- [x] Install JDK 17, Android cmdline-tools, NDK 27.2, build-tools 34.0.0, platform 34
- [x] Install cargo-apk (superseded: replaced by a hand-rolled APK pipeline)
- [x] Prove `cargo test` links on native via zig wrapper
- [x] Prove APK packaging end-to-end (bootstrap APK → final game APK)

## P1 — Data & Simulation (pure Rust, no macroquad)
- [x] Cargo.toml (package metadata, features, cdylib+rlib), lib/bin split
- [x] `data/units.rs` — 8 units, tiers, stat math, level/ascend costs, gold value
- [x] `data/upgrades.rs` — 8 meta lines, costs, effects, bow breakpoints, mana statue table
- [x] `data/stages.rs` — scaling formulas, tempo cycle, roster schedule, rewards, frenzy
- [x] `data/profile.rs` — Profile, serde defaults, battle-result application, loadout rules
- [x] `sim/types.rs` — Team, Outcome, SimEvent, layout constants
- [x] `sim/mod.rs` — Battle state, fixed step, public player API
- [x] `sim/spawn.rs` — mana regen, statue, cooldowns, spawn caps, loadout check
- [x] `sim/combat.rs` — targeting, melee, splash, deaths, gold, tower damage, frenzy
- [x] `sim/projectile.rs` — homing + arcing shells, splash
- [x] `sim/bow.rs` — auto-aim ballistic solve, manual angle, arrows, pierce/blast breakpoints
- [x] `sim/ai.rs` — tempo-weighted enemy spending
- [x] `tests/rules.rs` — 11 tests: mana, cooldown, cap, victory, bow, statue, determinism
- [x] `tests/progression.rs` — 9 tests: cost tables, gem budget, unlocks, loadout

## P2 — Balance
- [x] `sim/bot.rs` — ReferenceBot (battle policy + value-per-gold upgrade policy + unit probe)
- [x] `examples/balance_report.rs` + `examples/sweep.rs` — campaign table, sweep, efficiency table
- [x] Tune to the bands (see spec.md §13 for the shipped numbers)
- [x] `tests/balance.rs` — 3 harness assertions

## P3 — Rendering & App
- [x] `render/theme.rs`, `render/sketch.rs`, `render/icons.rs` (paper, ink primitives, 8×3 doodle unit art)
- [x] `render/battlefield.rs` (castles, units, arrows, shells, bow, particles, floats, shake)
- [x] `render/hud.rs` (HP bars, mana bar, cards, bow panel, statue, speed/pause, pause & result overlays)
- [x] `render/screens.rs` (title, stage select + loadout, how-to-play)
- [x] `render/shop.rs` (Units tab, Fortress tab)
- [x] `app/mod.rs` (screen machine, actions, autosave), `app/ui.rs`, `app/battle.rs`
- [x] `storage.rs` (desktop path + Android JNI filesDir bridge, atomic save, corrupt-file recovery)
- [x] `android_entry.rs` + `android/java/.../InkBridge.java`
- [ ] optional: procedural sound effects under feature `audio` (not shipped; game is silent)

## P4 — Playtest (desktop, Xvfb)
- [x] Screenshot every screen (`scripts/shoot.sh`): title, stage select, shop ×2, help, settings, battle,
      pause, victory, defeat — reviewed for overlap/clipping
- [x] Fix issues found: camera y-flip, clipped loadout chips, pips over blurb, orphan glyphs,
      result reward centering, roster/preview spacing, auto-aim label
- [x] Full `cargo test` suite green (44 tests)
- [ ] manual multi-stage mouse playthrough on desktop (untested: only scripted auto-play was run)

## P5 — Android
- [x] `scripts/build_apk.sh`: Rust cdylibs (arm64-v8a + armeabi-v7a) + miniquad Java glue + aapt2 +
      zipalign + apksigner, 16 KB page-aligned
- [x] `apksigner verify`, `aapt2 dump badging`, manifest checks (exported activity, sensorLandscape,
      configChanges), native libs & JNI symbols present (`quad_main`, `JNI_OnLoad`, Java_quad_*,
      `Java_id_izzudd_inkfront_InkBridge_nativeSetFilesDir`)
- [x] `dist/inkfront-1.0.1.apk` (2.3 MB) built
- [ ] install & smoke-test on a real Android device (no device/emulator available on this host)

## P6 — Handoff
- [x] README (what it is, controls, build, balance snapshot, screenshots in `shots/`)
- [ ] git init + commit

## P7 — Web (WebAssembly) + GitHub
- [x] `src/web_entry.rs` (exported `main`) + shared `src/platform.rs` frame loop for Android/web
- [x] wasm32 build: `scripts/build_web.sh` -> `docs/{index.html, main.wasm, mq_js_bundle.js, icon.png}`
- [x] Verified in a real browser (Chromium via CDP): title renders, PLAY -> stage select -> DEPLOY -> battle
- [x] Repo published under the izzudd account: https://github.com/izzudd/inkfront (public, default branch main)
- [x] GitHub Pages from `main` /docs: https://izzudd.github.io/inkfront/ (HTTP 200, wasm 589 KB)
- [ ] web audio (quad-snd web backend needs wasm-bindgen glue) and web saves (localStorage) not implemented

## P8 — Android input fixes (1.0.1)
- [x] Root cause: miniquad's `QuadSurface.onKey` returned `true` for every key, swallowing
      KEYCODE_VOLUME_UP/DOWN/MUTE (volume buttons did nothing) and KEYCODE_BACK (back never reached
      `Activity.onBackPressed`)
- [x] Vendored `MainActivity.java` in `android/java/id/izzudd/inkfront/` (miniquad 0.4.11, MIT/Apache):
      returns `false` for volume keys and BACK, `setVolumeControlStream(STREAM_MUSIC)`,
      `onBackPressed()` -> `finishAndRemoveTask()`, `enableOnBackInvokedCallback="false"` in manifest
- [x] Verified in the built dex: `onKey` compares keyCode 24/25/164/4 and returns false;
      `onBackPressed` -> `closeGame` -> `finishAndRemoveTask`; `setVolumeControlStream` called
- [x] Rebuilt APK 1.0.1 (versionCode 2) and the web build
- [ ] needs a real-device confirmation from Z (volume HUD + back closing the game)

## P9 — Web: saves, audio, keyboard (1.0.2)
- [x] Progress saved in `localStorage` via two wasm imports (`ink_storage_load` / `ink_storage_save`,
      registered by a `miniquad_add_plugin` in `web/index.html`); verified across a page reload
- [x] Web audio: wasm built with `--features audio` + `-C link-arg=--import-undefined`; `audio::Engine`
      polls decode futures each frame on wasm (browser decodeAudioData is async); verified 15/15
      buffers decoded and AudioContext running after the first click
- [x] Keyboard shortcuts in `platform.rs` (`handle_shortcuts`): 1-6 deploy, A bow mode, Left/Right aim,
      U mana statue, F speed, P/Esc pause; hints drawn on HUD key tabs only on wasm (`theme::KEY_HINTS`)
- [x] `dist/inkfront-1.0.2.apk` (versionCode 3) rebuilt from the same source; desktop build unchanged
- [ ] web audio still silent until the first click/keypress (browser autoplay policy; the loader
      resumes the AudioContext on the first gesture)
## P10 — Strategy rebalance (1.0.3)
- [x] Bot-vs-bot duel harness (`src/sim/duel.rs`): 8 single-class spam tactics + 5 compositions,
      symmetric arena (same mana/costs/cooldowns/levels, no bow, 1200 hp towers), mirrored matrix,
      replicator-equilibrium entropy metric
- [x] Hyperparameter search (`examples/tune.rs`): (1+4) evolution strategy over per-unit hp/damage
      multipliers (thread-local overrides, 4 threads); research notes in spec.md §14.1
- [x] New rule: raiders (Ninja, Angel) dive past tanks toward ranged enemies
- [x] Unit stats + tier forms rebuilt (roles: chaff, raider, ranged chip, siege area, caster,
      premium raider, wall, elite bruiser); Goblin loses splash at all tiers; Ninja tier range
      escalation removed
- [x] Enemy AI counter-picks from stage 20; ladder scaling softened; roster unlock schedule and gem
      costs aligned with the new curve; bow base damage 20 -> 24
- [x] ReferenceBot plays a role-based policy (counters, tank + damage behind, banking, statue)
- [x] tests/balance.rs: matrix targets at levels 1/5/10 + campaign bands (all green, 51 tests total)
- [x] Campaign after: 25/25 at 6 attempts (avg 1.55); 40/40 at 8 attempts (avg 1.32); maxed wall 70
## P11 — Abilities, shots, flying (1.0.4)
- [x] Effect enum (Burn / Chill / Knock) on units, shots, splash; step_status tick; burn counted in
      unit damage; chill slows move + swing; knock shoves along the lane
- [x] Per-tier abilities: Ninja burn & Storm shurikens, Mortar/Siege Mortar bombs + burn,
      Ice orb (Chill) -> Wind orb (Knock) -> Archwizard meteor (Burn, flying), Scythe pierce 2/3/4
      (Sky Angel +Chill), Goblin potion burn (tower x0.55), Robin Hood arrows, Colossus splash
- [x] Projectile kinds Bomb / Meteor / Scythe + effect-driven orb & flask visuals; Frost, Gust,
      MeteorImpact events with particles
- [x] Flying visuals: hover + shadow + wind wisps, Archwizard wings, shop/help portraits via
      flying_at; burn/chill markers; HP bars above hover height
- [x] Golem 400 hp (x1.72 L10, T3 x1.22 = 1227), re-tuned roster after duel matrix runs
- [x] Balance: tests green (51), matrix L1 .938 / L5 .833 / L10 .724, campaign 40/40 avg 1.22
- [x] INKFONT_SHOT=clash|clash_late staged battle shots for visual QA
## P12 — Wide viewport + swipe pan (1.1.1)
- [x] Dynamic logical viewport (theme::vw/vh/viewport_for/set_viewport), PAPER clear, no dark bars
- [x] Layout: right-anchored keep bar, centred mana bar/minimap/overlays/panels, menu_dx for fixed
      tables, title re-centred, cards/speed/pause dynamic
- [x] sim::view_w() widens the lane window on wide screens; set_cam_x/minimap/culling use it
- [x] BattleSession::handle_drag_pan shared by platform.rs (Android/web/touch) and main.rs
- [x] Arrow buttons scroll half a screen per tap; "swipe the lane" hint for the first 14 s
- [x] tests: view width clamp + drag pan (61 green); shoot_wide.sh 2400x1080 review
