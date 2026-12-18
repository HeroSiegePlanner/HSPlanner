//! Samurai's Exploding Bolas, TalentsSamurai case 140 (Sep 16 exe). It throws 1 + Multibolas' r
//! Samurai_Explosive_Bolas_obj 16 px out, 8° apart (L0x509-L0x510), at 8 px a frame × (1 +
//! Fastbol's 15 % a rank) (L0x4d0, L0x4fe). A bolas that touches the dummy leaves a
//! Samurai_Explosive_Bola_Attach_obj on it, whose Destroy_0 0.75 s on makes an Explosion_Item_obj
//! 1.5 + [71] big, Explosive Outburst's and Bola'd Stasis' 0.25 a rank (L0x4cf, L0x4f7), dealing
//! Longer Ropes' [250] = 1 + 0.2r of the hit (L0x4e2). Loaded Charge (attach Alarm_1 and Step_0)
//! stretches the attach's life five times and gives it a stack every 0.725 s, each adding 0.15r
//! to the explosion's damage and 0.1r to its size. Another One rolls 3 %/r once a throw
//! (L0x4dc-L0x4dd): [117] gives each explosion one pulse, a second one where it stands 0.15 s on.
//! Clusterducks throws Samurai_Exploding_Bolas_Cluster_Duck_obj instead, r more of them at half
//! the speed (L0x4ea-L0x4ef); a duck flies straight for 1 s, then heads for the nearest enemy
//! within 240 px and explodes on it (Step_0, Destroy_0) in an Explosion_Item_obj 1.75 + [71] big
//! dealing the duck's damage, pulsing on [117] too. Longer Ropes, Magnetic String and Bola'd Stasis
//! make the bolas pierce and pull, which a lone dummy does not show.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::samurai::explosive_kunai::pulse;
use crate::skill_sim::Spawn;

const MULTIBOLAS: &str = "multibolas";
const FASTBOL: &str = "fastbol";
const LOADED: &str = "loaded_charge";
const LONGER_ROPES: &str = "longer_ropes";
const ANOTHER_ONE: &str = "another_one";
const CLUSTERDUCKS: &str = "clusterducks";
const OUTBURST: &str = "explosive_outburst";
const STASIS: &str = "bolad_stasis";
const DUCK: &str = "Samurai_Exploding_Bolas_Cluster_Duck_obj";
const PERCENT: f32 = 0.01;
/// Loaded Charge's Alarm_1 stretches the bola's 0.75 s destroyTimer five times.
const LOADED_LIFE: u32 = 5;
/// Frames between two of the bola's loadedStacks; the first comes with it.
const STACK_EVERY: u32 = 44;
/// Explosion damage and size per stack and rank.
const STACK_SHARE: f32 = 0.15;
const STACK_SIZE: f32 = 0.1;
/// The explosions' scale before [71]: the bola's and the duck's.
const BOLA_BLAST: f32 = 1.5;
const DUCK_BLAST: f32 = 1.75;
/// The ducks fly at half the bolas' speed.
const DUCK_SPEED: f32 = 0.5;
/// Frames a duck that finds no enemy flies on in the preview.
const DUCK_LIFE: u32 = 240;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let chance = tree
        .proc(ANOTHER_ONE, "of_total_damage")
        .map_or(0., |(chance, _)| chance);
    rolled(spawns, tree, dice.roll(chance))
}

/// The throw, its explosions pulsing once if Another One came up.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, pulsing: bool) -> Vec<Spawn> {
    let throw = Throw::of(tree, pulsing);
    spawns.iter().map(|bolas| throw.thrown(bolas)).collect()
}

/// What the learned nodes make of one throw.
struct Throw {
    extra: u32,
    faster: f32,
    aoe: f32,
    ropes: f32,
    loaded: f32,
    ducks: bool,
    pulsing: bool,
}

impl Throw {
    fn of(tree: &Tree, pulsing: bool) -> Self {
        let count = |node| tree.own(node, "projectile_count").round().max(0.) as u32;
        let aoe = tree.own(OUTBURST, "area_of_effect") + tree.own(STASIS, "skill_range");
        Self {
            extra: count(MULTIBOLAS) + count(CLUSTERDUCKS),
            faster: 1. + tree.own(FASTBOL, "projectile_speed_pct") * PERCENT,
            aoe: aoe * PERCENT,
            ropes: 1. + tree.own(LONGER_ROPES, "of_total_damage") * PERCENT,
            loaded: tree.mods.rank(LOADED) as f32,
            ducks: tree.learned(CLUSTERDUCKS),
            pulsing: pulsing && tree.learned(ANOTHER_ONE),
        }
    }

    fn thrown(&self, bolas: &Spawn) -> Spawn {
        let speed = bolas.speed * self.faster;
        if self.ducks {
            return self.ducks(bolas, speed);
        }
        let attach = |proc: &Proc| Proc {
            spawn: self.attach(&proc.spawn),
            ..proc.clone()
        };
        Spawn {
            extra: bolas.extra + self.extra,
            speed,
            procs: bolas.procs.iter().map(attach).collect(),
            ..bolas.clone()
        }
    }

    /// The bola the bolas leaves on the dummy, and its explosion.
    fn attach(&self, attach: &Spawn) -> Spawn {
        let loaded = self.loaded > 0.;
        let life = attach
            .life
            .map(|life| if loaded { life * LOADED_LIFE } else { life });
        let stacks = match (loaded, life) {
            (true, Some(life)) => 1 + (life - 1) / STACK_EVERY,
            _ => 0,
        };
        let grown = stacks as f32 * self.loaded;
        let blast = |blast: &Spawn| {
            self.pulsed(Spawn {
                share: unless_one(self.ropes * (1. + grown * STACK_SHARE)),
                scale: Some([BOLA_BLAST + self.aoe + grown * STACK_SIZE; 2]),
                ..blast.clone()
            })
        };
        Spawn {
            life,
            on_end: attach.on_end.iter().map(blast).collect(),
            ..attach.clone()
        }
    }

    /// Clusterducks' ducks in the bolas' place, each exploding on the enemy it reaches.
    fn ducks(&self, bolas: &Spawn, speed: f32) -> Spawn {
        let blasts = bolas.procs.iter().flat_map(|proc| proc.spawn.on_end.iter());
        let blast = blasts.into_iter().next().cloned().unwrap_or_default();
        let blast = Spawn {
            scale: Some([DUCK_BLAST + self.aoe; 2]),
            ..blast
        };
        Spawn {
            object: DUCK.into(),
            ability: true,
            frame: bolas.frame,
            offset: bolas.offset,
            extra: bolas.extra + self.extra,
            speed: speed * DUCK_SPEED,
            life: Some(DUCK_LIFE),
            on_end: vec![self.pulsed(blast)],
            ..Spawn::default()
        }
    }

    fn pulsed(&self, blast: Spawn) -> Spawn {
        match self.pulsing {
            true => pulse(blast),
            false => blast,
        }
    }
}

#[cfg(test)]
#[path = "exploding_bolas_parity_tests.rs"]
mod parity;
