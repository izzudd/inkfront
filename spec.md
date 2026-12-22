# INKFRONT: Endless Doodle War — Game Specification

Status: approved design for v1.0 · Target: Android APK (arm64 + armv7 + x86_64) + desktop dev build · Stack: Rust + macroquad

## 1. Vision

A one-thumb, endless lane-push tower-defense game in the spirit of **Cartoon Wars 1 (Gamevil / Blue G&C, 2010)**:
you command the **Black & White Tribe** (ink doodles) marching from your tower on the left against the
**Color Tribe** on the right. Spawn units with regenerating mana, defend with a bow mounted on your tower,
destroy the enemy castle, and push one stage further down an infinite ladder.

What we keep from Cartoon Wars 1: tower-vs-tower lane combat, mana-gated unit cards with per-unit
cooldowns, a free-to-use tower bow, unit tiers that change the unit at level 5 and 10, a mid-battle
Mana Statue upgrade, and permanent gold-purchased upgrade lines.

What we deliberately change — **no pay-to-win**:
- **No in-app purchases, no ads, no energy timers, no loot boxes. Zero monetization.**
- Every unit and every upgrade is reachable by playing. **Gems** (the old rubies) come only from
  first-clearing new stages and milestone rewards. **Gold** comes from kills and clears.
- Raids/retries are free and unlimited. Nothing is ever lost on defeat.
- Difficulty scaling is tight and deliberate (section 7), verified by a headless balance harness.

## 2. Battle Rules

- Logical resolution **1280×720, landscape**, letterboxed to any screen aspect. All input is touch
  (mouse on desktop). UI hit-targets are ≥ 96×96 logical px.
- Player tower sits at x = 96, enemy tower at x = 1184. The lane field spans x ∈ [96, 1184].
- Units spawn beside their own tower and walk toward the enemy tower. They never block each other
  (5 cosmetic lanes give y-offsets so crowds stay readable).
- A unit targets the **nearest enemy unit in attack range**; if none is in range and the enemy tower is
  in range, it attacks the tower. Ranged units stop moving when a target is in range; melee units close
  to contact range.
- Attacking: melee resolves instantly on the attack timer; ranged and splash attacks spawn a
  projectile that travels to the target and applies damage on impact (splash hits every enemy unit
  within its radius, friendly fire is OFF for all units and for the bow).
- **Victory**: enemy tower HP reaches 0. **Defeat**: player tower HP reaches 0. No time limit.
- After victory the player may immediately advance to the next stage, replay for gold, or go upgrade.
  After defeat: retry (free) or go upgrade.
- Unit cap: 48 units alive per side (newest spawn of that side is refused while at cap; mana is not
  spent on a refused spawn).

## 3. Mana Economy

- Mana is per-battle. It never persists between battles.
- Player starts each battle at **35% of max mana**.
- Base **max mana 120**, base **regen 7.0 /s**.
- **Meta upgrades**: Mana Max +10% / level (20 levels → 360), Mana Regen +8% / level (20 levels → 18.2/s).
- **Mana Statue (in-battle, temporary)**: 5 levels, bought with mana, +15% regen and +10% max mana per
  level (compounding multiplicatively with meta upgrades). Cost: 45, 80, 130, 200, 300 mana.
  Resets every battle (like Cartoon Wars 1).
- Every unit card has a **mana cost** and an independent **cooldown**. A card can be tapped when
  `mana ≥ cost`, its cooldown is 0, and it is off its (short) global 0.15 s input lockout.
- Mana is displayed as a bar with a numeric value; when a card is unaffordable it dims; when only the
  cooldown is blocking, the card shows a sweeping cooldown shade instead.

## 4. Units and Upgrade Paths

Eight classes. Each has a **level 1–10** track. Levels 2–9 cost **gold** only; the level-5 step
changes the unit into its **Tier 2** form and the level-10 step is **Ascension** into its **Tier 3**
form, costing gold **and gems**. Stat growth is **+8% HP and +8% damage per level above 1**
(level 10 = ×1.72), multiplied by the tier's own multipliers.

Base stats (level 1, Tier 1):

| # | Unit | Unlock | Mana | Cooldown | HP | Dmg | Atk interval | Range | Speed | Attack | Splash | Notes |
|---|------|--------|-----:|---------:|----:|----:|-------------:|------:|------:|--------|-------:|-------|
| 0 | Warrior | free | 10 | 0.70 s | 60 | 8 | 0.80 s | 26 | 95 | melee | – | cheap swarm anchor |
| 1 | Ninja | 3 💎 | 16 | 0.90 s | 48 | 12 | 0.45 s | 28 | 155 | melee | – | fastest spammer |
| 2 | Gunner | 8 💎 | 24 | 1.40 s | 44 | 7 | 0.28 s | 135 | 70 | bullet | – | ranged chip DPS |
| 3 | Cannon | 15 💎 | 36 | 2.20 s | 100 | 20 | 1.70 s | 165 | 52 | shell | 45 | ×2.0 vs towers |
| 4 | Black Wizard | 28 💎 | 52 | 3.00 s | 95 | 26 | 1.50 s | 175 | 60 | orb | 55 | AoE caster |
| 5 | Dark Angel | 42 💎 | 68 | 4.00 s | 130 | 32 | 1.25 s | 185 | 120 | orb | 45 | flying, fast |
| 6 | Stone Golem | 58 💎 | 84 | 5.00 s | 380 | 24 | 1.90 s | 34 | 78 | melee | – | wall of rock |
| 7 | Green Goblin | 75 💎 | 100 | 6.00 s | 260 | 36 | 0.95 s | 155 | 110 | bullet | 35 | elite closer |

Tier 2 (level 5) and Tier 3 (level 10) — name, multipliers, and the stat overrides that define the form:

| Unit | Tier 2 (Lv 5) | Tier 2 changes | Tier 3 (Lv 10, gems) | Tier 3 changes |
|---|---|---|---|---|
| Warrior | Veteran Warrior | spear: range 44, dmg ×1.15, hp ×1.10 | **Robin Hood** (1 💎) | bow: range 150, atk 0.90 s, dmg ×1.00, hp ×1.20, speed ×0.80 |
| Ninja | Shadow Ninja | shuriken: range 70, atk 0.40 s, dmg ×1.15 | **Storm Ninja** (1 💎) | range 130, atk 0.40 s, dmg ×1.30, speed ×1.10 |
| Gunner | Rifleman | range 150, dmg ×1.20 | **Gatling Gunner** (2 💎) | atk 0.18 s, dmg ×0.95, hp ×1.15, speed ×1.60 |
| Cannon | Mortar | range 200, splash 60, dmg ×1.20 | **Siege Mortar** (3 💎) | splash 85, dmg ×1.35, tower ×2.5 |
| Wizard | White Wizard | splash 70, dmg ×1.20, hp ×1.10 | **Archwizard** (5 💎) | splash 100, range 195, dmg ×1.40 |
| Angel | White Angel | hp ×1.25, dmg ×1.25, speed ×0.90 | **Sky Angel** (7 💎) | speed ×1.15, splash 60, dmg ×1.40 |
| Golem | Veteran Golem | hp ×1.20, dmg ×1.20, range 40 | **Stone Colossus** (10 💎) | hp ×1.35, dmg ×1.35, splash 40, speed ×1.10 |
| Goblin | Hobgoblin | hp ×1.20, dmg ×1.20, splash 45 | **Goblin King** (13 💎) | hp ×1.35, dmg ×1.40, splash 55, speed ×1.10 |

Gold cost to go from level L to L+1 (L = 1..9): `round5((30 + 22·L) · w)` where
`w = sqrt(base_mana_cost / 10)` → w = 1.00, 1.26, 1.55, 1.90, 2.28, 2.61, 2.90, 3.16.
The Lv 9→10 step costs the same gold plus the Tier-3 gem price.

**Loadout**: before a battle the player picks **6 of the unlocked units** (always includes all unlocked
by default; tap portraits to toggle). Only loadout units appear as cards in battle.

Gold value of a killed enemy unit: `round((3 + 0.45 · base_mana_cost) · (1 + 0.05·(stage−1)) · gold_mult)`.

## 5. The Tower Bow

- Mounted on the player tower, **free to fire, infinite ammo** (mana never pays for arrows).
- Arrows launch from (150, 300) toward the right with speed 620 px/s, gravity 520 px/s², base damage 14.
- **Auto-aim (default ON)**: picks the nearest enemy unit within bow range and solves the launch
  angle ballistically; fires only when a target is in range. The aim slider is hidden in this mode.
- **Manual mode** (toggle button): the bow fires at the angle set by the vertical slider (15°–70°)
  on the left edge, at a fixed cadence, whether or not a target is present. A faint dotted arc previews
  the trajectory. This is the skill play: lead your shots.
- Meta upgrades: **Bow Power** +10%/lvl (at lvl 5 arrows pierce one extra target, lvl 10 pierce 2,
  lvl 15 +50% vs towers, lvl 20 splash 40), **Bow Speed** +6%/lvl, **Bow Range** +5%/lvl.
- Arrows only damage enemy units — never the player's own units (kept friendly for casual play).

## 6. Meta Progression: Gold, Gems, Upgrade Lines

**Gold** sources: enemy unit kills, + a trickle of `0.5 Gold/s` during battle (fractional, shown rounded),
+ stage-clear bonus `round((50 + 30·stage) · gold_mult)` on first clear and 50% of that on replays.
**Gems** sources: first clear of stage n = `min(8, 1 + floor(n/5))`; every 10th stage milestone = +5.

**Permanent upgrade lines (gold), 20 levels each.** Cost of level l→l+1 = `round5(base·(1 + 0.55·l))`.

| Line | Base cost | Effect per level | Notes |
|---|---:|---|---|
| Bow Power | 60 | +10% arrow damage | breakpoints at 5 / 10 / 15 / 20 |
| Bow Speed | 55 | +6% fire rate | |
| Bow Range | 50 | +5% bow range | |
| Castle HP | 70 | +12% tower HP (base 1000) | |
| Mana Max | 65 | +10% max mana | |
| Mana Regen | 75 | +8% mana regen | |
| Gold Gain | 80 | +8% gold from all sources | |
| Cool Time | 90 | −3% unit cooldowns (max −60%) | floor 0.1 s |

**Gem sinks**: unit unlocks (section 4 table, 229 total) and Tier-3 ascensions (42 total). Nothing else.
Gems are never sold, never expire, and never convert to gold at a loss.

## 7. Endless Stage Ladder & Enemy Scaling

Stage numbers run 1..∞ with no cap and no end screen. Per-stage generated difficulty:

- Enemy unit HP × `1 + 0.085·(n−1)`, enemy damage × `1 + 0.065·(n−1)`.
- Enemy tower HP = `900 · (1 + 0.16·(n−1))`; player tower HP = `1000 · (1 + 0.12·castle_lvl)`.
- Enemy mana: cap `120 + 4·(n−1)`, regen `5.5 + 0.22·(n−1)` /s, starts at 50% of cap.
- Enemy roster unlocks at stages: Ninja 3, Gunner 6, Cannon 9, Wizard 13, Angel 18, Golem 24,
  Goblin 30. Enemy units are always the same base stats as the player's Tier 1 at level 1 (no tiers).
- Stage "tempo" cycles with `n mod 4` to keep the fight varied: 0 = Balanced, 1 = Swarm (cheap units,
  faster spawn cadence), 2 = Siege (heavier, fewer units, cannon/wizard bias), 3 = Elite (slow build-up,
  big units, occasional double spawn). Tempo is shown as a one-word subtitle on the stage select card.
- Enemy AI: thinks every 0.35 s; spends mana on the most expensive affordable available unit with 70%
  probability and on a random affordable unit otherwise; holds mana when nothing affordable is worth
  deploying in Swarm tempo only if it has < 2 units alive.
- Enemy spawn cap: 6 + n/2 (integer) alive at once.
- First clear of a stage awards gems and unlocks the next stage. Replaying any unlocked stage is
  allowed and gives full kill gold plus half clear bonus and no gems.

**Difficulty band targets** (measured by the balance harness, `cargo run --release --example balance_report`):
1. A reference player who spends only gold earned so far and plays an average-reaction policy clears
   stage 1–3 without any upgrade purchases, and stage 1 in under 90 s.
2. Between stages 4 and 60 the reference player wins the next stage within 1–2 attempts on average.
3. The reference player reaches stage 50 in 3–5 hours of simulated playtime (no replay grinding), and
   cannot clear stage 65 without deliberately farming.
4. No unit is more than ~35% better than the average unit at converting mana into "damage delivered
   before death" within its unlock tier (harness prints a per-unit efficiency table and flags outliers).
5. The bow contributes 15–35% of total player damage in a typical battle — useful but never a full
   substitute for units.

## 8. UX Flow

- **Title**: logo, big PLAY button (goes to stage select), UPGRADES, HOW TO PLAY, save summary
  (gold, gems, best stage). Paper-and-ink doodle styling.
- **Stage Select**: card for the next stage (tempo name, enemy tower HP, first-clear reward, best/cleared
  badge) with ‹ › arrows to browse any unlocked stage, a LOADOUT strip of the 8 units (tap to include or
  exclude, 6 max; locked ones show their gem price), and a big DEPLOY button. Back arrow to title.
- **Upgrades**: two tabs. *Units* (8 rows: portrait, tier name, level 1–10 pips, next-level cost button
  with gold/gem icon; locked units show an UNLOCK button). *Fortress* (8 meta lines: bow power/speed/range,
  castle HP, mana max/regen, gold gain, cool time — each with pips and an upgrade button).
- **Battle HUD**: top-left player tower HP bar, top-right enemy tower HP bar; center-top mana bar with
  number; bottom-right row of 6 unit cards; bottom-left bow toggle + manual slider (left edge);
  top-centre Mana Statue button with next cost; top-right corner pause (⏸) and 1×/2× speed toggle.
  Pause overlay: Resume / Retreat (counts as defeat, no penalty).
- **Result overlay**: VICTORY / DEFEAT stamp, gold + gems earned, time and kills; buttons
  Next Stage (victory), Retry, Upgrades, Stage Select.
- **How To Play**: one page of 6 illustrated bullets (spawn units, mana, bow, upgrades, tiers, endless).

First-run: no tutorial wall. Everything needed is on the HUD; How To Play is one tap away.

## 9. Visual Direction

**Doodle-on-notebook-paper**: warm off-white paper with faint blue grid; thick black ink outlines with
slight hand-jitter (deterministic per-entity seed, never per-frame flicker); player tribe drawn in black
ink on white, Color Tribe filled with flat crayon colours (red, orange, teal, purple, green...).
Towers are sketched castles ("castles" in CW1); the player's has a bow emplacement on top. Units are
chunky stick-figures with clear silhouettes: sword/spear/bow, ninja headband, rifle/gatling, cannon
barrel, wizard hat, wings + halo, rock body, goblin ears + club. Tier 2 adds one visual cue (helmet,
scarf, visor, bigger barrel, white robe, bigger wings, shoulder rocks, headband spikes). Tier 3 adds a
crown/halo glow. Hit effects: ink splat particles, screen-shake on tower hits, floating gold "+N".
All drawing is procedural (`macroquad::shapes`) — no external art assets, no loading screen.

## 10. Save Data and Platforms

- One JSON profile saved to a platform-appropriate app-data directory (Android: `filesDir` via JNI,
  desktop: `~/.local/share/inkfront/profile.json`, fallback `./profile.json`). Atomic write
  (temp file + rename), schema versioned, corrupt file → backup and start fresh. Autosave on every
  screen change and after every battle.
- Android package `id.izzudd.inkfront`, app name **INKFRONT**, landscape, minSdk 24, targetSdk 34,
  arm64-v8a + armeabi-v7a + x86_64, release-signed (local keystore), versionCode 1 / versionName 1.0.0.
- Desktop build (`cargo run`) exists purely as a dev/verification target: same code, keyboard/mouse.

## 11. Non-Goals for v1.0

Multiplayer, cloud saves, PvP, hero units, story cutscenes, gamepad support, sound design beyond a
few optional synthesized blips, iOS/web builds, in-app purchases of any kind.

## 12. Research Notes (Cartoon Wars 1, for reference)

- Gamevil/Blue G&C 2010 RTS; two towers, units spawned with regenerating mana, per-unit cooldown,
  tower bow with angle control, infinite stages, 20-minute timer.
- Units: Warrior (10 mana) → Veteran Warrior (spear) → Robin Hood (bow); Ninja → Veteran → Super Ninja;
  Gunner → Veteran → Super Gunner; Cannon → Mortar → Super Mortar; Black Wizard → White Wizard →
  W-Wizard; Dark Angel → White Angel → W-Angel; Golem → Veteran → S-Golem; Green Goblin.
- Upgrades screen: units cost rubies (1, 3, 10, 20, 40, 70, 100); gold/rubies raise power & health;
  castle bow damage/range/fire speed, castle HP, gold gain, mana cap, mana regen, cool time.
- In-battle "Mana Booster Statue": spend mana for temporary mana-regen/cap growth.
- Main criticism (Pocket Gamer, 2012): pay-to-win gem walls and grind. Our design removes both.

## 13. Shipped Tuning Snapshot (v1.0.0) — supersedes the estimates in sections 4–7

The numbers above were the design baseline; the shipped build was tuned with the ReferenceBot
harness (`cargo run --release --example balance_report`). Where this section disagrees with a
table above, this section wins.

**Units (level 1, Tier 1)** — changes from the baseline table:

| Unit | Mana | HP | Dmg | Notes |
|---|---:|---:|---:|---|
| Warrior | 10 | 60 | 8 | unchanged |
| Ninja | 16 | 54 | 13 | slightly tougher and hits harder |
| Gunner | 22 | 50 | 8.5 | cheaper, sturdier, more chip damage |
| Cannon | 36 | 100 | 20 | unchanged |
| Black Wizard | 52 | 95 | 24 | slightly less burst |
| Dark Angel | 76 | 118 | 27 | costlier, less splash-less dominance |
| Stone Golem | 84 | 380 | 28 | hits a bit harder |
| Green Goblin | 108 | 260 | 32 | costlier, less burst |

**Progression costs**: meta upgrade line bases doubled (Bow Power 120, Bow Speed 110, Bow Range 100,
Castle HP 140, Mana Max 130, Mana Regen 150, Gold Gain 160, Cool Time 180) with cost of level l→l+1 =
`round5(base * (1 + 0.85*l))`. Unit levels cost `round5((60 + 50*l) * sqrt(mana_cost/10))`.
Unit unlock gems: 3, 6, 10, 16, 24, 34, 46 (total 139). Ascension gems unchanged (1, 1, 2, 3, 5, 7, 10, 13).

**Economy**: kill gold = `round((2 + 0.28*mana_cost) * (1 + 0.035*(stage-1)) * gold_mult)`; clear bonus
= `round((30 + 14*stage) * gold_mult)`, replay = half; a defeat pays half of the battle's kill gold and
no clear bonus. Gold trickle stays 0.5/s. First-clear gems stay `min(8, 1 + stage/5)` + 5 on every 10th.

**Bow**: base damage 20 (not 14), interval 0.80 s, damage growth +11%/level, range 520 px (+5%/level).
Breakpoints unchanged (pierce at 5/10, castle bonus at 15, blast at 20).

**Endless ladder**: enemy HP and DMG × `1 + 0.043*(n−1)` and `1 + 0.039*(n−1)`; enemy tower HP
`4800 * (1 + 0.105*(n−1))`; enemy mana cap `120 + 3*(n−1)`, regen `6.0 + 0.135*(n−1)`; enemy alive cap
`6 + n/2`. Player castle base HP 1200. **Frenzy**: from 150 s into a battle the Color Tribe's damage
ramps +0.4%/s (shown on the HUD), so a stalled battle resolves as a defeat instead of hanging.

**Measured with the ReferenceBot (no replays, 10 attempts/stage cap)**:
- Cleared stage 1–74; 69 of 74 first-try; average attempts stages 4–60 = 1.12.
- Battle time through stage 50 = 2.23 h; typical battle 60–140 s (stage 1 ≈ 3 min with no upgrades).
- Bow share of player damage ≈ 21% on average.
- Everything maxes out around stage 65–70; the bot's wall is stage 75.
- Unit efficiency probe (level 1, steady warrior stream, 25 s): mean 5.97 per mana, spread 1.39×
  (worst unit 18% above, best 15% below mean) — inside the ±35% band.


### Audio and Settings (added after 1.0.0)

- **Sound effects** (14, synthesised at startup, 22.05 kHz mono 16-bit WAV): click, deploy, hit, heavy
  hit, loot, arrow, shell, tower hit, purchase, refusal, mana statue, frenzy horn, victory, defeat.
  Per-effect rate limiting prevents spam when many units die at once.
- **Music**: a 35.6 s seamless loop (A minor, 108 BPM, 16 bars) with bass, pad, melody and light
  percussion. Generated in ~40 ms; no asset files ship in the APK.
- **Settings screen** (title → SETTINGS): *Sound Effects*, *Music*, *Screen Shake* toggles, saved to
  `profile.settings.{sound, music, screen_shake}`. Old saves default to all three ON. With screen
  shake off the renderer forces the shake amplitude to zero; with music off the loop is stopped; with
  sound off no effect is mixed.
- Audio playback uses macroquad's `audio` feature (quad-snd: OpenSL ES on Android). Desktop dev
  builds on this host compile without the feature (no ALSA headers), so the game is silent there.
