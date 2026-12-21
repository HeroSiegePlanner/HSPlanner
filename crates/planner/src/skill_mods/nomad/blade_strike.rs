//! Nomad's Blade Strike: TalentsNomad case 83 (Sep 16 exe, L0x3a4-L0x3eb) swings the weapon
//! (melee::strike), widened by Cleaving Slash's [130]; Agile Striker's roll (L0x3a8, [117]) swings
//! again 0.15 s on ([120]). A swing's hit runs ProjectileCollision05Nomad for what it holds:
//! Skewering Blades' 424 lobs a blade onto the enemy that bursts where it lands; Stacked Blade's
//! 425 piles the player's buff 34 or, on the hit that finds five stacks, fans [426] scimitars out
//! of the carrier and clears it. Catch-up Blade's roll (L0x3a4) also throws the weapon (L0x3eb),
//! which holds 425 but not 424. Both go off once a carrier: 425 is zeroed once used (L0xf4).
use crate::hitbox;
use crate::skill_effects::{Breakout, Dice, Orbit, Proc, Stacks};
use crate::skill_mods::jotunn::{damage_life, flight};
use crate::skill_mods::pyro::{blast, landing, sure, toward};
use crate::skill_mods::{Tree, melee, slicing_throw};
use crate::skill_sim::{self, ACTIVATION, Fall, Spawn};

const SKILL: &str = "blade_strike";
const CATCH_UP: &str = "catch_up_blade";
const CLEAVING: &str = "cleaving_slash";
const AGILE: &str = "agile_striker";
const SKEWERING: &str = "skewering_blades";
const STACKED: &str = "stacked_blade";
const PERCENT: f32 = 0.01;
/// The aim, the sim's +x, which the player faces too.
const AIM: f32 = 0.;
/// Case 83 [120]: Agile Striker swings again 0.15 s on.
const AGAIN: u32 = 9;
/// PC05 425 (L0xdb): buff 34's stacks the burst waits for.
const STACKS: u32 = 5;
/// Casts replayed: a whole turn of buff 34 for uses that hit once.
pub(super) const CASTS: u64 = STACKS as u64 + 1;
/// L0x3eb: an Augment_Weapon_Throw_obj (399) from the player along the aim, deltaSpeed 12 and
/// spinForce 80 (Create_0), returnTimer game_get_speed / 3 with disableReturning, by which its
/// Step ends it. Made in the player's Step, its age-2 hit check sees one move.
/// It turns 80° every Step; the game's spinForce slows 2.5 a frame down to 20.
const THROW: &str = "Augment_Weapon_Throw_obj";
const THROW_SPEED: f32 = 12.;
const THROW_STILL: u32 = 2;
const THROW_TIMER: f64 = 20.;
const SPIN: f32 = 80.;
/// PC05 424: a Nomad_Blade_Strike_Skewering_Blades_obj (3216) at the carrier's (x, y + 6), half
/// big, lobbed onto the enemy dealing the carrier's damage. Create_0: yy 10, zSpeed 4 + random(2),
/// gravityPower 0.125 + random(0.075) (their means here), spinSpeed 18, alarm[0] 3, whose speed
/// lands it on the enemy from the Begin Step after. Made in a Step, it runs a sim Step behind.
const SKEWER: &str = "Nomad_Blade_Strike_Skewering_Blades_obj";
const SKEWER_FROM: [f32; 2] = [0., 6.];
const SKEWER_SCALE: f32 = 0.5;
const SKEWER_FALL: Fall = Fall {
    height: 10.,
    height_step: 0.,
    z_speed: 5.,
    gravity: 0.1625,
};
const SKEWER_STILL: u32 = 4;
const SKEWER_SPIN: f32 = 18.;
/// Skewering Step_0 L0x5-L0x17: landed, an Explosion_Item_obj drawn and masked with
/// Viking_Odins_Fury_spr, half big, dealing the blade's damage, as Volcano's bounces.
const BURST: &str = "Explosion_Item_obj:Viking_Odins_Fury_spr";
const BURST_SCALE: f32 = 0.5;
const BURST_FADE: u32 = 48;
/// PC05 425 (L0xdc-L0xec): [426] Nomad_Blade_Strike_Stacked_Blade_obj (3217) 8 px out of the
/// carrier along the player's direction + 8° × (i − (n − 1) / 2), each dealing the carrier's
/// damage × the five stacks' [425]; Create_0: deltaSpeed 12, spinForce 80, destroyTimer 1.5 s.
const BLADE: &str = "Nomad_Blade_Strike_Stacked_Blade_obj";
const FAN: f32 = 8.;
const OUT: f32 = 8.;
const BLADE_SPEED: f32 = 12.;
const BLADE_TIMER: f64 = 90.;
/// Made in a Step, a damage object moves and is deadly from the parent's age 2, a sim Step early.
const STEP_MADE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, rolled(tree), stacks_before(tree))
}

/// A cast's own rolls: Catch-up Blade's throw (L0x3a4) and Agile Striker's swing (L0x3a8).
#[derive(Clone, Copy, Default)]
struct Rolls {
    throws: bool,
    again: bool,
}

/// The cast's rolls on its own dice.
fn rolled(tree: &Tree) -> Rolls {
    let mut dice = Dice::of_cast(tree.cast);
    let mut comes_up =
        |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let throws = comes_up(CATCH_UP);
    Rolls {
        throws,
        again: comes_up(AGILE),
    }
}

/// The cast with `rolls`, finding `from` stacks of buff 34 on the player.
fn cast(tree: &Tree, rolls: Rolls, from: u32) -> Vec<Spawn> {
    let attack = Attack::new(tree, from);
    let again = rolls.again.then(|| attack.swing(AGAIN));
    let throw = rolls.throws.then(|| attack.throw());
    std::iter::once(attack.swing(0))
        .chain(again)
        .chain(throw)
        .collect()
}

/// Buff 34's stacks the turn's earlier casts left, in cycles of five and the burst.
fn stacks_before(tree: &Tree) -> u32 {
    if !tree.learned(STACKED) {
        return 0;
    }
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return 0;
    };
    let piled = (0..tree.cast).map(|n| {
        let earlier = Tree {
            nodes: tree.nodes,
            mods: tree.mods,
            cast: n,
        };
        let spawns = cast(&earlier, rolled(&earlier), 0);
        skill_sim::replay_use(fx, hitbox, &spawns, 1, n)
            .effects
            .stacks
    });
    piled.sum::<u32>() % (STACKS + 1)
}

/// Flying `speed` px a frame along its heading from where it is made, from the Step after,
/// turning as the throw does.
fn spinning(speed: f32) -> Orbit {
    Orbit {
        from: STEP_MADE,
        turns: true,
        breakout: Some(Breakout {
            at: STEP_MADE,
            speed,
        }),
        spin: SPIN,
        ..Orbit::CIRCLE
    }
}

/// What every carrier of a cast holds.
struct Attack {
    dummy: [f32; 2],
    scale: f32,
    skewers: bool,
    /// Stacked Blade's scimitars, what each deals of its carrier's hit, and the stacks before.
    blades: u32,
    blade_share: f32,
    from: u32,
    /// What the throw deals of the hit: 1 + Catch-up Blade's value.
    thrown: f32,
    stretch: f64,
}

impl Attack {
    fn new(tree: &Tree, from: u32) -> Self {
        let wider = tree.own(CLEAVING, "area_of_effect") * PERCENT;
        let throw = tree.proc(CATCH_UP, "physical_skill_damage");
        Self {
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            scale: 1. + tree.mods.size_bonus + wider,
            skewers: tree.learned(SKEWERING),
            blades: tree.own(STACKED, "projectile_count").round() as u32,
            blade_share: tree.own(STACKED, "physical_skill_damage") * PERCENT * STACKS as f32,
            from,
            thrown: 1. + throw.map_or(0., |(_, value)| value) * PERCENT,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The swing `delay` frames on: its hit lobs Skewering Blades' blade and piles buff 34.
    fn swing(&self, delay: u32) -> Spawn {
        let strike = melee::strike(self.scale);
        let skewer = self.skewers.then(|| sure(self.skewer()));
        Spawn {
            frame: strike.frame + delay,
            procs: skewer.into_iter().chain(self.burst(1.)).collect(),
            ..strike
        }
    }

    /// Catch-up Blade's throw along the aim, piling buff 34 with its hit.
    fn throw(&self) -> Spawn {
        Spawn {
            object: THROW.into(),
            orbit: Some(Orbit {
                spin: SPIN,
                ..flight([0.; 2], AIM, THROW_SPEED, THROW_STILL)
            }),
            life: Some(slicing_throw::switch_age(THROW_TIMER)),
            share: Some(self.thrown),
            procs: self.burst(self.thrown),
            ..Spawn::default()
        }
    }

    /// Skewering Blades' blade, landing on the dummy, where it bursts.
    fn skewer(&self) -> Spawn {
        let landed = ACTIVATION + landing(SKEWER_FALL) - 1;
        let moves = landed + 1 - SKEWER_STILL;
        let reach = (self.dummy[0] - SKEWER_FROM[0]).hypot(self.dummy[1] - SKEWER_FROM[1]);
        let heading = toward(SKEWER_FROM, self.dummy);
        let burst = Spawn {
            object: BURST.into(),
            life: Some(0),
            fade: BURST_FADE,
            ..blast(BURST_SCALE)
        };
        Spawn {
            object: SKEWER.into(),
            orbit: Some(Orbit {
                spin: SKEWER_SPIN,
                ..flight(SKEWER_FROM, heading, reach / moves as f32, SKEWER_STILL)
            }),
            fall: Some(SKEWER_FALL),
            active_from: Some(STEP_MADE),
            scale: Some([SKEWER_SCALE; 2]),
            on_end: vec![burst],
            ..Spawn::default()
        }
    }

    /// Stacked Blade's scimitars, made by the hit of a carrier dealing `share` that finds buff 34
    /// full; every other hit piles a stack.
    fn burst(&self, share: f32) -> Vec<Proc> {
        let n = self.blades;
        let blade = |i: u32| {
            sure(Spawn {
                object: BLADE.into(),
                heading: Some(AIM + FAN * (i as f32 - (n as f32 - 1.) / 2.)),
                offset: OUT,
                orbit: Some(spinning(BLADE_SPEED)),
                active_from: Some(STEP_MADE),
                life: Some(damage_life(BLADE_TIMER, self.stretch) - STEP_MADE),
                share: Some(share * self.blade_share),
                stacks: Some(Stacks {
                    max: STACKS,
                    from: self.from,
                }),
                ..Spawn::default()
            })
        };
        (0..n).map(blade).collect()
    }
}

#[cfg(test)]
#[path = "blade_strike_parity_tests.rs"]
mod parity;
