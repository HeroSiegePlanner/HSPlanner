//! Viking's Shockwave: TalentsViking case 16 (Sep 16 exe 0x1461f0b90) makes one segment 52 px out
//! along the aim with numb 5. From the Step its image_index passes 3 (age 8), each segment's
//! Step_0 (0x14b236330) takes one off its numb and makes one more floor(48 × its scale) on with
//! that numb (L0x5-L0x48), Step after Step until its numb runs out: nothing stops it after the
//! first, so the line doubles into 2^numb segments, C(numb, k) of them k steps on. Those sit on
//! one spot, so the sim plays them as one segment from the frame the first is made, its count
//! as its share. The game never turns a segment (no image_angle), and its mask is round.
//!
//! The case reads the nodes before it makes the waves (L0x3a8-L0x3dd):
//! - Richter Scale adds r to the numb; Land Mass 8 %/r to the scale, the step with it.
//! - Multi Trail adds r trails 8° apart round the aim and multiplies the damage by its 25r %
//!   (L0x3b4-L0x3b5; the planner's −25 has its sign flipped).
//! - Cataclysmic Smash adds 4r waves, i × 360 / waves round the aim (L0x3ee-L0x3f4). Their
//!   first segments share the player's singleHitPackId, 52 px out where the dummy never is, and
//!   their dirChange sway never moves (dirAmount stays 0 from Create_0).
//! - Meteorology rolls 4r % a use for projEffect[304] = 0.4r: every segment hit then drops a
//!   Viking_Meteorology_obj on the enemy (ProjectileCollision01Viking L0x107-L0x10d), 320 px up
//!   at gravity 0.225, that lands in an Explosion_Item_obj dealing 0.4r of the segment's hit.
//! - Afterquake rolls 3r % a use for a Universal_Double_Cast_obj that casts the skill again a
//!   quarter of a second later (castDelay 0.25 s); the recast can roll it again.
//! - Trembling Trail sets [308] to the numb and cuts the line's numb to 5 (L0x3cb, L0x3fb). A
//!   segment whose numb has run out with [308] left zeroes it and makes 8 waves 45° apart
//!   floor(48 × scale) on with numb [308] (Step_0 L0x89-L0xa1). InheritModifiers hands [308] down
//!   the line, so each of its segments rings once its numb runs out.
//! - Forking Crust rolls 8r % at each child a segment makes for a pair of forks floor(24 × scale)
//!   out of the parent, the direction ∓ choose(30, 50, 70), with numb 5 and no Forking Crust of
//!   their own (Step_0 L0x4a-L0x82). Forks take [308] too and ring as well; the sim leaves their
//!   rings out, 8 640 more spots a line that Cataclysmic Smash and Multi Trail multiply past a
//!   million, more than the preview can play.
use std::collections::BTreeMap;

use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{self, lengthdir, toward};
use crate::skill_sim::{Fall, Placement, Spawn};

const SKILL: &str = "shockwave";
const RICHTER: &str = "richter_scale";
const MULTI: &str = "multi_trail";
const METEOROLOGY: &str = "meteorology";
const AFTERQUAKE: &str = "afterquake";
const LAND: &str = "land_mass";
const TREMBLING: &str = "trembling_trail";
const CATACLYSMIC: &str = "cataclysmic_smash";
const FORKING: &str = "forking_crust";
const RANGE: &str = "skill_range";
const TRAILS: &str = "trail_count";
const OF_TOTAL: &str = "of_total_damage";
const AREA: &str = "area_of_effect";
const PHYSICAL: &str = "physical_skill_damage";
const METEOR: &str = "Viking_Meteorology_obj";
const BLAST: &str = "Explosion_Item_obj";
const PERCENT: f32 = 0.01;
const NUMB: u32 = 5;
const FIRST: f32 = 52.;
const STEP: f32 = 48.;
/// Alarm_1 restarts the 30 fps sprite at age 1; image_index passes 3 at age 8.
const NEXT: u32 = 8;
/// A segment made with no numb rings in the Step its Alarm_1 activates it.
const RING_FIRST: u32 = 1;
const RING_WAVES: u32 = 8;
const RING_TURN: f32 = 45.;
const SPREAD: f32 = 8.;
const FULL_TURN: f32 = 360.;
const FORK_TURNS: [f32; 3] = [30., 50., 70.];
const FORK_OUT: f32 = 0.5;
const FORK_NUMB: u32 = 5;
/// Universal_Double_Cast_obj's castDelay, a quarter of a second.
const RECAST: u32 = 15;
const METEOR_HEIGHT: f32 = 320.;
const METEOR_GRAVITY: f32 = 0.225;
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 24;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    spawns
        .iter()
        .flat_map(|segment| Shockwave::new(segment, tree).spawns(tree))
        .collect()
}

/// Where one line of segments starts and runs, and what its segments do.
#[derive(Clone, Copy)]
struct Line {
    at: [f32; 2],
    dir: f32,
    numb: u32,
    frame: u32,
    /// Segments of the game its first one stands for.
    count: f32,
    chance: Option<f32>,
    rings: bool,
    forks: bool,
}

impl Line {
    fn reach(&self, length: f32) -> [f32; 2] {
        let [x, y] = lengthdir(length, self.dir);
        [self.at[0] + x, self.at[1] + y]
    }
}

/// One spot segments of the game sit on: from when, how many of them and on what odds.
#[derive(Clone, Copy)]
struct Segment {
    at: [f32; 2],
    frame: u32,
    count: f32,
    chance: Option<f32>,
}

struct Shockwave<'a> {
    segment: &'a Spawn,
    scale: f32,
    step: f32,
    damage: f32,
    rings: Option<u32>,
    fork: Option<f32>,
    meteor: Option<(f32, f32)>,
}

impl<'a> Shockwave<'a> {
    fn new(segment: &'a Spawn, tree: &Tree) -> Self {
        let scale = 1. + tree.own(LAND, AREA) * PERCENT;
        let less = tree.own(MULTI, OF_TOTAL);
        let numb = NUMB + tree.own(RICHTER, RANGE) as u32;
        Self {
            segment,
            scale,
            step: (STEP * scale).floor(),
            damage: if less < 0. { -less * PERCENT } else { 1. },
            rings: tree.learned(TREMBLING).then_some(numb),
            fork: tree.proc(FORKING, PHYSICAL).map(|(chance, _)| chance),
            meteor: (tree.proc(METEOROLOGY, PHYSICAL))
                .map(|(chance, value)| (chance, value * PERCENT)),
        }
    }

    /// Every wave and trail of the use, and the recast Afterquake may roll.
    fn spawns(&self, tree: &Tree) -> Vec<Spawn> {
        let aim = toward([0., 0.], pyro::cursor(SKILL));
        let trails = 1 + tree.own(MULTI, TRAILS) as u32;
        let waves = 1 + tree.own(CATACLYSMIC, TRAILS) as u32;
        let numb = match self.rings {
            Some(_) => NUMB,
            None => NUMB + tree.own(RICHTER, RANGE) as u32,
        };
        let mut made = Vec::new();
        for wave in 0..waves {
            for trail in 0..trails {
                let spread = SPREAD * (trail as f32 - (trails - 1) as f32 / 2.);
                let dir = aim + spread + wave as f32 * FULL_TURN / waves as f32;
                let line = Line {
                    at: lengthdir(FIRST, dir),
                    dir,
                    numb,
                    frame: 0,
                    count: 1.,
                    chance: None,
                    rings: self.rings.is_some(),
                    forks: self.fork.is_some(),
                };
                self.line(line, &mut made);
            }
        }
        if let Some((chance, _)) = tree.proc(AFTERQUAKE, OF_TOTAL) {
            let again = made.iter().map(|s| recast(*s, chance / (1. - chance)));
            let again: Vec<Segment> = again.collect();
            made.extend(again);
        }
        self.grouped(made)
    }

    /// The segments of one line, step by step, with the rings and forks they make.
    fn line(&self, line: Line, made: &mut Vec<Segment>) {
        for k in 0..=line.numb {
            let at = line.reach(k as f32 * self.step);
            let count = line.count * choose(line.numb, k) as f32;
            let frame = line.frame + NEXT * k;
            let chance = line.chance;
            made.push(Segment {
                at,
                frame,
                count,
                chance,
            });
            if line.rings {
                let frame = line.frame + rings_at(line.numb, k);
                self.ring(
                    Line {
                        at,
                        frame,
                        count,
                        ..line
                    },
                    made,
                );
            }
            let fork = self.fork.filter(|_| line.forks && k > 0);
            if let Some(odds) = fork {
                let at = line.reach((k - 1) as f32 * self.step);
                let chance = Some(odds * chance.unwrap_or(1.));
                self.forks(
                    Line {
                        at,
                        frame,
                        count,
                        chance,
                        ..line
                    },
                    made,
                );
            }
        }
    }

    /// Trembling Trail's 8 waves where `from`'s segments run out of numb.
    fn ring(&self, from: Line, made: &mut Vec<Segment>) {
        let Some(numb) = self.rings else {
            return;
        };
        for wave in 0..RING_WAVES {
            let dir = from.dir + RING_TURN * wave as f32;
            let at = Line { dir, ..from }.reach(self.step);
            let line = Line {
                at,
                dir,
                numb,
                rings: false,
                forks: false,
                ..from
            };
            self.line(line, made);
        }
    }

    /// Forking Crust's pairs off `from`, the parent, a third of them at each turn.
    fn forks(&self, from: Line, made: &mut Vec<Segment>) {
        let out = (STEP * FORK_OUT * self.scale).floor();
        let count = from.count / FORK_TURNS.len() as f32;
        for turn in FORK_TURNS.into_iter().flat_map(|turn| [-turn, turn]) {
            let dir = from.dir + turn;
            let at = Line { dir, ..from }.reach(out);
            let line = Line {
                at,
                dir,
                numb: FORK_NUMB,
                count,
                rings: false,
                forks: false,
                ..from
            };
            self.line(line, made);
        }
    }

    /// The segments as spawns, one for each frame, share and odds they share.
    fn grouped(&self, made: Vec<Segment>) -> Vec<Spawn> {
        let mut groups: BTreeMap<_, Vec<Placement>> = BTreeMap::new();
        for s in made {
            let key = (s.frame, s.count.to_bits(), s.chance.map(f32::to_bits));
            let place = Placement {
                frame: s.frame,
                offset: s.at,
            };
            groups.entry(key).or_default().push(place);
        }
        let spawn = |((_, count, chance), layout): ((u32, u32, Option<u32>), _)| {
            let share = f32::from_bits(count) * self.damage;
            Spawn {
                layout,
                faces: Some(0.),
                scale: Some([self.scale; 2]),
                share: Some(share),
                chance: chance.map(f32::from_bits),
                procs: self.meteor(share),
                ..self.segment.clone()
            }
        };
        groups.into_iter().map(spawn).collect()
    }

    /// Meteorology's meteor on the enemy a segment hits, its blast dealing 0.4r of the hit.
    fn meteor(&self, share: f32) -> Vec<Proc> {
        let Some((chance, more)) = self.meteor else {
            return Vec::new();
        };
        let blast = Spawn {
            object: BLAST.into(),
            active_from: Some(BLAST_ACTIVE),
            life: Some(BLAST_LIFE),
            share: Some(share * more),
            ..Spawn::default()
        };
        let meteor = Spawn {
            object: METEOR.into(),
            at_enemy: true,
            ability: true,
            fall: Some(Fall {
                height: METEOR_HEIGHT,
                gravity: METEOR_GRAVITY,
                ..Fall::default()
            }),
            on_end: vec![blast],
            ..Spawn::default()
        };
        vec![Proc {
            chance,
            spawn: meteor,
            pull: None,
            once: false,
        }]
    }
}

/// `segment` cast again by Afterquake's recasts, `times` a use on average: each rolls again.
fn recast(segment: Segment, times: f32) -> Segment {
    Segment {
        frame: segment.frame + RECAST,
        chance: Some(times * segment.chance.unwrap_or(1.)),
        ..segment
    }
}

/// Frames from a line's start to the first ring of its segments k steps on: the first segment
/// rings once its numb runs out; past it, those made with no numb ring first, numb + 7k frames
/// on, the Step after their Alarm_1.
fn rings_at(numb: u32, k: u32) -> u32 {
    match (numb, k) {
        (0, _) => RING_FIRST,
        (_, 0) => NEXT + numb,
        _ => numb + (NEXT - 1) * k + RING_FIRST,
    }
}

/// C(n, k): how many of the 2^n segments of a line sit k steps on.
fn choose(n: u32, k: u32) -> u64 {
    (0..k).fold(1, |made, i| made * u64::from(n - i) / u64::from(i + 1))
}

#[cfg(test)]
#[path = "shockwave_parity_tests.rs"]
mod parity;
