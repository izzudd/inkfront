//! Bot-vs-bot duels: the harness used to tune unit balance (see spec.md §14).
//!
//! Both sides fight on a symmetric arena with identical rules (same mana, same card
//! costs and cooldowns, no bow, no stage scaling), each commanded by a simple tactic:
//! either spamming a single class or playing a role-based composition. The win-rate
//! matrix between tactics is the balance signal: a healthy roster has no tactic that
//! beats the field, and every tactic has a counter.

use crate::data::units::{def, ALL_UNITS, AttackKind, UnitId, UNIT_COUNT};
use crate::data::upgrades;

use super::types::*;
use super::{Battle, BattleConfig, DuelCfg, Unit};

pub const DUEL_TOWER_HP: f32 = 1200.0;
pub const DUEL_MAX_SECONDS: f32 = 120.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tactic {
    /// Deploy only this class, whenever mana allows.
    Spam(UnitId),
    /// Cheap bodies only: Warrior + Ninja flood.
    Swarm,
    /// Tank in front, ranged damage behind, area damage against clumps.
    TankDps,
    /// Warrior screen, Cannon + Wizard area damage.
    Siege,
    /// Fast raiders (Ninja + Angel) that dive past tanks to the ranged backline.
    Raiders,
    /// Reads the opponent: splash vs clumps, high single-target vs tanks,
    /// fast raiders vs ranged lines, otherwise tank + damage.
    Adaptive,
}

pub const SPAM_TACTICS: [Tactic; 8] = [
    Tactic::Spam(UnitId::Warrior),
    Tactic::Spam(UnitId::Ninja),
    Tactic::Spam(UnitId::Gunner),
    Tactic::Spam(UnitId::Cannon),
    Tactic::Spam(UnitId::Wizard),
    Tactic::Spam(UnitId::Angel),
    Tactic::Spam(UnitId::Golem),
    Tactic::Spam(UnitId::Goblin),
];

pub const COMBO_TACTICS: [Tactic; 5] = [
    Tactic::Swarm,
    Tactic::TankDps,
    Tactic::Siege,
    Tactic::Raiders,
    Tactic::Adaptive,
];

impl Tactic {
    pub fn name(self) -> String {
        match self {
            Tactic::Spam(id) => format!("spam_{}", def(id).base_name.replace(' ', "")),
            Tactic::Swarm => "combo_swarm".to_string(),
            Tactic::TankDps => "combo_tankdps".to_string(),
            Tactic::Siege => "combo_siege".to_string(),
            Tactic::Raiders => "combo_raiders".to_string(),
            Tactic::Adaptive => "combo_adaptive".to_string(),
        }
    }

    pub fn deck(self) -> Vec<UnitId> {
        match self {
            Tactic::Spam(id) => vec![id],
            Tactic::Swarm => vec![UnitId::Warrior, UnitId::Ninja],
            Tactic::TankDps => vec![UnitId::Golem, UnitId::Gunner, UnitId::Wizard],
            Tactic::Siege => vec![UnitId::Warrior, UnitId::Cannon, UnitId::Wizard],
            Tactic::Raiders => vec![UnitId::Warrior, UnitId::Ninja, UnitId::Angel],
            Tactic::Adaptive => vec![
                UnitId::Warrior,
                UnitId::Ninja,
                UnitId::Gunner,
                UnitId::Cannon,
                UnitId::Wizard,
                UnitId::Golem,
            ],
        }
    }
}

pub fn all_tactics() -> Vec<Tactic> {
    let mut v: Vec<Tactic> = SPAM_TACTICS.to_vec();
    v.extend_from_slice(&COMBO_TACTICS);
    v
}

fn enemy_units(b: &Battle, team: Team) -> Vec<&Unit> {
    let opp = team.opponent();
    b.units.iter().filter(|u| u.team == opp && !u.dead).collect()
}

fn pick_cheapest_affordable(b: &Battle, team: Team) -> Option<UnitId> {
    let deck = match team {
        Team::Player => &b.cfg.loadout,
        Team::Enemy => match &b.cfg.duel {
            Some(d) => &d.enemy_deck,
            None => return None,
        },
    };
    let mut best: Option<UnitId> = None;
    for id in deck.iter() {
        if b.affordable_for(team, *id) {
            if best.is_none() || def(*id).mana_cost < def(best.unwrap()).mana_cost {
                best = Some(*id);
            }
        }
    }
    best
}

/// The tactic's next deployment choice, or None to keep banking mana.
pub fn choose(tactic: Tactic, b: &Battle, team: Team) -> Option<UnitId> {
    if b.outcome().is_some() {
        return None;
    }
    // Never sit on a full mana bar: dump into the cheapest card that fits.
    if b.mana_of(team) >= b.mana_cap() * 0.9 {
        if let Some(id) = pick_cheapest_affordable(b, team) {
            return Some(id);
        }
    }
    let mine = |id: UnitId| b.alive_of(team, id);
    let aff = |id: UnitId| b.affordable_for(team, id);
    match tactic {
        Tactic::Spam(id) => {
            if aff(id) {
                Some(id)
            } else {
                None
            }
        }
        Tactic::Swarm => {
            // A thin warrior screen in front, then a steady stream of ninjas.
            if mine(UnitId::Warrior) < 2 && aff(UnitId::Warrior) {
                Some(UnitId::Warrior)
            } else if aff(UnitId::Ninja) {
                Some(UnitId::Ninja)
            } else if aff(UnitId::Warrior) {
                Some(UnitId::Warrior)
            } else {
                None
            }
        }
        Tactic::TankDps => {
            let foes = enemy_units(b, team);
            let air = foes.iter().any(|u| u.flying);
            let clump = foes.iter().filter(|u| u.max_hp <= 90.0).count() >= 3;
            if air {
                if aff(UnitId::Gunner) {
                    return Some(UnitId::Gunner);
                }
                if aff(UnitId::Wizard) {
                    return Some(UnitId::Wizard);
                }
            }
            if mine(UnitId::Golem) == 0 {
                if aff(UnitId::Golem) {
                    return Some(UnitId::Golem);
                }
                // Bank for the tank unless the bar is nearly full.
                if b.mana_of(team) < b.mana_cap() * 0.85 {
                    return None;
                }
            }
            if clump && aff(UnitId::Wizard) {
                return Some(UnitId::Wizard);
            }
            if aff(UnitId::Gunner) {
                return Some(UnitId::Gunner);
            }
            if aff(UnitId::Wizard) {
                return Some(UnitId::Wizard);
            }
            None
        }
        Tactic::Siege => {
            let foes = enemy_units(b, team);
            if mine(UnitId::Warrior) < 2 && aff(UnitId::Warrior) {
                return Some(UnitId::Warrior);
            }
            if foes.len() >= 3 {
                if aff(UnitId::Wizard) {
                    return Some(UnitId::Wizard);
                }
                if aff(UnitId::Cannon) {
                    return Some(UnitId::Cannon);
                }
            }
            if aff(UnitId::Cannon) {
                Some(UnitId::Cannon)
            } else if aff(UnitId::Wizard) {
                Some(UnitId::Wizard)
            } else if aff(UnitId::Warrior) && mine(UnitId::Warrior) < 4 {
                Some(UnitId::Warrior)
            } else {
                None
            }
        }
        Tactic::Raiders => {
            let foes = enemy_units(b, team);
            let back_line = foes.iter().filter(|u| u.range >= 90.0).count();
            if back_line >= 2 && aff(UnitId::Angel) {
                Some(UnitId::Angel)
            } else if aff(UnitId::Ninja) {
                Some(UnitId::Ninja)
            } else if aff(UnitId::Angel) {
                Some(UnitId::Angel)
            } else {
                None
            }
        }
        Tactic::Adaptive => {
            let foes = enemy_units(b, team);
            let air = foes.iter().filter(|u| u.flying).count();
            let clump = foes.iter().filter(|u| u.max_hp <= 100.0).count();
            let big = foes.iter().filter(|u| u.max_hp >= 180.0).count();
            let raiders = foes.iter().filter(|u| u.raider).count();
            let ranged = foes.iter().filter(|u| u.range >= 90.0).count();
            // 0. Flying threats: respond with anti-air (Gunner or Wizard).
            if air >= 2 && (aff(UnitId::Gunner) || aff(UnitId::Wizard)) {
                return if aff(UnitId::Gunner) { Some(UnitId::Gunner) } else { Some(UnitId::Wizard) };
            }
            // 1. Clumps of cheap bodies or raiders on my backline: area damage.
            if (clump >= 3 || raiders >= 2 || foes.len() >= 5) && (aff(UnitId::Wizard) || aff(UnitId::Cannon)) {
                if aff(UnitId::Wizard) {
                    return Some(UnitId::Wizard);
                }
                return Some(UnitId::Cannon);
            }
            // 2. Enemy has a wall: keep one of my own in front, then sustained damage.
            if big >= 1 {
                if mine(UnitId::Golem) == 0 && mine(UnitId::Warrior) == 0 {
                    if aff(UnitId::Golem) {
                        return Some(UnitId::Golem);
                    }
                    if aff(UnitId::Warrior) {
                        return Some(UnitId::Warrior);
                    }
                }
                if aff(UnitId::Gunner) {
                    return Some(UnitId::Gunner);
                }
                if aff(UnitId::Ninja) {
                    return Some(UnitId::Ninja);
                }
            }
            // 3. Enemy backline: raiders eat it.
            if ranged >= 2 {
                if aff(UnitId::Ninja) {
                    return Some(UnitId::Ninja);
                }
            }
            // 4. Default: tank first, then damage behind it.
            if mine(UnitId::Golem) == 0 {
                if aff(UnitId::Golem) {
                    return Some(UnitId::Golem);
                }
                if mine(UnitId::Warrior) < 2 && aff(UnitId::Warrior) {
                    return Some(UnitId::Warrior);
                }
            }
            if aff(UnitId::Gunner) {
                return Some(UnitId::Gunner);
            }
            if aff(UnitId::Wizard) {
                return Some(UnitId::Wizard);
            }
            if aff(UnitId::Ninja) {
                return Some(UnitId::Ninja);
            }
            None
        }
    }
}

pub struct DuelResult {
    /// 1.0 = A won, 0.0 = B won, 0.5 = timeout draw (equal tower HP).
    pub score: f32,
    pub seconds: f32,
    pub tower_frac: [f32; 2],
}

/// One symmetric duel between two tactics at a fixed unit level.
pub fn duel(a: Tactic, b: Tactic, level: u8, seed: u64) -> DuelResult {
    let deck_a = a.deck();
    let deck_b = b.deck();
    let mut levels = [0u8; UNIT_COUNT];
    for id in deck_a.iter().chain(deck_b.iter()) {
        levels[id.index()] = level;
    }
    let cfg = BattleConfig {
        stage: 1,
        loadout: deck_a,
        levels,
        mana_cap: upgrades::BASE_MANA_CAP,
        mana_regen: upgrades::BASE_MANA_REGEN,
        gold_mult: 1.0,
        cooldown_mult: 1.0,
        player_tower_hp: DUEL_TOWER_HP,
        bow_power: 0,
        bow_speed: 0,
        bow_range: 0,
        bow_manual: false,
        bow_angle: 45.0,
        seed: seed.max(1),
        duel: Some(DuelCfg { tower_hp: DUEL_TOWER_HP, enemy_deck: deck_b }),
    };
    let mut battle = Battle::new(cfg);
    let trace = std::env::var("DUEL_TRACE").is_ok();
    let mut next_print = 0.0f32;
    while battle.outcome().is_none() && battle.time < DUEL_MAX_SECONDS {
        if let Some(id) = choose(a, &battle, Team::Player) {
            battle.try_spawn_for(Team::Player, id);
        }
        if let Some(id) = choose(b, &battle, Team::Enemy) {
            battle.try_spawn_for(Team::Enemy, id);
        }
        battle.step(MAX_STEP);
        if battle.events.len() > 512 {
            battle.events.clear();
        }
        if trace && battle.time >= next_print {
            next_print += 10.0;
            let alive = |team: Team| battle.units.iter().filter(|u| !u.dead && u.team == team).count();
            println!(
                "t={:.0} P: units={} mana={:.0} tower={:.0} | E: units={} mana={:.0} tower={:.0}",
                battle.time,
                alive(Team::Player),
                battle.mana_of(Team::Player),
                battle.tower_hp(Team::Player),
                alive(Team::Enemy),
                battle.mana_of(Team::Enemy),
                battle.tower_hp(Team::Enemy)
            );
        }
    }
    let pa = (battle.tower_hp(Team::Player) / DUEL_TOWER_HP).clamp(0.0, 1.0);
    let pb = (battle.tower_hp(Team::Enemy) / DUEL_TOWER_HP).clamp(0.0, 1.0);
    let score = match battle.outcome() {
        Some(Outcome::Victory) => 1.0,
        Some(Outcome::Defeat) => 0.0,
        None => {
            if pa > pb + 0.02 {
                1.0
            } else if pb > pa + 0.02 {
                0.0
            } else {
                0.5
            }
        }
    };
    DuelResult { score, seconds: battle.time, tower_frac: [pa, pb] }
}

/// Round-robin win-rate matrix: `m[a][b]` is how often tactic `a` beats tactic `b`
/// (0..1). Every unordered pair is played from both sides and over all `seeds`, which
/// cancels seat and seed bias; the result is anti-symmetric around 0.5.
pub fn matrix(tactics: &[Tactic], level: u8, seeds: &[u64]) -> (Vec<Vec<f32>>, f32, f32) {
    let n = tactics.len();
    let mut m = vec![vec![0.5f32; n]; n];
    let mut dur = 0.0f32;
    let mut cnt = 0.0f32;
    let mut draws = 0.0f32;
    for i in 0..n {
        for j in (i + 1)..n {
            let mut ij = 0.0;
            let mut ji = 0.0;
            for s in seeds {
                let r1 = duel(tactics[i], tactics[j], level, *s);
                let r2 = duel(tactics[j], tactics[i], level, *s);
                ij += r1.score;
                ji += r2.score;
                dur += r1.seconds + r2.seconds;
                cnt += 2.0;
                draws += (r1.score == 0.5) as u32 as f32 + (r2.score == 0.5) as u32 as f32;
            }
            let k = seeds.len() as f32;
            let a = (ij / k + (1.0 - ji / k)) * 0.5;
            m[i][j] = a;
            m[j][i] = 1.0 - a;
        }
    }
    (m, dur / cnt.max(1.0), draws / cnt.max(1.0))
}

/// Replicator dynamics on the symmetric zero-sum game: returns the limiting mix.
/// A healthy roster keeps several tactics alive; a dominant tactic collapses the mix
/// onto itself.
pub fn replicator(m: &[Vec<f32>]) -> Vec<f32> {
    let n = m.len();
    if n == 0 {
        return Vec::new();
    }
    let mut p = vec![1.0 / n as f32; n];
    for _ in 0..4000 {
        let u: Vec<f32> = (0..n)
            .map(|a| (0..n).map(|b| p[b] * (2.0 * m[a][b] - 1.0)).sum::<f32>())
            .collect();
        let mean: f32 = (0..n).map(|a| p[a] * u[a]).sum();
        let mut z = 0.0;
        for a in 0..n {
            p[a] *= 1.0 + 1.5 * (u[a] - mean);
            if p[a] < 0.0 {
                p[a] = 0.0;
            }
            z += p[a];
        }
        if z > 0.0 {
            for x in p.iter_mut() {
                *x /= z;
            }
        }
    }
    p
}

/// Normalised Shannon entropy of a mix (0 = one tactic, 1 = uniform).
pub fn mix_entropy(p: &[f32]) -> f32 {
    let n = p.len();
    if n <= 1 {
        return 0.0;
    }
    let h: f32 = p
        .iter()
        .filter(|x| **x > 1e-6)
        .map(|x| -x * x.ln())
        .sum();
    h / (n as f32).ln()
}

/// Diagnostics for a win-rate matrix.
pub struct Summary {
    /// Win rate of the strongest tactic against the rest of the field (0.5 = none).
    pub dominance: f32,
    pub row_means: Vec<f32>,
    /// How often tactic i loses its worst matchup (1.0 = some tactic beats it always).
    pub best_response: Vec<f32>,
    pub mix: Vec<f32>,
    /// Normalised entropy of the replicator equilibrium mix (1 = uniform, 0 = one tactic).
    pub entropy: f32,
    pub avg_seconds: f32,
    pub draw_rate: f32,
}

pub fn summarize(m: &[Vec<f32>], seconds: f32, draw_rate: f32) -> Summary {
    let n = m.len();
    let mut row_means = vec![0.5; n];
    let mut best_response = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        let mut cnt = 0;
        for j in 0..n {
            if i == j {
                continue;
            }
            sum += m[i][j];
            cnt += 1;
        }
        row_means[i] = sum / cnt.max(1) as f32;
        let mut br = 0.0f32;
        for j in 0..n {
            if i == j {
                continue;
            }
            br = br.max(m[j][i]);
        }
        best_response[i] = br;
    }
    let mix = replicator(m);
    let dominance = row_means.iter().cloned().fold(0.0f32, f32::max);
    Summary {
        dominance,
        row_means,
        best_response,
        entropy: mix_entropy(&mix),
        mix,
        avg_seconds: seconds,
        draw_rate,
    }
}
