# INKFRONT — Implementation Plan

## 1. Architecture at a glance

```
src/
  main.rs            window config (1280x720, landscape), asset-free boot, macroquad loop
  lib.rs             module exports (all game logic lives in the lib so tests/examples use it)
  app/
    mod.rs           App: Screen state machine, input routing, profile mutation, autosave
    battle.rs        BattleSession: fixed-step driver (60 Hz), speed 1x/2x, events -> HUD state
    ui.rs            immediate-mode hit-testing helpers (BTree-free, tiny): buttons, sliders, rects
  data/
    units.rs         UnitId, UnitDef, TierDef, stat computation at (level, tier), costs, gold value
    upgrades.rs      MetaId (8 lines), cost/effect curves, ManaStatue table, Bow breakpoints
    stages.rs        StageInfo (tower HP, enemy multipliers, roster, tempo, rewards)
    profile.rs       Profile (serde): gold, gems, best_stage, unit levels, unlocked, loadout,
                     meta levels, settings, lifetime stats; Profile::apply_battle_result
  sim/
    mod.rs           Battle: owns state, step(dt), public player commands, SimEvent drain
    types.rs         Team, Outcome, SimEvent, FloatAmt helpers
    unit.rs          Unit struct + derived combat stats (atk, range, speed, splash, flags)
    spawn.rs         mana regen, cooldown tick, spawn_unit (player/enemy), cap checks, statue
    combat.rs        targeting, attack timers, melee instant hits, splash application, deaths
    projectile.rs    homing shots (bullet/orb/arrow) & arcing shells (cannon) with impact/splash
    bow.rs           Bow state: auto-aim ballistic solver, manual angle fire, arrow entities
    ai.rs            EnemyAI: tempo-based spending policy at 0.35 s cadence
    bot.rs           ReferenceBot: deterministic policy player + between-battle purchase policy
  render/
    theme.rs         color palette, font sizes, layout rects, z-order constants
    sketch.rs        hand-drawn primitives (jittered line/rect/circle/poly), paper background,
                     deterministic jitter from a seed
    icons.rs         procedural unit portraits / weapon glyphs shared by HUD, shop, stage select
    battlefield.rs   towers, ground, units (per-class doodle art), projectiles, particles, floats
    hud.rs           battle HUD (bars, cards, bow panel, statue, speed/pause, overlays)
    screens.rs       title, stage select, how-to-play, result overlay, pause overlay
    shop.rs          upgrades screen (Units / Fortress tabs)
    mod.rs           draw(app, session) dispatch + transient visual effects store
  storage.rs         save path (Android JNI filesDir / desktop XDG), load & atomic save
  sfx.rs             optional procedural blips, compiled only with feature "audio"
examples/
  balance_report.rs  runs ReferenceBot through N stages, prints table + verdicts
  playtrace.rs       headless ASCII trace of a battle (debug aid)
tests/
  rules.rs           core rules: mana, cooldown, cap, victory, rewards, save roundtrip
  progression.rs     unlock/ascend cost tables, gem totals, no hard-lock states
  balance.rs         harness assertions from SPEC section 7
  determinism.rs     same seed + same inputs => identical battle state hash
```

Invariants:
- `sim/` and `data/` never import `macroquad`. `render/` never mutates sim state.
- Fixed 1/60 s sim tick. Rendering interpolates nothing (fast enough) but caps frame dt at 0.1 s.
- Deterministic RNG (`rand::rngs::SmallRng`, seeded from stage number) so tests and balance runs
  reproduce exactly.
- Profile is the only persistent state; Battle is throwaway.

## 2. Key data contracts (locked before fan-out)

```rust
// data/units.rs
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum UnitId { Warrior, Ninja, Gunner, Cannon, Wizard, Angel, Golem, Goblin }
pub const UNIT_COUNT: usize = 8;
pub struct UnitDef { pub id: UnitId, pub key: &'static str, pub base_name: &'static str,
  pub mana_cost: u32, pub cooldown: f32, pub hp: f32, pub dmg: f32, pub atk_interval: f32,
  pub range: f32, pub speed: f32, pub attack: AttackKind, pub splash: f32, pub tower_mult: f32,
  pub unlock_gems: u32, pub ascend_gems: u32, pub gold_weight: f32, pub color: [u8;3] }
pub enum AttackKind { Melee, Bullet, Shell, Orb }
pub struct TierDef { pub name: &'static str, pub hp_mult: f32, pub dmg_mult: f32, pub speed_mult: f32,
  pub range: Option<f32>, pub atk_interval: Option<f32>, pub splash: Option<f32>,
  pub tower_mult: Option<f32>, pub attack: Option<AttackKind> }
pub fn def(id: UnitId) -> &'static UnitDef;
pub fn tier(id: UnitId, level: u8) -> &'static TierDef;      // level<=4 => T1, <=9 => T2, else T3
pub fn stats_at(id: UnitId, level: u8) -> Stats;              // resolved, final numbers
pub fn level_up_cost(id: UnitId, level: u8) -> u32;           // gold, level 1..9 -> next
```

- `Battle::new(cfg: BattleConfig) -> Battle` where `BattleConfig { stage: u32, loadout: [UnitId;6],
  levels: [u8;8], mana_max_mult, mana_regen_mult, gold_mult, cooldown_mult, castle_hp, bow_power_lvl,
  bow_speed_lvl, bow_range_lvl }`.
- Player API: `try_spawn(UnitId) -> bool`, `upgrade_statue() -> bool`, `set_bow_manual(bool)`,
  `set_bow_angle(f32 degrees)`, `step(dt)`; read `mana()`, `tower(Team)`, `units()`, `arrows()`,
  `shots()`, `outcome()`, `stats()`, `events()`.
- `SimEvent`: `Spawned{team,id,kind}`, `Died{team,id,kind,x,y,gold}`, `Hit{x,y,amount,heavy}`,
  `TowerHit{team,amount}`, `ArrowFired`, `ShellImpact{x,y,splash}`, `StatueUpgraded(level)`,
  `GoldTick(amount)`, `Outcome(Outcome)`.

## 3. Build pipeline (no root on this host)

Host has no compiler, no Android SDK, no root. Everything installs under `$HOME`:

```
~/android-toolchain/jdk            Temurin JDK 17
~/android-toolchain/sdk            cmdline-tools, platform-tools, platforms;android-34,
                                   build-tools;34.0.0, ndk;27.2.12479018
~/.cargo                           rustup stable + aarch64-linux-android, armv7-linux-androideabi,
                                   x86_64-linux-android + cargo-apk
~/.local/opt/zig                   Zig, used as the native Linux linker + libc for cargo test / desktop
```

- **Desktop build/test**: `cargo test` with `target.x86_64-unknown-linux-gnu.linker = "zigcc"`
  (small wrapper calling `zig cc`). `macroquad` default features are disabled on native (audio off) so
  no ALSA headers are needed; X11/GL are resolved from system `.so.6` via local `.so` symlinks in
  `~/.local/lib` and `-L` rustflags.
- **Android build**: `cargo apk build --release --features audio --target aarch64-linux-android`
  with `ANDROID_HOME`, `ANDROID_NDK_HOME`, `JAVA_HOME` exported. `Cargo.toml` carries the
  `[package.metadata.android]` block (package, label, minsdk/targetsdk, orientation, aapt flags).
  Signing uses a locally generated release keystore (`~/android-toolchain/inkfront.keystore`,
  passwords in `keystore.properties`, never committed) so the APK installs on any phone.
  Output copied to `dist/inkfront-1.0.0.apk`; verified with `aapt2 dump badging` and `apksigner verify`.
- **Visual verification**: desktop binary launched under `Xvfb :99` with `LIBGL_ALWAYS_SOFTWARE=1`,
  an env-driven scripted input mode (`INKFRONT_DEMO=1`) that advances screens and saves PNG
  screenshots via `get_screen_data().export_png(...)`, inspected with vision.

## 4. Phases

1. **P0 Toolchain** — install zig, rustup + targets, JDK, Android SDK/NDK, cargo-apk; confirm
   `cargo test` links and `cargo apk build` produces a hello-world APK. *(Owner: lead)*
2. **P1 Data + Sim** — units/upgrades/stages/profile tables; Battle simulation (mana, spawn, combat,
   projectiles, bow, AI); tests green; `playtrace` shows sane battle. *(Owner: lead; parallel: test
   authoring once contracts compile)*
3. **P2 Balance Bot** — ReferenceBot + balance_report; tune tables until SPEC section 7 bands hold.
   *(Owner: lead, optionally delegated tuning sweeps)*
4. **P3 Render + UX** — theme/sketch/icons, battlefield, HUD, screens, shop, app state machine,
   storage. Delegated in three disjoint packets (battlefield art; screens+shop; hud+app wiring).
5. **P4 Desktop playtest** — Xvfb screenshots of every screen, fix layout/overlap, verify a full
   stage flow end-to-end and profile persistence.
6. **P5 Android** — cargo-apk release build, APK verification (badging, signature, native libs,
   orientation), deliver `dist/inkfront-1.0.0.apk`.
7. **P6 Docs + handoff** — README with screenshots, build instructions, balance table snapshot.

## 5. Delegation map

| Packet | Files (exclusive) | Depends on |
|---|---|---|
| W1 Battlefield art | `src/render/{theme,sketch,icons,battlefield}.rs` | P1 sim types, P3 contracts in `render/mod.rs` |
| W2 Screens & shop | `src/render/{screens,shop}.rs` | `data/profile.rs`, `app/mod.rs` state enum |
| W3 HUD & effects | `src/render/hud.rs`, `src/app/battle.rs` | sim events, `app/mod.rs` |
| W4 Storage & audio | `src/storage.rs`, `src/sfx.rs` | `data/profile.rs` |
| W5 Tests & balance report | `tests/{rules,progression,balance}.rs`, `examples/balance_report.rs` | P1 |

Lead owns `Cargo.toml`, `src/{main,lib}.rs`, `src/app/{mod,ui}.rs`, `src/render/mod.rs`, `data/*`,
`sim/*` and all integration fixes.

## 6. Risks

- **No system linker**: mitigated by Zig; fallback is building only for Android targets and using the
  NDK's clang for all verification.
- **cargo-apk vs macroquad 0.4.16**: cargo-apk expects `android-activity` glue; macroquad ships its own
  `NativeActivity` path. If `cargo apk` mismatches, fall back to `cargo-ndk` + a 60-line Gradle project
  with the same `libmain.so`, or `xbuild`. Validate with a hello-world at P0 before writing game code.
- **Balance drift across 8 units × 3 tiers**: contained by the automated ReferenceBot harness and a
  single balance table module; tuning is data-only.
- **Touch ergonomics on small phones**: 1280×720 design with ≥96 px targets; verify by rendering at
  720×405 emulated density and checking card tap sizes.
