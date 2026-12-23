//! Color Tribe commander: tempo-driven spending policy over its unlocked roster.

use rand::Rng;

use crate::data::stages::Tempo;
use crate::data::units::{def, UnitId};

use super::types::Team;
use super::Battle;

#[derive(Clone, Debug, Default)]
pub struct EnemyAI {
    pub roster: Vec<UnitId>,
    pub tempo: Tempo,
    pub think: f32,
    pub interval: f32,
    pub max_alive: usize,
    pub think_count: u32,
}

impl EnemyAI {
    pub fn new(stage: u32, tempo: Tempo, roster: Vec<UnitId>) -> EnemyAI {
        let max_alive = crate::data::stages::enemy_max_alive(stage);
        EnemyAI {
            roster,
            tempo,
            think: 1.6,
            interval: tempo.think_interval(),
            max_alive,
            think_count: 0,
        }
    }

    pub fn step(&mut self, b: &mut Battle, dt: f32) {
        if b.outcome.is_some() {
            return;
        }
        self.think -= dt;
        if self.think > 0.0 {
            return;
        }
        let jitter: f32 = b.rng.gen_range(0.85..1.15);
        self.think = (self.interval * jitter).max(0.2);
        self.think_count += 1;

        if let Some(id) = self.pick(b, false) {
            b.enemy_try_spawn(id);
        }
        // Elite tempo occasionally doubles up with a cheap screen.
        if self.tempo == Tempo::Elite && self.think_count % 3 == 0 {
            if let Some(id) = self.pick(b, true) {
                b.enemy_try_spawn(id);
            }
        }
    }

    fn affordable(&self, _b: &Battle, budget: f32, max_cost: u32) -> Vec<UnitId> {
        self.roster
            .iter()
            .copied()
            .filter(|u| {
                let c = def(*u).mana_cost;
                c as f32 <= budget && c <= max_cost
            })
            .collect()
    }

    fn pick(&mut self, b: &mut Battle, secondary: bool) -> Option<UnitId> {
        let mana = b.enemy_mana;
        let max_cost = if secondary { 24 } else { u32::MAX };
        let pool = self.affordable(b, mana, max_cost);
        if pool.is_empty() {
            return None;
        }
        let most_expensive = |pool: &[UnitId]| -> UnitId {
            *pool.iter().max_by_key(|u| def(**u).mana_cost).unwrap()
        };
        let roll: f32 = b.rng.gen();
        let pick = match self.tempo {
            Tempo::Balanced => {
                if roll < 0.70 || pool.len() == 1 {
                    most_expensive(&pool)
                } else {
                    pool[b.rng.gen_range(0..pool.len())]
                }
            }
            Tempo::Swarm => {
                if roll < 0.75 && pool.len() > 1 {
                    // Bias toward cheap bodies: weight 1 / cost^2.
                    let weights: Vec<f32> = pool.iter().map(|u| 1.0 / (def(*u).mana_cost as f32).powi(2)).collect();
                    let total: f32 = weights.iter().sum();
                    let mut t: f32 = b.rng.gen_range(0.0..total);
                    let mut chosen = pool[0];
                    for (u, w) in pool.iter().zip(weights.iter()) {
                        t -= *w;
                        if t <= 0.0 {
                            chosen = *u;
                            break;
                        }
                    }
                    chosen
                } else {
                    most_expensive(&pool)
                }
            }
            Tempo::Siege => {
                let heavy: Vec<UnitId> = pool.iter().copied().filter(|u| def(*u).mana_cost >= 36).collect();
                if !heavy.is_empty() && roll < 0.80 {
                    if roll < 0.45 {
                        most_expensive(&heavy)
                    } else {
                        heavy[b.rng.gen_range(0..heavy.len())]
                    }
                } else if roll < 0.90 && pool.len() > 1 {
                    // occasional cheap escort
                    let cheapest = *pool.iter().min_by_key(|u| def(**u).mana_cost).unwrap();
                    cheapest
                } else {
                    most_expensive(&pool)
                }
            }
            Tempo::Elite => {
                if roll < 0.85 || pool.len() == 1 {
                    most_expensive(&pool)
                } else {
                    pool[b.rng.gen_range(0..pool.len())]
                }
            }
        };
        let _ = secondary;
        // Every other decision, consider a direct answer to the player's board: area
        // damage against cheap clumps, raiders against a ranged backline, single-target
        // damage against walls. This is what punishes spamming one class.
        if self.think_count % 2 == 0 && b.stage >= 20 {
            if let Some(c) = self.counter_pick(b, &pool) {
                if b.rng.gen::<f32>() < 0.4 {
                    return Some(c);
                }
            }
        }
        Some(pick)
    }

    fn counter_pick(&self, b: &Battle, pool: &[UnitId]) -> Option<UnitId> {
        let mut cheap = 0usize;
        let mut ranged = 0usize;
        let mut wall = 0usize;
        for u in b.units.iter().filter(|u| u.team == Team::Player && !u.dead) {
            if u.max_hp <= 100.0 {
                cheap += 1;
            }
            if u.range >= 90.0 {
                ranged += 1;
            }
            if u.max_hp >= 200.0 {
                wall += 1;
            }
        }
        let mut best: Option<(f32, UnitId)> = None;
        for id in pool.iter() {
            let d = def(*id);
            let dps = d.dmg / d.atk_interval;
            let dps_per_mana = dps / d.mana_cost as f32;
            let mut score = 0.0f32;
            if d.splash > 0.0 && cheap >= 3 {
                score += 1.0 + 0.1 * cheap as f32;
            }
            if d.raider && ranged >= 2 {
                score += 1.2;
            }
            if dps_per_mana > 0.85 && d.splash == 0.0 && wall >= 1 {
                score += 1.0;
            }
            if d.hp >= 250.0 && cheap >= 4 && ranged <= 1 {
                score += 0.6;
            }
            if score > 0.0 && best.map_or(true, |(bs, _)| score > bs) {
                best = Some((score, *id));
            }
        }
        best.map(|(_, id)| id)
    }
}
