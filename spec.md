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

## 13. Shipped Tuning Snapshot (v1.0.0) — superseded by §14 for units, bow base and ladder scaling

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

## 14. Rebalance for strategy diversity (v1.0.3) — bot-vs-bot tuning

**Problem (reported by players):** spamming a single class - "veteran ninja only" - cleared the
ladder. The roster had one dominant option, so the tank / damage / area composition the game is
about was never needed.

### 14.1 What the research says

- **No invincible unit, only matchups.** Clash Royale's units form a rock-paper-scissors web: a
  near-indestructible Giant is shredded by a high-damage Mini P.E.K.K.A, which is helpless against
  flyers; massed Archers beat flyers but melt to a splash Bomber (gamedeveloper.com, "Three days
  with Clash Royale").
- **Transitive + intransitive balance.** Cheap cards are balanced by cost efficiency (transitive);
  roles are balanced by counters (intransitive): swarms beat single-target hitters, splash beats
  swarms, tanks beat swarms, sustained damage beats tanks. Role variety ("fruitiness") is what keeps
  a metagame alive (mechanicsofmagic.com, "Critical Play: Is this game balanced?").
- **Intransitive mechanics need a cycle, not a ladder.** If one option beats everything the game
  collapses to that option (gamebalanceconcepts, "Level 9: Intransitive Mechanics"; GDC, "Quest for a
  Healthy Metagame: Balancing Cards in Clash Royale").
- **Design first, metrics second.** Supercell balances by design intent and uses win / use rates as
  a sanity check (gamedeveloper.com, "Clash Royale's card balancing guru leans less on metrics, more
  on design intuition").
- **Automated search over simulated matches works.** "Ludus" (AAAI-22) optimises auto-battler card
  stats against a target metagame; "Metagame Autobalancing" (IEEE CoG 2020) and evolutionary RTS
  balancing papers do the same with parameter search over bot-played matches.

### 14.2 What changed

**1. Raiders (new rule).** Ninja and Angel are *raiders*: when an enemy ranged unit is within reach
(attack range + 190 px) they run past tanks to hit it, even while melee units are hitting them. That
gives "tank + damage behind it" a real weakness without adding a new stat.

**2. New unit numbers** (level 1, tier 1):

| Unit | Mana | HP | Dmg | Interval | DPS | Range | Splash | Role |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| Warrior | 10 | 65 | 7.0 | 0.80 | 8.8 | 26 | - | cheap chaff / screen; melts to area |
| Ninja | 16 | 47 | 11.7 | 0.45 | 26.0 | 28 | - | raider: dives ranged & castles; one clean hit kills |
| Gunner | 22 | 37 | 6.0 | 0.30 | 20.0 | 135 | - | single-target chip; wall-killer when protected |
| Cannon | 36 | 96 | 18.9 | 1.70 | 11.1 | 165 | 45 | siege / area; tower x2.0; poor alone |
| Black Wizard | 52 | 95 | 20.9 | 1.50 | 13.9 | 175 | 55 | area caster; deletes clumps |
| Dark Angel | 76 | 131 | 31.1 | 1.05 | 29.6 | 130 | 40 | premium raider |
| Stone Golem | 84 | 305 | 33.0 | 1.90 | 17.4 | 34 | - | wall; pair with damage behind |
| Green Goblin | 96 | 180 | 28.0 | 0.90 | 31.1 | 155 | - | elite single-target bruiser; swarms eat him |

Tier forms lose their biggest outliers: Ninja T2/T3 no longer jump to 70/130 range at 0.40 s swings
(Shadow Ninja 32 px, Storm Ninja 46 px); Gatling Gunner trades per-shot damage (x0.70) for a 0.18 s
interval; Goblin has no splash at any tier. Tier multipliers now sit at +5..15% (T2) and +15..28%
(T3) instead of up to +40%.

**3. Enemy AI answers the board (stage 20+).** Every other think the Color Tribe commander weighs a
counter to what the player has on the field: area damage vs 3+ cheap bodies, raiders vs 2+ ranged
units, single-target dps vs walls (40% chance to take it).

**4. Bow base damage 20 -> 24** (player-only asset, does not affect the duel matrix): gives the
player a reliable tool while the ladder's smarter AI is ramping up.

**5. Ladder scaling softened** because the AI is smarter: enemy HP +3.3%/stage (was 4.3%), damage
+2.8% (was 3.9%), tower HP +9.2% (was 10.5%), mana cap +2.2/stage (was 3.0), mana regen +0.092/stage
(was 0.135). Enemy roster unlocks moved out a little (Cannon 10, Wizard 14, Angel 19, Golem 26,
Goblin 32) and player unlock prices / gem income rebalanced (Ninja 2, Gunner 5, Cannon 8, Wizard 12,
Angel 18, Golem 26, Goblin 36; first-clear gems `1 + stage/4` capped at 8 + milestone) so the
player's roster tracks the enemy's.

### 14.3 The harness

`src/sim/duel.rs` runs symmetric bot-vs-bot duels: identical mana, card costs, cooldowns and card
levels for both sides, no bow, no stage scaling, 1200 HP towers, 120 s cap (timeout decided by tower
HP). Thirteen tactics are compared: eight single-class spam bots and five compositions -

- `Swarm` (Warrior screen + Ninja flood), `TankDps` (Golem, Gunner, Wizard),
- `Siege` (Warrior screen + Cannon + Wizard), `Raiders` (Ninja + Angel),
- `Adaptive` (six roles; reads the enemy board like the campaign AI).

Both seat orders are played with the same seeds, so every pair yields an anti-symmetric win-rate
matrix. `examples/duel_matrix.rs` prints it; `examples/tune.rs` searches per-unit hp/damage
multipliers with a (1+4) evolution strategy in four threads against a loss built from the targets
below. Candidates are applied through a thread-local override (`units::set_tuning`); the shipped
numbers were baked into `units.rs` by hand from the best run.

**Targets:** every spam tactic's mean win rate vs the field `<= 0.82`; every spam beaten by at least
one composition `>= 65%` of the time; TankDps and Adaptive beat spam fields; no composition
unbeaten (`>= 55%` counter exists).

### 14.4 Result (4 seeds per pair, mirrored)

| Level | Dominance (best tactic vs field) | Worst single-class spam mean | Every spam has a comp counter | Comps vs spam (tankdps / adaptive / siege) |
|---|---:|---:|---:|---|
| 1 | 0.76 | 0.76 (Warrior) | yes, 1.00 | .72 / .76 / .91 |
| 5 | 0.83 (Siege) | 0.55 (Cannon) | yes, 1.00 | .69 / .58 / .88 |
| 10 | 0.71 | 0.67 (Warrior) | yes, 0.75 | .78 / .81 / .58 |

Before the pass (same harness): dominance 0.91-1.00 at every level, spam_Ninja 0.73 at level 5 and
0.92 at level 10, spam_GreenGoblin 0.82-0.92 - one-class spam won the field. After: every class's
spam is answered by a composition (>= 65% of the time), and the top compositions are themselves
countered (Siege loses to TankDps and Angel spam, TankDps loses to Cannon spam, Adaptive has no free
lunch).

### 14.5 Campaign after the pass (ReferenceBot, no replays)

The reference bot now plays a role-based policy (screens, counters, tanks, damage behind, banking
for the card it wants, Mana Statue levels) instead of "spend every 10 mana", which was exactly the
spam the rebalance punishes.

- `balance_report 40 8`: **40/40 stages cleared**, 34 first-try, **avg attempts 1.32** (stages 4-60),
  bow share 21%, ladder wall for a maxed profile at **stage 70** (`examples/sweep`).
- `balance_report 25 6`: 25/25, avg 1.55, bow 24%.
- `tests/balance.rs` asserts the matrix targets at levels 1, 5, 10 and the campaign curve bands
  (runs in ~1 s).

## 15. Unit abilities, richer shots, flying (v1.0.4)

**Goals (player feedback):** strategies were balanced but the classes still felt like piles of
stats - no statuses, the same ball/orb for every projectile, no way to tell a flying unit from a
ground one, and the Golem melted to a Goblin. This pass adds mechanics without changing the
12-seed balance method (re-ran `duel_matrix` and `balance_report` afterwards).

### 15.1 Status effects (`data::units::Effect`)

`Effect` is a plain value carried by a unit def/tier and by every shot it fires:

| Effect | On hit | Implementation |
|---|---|---|
| `Burn { dps, secs }` | damage over time, stacks by refresh | `Unit.burn_t/burn_dps`; `step_status` ticks damage through `damage_unit_inner(..., emit=false)` so it never spams hit events; burn damage is counted in `stats.unit_damage` |
| `Chill { pct, secs }` | slower movement (speed x `1-pct`) and slower swings (cooldown / `1-pct`) | `Unit.chill_t/chill_pct`; read in `step_units` and `perform_attack` |
| `Knock { px }` | instant shove along the shot direction, clamped to the lane | `apply_effect_idx` moves `Unit.x` |

Effects ride on melee hits, direct hits and splash (`splash_with_effect`), so a burning cannon shell
or a chilling shard applies to everything it touches. A raider melee hit on a flying target does
75% damage (flying units are harder to hit with hand weapons) - the only mechanical meaning of
"flying" besides the AI's raider logic.

### 15.2 Per-unit abilities (T1 -> T2 -> T3)

| Unit | T1 | T2 | T3 |
|---|---|---|---|
| Warrior | - | - | **Robin Hood**: arrows (Bullet) at range 100 |
| Ninja | blades: Burn 1.5/s 2 s | Shadow Ninja: Burn 2.5/s 3 s | Storm Ninja: shurikens (Bullet), Burn 2.5/s 3 s |
| Gunner | - | - | Gatling: damage x0.70, interval 0.18 s |
| Cannon | Shell splash 45 | **Mortar**: lobbed **Bomb**, splash 58, Burn 5/s 2.5 s | **Siege Mortar**: splash 78, tower x2.4, Burn 8/s 3 s |
| Wizard | **Ice orb**: splash 55, **Chill 30% for 1.5 s** | **Wind orb**: splash 70, **Knock 46 px** | **Archwizard (FLIES)**: **Meteor** splash 95, Burn 12/s 3 s |
| Angel | **Scythe** (pierces 2, flying) | White Angel: pierces 3 | **Sky Angel**: pierces 4, Chill 30% 1.5 s |
| Golem | melee, 426 hp | Veteran Golem | **Stone Colossus**: splash 45 |
| Goblin | **potion flask** (Bullet), Burn 3/s 2 s, tower x0.55 | Hobgoblin: Burn 4/s 2.5 s | **Goblin King**: Burn 5/s 3 s |

New/changed numbers: Warrior 67 hp / 5.4 dmg; Ninja 50 / 10.4; Gunner 41 / 7.0; Cannon 104 / 15.6;
Wizard 104 / 16.5; Angel 112 / 23.0; **Golem 400 / 26.0** (T3 hp x1.22); Goblin 135 / 27.5 at 96
mana, **tower_mult 0.55**, no splash at any tier. Golem went from "squishy" (305 hp) to reliably
eating ~17 Goblin hits at L1 (426 hp vs 27.5 per 0.9 s + burn) and ~25 hits at L3 Goblin King
(1227 hp after x1.72 level and x1.22 T3 vs ~76 per swing).

### 15.3 New projectiles (`sim/projectile.rs`, `render/battlefield.rs`)

- `ShotKind::Bomb` - high lob with a fuse spark; explodes with splash + Burn.
- `ShotKind::Meteor` - falls diagonally out of the caster's sky onto the target tile (Burn + big
  splash); `SimEvent::MeteorImpact`.
- `ShotKind::Scythe` - straight-flying spinning blade; sweeps a segment each tick, cuts each unit at
  most once, keeps going for `pierce` hits or 250 px, then drops into the tower if aimed at it.
- Orbs now read their effect: cyan shard-ring ice orb (Chill) vs white swirl wind orb (Knock), with
  `SimEvent::Frost` / `SimEvent::Gust` bursts; Bullet with an effect draws as a green potion flask.
- `Shot` gained `effect`, `pierce_left`, `travel`, `max_travel`, `hit`, `dir`, `start_x/start_h`.

### 15.4 Flying visuals

`Unit.flying` (from `TierDef.flying`, default true for Angel, true only for Wizard T3) now drives
rendering: the sprite hovers ~18 px above its feet with a bobbing offset over a soft ground shadow
plus wind wisps, and the Archwizard draws feather wings (`unit_doodle(..., flying)`); the shop/help
portraits call `units::flying_at(id, level)` so the Archwizard and all Angel forms show as fliers.
Status markers: flame ticks above burning units, an ice ring + snowflake above chilled units, hp
bars lifted above the hover height.

### 15.5 Balance after the pass (4 seeds, 13 tactics; tests: 2 seeds)

| Level | Best tactic vs field | Worst spam mean | Comps vs spam (tankdps / siege / adaptive) |
|---|---:|---:|---|
| 1 | 0.938 (tank+dps) | 0.61 (Dark Angel) | .91 / .83 / .85 |
| 5 | 0.833 | 0.65 (Dark Angel) | .86 / .88 / .66 |
| 10 | 0.724 | 0.66 (Dark Angel) | .84 / .56 / .76 |

`tests/balance.rs` still passes unchanged (spam mean <= 0.82, every spam countered by a comp >= 0.65,
tankdps/adaptive beat pure spam, no comp unbeatable). Level 1 tank+dps is the one soft spot (0.94);
it is kept because the Golem's HP was deliberately raised per player feedback. Campaign
(`balance_report 40 8`): 40/40 cleared, 35 first-try, avg attempts 1.22, bow share 19.1%; maxed wall
(`sweep`) 66. `INKFONT_SHOT=clash|clash_late` renders a maxed staged battle for eyeballing the new
shots and flying units.

**Tuning notes:** the first attempt at the Goblin (splash 26 + burn) was an auto-win (1.00 dominance)
because a splash bruiser both wiped swarms and out-ranged everything; it is back to single-target
plus a burn, and its tower damage was cut to 0.55x so "goblin spam" cannot race keeps. Angel was
likewise brought down (hp 143 -> 112, dmg 29 -> 23, pierce 3/4/5 -> 2/3/4) after its scythe +
flying + raider kit dominated at level 5/10.

## 16. Wide-screen viewport and swipe panning (v1.1.1)

**Player report:** on wide screens (phones 20:9, tablets) the 2048 px battlefield was drawn into a
fixed 1280x720 canvas, so the game sat between two dark DESK-coloured bars; and the lane could only
be panned with the `<` `>` arrows because drag/swipe panning existed only in the desktop loop
(`main.rs`), not in the shared Android/web loop (`platform.rs`).

**Dynamic logical viewport.** The UI is still authored in 1280x720, but the logical canvas now
follows the window (`render::theme::viewport_for`):

- aspect >= 16:9: height stays 720, width = `720 * aspect` (capped at 2560);
- aspect < 16:9: width stays 1280, height = `1280 / aspect` (capped at 1180);
- `clear_background` is PAPER (not DESK), so any capped extreme ratio shows paper, never dark bars.

Both frame loops set `theme::set_viewport(vw, vh)` and `sim::set_view_w(vw)` and map the camera to
the whole logical viewport (`target = (vw/2, vh/2)`); pointer coordinates map through the same
scale. `theme::vw()/vh()` replace the fixed `W`/`H` in layout: `card_rect`, `speed_rect`,
`pause_rect`, `enemy_hp_rect` (right-anchored), `mana_bar_rect` (centred), the minimap, overlays and
panels are centred, the bow panel stays left-anchored. Fixed-width 1280 tables (stage-select
card+panel, shop rows, settings list) shift by `theme::menu_dx() = (vw-1280)/2`; help boxes widen;
the title art, VS burst, buttons and the ground line re-centre on `vw()/2`.

**The lane view widens instead of letterboxing.** `sim::view_w()` (atomic, default 1280) is the
current visible window width; `BattleSession::set_cam_x` clamps to `WORLD_W - view_w()`, the
minimap draws the viewport box with it, and a 20:9 phone sees 1600 world px at once (less panning).
Battlefield culling uses `vw()`.

**Swipe / drag panning everywhere.** `BattleSession::handle_drag_pan(ui)` (app/battle.rs) is the one
drag implementation: a press inside the lane area (y 140 .. vh-140, not while dragging the bow
slider, paused or on the result overlay) starts a drag, moving the pointer scrolls the camera 1:1,
releasing ends it. Both `platform.rs` (Android + web, where `ui` merges `touches()` and the mouse)
and `main.rs` call it; keyboard panning now works on web too (Left/Right pan when the bow is not in
MANUAL mode, otherwise they aim). The `<` `>` arrows became a real tap control: one tap scrolls 45%
of a screen (`view_w * 0.45`), the minimap still drags, a small "swipe the lane or tap the arrows"
hint shows for the first 14 s when the field is wider than one screen.

**Checks:** `tests/rules.rs` gained `camera_pans_with_the_runtime_view_width` and
`drag_pan_scrolls_and_clamps_the_camera` (61 tests green). `scripts/shoot_wide.sh` runs the desktop
build under Xvfb at 2400x1080 (`INKFONT_WIN=2400x1080` overrides `window_conf`); clash, title,
result, stage-select and shop screenshots at 20:9 were reviewed: full-bleed paper, no dark bars,
HUD edge-anchored/centred, no clipped panels.
