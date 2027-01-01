//! Shaman's Rock Fragments: TalentsShaman case 220 (Sep 16 exe 0x14654e1f0) lobs 5 + Multistone
//! Fragments' r Shaman_Rock_Fragments_obj, the i-th turned 0, +15, -15, 0, … from the aim
//! (L0x15c-L0x178), at 8 × (1 + Swift Fragments' 15r % + Accumulating Density's 20r %) px a frame
//! (L0x130, L0x13c, L0x14d) and scale 1 + Stonegrowth's 15r % (L0x12e, L0x14b). Mad Rockslinger
//! adds 5r and throws each irandom(360) (L0x146-L0x148, L0x15f). An activated fragment over an
//! enemy sinks 1 a frame (Collision_Enemy_Parent_obj), and where it lands its Destroy_0 makes an
//! Explosion_Item_obj with its damage. Fragment Growth's 3r % roll at activation adds 0.15r to
//! its scale (Alarm_1 L0x2f-L0x37); its damage part stays the engine's.
//! Each explosion hit rolls Arcanastone's 3r % (ProjectileCollision13Shaman L0x21d-L0x248) for a
//! Shaman_Rock_Fragments_Arcanastone_obj with the explosion's damage. Elemental Fragments doubles
//! the roll and picks irandom(2): a storm bolt onto the enemy, a Pyromancer_Firenova_obj growing to
//! 1.5, or the arcane nova at 1 + 15r % of the damage.
//! Colossus Stone Fragment throws one fragment in place of the n (L0x142-L0x144); where it lands
//! the n go out round it at half its scale and 30r % of its damage, and each of them, landing,
//! sends floor(n/2) more round it at half again (Destroy_0 L0x3c-L0x72).
//! Impaired Stone's ricochet aims at the second-nearest enemy (Destroy_0 L0x1d, n = 2), which a
//! lone dummy lacks.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::{Mods, Tree, pyro};
use crate::skill_sim::{Placement, Spawn};

const MULTISTONE: &str = "multistone_fragments";
const SWIFT: &str = "swift_fragments";
const DENSITY: &str = "accumulating_density";
const STONEGROWTH: &str = "stonegrowth";
const GROWTH: &str = "fragment_growth";
const ARCANASTONE: &str = "arcanastone";
const ELEMENTAL: &str = "elemental_fragments";
const COLOSSUS: &str = "colossus_stone_fragment";
const MAD: &str = "mad_rockslinger";
const SIZE: &str = "projectile_size";
const PERCENT: f32 = 0.01;
const FRAGMENTS: u32 = 5;
const TURN_STEP: f32 = 15.;
const TURN_WRAP: f32 = -15.;
/// alarm[1] = 1 + 0.05 s × i lets it fly from 8 px out along its direction and 6 px down.
const STAGGER: u32 = 3;
const HELD: f32 = 8.;
const HELD_DOWN: f32 = 6.;
/// irandom(360)'s outcomes.
const DIRECTIONS: f32 = 361.;
const FULL_TURN: f32 = 360.;
/// Each split halves the scale and the count (Destroy_0 L0x44-L0x4e, L0x60-L0x61).
const SPLIT: f32 = 0.5;
/// The colossus, its pieces and theirs.
const GENERATIONS: u32 = 2;
const NOVA: &str = "Shaman_Rock_Fragments_Arcanastone_obj";
/// Alarm_0 at 1 shows it; Other_7 ends it with Shaman_Rock_Fragments_Arcanastone_spr's 16 frames
/// at 50 fps.
const NOVA_FROM: u32 = 1;
const NOVA_LIFE: u32 = 20;
/// PC13 L0x239: maxScale 1.5.
const FIRE_NOVA_MAX: f32 = 1.5;
/// A non-travelling chain that moves onto the enemy and hits it, ending 13 frames in.
const BOLT: &str = "Shaman_Totem_Storm_Projectile_obj:Hit";
const BOLT_LIFE: u32 = 13;
const ELEMENTS: f32 = 3.;
/// Casts replayed, so Fragment Growth's rolls and Mad Rockslinger's throws show now and then.
const CASTS: u64 = 8;

pub(crate) fn casts(mods: &Mods) -> u64 {
    if mods.rank(GROWTH) > 0 || mods.rank(MAD) > 0 {
        CASTS
    } else {
        1
    }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let count = count(tree);
    let headings: Vec<f32> = if tree.learned(MAD) {
        (0..count)
            .map(|_| (dice.unit() * DIRECTIONS).floor().min(FULL_TURN))
            .collect()
    } else {
        fanned(count)
    };
    let chance = tree.proc(GROWTH, SIZE).map_or(0., |(chance, _)| chance);
    throw(spawns, tree, &headings, &mut || dice.roll(chance))
}

/// Fragments the use throws.
pub(super) fn count(tree: &Tree) -> u32 {
    let mad = tree.own(MAD, "projectile_count").round().max(0.) as u32;
    if tree.learned(COLOSSUS) {
        1 + mad
    } else {
        pieces(tree) + mad
    }
}

/// The fragments a use throws without the Colossus, which its colossus breaks into.
fn pieces(tree: &Tree) -> u32 {
    FRAGMENTS + tree.own(MULTISTONE, "projectile_count").round().max(0.) as u32
}

/// The i-th fragment's turn from the aim: 0, +15, -15, 0, …
pub(super) fn fanned(count: u32) -> Vec<f32> {
    let mut turn = 0_f32;
    (0..count)
        .map(|_| {
            let made = turn;
            turn = if turn > 0. {
                TURN_WRAP
            } else {
                turn + TURN_STEP
            };
            made
        })
        .collect()
}

/// The use's fragments flying `headings`, each grown by Fragment Growth when `grows` comes up.
pub(super) fn throw(
    spawns: &[Spawn],
    tree: &Tree,
    headings: &[f32],
    grows: &mut dyn FnMut() -> bool,
) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let throw = Throw::new(base, tree);
    let mut placed = |(i, &heading): (usize, &f32)| {
        let (sin, cos) = heading.to_radians().sin_cos();
        Spawn {
            layout: vec![Placement {
                frame: STAGGER * i as u32,
                offset: [cos * HELD, -sin * HELD + HELD_DOWN],
            }],
            ..throw.fragment(heading, throw.scale, 0, grows)
        }
    };
    headings.iter().enumerate().map(&mut placed).collect()
}

/// What every fragment of a use shares.
struct Throw<'a> {
    base: &'a Spawn,
    speed: f32,
    scale: f32,
    growth: f32,
    /// The colossus's pieces and the share of its damage each deals.
    split: Option<(u32, f32)>,
    procs: Vec<(f32, Spawn)>,
}

impl<'a> Throw<'a> {
    fn new(base: &'a Spawn, tree: &Tree) -> Self {
        let speed = 1.
            + (tree.own(SWIFT, "projectile_speed_pct") + tree.own(DENSITY, "projectile_speed_pct"))
                * PERCENT;
        let split = (tree.learned(COLOSSUS)).then(|| {
            (
                pieces(tree),
                tree.own(COLOSSUS, "of_total_damage") * PERCENT,
            )
        });
        Self {
            base,
            speed: base.speed * speed,
            scale: 1. + tree.own(STONEGROWTH, SIZE) * PERCENT,
            growth: tree
                .proc(GROWTH, SIZE)
                .map_or(0., |(_, size)| size * PERCENT),
            split,
            procs: procs(tree),
        }
    }

    /// A fragment `depth` splits down flying `heading` at `scale` before Fragment Growth.
    fn fragment(
        &self,
        heading: f32,
        scale: f32,
        depth: u32,
        grows: &mut dyn FnMut() -> bool,
    ) -> Spawn {
        let scale = scale
            + if self.growth > 0. && grows() {
                self.growth
            } else {
                0.
            };
        let share = match (depth, self.split) {
            (1.., Some((_, share))) => share,
            _ => 1.,
        };
        let mut on_end: Vec<Spawn> = (self.base.on_end.iter())
            .map(|blast| self.blast(blast, share))
            .collect();
        if let Some((pieces, _)) = self.split.filter(|_| depth < GENERATIONS) {
            let count = (pieces as f32 * SPLIT.powi(depth as i32)).floor() as u32;
            let out = |i: u32| heading + FULL_TURN * i as f32 / count as f32;
            for i in 0..count {
                on_end.push(self.fragment(out(i), scale * SPLIT, depth + 1, grows));
            }
        }
        Spawn {
            layout: Vec::new(),
            heading: Some(heading),
            speed: self.speed,
            scale: (scale != 1.).then_some([scale; 2]),
            on_end,
            ..self.base.clone()
        }
    }

    /// The explosion a fragment dealing `share` of the hit leaves, rolling Arcanastone.
    fn blast(&self, blast: &Spawn, share: f32) -> Spawn {
        let proc = |(chance, made): &(f32, Spawn)| Proc {
            chance: *chance,
            spawn: Spawn {
                share: Some(made.share.unwrap_or(1.) * share),
                ..made.clone()
            },
            pull: None,
            once: false,
        };
        Spawn {
            share: (share != 1.).then_some(share),
            procs: self.procs.iter().map(proc).collect(),
            ..blast.clone()
        }
    }
}

/// What Arcanastone makes on an explosion hit, with its odds: its nova, or with Elemental
/// Fragments one of three elements at twice the odds.
fn procs(tree: &Tree) -> Vec<(f32, Spawn)> {
    let Some((chance, _)) = tree.proc(ARCANASTONE, "") else {
        return Vec::new();
    };
    if !tree.learned(ELEMENTAL) {
        return vec![(chance, nova(1.))];
    }
    let each = 2. * chance / ELEMENTS;
    let arcane = 1. + tree.own(ELEMENTAL, "arcane_skill_damage") * PERCENT;
    let bolt = Spawn {
        object: BOLT.into(),
        at_enemy: true,
        life: Some(BOLT_LIFE),
        ..Spawn::default()
    };
    let fire = Spawn {
        at_enemy: true,
        ..pyro::firenova(FIRE_NOVA_MAX)
    };
    [bolt, fire, nova(arcane)]
        .into_iter()
        .map(|made| (each, made))
        .collect()
}

fn nova(share: f32) -> Spawn {
    Spawn {
        object: NOVA.into(),
        at_enemy: true,
        active_from: Some(NOVA_FROM),
        life: Some(NOVA_LIFE),
        share: (share != 1.).then_some(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "rock_fragments_parity_tests.rs"]
mod parity;
