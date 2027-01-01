//! Demon Slayer's Possessed Bullet: talent case 187 (Sep 16 exe, L0x1d0-L0x230) arms an attack
//! whose attackClasses fires one Demon_Slayer_Possessed_Bullet_obj, and a second 0.15 s later
//! when Secondary Haunting's once-a-use roll comes up (L0x1e8-L0x1e9). The bullet's hit runs
//! hitboxCollisionPossessedBullet: m = 8 + RSS391 + XPR + Spirits Within Rounds' r + Malignance's
//! 2r more of them (+3r on The Demon Within's once-a-use roll, L0x1f0-L0x1f1) 10 px out of the
//! enemy, 360/m° apart, at 11 px a frame and on one pack, so the ring lands one hit; the bullet
//! ends. Seeking Host turns each ghost back after its second for a hit of its own (Alarm_10);
//! Ghostwhirl spins them round where they start instead, where no timer runs out (Step_0). Hits
//! of what holds 609, 629 and 630 run PC11: Blood Ripples' ripple, Haunting's heart and
//! Malignance's ghost, none of which hold them.
//! RSS391 is left out, Malignance's ghost starts at the player instead of 32 px up and
//! left of it, and a whirling ghost ends after 2 s, as nothing read ends it.
use super::Tree;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{ability_last, along, damage_life, flight};
use super::pyro::sure;
use crate::hitbox;
use crate::skill_centre::Drift;
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_sim::{self, Spawn};
use std::iter;

const SKILL: &str = "possessed_bullet";
const SECONDARY: &str = "secondary_haunting";
const SPIRITS: &str = "spirits_within_rounds";
const RIPPLES: &str = "blood_ripples";
const BARREL: &str = "longlasting_barrel";
const WITHIN: &str = "the_demon_within";
const WHIRL: &str = "ghostwhirl";
const SEEKING: &str = "seeking_host";
const HAUNTING: &str = "haunting";
const MALIGNANCE: &str = "malignance";
/// Casts replayed, so the case's once-a-use rolls show their odds.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// attackClasses: volley k's bullet, made a frame into the attack, waits alarm[11] = 2 + [120] ×
/// k with [120] = 0.15 s (L0x21d); its Alarm_11 arms it and the parent moves it from the next
/// Step, as Trigger Finger's.
const MADE: u32 = 1;
const WAIT: f64 = 2.;
const STAGGER: f64 = 0.15;
const STILL: u32 = 1;
/// Create: deltaSpeed 8, × (1 + Longlasting Barrel's [1085]) at PDP Alarm_11; destroyTimer 1 s.
pub(super) const BULLET: &str = "Demon_Slayer_Possessed_Bullet_obj";
const SPEED: f32 = 8.;
const BULLET_TIMER: f64 = 60.;
/// hitboxCollisionPossessedBullet L0x14-L0x2d: the ring's ghosts are 1168 too, 10 px out of the
/// enemy at 11 px a frame (the enemy's [1085] is 0), first moving past their age-2 check;
/// destroyTimer 1 s, which none of the slots they copy stretches.
const GHOSTS: u32 = 8;
const GHOST_OUT: f32 = 10.;
const GHOST_SPEED: f32 = 11.;
const GHOST_STILL: u32 = 2;
const GHOST_TIMER: f64 = 60.;
/// Seeking Host's Alarm_10 turns it back toward where it started; Step_0 L5-L7 ends it within
/// 1.25 × its speed of it, after that frame's hit.
const NEAR: f32 = 1.25;
/// Ghostwhirl's Step_0: 11° and 1 + [627] px further round where it started each Step, from 16 px
/// out, facing 90° past its turn; a ghost's first hit check sees one Step of it.
const WHIRL_TURN: f32 = 11.;
const WHIRL_RADIUS: f32 = 16.;
const WHIRL_FACE: f32 = 90.;
const WHIRL_LIFE: u32 = 120;
/// PC11 609 (L0x2c-L0x38): a Demon_Slayer_Possessed_Bullet_Ripple_obj on the enemy, singleHit,
/// deadlyFrames 15, gone with its 16 frames at 60 fps (Other_7), dealing the carrier's damage.
pub(super) const RIPPLE: &str = "Demon_Slayer_Possessed_Bullet_Ripple_obj";
const RIPPLE_DEADLY: u32 = 15;
const RIPPLE_LIFE: u32 = 16;
/// PC11 629 (L0x137-L0x148): a Demon_Slayer_Demons_Heart_obj on the enemy, 1 + [629][1] × 0.01
/// big (the game's second 0.01), floor(damage × (1 + 0.4r)); it follows the enemy 0.75 s and its
/// Destroy_0 leaves an Explosion_Item_obj as big.
pub(super) const HEART: &str = "Demon_Slayer_Demons_Heart_obj";
const HEART_TIMER: f64 = 45.;
/// PC11 630 (L0x14f-L0x158): a Demon_Slayer_Possessed_Bullet_Ghost_obj by the player, dealing
/// damage × (1 + 0.3r), homing (skill_homing.rs HOMERS) at 4 px a frame; destroyTimer 2.5 s.
pub(super) const GHOST: &str = "Demon_Slayer_Possessed_Bullet_Ghost_obj";
const GHOST_OBJ_SPEED: f32 = 4.;
const GHOST_OBJ_TIMER: f64 = 150.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The use with the dummy at `dummy` and the aim along +x, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    armed(tree, dummy, fate, 0)
}

/// The use with `extra` item projectiles, which join the ring (L0x1d2): a bullet for each way
/// The Demon Within's roll may go, by its weight, each with Secondary Haunting's second volley.
pub(super) fn armed(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate, extra: u32) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, fate, extra);
    let rings = cast.rings.into_iter().filter(|&(_, weight)| weight > 0.);
    let volleys = rings.flat_map(|(m, weight)| {
        let second = (cast.second > 0.).then(|| cast.bullet(1, m, weight * cast.second));
        iter::once(cast.bullet(0, m, weight)).chain(second)
    });
    volleys.collect()
}

/// Ghostwhirl's spiral round `centre` from where it heads, 1 + `growth` px wider each Step.
fn whirl(centre: [f32; 2], growth: f32) -> Orbit {
    let step = 1. + growth;
    Orbit {
        radius: WHIRL_RADIUS - step,
        speed: WHIRL_TURN,
        from: GHOST_STILL,
        spread: step,
        turns: true,
        face: WHIRL_FACE,
        drift: Some(Drift {
            from: centre,
            step: [0., 0.],
        }),
        ..Orbit::CIRCLE
    }
}

/// One use: the tree, where the dummy stands, its rolls and how its bullets fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    /// The ring with The Demon Within's ghosts and without, by the weight of its roll: 1 or 0
    /// rolled, its odds laid out.
    rings: [(u32, f32); 2],
    /// Weight of Secondary Haunting's second volley.
    second: f32,
    speed: f32,
    scale: f32,
    /// Ghostwhirl's [627]: how much faster than 1 px a Step its spiral widens.
    whirl: Option<f32>,
    /// Seeking Host's [628]: the share of a returning ghost's hit, unless Ghostwhirl keeps them.
    returns: Option<f32>,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], fate: &mut impl Fate, extra: u32) -> Self {
        let second = tree
            .proc(SECONDARY, "")
            .map_or(0., |(chance, _)| fate.split(chance)[0]);
        let within = tree.proc(WITHIN, "projectile_count");
        let [more, fewer] = within.map_or([0., 1.], |(chance, _)| fate.split(chance));
        let added = within.map_or(0, |(_, count)| count as u32);
        let m = GHOSTS
            + extra
            + tree.own(SPIRITS, "projectile_count") as u32
            + tree.own(MALIGNANCE, "projectile_count") as u32;
        let whirl = (tree.learned(WHIRL)).then(|| tree.own(WHIRL, "skill_range") * PERCENT);
        let returns = (tree.learned(SEEKING) && whirl.is_none())
            .then(|| tree.own(SEEKING, "of_total_damage") * PERCENT);
        Self {
            tree,
            dummy,
            rings: [(m + added, more), (m, fewer)],
            second,
            speed: SPEED * (1. + tree.own(BARREL, "projectile_speed_pct") * PERCENT),
            scale: 1. + tree.mods.size_bonus,
            whirl,
            returns,
            weighs: fate.weighs(),
        }
    }

    /// Volley `k`'s bullet dealing `share`, its hit making a ring of `m`.
    fn bullet(&self, k: u32, m: u32, share: f32) -> Spawn {
        let ring = self.ring(m, share).into_iter().map(sure);
        Spawn {
            procs: ring.chain(self.procs(share)).collect(),
            ..self.shot(k, share)
        }
    }

    /// Volley `k`'s bullet as it flies, with nothing on its hit.
    fn shot(&self, k: u32, share: f32) -> Spawn {
        let wait = (WAIT + STAGGER * SECOND * f64::from(k)).ceil() as u32;
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        Spawn {
            frame: MADE + wait,
            orbit: Some(flight([0., 0.], AIM, self.speed, STILL)),
            active_from: Some(STILL),
            life: Some(damage_life(BULLET_TIMER, stretch)),
            ends_on_contact: true,
            ..self.carrier(share)
        }
    }

    /// What every 1168 is: its size and the share of its hits.
    fn carrier(&self, share: f32) -> Spawn {
        Spawn {
            object: BULLET.into(),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            share: unless_one(share),
            ..Spawn::default()
        }
    }

    /// The ring of `m` the hit of a carrier dealing `share` makes round the enemy: its first
    /// ghost to touch the dummy lands the pack's hit and rolls PC11; each turns back with Seeking
    /// Host.
    fn ring(&self, m: u32, share: f32) -> Vec<Spawn> {
        let turns: Vec<f32> = (0..m).map(|i| FULL_TURN * i as f32 / m as f32).collect();
        let hitter = self.hitter(&turns);
        let ghost = |(i, &turn): (usize, &f32)| {
            let ghost = Spawn {
                on_end: self.back(turn, share).into_iter().collect(),
                ..self.ghost(turn, share)
            };
            if Some(i) == hitter {
                Spawn {
                    procs: self.procs(share),
                    ..ghost
                }
            } else {
                Spawn {
                    ability: true,
                    ..ghost
                }
            }
        };
        turns.iter().enumerate().map(ghost).collect()
    }

    /// The ring's ghost heading `turn` past the bullet's way, made where it starts and flying
    /// out or whirling round there.
    fn ghost(&self, turn: f32, share: f32) -> Spawn {
        let start = along(self.dummy, AIM + turn, GHOST_OUT);
        let (orbit, life) = match self.whirl {
            Some(growth) => (whirl(start, growth), WHIRL_LIFE),
            None => (
                flight(start, 0., GHOST_SPEED, GHOST_STILL),
                damage_life(GHOST_TIMER, 0.),
            ),
        };
        Spawn {
            at_enemy: true,
            offset: GHOST_OUT,
            turn: Some(turn),
            orbit: Some(orbit),
            life: Some(life),
            ..self.carrier(share)
        }
    }

    /// Seeking Host's turn back of the ring's ghost heading `turn`, from where its flight ends
    /// toward where it started, hitting with 0.7r of its `share` and rolling PC11 again. Aimed at
    /// the dummy, on that line, so it turns that way from its first frame.
    fn back(&self, turn: f32, share: f32) -> Option<Spawn> {
        let returns = self.returns?;
        let out = GHOST_SPEED * (damage_life(GHOST_TIMER, 0.) - GHOST_STILL) as f32;
        let end = along(self.dummy, AIM + turn, GHOST_OUT + out);
        let share = share * returns;
        Some(Spawn {
            aim: true,
            orbit: Some(flight(end, 0., GHOST_SPEED, 0)),
            life: Some(((out - NEAR * GHOST_SPEED) / GHOST_SPEED).ceil() as u32),
            procs: self.procs(share),
            ..self.carrier(share)
        })
    }

    /// Of the ring's ghosts heading `turns`, the first to touch the dummy alone.
    fn hitter(&self, turns: &[f32]) -> Option<usize> {
        let contacts: Vec<Option<u32>> = turns.iter().map(|&turn| self.contact(turn)).collect();
        let first = contacts.iter().flatten().min().copied();
        contacts.iter().position(|&at| at.is_some() && at == first)
    }

    /// The frame on which the ghost heading `turn`, alone in the ring, first hits the skill's own
    /// dummy: the hit after its bullet's.
    fn contact(&self, turn: f32) -> Option<u32> {
        let fx = skill_sim::skill(SKILL)?;
        let hitbox = hitbox::skill(SKILL)?;
        let lone = Spawn {
            procs: vec![sure(self.ghost(turn, 1.))],
            ..self.shot(0, 1.)
        };
        let hits = skill_sim::replay_use(fx, hitbox, &[lone], 1, 0).hits;
        hits.get(1).copied()
    }

    /// PC11's rolls on a hit dealing `share`: Blood Ripples', Haunting's and Malignance's.
    fn procs(&self, share: f32) -> Vec<Proc> {
        let procs = [self.ripple(share), self.heart(share), self.spirit(share)];
        procs.into_iter().flatten().collect()
    }

    /// Blood Ripples' 4r% for a ripple on the enemy.
    fn ripple(&self, share: f32) -> Option<Proc> {
        let (chance, _) = self.tree.proc(RIPPLES, "")?;
        let (chance, share) = odds(self.weighs, chance, share);
        Some(rolled(
            chance,
            Spawn {
                object: RIPPLE.into(),
                at_enemy: true,
                deadly: Some(RIPPLE_DEADLY),
                life: Some(RIPPLE_LIFE),
                share: unless_one(share),
                ..Spawn::default()
            },
        ))
    }

    /// Haunting's heart on the enemy, exploding as it ends.
    fn heart(&self, share: f32) -> Option<Proc> {
        if !self.tree.learned(HAUNTING) {
            return None;
        }
        let damage = 1. + self.tree.own(HAUNTING, "physical_skill_damage") * PERCENT;
        let scale = 1. + self.tree.own(HAUNTING, "area_of_effect") * PERCENT * PERCENT;
        Some(rolled(1., heart(scale, share * damage)))
    }

    /// Malignance's ghost from the player, homing on the enemy.
    fn spirit(&self, share: f32) -> Option<Proc> {
        if !self.tree.learned(MALIGNANCE) {
            return None;
        }
        let damage = 1. + self.tree.own(MALIGNANCE, "physical_skill_damage") * PERCENT;
        Some(rolled(
            1.,
            Spawn {
                object: GHOST.into(),
                at_player: true,
                speed: GHOST_OBJ_SPEED,
                life: Some(damage_life(GHOST_OBJ_TIMER, 0.)),
                share: unless_one(share * damage),
                ..Spawn::default()
            },
        ))
    }
}

/// A Demon_Slayer_Demons_Heart_obj on the enemy, `scale` big, its explosion as big dealing
/// `share` of the hit as it ends.
pub(super) fn heart(scale: f32, share: f32) -> Spawn {
    let blast = Spawn {
        share: unless_one(share),
        ..explosion(scale)
    };
    Spawn {
        object: HEART.into(),
        at_enemy: true,
        ability: true,
        scale: Some([scale; 2]),
        life: Some(ability_last(HEART_TIMER, 0.)),
        on_end: vec![blast],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "possessed_bullet_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "possessed_bullet_tests.rs"]
mod tests;
