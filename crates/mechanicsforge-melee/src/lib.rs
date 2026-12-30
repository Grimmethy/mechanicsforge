//! The rules of a close fight. The swing decides whether it touches; the d20 decides whether it lands clean.
//! No engine, no clock and no random numbers of its own: the caller hands those in. Every number comes from a pack.
use serde::Deserialize;
use std::collections::BTreeMap;

/// Where a swing starts, or where a guard is held, as the fighter sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Right,
    Left,
    High,
}

impl Side {
    /// The guard that stops a swing from this side: a swing from my right comes in on your left.
    pub fn guard(self) -> Side {
        match self {
            Side::Right => Side::Left,
            Side::Left => Side::Right,
            Side::High => Side::High,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Swing {
    pub wound: f64,
    pub square: f64,
    pub spent: f64,
    pub held_from_s: f64,
    pub held_full_s: f64,
    pub held_bonus: f64,
    pub timing_floor: f64,
    pub closing_bonus: f64,
    pub closing_full: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Guard {
    pub half_angle: f64,
    pub up_after_s: f64,
    pub parry_until_s: f64,
    pub open_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Touch {
    pub body: f64,
    pub weapon: f64,
    pub head: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sight {
    pub base: f64,
    pub per_wisdom: f64,
    pub least: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Breath {
    pub full: f64,
    pub back_per_s: f64,
    pub behind_guard: f64,
    pub swing: f64,
    pub heavy: f64,
    pub stopped: f64,
    pub raise: f64,
    pub dodge: f64,
    pub kick: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GoblinBreath {
    pub back_per_s: f64,
    pub swing: f64,
    pub block: f64,
    pub block_heavy: f64,
}

/// How a goblin goes for somebody: what `Raid` in worldforge-client is given.
#[derive(Clone, Debug, Deserialize)]
pub struct GoblinRaid {
    pub within: f64,
    pub rest_s: [f64; 2],
    pub wind_s: [f64; 2],
    pub tell_s: f64,
    pub strike: f64,
    pub crowd: f64,
    pub give_up_s: f64,
    pub pace: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Weapon {
    pub sides: u32,
    #[serde(default)]
    pub light: bool,
}

/// A whole melee pack.
#[derive(Clone, Debug, Deserialize)]
pub struct Rules {
    pub swing: Swing,
    pub guard: Guard,
    pub touch: Touch,
    pub sight: Sight,
    pub breath: Breath,
    pub goblin_breath: GoblinBreath,
    pub goblin_raid: GoblinRaid,
    /// Strength, dexterity, constitution, intelligence, wisdom, charisma.
    pub scores: BTreeMap<String, [i32; 6]>,
    pub weapons: BTreeMap<String, Weapon>,
}

/// What the dice need to know about somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fighter {
    pub armour: i32,
    pub to_hit: i32,
    pub sides: u32,
    pub bonus: i32,
}

/// One attack roll and what came of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blow {
    pub d20: Vec<u32>,
    pub total: i32,
    pub critical: bool,
    pub clean: bool,
    pub damage: i32,
}

/// An ability score's modifier.
pub fn modifier(score: i32) -> i32 {
    (score - 10).div_euclid(2)
}

impl Rules {
    pub fn from_toml(text: &str) -> Result<Rules, toml::de::Error> {
        toml::from_str(text)
    }

    /// How well a blow is timed: 1 when it meets the target square on, 0 while winding up and once it is spent.
    pub fn timing(&self, u: f64) -> f64 {
        let s = &self.swing;
        if u <= s.wound || u >= s.spent {
            0.0
        } else if u < s.square {
            (u - s.wound) / (s.square - s.wound)
        } else {
            (s.spent - u) / (s.spent - s.square)
        }
    }

    /// How long the swing was held back, from 0 (quick) to 1 (everything you have).
    pub fn power(&self, held_s: f64) -> f64 {
        let s = &self.swing;
        ((held_s - s.held_from_s) / (s.held_full_s - s.held_from_s)).clamp(0.0, 1.0)
    }

    /// Everything about the swing together. `closing`: how fast the two come together, metres a second.
    pub fn force(&self, power: f64, timing: f64, closing: f64) -> f64 {
        let s = &self.swing;
        let run = 1.0 + s.closing_bonus * (closing / s.closing_full).clamp(-1.0, 1.0);
        (1.0 + s.held_bonus * power) * (s.timing_floor + (1.0 - s.timing_floor) * timing) * run
    }

    /// Does the weapon, from `hand` to `tip` (x, up, z), touch somebody `tall` metres high standing at `at` (x, z)?
    pub fn touches(&self, hand: [f64; 3], tip: [f64; 3], at: [f64; 2], tall: f64) -> bool {
        let t = &self.touch;
        (0..=8).any(|i| {
            let f = f64::from(i) / 8.0;
            let p: [f64; 3] = std::array::from_fn(|j| hand[j] + (tip[j] - hand[j]) * f);
            let up = (p[1] - tall * t.head).max(0.08 - p[1]).max(0.0);
            let (x, z) = (p[0] - at[0], p[2] - at[1]);
            (x * x + z * z + up * up).sqrt() < t.body * tall + t.weapon
        })
    }

    /// The matching guard stops any swing, however strong, unless you look too far away (`turned`, radians).
    pub fn guarded(&self, guard: Side, from: Side, turned: f64) -> bool {
        guard == from.guard() && turned.abs() < self.guard.half_angle
    }

    /// A guard that has only just gone up throws the attacker open as well.
    pub fn parried(&self, up_s: f64) -> bool {
        up_s > self.guard.up_after_s && up_s < self.guard.parry_until_s
    }

    /// How near an attacker must be before you can tell the side: further for the perceptive.
    pub fn sight(&self, wisdom: i32) -> f64 {
        let s = &self.sight;
        (s.base + s.per_wisdom * f64::from(modifier(wisdom))).max(s.least)
    }

    /// Breath after `dt` seconds, and the rest still needed before it starts to come back.
    pub fn breathe(&self, air: f64, rest_s: f64, dt: f64, guarding: bool, back_per_s: f64) -> (f64, f64) {
        if rest_s > 0.0 {
            return (air, (rest_s - dt).max(0.0));
        }
        let share = if guarding { self.breath.behind_guard } else { 1.0 };
        ((air + back_per_s * share * dt).min(self.breath.full), 0.0)
    }

    /// One attack roll. With advantage the better of two d20 counts. 20 is always clean and doubles the dice, 1 never is.
    /// A touch always costs at least 1. `roll(n)` gives 1 to n.
    pub fn attack(&self, by: &Fighter, armour: i32, advantage: bool, force: f64, roll: &mut dyn FnMut(u32) -> u32) -> Blow {
        let d20: Vec<u32> = (0..if advantage { 2 } else { 1 }).map(|_| roll(20)).collect();
        let best = d20.iter().copied().max().unwrap_or(1);
        let total = best as i32 + by.to_hit;
        let critical = best == 20;
        let clean = critical || (best != 1 && total >= armour);
        let mut damage = 1;
        if clean {
            let dice: u32 = (0..if critical { 2 } else { 1 }).map(|_| roll(by.sides)).sum();
            // Halves round up, as they do on the test page these rules were tuned on.
            damage = ((f64::from(dice as i32 + by.bonus) * force + 0.5).floor() as i32).max(1);
        }
        Blow { d20, total, critical, clean, damage }
    }

    /// Somebody of a known people with a known weapon. None if the pack does not have them.
    pub fn fighter(&self, people: &str, weapon: &str, armour: i32) -> Option<Fighter> {
        let (s, w) = (self.scores.get(people)?, self.weapons.get(weapon)?);
        let bonus = if w.light { modifier(s[0]).max(modifier(s[1])) } else { modifier(s[0]) };
        Some(Fighter { armour, to_hit: bonus + 2, sides: w.sides, bonus })
    }
}
