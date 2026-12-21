//! Pirate's Land Ahoy: TalentsPirate case 73 (Sep 16 exe, L0x648-L0x6dc) drops floor((15 +
//! Armada's 15r) × (1 + Concentrated Blast Radius' 0.2r + Traveling Bombardment's 0.1r)) rings
//! of Pirate_Land_Ahoy_obj round the target point, ring i falling from 750 (i + 1) +
//! irandom(100) px with gravity 0.5 + random(0.25). The first ring has 3 balls 32 px out, each
//! next one a ball more and 40 × explosionAOE px further, back to the first once a ring is half
//! the reset distance (400) out; each ball sits at 360/m·b + irandom(360)°. Its Destroy_0 leaves
//! an Explosion_Item_obj its own scale × explosionAOE big, 1 + Blunder Bombs' 0.1r.
//! Concentrated Blast Radius halves the reset distance; Land Annihilation keeps a tenth of the
//! rings, makes the reset distance 1 + 0.3r longer and adds 2 to explosionAOE; Traveling
//! Bombardment centres ring i 96 + 48 (i + 1) px from the player along the aim. Each ball rolls
//! Rum Infused Ammo's 3r % for one pulse of its explosion 0.15 s later and MOAB's 3r % for a
//! 1.75 scale. Strategic Airstrikes' 4r % cast roll drops 3r more balls on
//! instance_nth_nearest's enemy, n clamped to the enemies there are, so all on the dummy.
//! The random angle is a golden-angle step, heights and gravity their means; a cast
//! draws at most 160 falling balls, every explosion still lands where its ball would.
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "land_ahoy";
const ARMADA: &str = "armada";
const RUM: &str = "rum_infused_ammo";
const BLUNDER: &str = "blunder_bombs";
const AIRSTRIKES: &str = "strategic_airstrikes";
const MOAB: &str = "moab";
const CONCENTRATED: &str = "concentrated_blast_radius";
const ANNIHILATION: &str = "land_annihilation";
const TRAVELING: &str = "traveling_bombardment";
const AREA: &str = "area_of_effect";
const MORE: &str = "of_total_damage";
const TARGETS: &str = "max_targets";
const PERCENT: f64 = 0.01;
const RINGS: f64 = 15.;
const FIRST_BALLS: u32 = 3;
const NEAREST: f64 = 32.;
const RING_STEP: f64 = 40.;
const RESET: f64 = 400.;
const HALF: f64 = 0.5;
const ANNIHILATION_RINGS: f64 = 0.1;
const ANNIHILATION_AREA: f64 = 2.;
const TRAVEL_FROM: f32 = 96.;
const TRAVEL_STEP: f32 = 48.;
/// The cursor on the dummy's visible centre, 6 px under the target point.
const CURSOR_ABOVE: f32 = 24.;
const DROP: f32 = 750.;
const DROP_SPREAD: f32 = 50.;
const GOLDEN: f32 = 137.508;
const MOAB_SCALE: f32 = 1.75;
/// 0.15 s from an explosion to its pulse.
const PULSE_GAP: u32 = 9;
/// Pirate_Land_Ahoy_obj Create_0's yy and gravityPower, which airstrike balls keep.
const STRIKE_FALL: Fall = Fall {
    height: 1000.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.75,
};
const DRAWN: usize = 160;
/// The sim's MAX_FRAMES: a ball still falling then never lands.
const LONGEST_FALL: u32 = 3600;

/// One ring of balls: its centre from the target point, how far out its balls sit and how many.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Ring {
    pub centre: [f32; 2],
    pub rho: f32,
    pub balls: u32,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let strikes = tree.proc(AIRSTRIKES, TARGETS);
    let airstrike = strikes.is_some_and(|(chance, _)| dice.roll(chance));
    let moab = tree.proc(MOAB, "").map_or(0., |(chance, _)| chance);
    cast(spawns, tree, airstrike, &mut || dice.roll(moab))
}

/// The cast's falling balls and the explosions they leave, Strategic Airstrikes' roll and each
/// ball's MOAB roll given.
pub(super) fn cast(
    spawns: &[Spawn],
    tree: &Tree,
    airstrike: bool,
    moab: &mut dyn FnMut() -> bool,
) -> Vec<Spawn> {
    let [ball] = spawns else {
        return spawns.to_vec();
    };
    let struck = if airstrike { strikes(tree) } else { 0 };
    let mut drops: Vec<_> = (0..struck)
        .map(|_| ([0., TARGET_ABOVE], Some(STRIKE_FALL), false))
        .collect();
    let mut k = 0.;
    for (i, ring) in rings(tree).iter().enumerate() {
        let fall = ball.fall.map(|fall| Fall {
            height: DROP * (i + 1) as f32 + DROP_SPREAD,
            ..fall
        });
        for b in 0..ring.balls {
            k += 1.;
            let angle = 360. / ring.balls as f32 * b as f32 + GOLDEN * k;
            let [x, y] = lengthdir(ring.rho, angle);
            drops.push(([ring.centre[0] + x, ring.centre[1] + y], fall, moab()));
        }
    }
    let balls = (drops.iter().take(DRAWN)).map(|&(at, fall, big)| dropped(ball, at, fall, big));
    let blasts = (drops.iter())
        .flat_map(|&(at, fall, big)| blasts(ball, tree, at, fall.map_or(0, landing), big));
    balls.chain(blasts).collect()
}

/// The rings a cast drops, in the order they fall.
pub(super) fn rings(tree: &Tree) -> Vec<Ring> {
    let own = |node, key| f64::from(tree.own(node, key)) * PERCENT;
    let (mut reset, mut count) = (RESET, RINGS + f64::from(tree.own(ARMADA, MORE)));
    if tree.learned(CONCENTRATED) {
        reset = (reset - reset * HALF).floor();
    }
    if tree.learned(ANNIHILATION) {
        reset = (reset + reset * own(ANNIHILATION, AREA)).floor();
        count *= ANNIHILATION_RINGS;
    }
    let count = (count + count * (own(CONCENTRATED, MORE) + own(TRAVELING, MORE))).floor();
    let (travels, step) = (tree.learned(TRAVELING), RING_STEP * area(tree));
    let (mut rho, mut balls) = (NEAREST, FIRST_BALLS);
    let mut rings = Vec::new();
    for i in 0..count as u32 {
        let centre = if travels { travelled(i) } else { [0., 0.] };
        rings.push(Ring {
            centre,
            rho: rho as f32,
            balls,
        });
        (rho, balls) = (rho + step, balls + 1);
        if rho >= reset * HALF {
            (rho, balls) = (NEAREST, FIRST_BALLS);
        }
    }
    rings
}

/// Strategic Airstrikes' balls, when its cast roll comes up.
pub(super) fn strikes(tree: &Tree) -> u32 {
    tree.proc(AIRSTRIKES, TARGETS)
        .map_or(0, |(_, balls)| balls.round() as u32)
}

/// The explosion a ball leaves at `at` on `frame`, its scale × explosionAOE big, and Rum Infused
/// Ammo's pulse of it.
pub(super) fn blasts(ball: &Spawn, tree: &Tree, at: [f32; 2], frame: u32, big: bool) -> Vec<Spawn> {
    let size = area(tree) as f32 * if big { MOAB_SCALE } else { 1. };
    let rum = tree.proc(RUM, "").map(|(chance, _)| chance);
    let placed = |frame| vec![Placement { frame, offset: at }];
    let explosions = ball.on_end.iter().flat_map(|end| {
        let blast = Spawn {
            target: ball.target,
            layout: placed(frame),
            scale: end.scale.map(|scale| scale.map(|s| s * size)),
            ..end.clone()
        };
        let pulse = rum.map(|chance| Spawn {
            layout: placed(frame + PULSE_GAP),
            chance: Some(chance),
            ..blast.clone()
        });
        std::iter::once(blast).chain(pulse)
    });
    explosions.collect()
}

/// explosionAOE: 1 + Blunder Bombs' 0.1r, Land Annihilation adding 2.
fn area(tree: &Tree) -> f64 {
    let annihilation = if tree.learned(ANNIHILATION) {
        ANNIHILATION_AREA
    } else {
        0.
    };
    1. + f64::from(tree.own(BLUNDER, AREA)) * PERCENT + annihilation
}

/// Traveling Bombardment's centre of ring `i`, from the target point: 96 + 48 (i + 1) px from
/// the player along the aim at the cursor.
fn travelled(i: u32) -> [f32; 2] {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let aim = CURSOR_ABOVE.atan2(dummy).to_degrees();
    let [x, y] = lengthdir(TRAVEL_FROM + TRAVEL_STEP * (i + 1) as f32, aim);
    [x - dummy, y + TARGET_ABOVE]
}

/// A falling ball, drawn only: the explosion it leaves is placed where and when it lands.
fn dropped(ball: &Spawn, at: [f32; 2], fall: Option<Fall>, big: bool) -> Spawn {
    let size = if big { MOAB_SCALE } else { 1. };
    Spawn {
        layout: vec![Placement {
            frame: 0,
            offset: at,
        }],
        fall,
        scale: ball.scale.map(|scale| scale.map(|s| s * size)),
        on_end: Vec::new(),
        ..ball.clone()
    }
}

/// The frame after a ball dropped on frame 0 lands, when the explosion it leaves first plays:
/// the sim pulls an ability down from its first frame on.
fn landing(fall: Fall) -> u32 {
    let (mut height, mut z_speed) = (fall.height, fall.z_speed);
    let lands = |_: &u32| {
        z_speed -= fall.gravity;
        height += z_speed;
        height <= 0.
    };
    1 + (1..LONGEST_FALL).find(lands).unwrap_or(LONGEST_FALL)
}

#[cfg(test)]
#[path = "land_ahoy_parity_tests.rs"]
mod parity;
