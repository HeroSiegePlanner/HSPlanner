//! Butcher's Chain Rip: TalentsButcher case 371 (Sep 16 exe 0x1467e974e) lists the enemies in a
//! circle ahead along the aim and throws a hook (butcher::hook) at each it sees; the hook lands
//! its one hit on the way out, reaches the enemy and drags it back a third of the way. The hit runs
//! ProjectileCollision21Butcher, where Carcass Rip (case 834) throws another hook from the enemy
//! hit at its second-nearest enemy: the dummy itself when it stands alone. Chainfueled Hunting
//! makes a controller instead, which fans 4 chains a rank out from the player. The hits deal only
//! damage[0], the physical part (L0x1b5, L0x1d1). Every node's roll (Torture the Skin, Break the
//! Flesh, They Never Know What Hit Them) is made once a cast and leaves no object.
use super::Tree;
use super::butcher::{self, Reel};
use super::jotunn::{self, along, flight};
use super::pyro::{sure, toward};
use crate::skill_effects::Proc;
use crate::skill_sim::{self, DUMMY_RADIUS, Spawn};

const SKILL: &str = "chain_rip";
const RANGED: &str = "ranged_suffering";
const ROCKET: &str = "rocket_propelled_chains";
const ATTACHED: &str = "chains_attached";
const CHAINFUELED: &str = "chainfueled_hunting";
const CARCASS: &str = "carcass_rip";
/// Casts replayed: a cast carries nothing to the next and rolls nothing the dummy sees.
pub(super) const CASTS: u64 = 1;
/// zpm1: the case turns a node's percent into a share (L0x174-L0x19d).
const PERCENT: f32 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;

/// L0x161-L0x162, L0x174, L0x193, L0x1a0, L0x1c2: collision_circle_list 96 px out along the aim,
/// 128 × (1 + 17.5r% Ranged Suffering + 40r% Chains Attached) px wide, prec false: the circle
/// against each enemy's box.
const SEARCH: f32 = 128.;
const SEARCH_OUT: f32 = 96.;
/// L0x163, L0x175, L0x1a2: hookSpeed 7 × (1 + 15r% Rocket Propelled Chains).
const HOOK_SPEED: f32 = 7.;
/// L0x1c5, L0x1c9: each hook is made 48 px out along the aim, where Alarm_1 measures it.
const HOOK_OUT: f32 = 48.;

/// Carcass Rip's hook (case 834 L0x1ab-L0x1bd): made on the enemy hit, with it as host and its
/// second-nearest enemy as target, so its reel is 0 px: caught on its first Step (L0x2c), it
/// lands its hit on its second, alarm[11] = 2, before that Step drops the enemy and ends it
/// (L0x3d-L0x49). Made in the hook's Step, its sim age runs a Step behind the game's.
const CARCASS_HOOK: &str = "Butcher_Chain_Rip_obj:Carcass";
const CARCASS_ACTIVE: u32 = 1;
const CARCASS_LIFE: u32 = 2;

/// Chainfueled Hunting (L0x195-L0x196, L0x1af-L0x1bf): a Butcher_Chain_Rip_Chainfueled_Hunting_obj
/// takes skillAmount = 4r chains and the aim; its Alarm_0 (a Step on) sets totalAmount to it.
/// Hunting Step_0 (0x147413f40) throws one each time its skillTimer runs out, then waits 0.05 s
/// (L0x19-L0x1a): its first Step, then every 4th. Made in the player's Step, its first Step is
/// the use's frame 1.
const CHAIN_FIRST: u32 = 1;
const CHAIN_EVERY: u32 = 4;
/// Hunting Step_0 L6-L7: with `left` chains to throw, it turns the next skillDirection − 4 ×
/// totalAmount / 2 + 4 × left + 4 / 2; L9: 32 px out along that from (x, y + 6).
const FAN_STEP: f32 = 4.;
const CHAIN_OUT: f32 = 32.;
const CHAIN_BELOW: f32 = 6.;
/// Butcher_Chain_Rip_Chainfueled_Chain_obj (706) Create_0 (0x147410730): deltaSpeed 8.5 from the
/// parent's first Begin Step, destroyTimer 0.8 s, no singleHit: one hit each. Made in the
/// controller's Step, its age-2 hit check sees one move.
const CHAIN: &str = "Butcher_Chain_Rip_Chainfueled_Chain_obj";
const CHAIN_SPEED: f32 = 8.5;
const CHAIN_TIMER: f64 = 0.8;
const CHAIN_STILL: u32 = 2;
/// Alarm_1 picks the chain's frame by GetDirection8 (45° sectors): turned past 22.5° up or down
/// it shows Butcher_Hook_spr's frame 1 or 7.
const CHAIN_UP: &str = "Butcher_Chain_Rip_Chainfueled_Chain_obj:Up";
const CHAIN_DOWN: &str = "Butcher_Chain_Rip_Chainfueled_Chain_obj:Down";
const SECTOR: f32 = 22.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.])
}

/// The cast with the dummy at `dummy`, aimed along +x.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    aimed(tree, dummy, AIM)
}

/// The cast aimed `aim` degrees: Chainfueled Hunting's chains, or a hook if the search finds the
/// dummy, with the pull line while it drags it.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim);
    if tree.learned(CHAINFUELED) {
        return cast.chains();
    }
    if !cast.finds() {
        return Vec::new();
    }
    let (dir, reel) = (cast.dir(), cast.reel());
    let hook = Spawn {
        share: cast.share,
        procs: cast.carcass().into_iter().collect(),
        ..butcher::hook([0.; 2], dir, reel, cast.scale)
    };
    vec![hook, butcher::drag([0.; 2], dir, reel)]
}

/// The direction of a chain thrown along `aim` with `left` of `total` still to throw (Hunting
/// Step_0 L7).
pub(super) fn chain_turn(aim: f32, total: u32, left: u32) -> f32 {
    aim - FAN_STEP / 2. * total as f32 + FAN_STEP * left as f32 + FAN_STEP / 2.
}

/// One cast: the tree, where the dummy stands, the aim, and what every hit of the cast shares.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    aim: f32,
    /// Share of the skill's hit each hit deals: damage[0], the physical part.
    share: Option<f32>,
    /// The size bonus on the masks, which the case's objects carry (SetAllModifiersNew).
    scale: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32) -> Self {
        let physical = 1. - tree.mods.elemental;
        Self {
            tree,
            dummy,
            aim,
            share: (physical != 1.).then_some(physical),
            scale: 1. + tree.mods.size_bonus,
        }
    }

    fn stretch(&self) -> f64 {
        f64::from(self.tree.mods.duration_pct) / 100.
    }

    /// The search circle's radius.
    fn radius(&self) -> f32 {
        let range = self.tree.own(RANGED, "skill_range") + self.tree.own(ATTACHED, "skill_range");
        SEARCH * (1. + range * PERCENT)
    }

    /// Whether the search circle (L0x1c2) reaches the dummy's 24 px box.
    fn finds(&self) -> bool {
        let centre = along([0.; 2], self.aim, SEARCH_OUT);
        let r = DUMMY_RADIUS as f32;
        let near = |c: f32, d: f32| c.clamp(d - r, d + r - 1.) - c;
        let gap = near(centre[0], self.dummy[0]).hypot(near(centre[1], self.dummy[1]));
        gap <= self.radius()
    }

    /// The hook's way, player to dummy (Alarm_1 L0x1c).
    fn dir(&self) -> f32 {
        toward([0.; 2], self.dummy)
    }

    /// The hook's reel: hookSpeed, plus Alarm_1's px a Step per 32 px from where it is made.
    fn reel(&self) -> Reel {
        let rocket = self.tree.own(ROCKET, "projectile_speed_pct") * PERCENT;
        let made = along([0.; 2], self.aim, HOOK_OUT);
        let off = |a: [f32; 2]| (self.dummy[0] - a[0]).hypot(self.dummy[1] - a[1]);
        Reel::new(HOOK_SPEED * (1. + rocket), off(made), off([0.; 2]))
    }

    /// Carcass Rip's hook on the hook's hit while [834] = 0.3r is up (L0x19c-L0x19d, case 834
    /// L0x1a7-L0x1aa: the carrier a Butcher_Chain_Rip_obj, the next enemy within 260 px, which a
    /// lone dummy always is). InheritModifiers skips 834 and the case gives it no pack: it chains
    /// no further and hits apart from the hook.
    fn carcass(&self) -> Option<Proc> {
        self.tree.learned(CARCASS).then(|| {
            sure(Spawn {
                object: CARCASS_HOOK.into(),
                at_enemy: true,
                active_from: Some(CARCASS_ACTIVE),
                life: Some(CARCASS_LIFE),
                scale: (self.scale != 1.).then_some([self.scale; 2]),
                share: self.share,
                ..Spawn::default()
            })
        })
    }

    /// Chainfueled Hunting's chains: [3628] = 4r (L0x196), all thrown whatever the search finds.
    fn chains(&self) -> Vec<Spawn> {
        let total = self
            .tree
            .own(CHAINFUELED, "projectile_count")
            .round()
            .max(0.) as u32;
        (0..total).map(|i| self.chain(total, i)).collect()
    }

    /// The `i`-th chain of `total`.
    fn chain(&self, total: u32, i: u32) -> Spawn {
        let dir = chain_turn(self.aim, total, total - i);
        let from = along([0., CHAIN_BELOW], dir, CHAIN_OUT);
        let object = match (dir + 180.).rem_euclid(360.) - 180. {
            d if d > SECTOR => CHAIN_UP,
            d if d < -SECTOR => CHAIN_DOWN,
            _ => CHAIN,
        };
        Spawn {
            object: object.into(),
            frame: CHAIN_FIRST + CHAIN_EVERY * i,
            orbit: Some(flight(from, dir, CHAIN_SPEED, CHAIN_STILL)),
            life: Some(jotunn::damage_life(CHAIN_TIMER * SECOND, self.stretch())),
            scale: (self.scale != 1.).then_some([self.scale; 2]),
            share: self.share,
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "chain_rip_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "chain_rip_tests.rs"]
mod tests;
