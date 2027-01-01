//! Necromancer's Bone Spear: TalentsNecromancer case 114 (Sep 16 exe, L0x193-L0x20d) throws
//! XSP(1 + Plenty of Bone's 2r) Necromancer_Bone_Spear_obj 8° apart from 8 px down the aim and
//! lengthdir_x(8, D) below it (skill-fx.json `cosY`), scaled 1 + Impaling Spine's 1 − Plenty of
//! Bone's 0.5 (L0x1bf, L0x1c9, L0x1d3) and sped up by Bone Sling's 12r % (L0x1aa).
//! ProjectileCollision07Necromancer (self = the dummy, args[2] the spear) then makes on each
//! spear's hit: Raising Spirits' Bone Spirit at the player, rolled 6r % a cast, its blast only
//! (L0x5d-L0x6f); Bone Nova's nova on the dummy dealing damage × r ([470] = 0 + 0.01 · 100r,
//! L0x1a4, L0x1c3; PC07 L0x73-L0x86), its mask and drawn circle radius 1 + 6 a frame;
//! Bone Splinters' 2r spears 10 px out from the dummy, 10° apart, at 0.75 of the spear's speed
//! (L0x8a-L0xa3). Made in the spear's Step, they hit as their Alarm_0 arms them, before moving.
//! The splinters fan round the aim rather than round a side spear's heading.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SPIRITS: &str = "raising_spirits";
const SLING: &str = "bone_sling";
const SPINE: &str = "impaling_spine";
const NOVA: &str = "bone_nova";
const PLENTY: &str = "plenty_of_bone";
const SPLINTERS: &str = "bone_splinters";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
const SPINE_SIZE: f32 = 1.;
const PLENTY_SIZE: f32 = 0.5;
/// The skill whose spirit Raising Spirits makes, and its blast without Life Infusion.
const SPIRIT_SKILL: &str = "bone_spirit";
const SPIRIT_BLAST: f32 = 1.;
const NOVA_OBJ: &str = "Necromancer_Bone_Spear_Nova_obj";
/// Create_0 myRadius 1, Step_0 + 6 a frame, image scale myRadius × 2 / 64, so the 32 px mask's
/// radius is myRadius; past 148 alpha − 0.05.
const NOVA_RADIUS: f32 = 1.;
const NOVA_GROWTH: f32 = 6.;
const NOVA_MASK: f32 = 32.;
const NOVA_LIFE: u32 = 24;
const NOVA_FADE: u32 = 20;
const SPLINTER: &str = "Necromancer_Bone_Spear_obj:Splinter";
const SPLINTER_OUT: f32 = 10.;
const SPLINTER_STEP: f32 = 10.;
const SPLINTER_SPEED: f32 = 0.75;
/// Proc children are armed at their first Step, a frame after the Step that made them.
const ARMED: u32 = 0;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    spawns.iter().map(|spear| thrown(spear, tree)).collect()
}

fn thrown(spear: &Spawn, tree: &Tree) -> Spawn {
    let learned = |node: &str| if tree.learned(node) { 1. } else { 0. };
    let size = 1. + SPINE_SIZE * learned(SPINE) - PLENTY_SIZE * learned(PLENTY);
    let speed = spear.speed * (1. + tree.own(SLING, "projectile_speed_pct") * PERCENT);
    let made = spirit(tree).into_iter().chain(bone_nova(tree));
    let procs = made.chain(splinters(tree, speed, spear.life)).collect();
    Spawn {
        extra: tree.own(PLENTY, COUNT) as u32,
        speed,
        scale: spear.scale.map(|scale| scale.map(|s| s * size)),
        procs,
        ..spear.clone()
    }
}

pub(super) fn every_hit(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: true,
    }
}

/// Raising Spirits' Bone Spirit, flying from the player on the spear's heading.
fn spirit(tree: &Tree) -> Option<Proc> {
    let (chance, _) = tree.proc(SPIRITS, COUNT)?;
    let spirit = skill_sim::skill(SPIRIT_SKILL)?.spawn.first()?;
    let spawn = Spawn {
        at_player: true,
        offset: 0.,
        on_end: vec![explosion(SPIRIT_BLAST)],
        ..spirit.clone()
    };
    Some(Proc {
        chance,
        ..every_hit(spawn)
    })
}

fn bone_nova(tree: &Tree) -> Option<Proc> {
    let share = tree.own(NOVA, "arcane_skill_damage") * PERCENT;
    (share > 0.).then(|| every_hit(nova(NOVA_OBJ, share)))
}

/// A nova on the enemy dealing `share`, as Bone Nova's and Cursed Blast's share one Step_0.
pub(super) fn nova(object: &str, share: f32) -> Spawn {
    Spawn {
        object: object.into(),
        at_enemy: true,
        scale: Some([NOVA_RADIUS / NOVA_MASK; 2]),
        grow: Some(Grow {
            step: NOVA_GROWTH / NOVA_MASK,
            ..Grow::default()
        }),
        life: Some(NOVA_LIFE),
        fade: NOVA_FADE,
        active_from: Some(ARMED),
        share: unless_one(share),
        ..Spawn::default()
    }
}

fn splinters(tree: &Tree, speed: f32, life: Option<u32>) -> impl Iterator<Item = Proc> {
    let count = tree.own(SPLINTERS, COUNT) as u32;
    let first = -SPLINTER_STEP / 2. * count.saturating_sub(1) as f32;
    (0..count).map(move |i| {
        every_hit(Spawn {
            object: SPLINTER.into(),
            at_enemy: true,
            offset: SPLINTER_OUT,
            heading: Some(first + SPLINTER_STEP * i as f32),
            speed: speed * SPLINTER_SPEED,
            life,
            active_from: Some(ARMED),
            ..Spawn::default()
        })
    })
}

#[cfg(test)]
#[path = "bone_spear_parity_tests.rs"]
mod parity;
