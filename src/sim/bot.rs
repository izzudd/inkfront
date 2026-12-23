//! ReferenceBot: a deterministic "reasonable player" used to prove the balance
//! targets in spec.md section 7. It plays with auto-aim, spends mana greedily on the
//! most expensive affordable card (to avoid waste when near the cap), buys the Mana
//! Statue when it is clearly worth it, and between battles buys the upgrade with the
//! best marginal-value-per-gold score. It never replays a cleared stage.

use crate::data::profile::{BattleReport, Profile};
use crate::data::units::{def, level_up_cost, UnitId, ALL_UNITS, LOADOUT_SLOTS, MAX_LEVEL};
use crate::data::upgrades::{self, MetaId, ALL_META, META_MAX_LEVEL};

use super::types::*;
use super::{Battle, BattleConfig};

#[derive(Clone, Debug)]
pub struct PlayResult {
    pub outcome: Option<Outcome>,
    pub seconds: f32,
    pub gold: u32,
    pub kills: u32,
    pub stats: BattleStats,
    pub statue_level: u8,
    pub tower_hp: f32,
    pub enemy_tower_hp: f32,
}

/// One tick of bot decision making: a role-based "reasonable player" (spec.md §13).
/// It answers the enemy board (area damage against clumps and raiders, sustained
/// damage against walls, raiders against backlines), keeps one tank or a thin warrior
/// screen in front, and otherwise spends on damage behind that front.
pub fn bot_step(b: &mut Battle) {
    // Mana Statue: take the first three levels once the fight has settled.
    if b.statue_level < 3 {
        if let Some(cost) = b.next_statue_cost() {
            if b.time > 15.0 && b.mana >= cost as f32 + 25.0 {
                b.try_upgrade_statue();
            }
        }
    }
    if b.outcome().is_some() {
        return;
    }
    let cap = b.mana_cap();
    for id in bot_wishlist(b) {
        if !b.cfg.loadout.contains(&id) {
            continue;
        }
        let idx = id.index();
        if b.global_lock > 0.0 || b.cooldowns[idx] > 0.0 {
            continue;
        }
        if b.card_affordable(id) {
            if b.try_spawn(id) {
                return;
            }
        }
        let cost = def(id).mana_cost as f32;
        // Bank for the card we actually want instead of dumping mana into the next
        // best thing - unless that card can never fit in the mana bar.
        if cost <= cap {
            return;
        }
    }
}

/// Deployment wishlist, best first.
fn bot_wishlist(b: &Battle) -> Vec<UnitId> {
    let mut clump = 0usize;
    let mut wall = 0usize;
    let mut raiders = 0usize;
    let mut ranged = 0usize;
    let mut foes = 0usize;
    for u in b.units.iter().filter(|u| u.team == Team::Enemy && !u.dead) {
        foes += 1;
        if u.max_hp <= 100.0 {
            clump += 1;
        }
        if u.max_hp >= 200.0 {
            wall += 1;
        }
        if u.raider {
            raiders += 1;
        }
        if u.range >= 90.0 {
            ranged += 1;
        }
    }
    let mut order: Vec<UnitId> = Vec::new();
    // 1. Answer the board in front of us.
    if clump >= 3 || raiders >= 2 || foes >= 5 {
        order.push(UnitId::Wizard);
        order.push(UnitId::Cannon);
    }
    if wall >= 1 {
        order.push(UnitId::Gunner);
        order.push(UnitId::Goblin);
    }
    if ranged >= 2 {
        order.push(UnitId::Ninja);
        order.push(UnitId::Angel);
    }
    // 2. One tank in front, or two warriors as a budget screen.
    let golem_alive = b.alive_of(Team::Player, UnitId::Golem);
    if golem_alive == 0 {
        order.push(UnitId::Golem);
        if b.alive_of(Team::Player, UnitId::Warrior) < 2 {
            order.push(UnitId::Warrior);
        }
    }
    // 3. Damage behind the front. (No Warrior here: cheap chaff is only a screen when
    // the front is thin or the mana bar is about to overflow - otherwise the bot would
    // spend every 10 mana on chaff instead of saving for real cards.)
    order.extend([
        UnitId::Gunner,
        UnitId::Wizard,
        UnitId::Cannon,
        UnitId::Ninja,
        UnitId::Angel,
        UnitId::Goblin,
    ]);
    if b.alive_of(Team::Player, UnitId::Warrior) < 2 {
        order.push(UnitId::Warrior);
    }
    // 4. Sitting on a full bar: dump into the cheapest thing we have.
    if b.mana >= b.mana_cap() * 0.9 {
        let mut cheap = b.cfg.loadout.clone();
        cheap.sort_by_key(|id| def(*id).mana_cost);
        order.extend(cheap);
    }
    order
}

pub fn play_battle(cfg: &BattleConfig, seed: u64) -> PlayResult {
    let mut c = cfg.clone();
    c.seed = seed;
    let mut b = Battle::new(c);
    let max_seconds = 900.0;
    while b.outcome().is_none() && b.time < max_seconds {
        bot_step(&mut b);
        b.step(MAX_STEP);
        if b.events.len() > 4096 {
            b.events.clear();
        }
    }
    PlayResult {
        outcome: b.outcome(),
        seconds: b.time,
        gold: b.gold_earned(),
        kills: b.kills(),
        stats: b.stats,
        statue_level: b.statue_level,
        tower_hp: b.tower_hp(Team::Player),
        enemy_tower_hp: b.tower_hp(Team::Enemy),
    }
}

// ---------------------------------------------------------------- between battles

/// A sensible player roster: cheap anchors first, then the strongest power cards.
const BOT_PREFERENCE: [UnitId; 8] = [
    UnitId::Warrior,
    UnitId::Gunner,
    UnitId::Wizard,
    UnitId::Cannon,
    UnitId::Ninja,
    UnitId::Golem,
    UnitId::Angel,
    UnitId::Goblin,
];

/// Roster the bot takes into battle: first six unlocked in `BOT_PREFERENCE` order.
pub fn bot_loadout(p: &Profile) -> Vec<UnitId> {
    let mut v: Vec<UnitId> = BOT_PREFERENCE.iter().copied().filter(|id| p.unlocked(*id)).collect();
    v.truncate(LOADOUT_SLOTS);
    v
}

fn apply_bot_loadout(p: &mut Profile) {
    let want = bot_loadout(p);
    for id in ALL_UNITS {
        p.loadout[id.index()] = want.contains(&id);
    }
}

/// Marginal value of a unit's next level (in "relative power" units).
fn unit_level_value(id: UnitId, level: u8) -> f32 {
    let l = level as f32;
    let base_gain = 0.08 / (1.0 + 0.08 * (l - 1.0));
    let tier_bonus = if level == 4 {
        0.55 // Tier 2 form
    } else if level == 9 {
        0.75 // Tier 3 ascension
    } else {
        0.0
    };
    let weight = match id {
        UnitId::Warrior => 0.85,
        UnitId::Ninja => 0.9,
        UnitId::Gunner => 0.85,
        UnitId::Cannon => 0.9,
        UnitId::Wizard => 0.95,
        UnitId::Angel => 1.0,
        UnitId::Golem => 0.95,
        UnitId::Goblin => 1.0,
    };
    (base_gain + tier_bonus) * weight
}

fn meta_value(id: MetaId, level: u8) -> f32 {
    let l = level as f32;
    match id {
        MetaId::ManaRegen => 0.08 / (1.0 + 0.08 * l) * 1.0,
        MetaId::ManaMax => 0.10 / (1.0 + 0.10 * l) * 0.35,
        MetaId::GoldGain => 0.08 / (1.0 + 0.08 * l) * 0.8,
        MetaId::BowPower => {
            let b = match level {
                4 | 9 | 14 | 19 => 0.12,
                _ => 0.0,
            };
            0.10 / (1.0 + 0.10 * l) * 0.55 + b
        }
        MetaId::BowSpeed => 0.06 / (1.0 + 0.06 * l) * 0.35,
        MetaId::BowRange => 0.05 / (1.0 + 0.05 * l) * 0.15,
        MetaId::CastleHp => 0.12 / (1.0 + 0.12 * l) * 0.45,
        MetaId::CoolTime => (0.03 / (1.0 - 0.03 * l).max(0.4)) * 0.45,
    }
}

/// Buy whatever gives the best marginal value per gold, until nothing is affordable.
/// Returns the names of the purchases made, in order.
pub fn auto_spend(p: &mut Profile) -> Vec<String> {
    let mut log = Vec::new();
    apply_bot_loadout(p);

    // 1. Spend gems on unlocks (in roster order) whenever affordable.
    loop {
        let next_locked = ALL_UNITS
            .iter()
            .copied()
            .skip(1)
            .find(|id| !p.unlocked(*id) && p.gems >= def(*id).unlock_gems);
        match next_locked {
            Some(id) => {
                if p.try_unlock(id).is_ok() {
                    log.push(format!("unlock {}", def(id).base_name));
                    apply_bot_loadout(p);
                    continue;
                }
                break;
            }
            None => break,
        }
    }

    // 2. Gold purchases by marginal value / cost.
    loop {
        let mut best: Option<(f32, Purchase)> = None;
        for m in ALL_META {
            if let Some(cost) = p.next_meta_cost(m) {
                if p.gold >= cost && p.meta_level(m) < META_MAX_LEVEL {
                    let score = meta_value(m, p.meta_level(m)) / cost as f32;
                    if best.as_ref().map_or(true, |(s, _)| score > *s) {
                        best = Some((score, Purchase::Meta(m)));
                    }
                }
            }
        }
        for id in ALL_UNITS {
            if p.unlocked(id) {
                if let Some(up) = p.next_unit_upgrade(id) {
                    if p.gold >= up.gold && p.gems >= up.gems {
                        let score = unit_level_value(id, up.from_level) / up.gold as f32;
                        if best.as_ref().map_or(true, |(s, _)| score > *s) {
                            best = Some((score, Purchase::Unit(id)));
                        }
                    }
                }
            }
        }
        match best {
            Some((_, Purchase::Meta(m))) => {
                if p.try_upgrade_meta(m).is_err() {
                    break;
                }
                log.push(format!("{} -> {}", def_meta_name(m), p.meta_level(m)));
            }
            Some((_, Purchase::Unit(id))) => {
                let to = p.level(id) + 1;
                if p.try_upgrade_unit(id).is_err() {
                    break;
                }
                log.push(format!("{} -> L{}", def(id).base_name, to));
            }
            None => break,
        }
    }
    log
}

enum Purchase {
    Meta(MetaId),
    Unit(UnitId),
}

fn def_meta_name(m: MetaId) -> &'static str {
    upgrades::meta_def(m).name
}

// ---------------------------------------------------------------- harness

#[derive(Clone, Debug)]
pub struct StageRun {
    pub stage: u32,
    pub attempts: u32,
    pub won: bool,
    pub seconds_total: f32,
    pub gold_before: u32,
    pub gold_after: u32,
    pub gems_after: u32,
    pub purchases: Vec<String>,
    pub bow_share: f32,
    pub cleared_first_try: bool,
    /// Snapshot of the profile after this stage's purchases.
    pub meta_total: u32,
    pub unit_levels_sum: u32,
    pub unlocked: u32,
    pub earned_cum: u64,
    pub spent_cum: u64,
}

pub struct CampaignResult {
    pub stages: Vec<StageRun>,
    pub profile: Profile,
    pub total_seconds: f32,
    pub reached_stage: u32,
}

/// Play stages 1..=max_stage without ever replaying a cleared stage.
/// Stops when a stage takes more than `max_attempts` tries (the wall).
pub fn run_campaign(max_stage: u32, max_attempts: u32) -> CampaignResult {
    let mut p = Profile::new_game();
    let mut stages = Vec::new();
    let mut total_seconds = 0.0;
    let mut reached = 0;
    let mut stage = 1;
    while stage <= max_stage {
        let cfg = BattleConfig::from_profile(&p, stage);
        let gold_before = p.gold;
        let mut attempts = 0;
        let mut seconds_total = 0.0;
        let mut bow_dmg = 0.0;
        let mut unit_dmg = 0.0;
        let mut purchases = Vec::new();
        let mut won = false;
        loop {
            attempts += 1;
            let r = play_battle(&cfg, (stage as u64) * 1000 + attempts as u64);
            total_seconds += r.seconds;
            seconds_total += r.seconds;
            bow_dmg += r.stats.bow_damage;
            unit_dmg += r.stats.unit_damage;
            let report = BattleReport {
                stage,
                won: r.outcome == Some(Outcome::Victory),
                gold: r.gold,
                kills: r.kills,
                seconds: r.seconds,
            };
            p.apply_report(&report);
            won = report.won;
            if won {
                break;
            }
            // After a loss the player spends gold and tries again.
            purchases.extend(auto_spend(&mut p));
            if attempts >= max_attempts {
                break;
            }
        }
        purchases.extend(auto_spend(&mut p));
        let total_dmg = (bow_dmg + unit_dmg).max(1.0);
        stages.push(StageRun {
            stage,
            attempts,
            won,
            seconds_total,
            gold_before,
            gold_after: p.gold,
            gems_after: p.gems,
            purchases,
            bow_share: bow_dmg / total_dmg,
            cleared_first_try: won && attempts == 1,
            meta_total: p.total_meta_levels(),
            unit_levels_sum: p.unit_levels.iter().map(|l| *l as u32).sum(),
            unlocked: p.unlocked_count() as u32,
            earned_cum: p.lifetime.gold_earned,
            spent_cum: p.lifetime.gold_earned.saturating_sub(p.gold as u64),
        });
        if !won {
            reached = stage - 1;
            break;
        }
        reached = stage;
        stage += 1;
    }
    CampaignResult { stages, profile: p, total_seconds, reached_stage: reached }
}

// ---------------------------------------------------------------- unit probes

#[derive(Clone, Debug)]
pub struct Probe {
    pub id: UnitId,
    pub level: u8,
    pub cost: u32,
    pub damage: f32,
    pub tower_damage: f32,
    pub absorbed: f32,
    pub survived: bool,
    pub killed_enemies: u32,
    /// (damage dealt + 0.6 * damage absorbed) per point of mana.
    pub efficiency: f32,
}

/// Fair arena probe: one player unit of `id` at `level` fights a steady stream of
/// fresh enemy warriors (up to 4 alive at a time) for 25 seconds, with the bow and
/// enemy AI disabled and tower damage ignored. Efficiency = (damage dealt to enemy
/// units + 0.6 × damage absorbed) / mana cost.
pub fn probe_unit(id: UnitId, level: u8) -> Probe {
    let mut c = BattleConfig::for_stage(1);
    c.loadout = vec![id];
    c.levels[id.index()] = level;
    c.player_tower_hp = 1_000_000.0;
    let mut b = Battle::new(c);
    b.ai.roster.clear();
    b.enemy_max_alive = 0;
    b.bow.interval = 9999.0;
    b.bow.cd = 9999.0;
    b.mana_cap_base = 10_000.0;
    b.mana = 10_000.0;
    b.enemy_mana = 0.0;
    b.enemy_mana_regen = 0.0;
    assert!(b.try_spawn(id));
    b.units[0].x = 330.0;
    for k in 0..3 {
        let uid = b.spawn_unit(Team::Enemy, UnitId::Warrior, 1, 1.0, 1.0);
        if let Some(u) = b.units.iter_mut().find(|u| u.id == uid) {
            u.x = 450.0 + k as f32 * 40.0;
        }
    }
    let start_enemy_tower = b.tower_hp(Team::Enemy);
    let mut next_wave = 6.0;
    for _ in 0..(25 * 60) {
        if b.time >= next_wave {
            next_wave += 2.5;
            if b.alive_count(Team::Enemy) < 4 {
                let uid = b.spawn_unit(Team::Enemy, UnitId::Warrior, 1, 1.0, 1.0);
                b.units.iter_mut().find(|u| u.id == uid).unwrap().x = 620.0;
            }
        }
        // Keep the probe unit from walking past the arena: freeze it at 330 once it
        // has cleared the first wave so the measurement window stays comparable.
        if let Some(u) = b.units.iter_mut().find(|u| u.team == Team::Player) {
            if u.x > 520.0 {
                u.x = 520.0;
            }
        }
        b.step(MAX_STEP);
        if b.events.len() > 4096 {
            b.events.clear();
        }
    }
    let player_alive = b.units.iter().any(|u| u.team == Team::Player);
    let dmg = b.stats.unit_damage;
    let absorbed = b.stats.damage_taken;
    let tower = (start_enemy_tower - b.tower_hp(Team::Enemy)).min(b.stats.tower_damage);
    let cost = def(id).mana_cost;
    Probe {
        id,
        level,
        cost,
        damage: dmg,
        tower_damage: tower,
        absorbed,
        survived: player_alive,
        killed_enemies: b.stats.kills,
        efficiency: (dmg + 0.6 * absorbed) / cost as f32,
    }
}
