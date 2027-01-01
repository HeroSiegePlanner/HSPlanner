//! Necromancer's Corpse Explosion: TalentsNecromancer case 117 (Sep 16 exe, L0x2cc-L0x386)
//! makes an Explosion_Item_obj 1.25 × (1 + Volatile Magic's 15r %) big on every corpse within
//! 80 × (1 + Reaching Conduit's 12r %) px of the cursor (L0x313-L0x315, L0x33b-L0x34d). The dummy
//! never dies, so its corpse is Meat Bomb's, which Step_0 leaves 48 px right of where the bomb
//! lands (L0x2a-L0x41); the fx lays it there, inside the search radius at every rank. Assured
//! Passing's 2r % cast roll gives the explosions one pulse (L0x2ef-L0x2f0): the explosion's
//! Step_0 makes another as big where it is 0.15 s on. Lich's Command lights the corpse instead
//! (L0x30c-L0x314, L0x347-L0x34f) and Devouring Aura makes its aura round the player and no
//! explosion at all (L0x323-L0x338).
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const VOLATILE: &str = "volatile_magic";
const ASSURED: &str = "assured_passing";
const DEVOURING: &str = "devouring_aura";
const LICH: &str = "lichs_command";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Assured Passing's cast roll shows its odds.
pub(super) const CASTS: u64 = 8;
const EXPLOSION_SCALE: f32 = 1.25;
/// pulseTimer: 0.15 s.
const PULSE_AFTER: u32 = 9;
/// Necromancer_Corpse_Explosion_Fire_obj (3044): Create_0 holds it 1 big, singleHit 0, tick 1 s,
/// 3 s before it fades; Step_0 grows it 0.075 a frame to maxScale 0.66 × (1 + the size bonus),
/// clamps it there and shrinks it as much a frame once it fades.
const FIRE: &str = "Necromancer_Corpse_Explosion_Fire_obj";
const FIRE_SCALE: f32 = 0.66;
const FIRE_START: f32 = 1.;
const FIRE_GROWTH: f32 = 0.075;
const FIRE_ACTIVE: u32 = 2;
const FIRE_LIFE: u32 = 180;
const FIRE_TICK: f32 = 60.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let pulse = (tree.proc(ASSURED, "")).is_some_and(|(chance, _)| dice.roll(chance));
    rolled(spawns, tree, pulse)
}

/// A cast whose Assured Passing roll came up `pulse`.
fn rolled(spawns: &[Spawn], tree: &Tree, pulse: bool) -> Vec<Spawn> {
    let [blast] = spawns else {
        return spawns.to_vec();
    };
    if tree.learned(DEVOURING) {
        return Vec::new();
    }
    let bonus = tree.own(VOLATILE, "area_of_effect") * PERCENT;
    if tree.learned(LICH) {
        return vec![fire(
            blast,
            bonus + tree.own(LICH, "projectile_size") * PERCENT,
        )];
    }
    let blast = Spawn {
        scale: Some([EXPLOSION_SCALE * (1. + bonus); 2]),
        ..blast.clone()
    };
    let pulse = pulse.then(|| Spawn {
        layout: later(&blast.layout, PULSE_AFTER),
        ..blast.clone()
    });
    std::iter::once(blast).chain(pulse).collect()
}

/// The layout's places `frames` later.
fn later(layout: &[Placement], frames: u32) -> Vec<Placement> {
    let later = |place: &Placement| Placement {
        frame: place.frame + frames,
        ..*place
    };
    layout.iter().map(later).collect()
}

/// Lich's Command's fire on the corpse, `bonus` added to its size.
fn fire(blast: &Spawn, bonus: f32) -> Spawn {
    let max = FIRE_SCALE * (1. + bonus);
    Spawn {
        object: FIRE.into(),
        target: true,
        layout: blast.layout.clone(),
        scale: Some([max.min(FIRE_START); 2]),
        grow: (max > FIRE_START).then_some(Grow {
            step: FIRE_GROWTH,
            max: Some(max),
            ..Grow::default()
        }),
        active_from: Some(FIRE_ACTIVE),
        life: Some(FIRE_LIFE),
        fade: (max / FIRE_GROWTH).ceil() as u32,
        shrink: FIRE_GROWTH,
        tick: FIRE_TICK,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "corpse_explosion_parity_tests.rs"]
mod parity;
