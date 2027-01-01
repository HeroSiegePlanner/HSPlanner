//! Marksman's Landmine: TalentsMarksman case 52 (Sep 16 exe 0x1462bf4d9) makes 1 + Mine Field's
//! 5r Marksman_Landmine_obj heading along the aim D (L0x529-L0x537): the first at the aim point,
//! mines 1 to 5 40 px round it at D + 360/(n − 1)·(i − 1)° and the rest 80 px round it at
//! D + 360/(n − 5)·(i − 5)°. Mine Field makes them 0.4 big, their explosionSize 0.4 × 2 and their
//! damage 40r % (L0x4fe-L0x500); Blasting Radius's 20r % and Incendiary Mine's 45r % widen the
//! explosion (L0x4e0, L0x50d, L0x512); Rolling Mine rolls them at 5 px a frame (L0x4ea), Homing
//! Landmine makes them home (L0x505) and Air Raid hands them 4r bombs (L0x509). The mine's Step_0
//! (0x1488fa857) checks distance_to_object(Enemy) < 32, 128 homing, on its first Step and every
//! 16th after until it finds one (L0x17-L0x29), then goes off 1.25 s later, 0.25 s under half
//! size, or 2 s homing at 4 px a frame on the enemy until within 16 px (L0xa-L0xe, L0x1a-L0x26);
//! unarmed it goes off when case 52's 5 s run out. A rolling mine stops where its centre meets the
//! enemy (L0x2f-L0x31). Destroy_0 makes an Explosion_Item_obj explosionSize big and, armed with
//! bombs, a Marksman_Landmine_Air_Raid_obj 400 px right of it flying left at 8 px a frame
//! (Create_0 0x1488f1022), which drops every bomb within 32 px of the mine (Step_0 L0x6-L0xf):
//! yy 320 − 20i under gravityPower 0.35, each an explosion explosionSize big where it lands.
//! Panzer Mine's roll per cast for a 20r % bigger mine and blast, XSP's extra mines and
//! the bombs' irandom(16) − 8 px scatter are left out; the plane's destroyTimer (a static RValue)
//! is unread, so it is drawn for 100 frames.
use crate::skill_centre::Path;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::{self, toward};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{self, DUMMY_RADIUS, Fall, Placement, Spawn};

const SKILL: &str = "landmine";
const MINE: &str = "Marksman_Landmine_obj";
const PLANE: &str = "Marksman_Landmine_Air_Raid_obj";
const BOMB: &str = "Marksman_Landmine_Air_Raid_Bomb_obj";
const BLASTING_RADIUS: &str = "blasting_radius";
const ROLLING: &str = "rolling_mine";
const MINE_FIELD: &str = "mine_field";
const HOMING: &str = "homing_landmine";
const AIR_RAID: &str = "air_raid";
const INCENDIARY: &str = "incendiary_mine";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Mines 1 to 5 lie 40 px round the first, the rest 80 px.
const INNER: u32 = 5;
const INNER_OUT: f32 = 40.;
const OUTER_OUT: f32 = 80.;
const FIELD_SCALE: f32 = 0.4;
const BLAST_SCALE: f32 = 2.;
/// destroyTimer GetTalentInfo(52, 25): the skill's 5 s.
const LIFETIME: u32 = 300;
/// detectTimer 0.25 s, counted down after the Step that checks.
const CHECK_EVERY: u32 = 16;
const REACH: f32 = 32.;
const HOMING_REACH: f32 = 128.;
/// Half the 32 px mine's and the 24 px dummy's boxes.
const MINE_HALF: f32 = 16.;
const DUMMY_HALF: f32 = 12.;
const FUSE: u32 = 75;
const SMALL: f32 = 0.5;
const SMALL_FUSE: u32 = 15;
const HOMING_FUSE: u32 = 120;
const ROLL_SPEED: f32 = 5.;
const HOMING_SPEED: f32 = 4.;
const HOMING_STOP: f32 = 16.;
const PLANE_OUT: f32 = 400.;
const PLANE_SPEED: f32 = 8.;
const PLANE_HEADING: f32 = 180.;
/// Steps the plane flies before it is within 32 px of the mine: 400 − 8 × 47 = 24.
const DROP: u32 = 47;
const PLANE_LIFE: u32 = 100;
const BOMB_HEIGHT: f32 = 320.;
const BOMB_STACK: f32 = 20.;
const BOMB_GRAVITY: f32 = 0.35;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let (Some(mine), Some(fx)) = (
        spawns.iter().find(|spawn| spawn.object == MINE),
        skill_sim::skill(SKILL),
    ) else {
        return spawns.to_vec();
    };
    let field = Field::new(tree, mine, [fx.dummy, 0.]);
    (0..field.count).map(|i| field.mine(i)).collect()
}

/// What case 52 hands every mine of a cast.
struct Field<'a> {
    mine: &'a Spawn,
    dummy: [f32; 2],
    count: u32,
    heading: f32,
    scale: f32,
    /// explosionSize.
    blast: f32,
    share: Option<f32>,
    rolling: bool,
    homing: bool,
    bombs: u32,
}

/// Where a mine rolls or homes, the age it goes off at and whether it found an enemy first.
struct Walk {
    path: Option<Path>,
    life: u32,
    armed: bool,
}

impl<'a> Field<'a> {
    fn new(tree: &Tree, mine: &'a Spawn, dummy: [f32; 2]) -> Self {
        let field = tree.learned(MINE_FIELD);
        let scale = if field { FIELD_SCALE } else { 1. };
        let area =
            tree.own(BLASTING_RADIUS, "area_of_effect") + tree.own(INCENDIARY, "area_of_effect");
        Self {
            mine,
            dummy,
            count: 1 + tree.own(MINE_FIELD, "projectile_count") as u32,
            heading: toward([0., 0.], pyro::cursor(SKILL)),
            scale,
            blast: BLAST_SCALE * scale * (1. + area * PERCENT),
            share: field.then(|| tree.own(MINE_FIELD, "of_total_damage") * PERCENT),
            rolling: tree.learned(ROLLING),
            homing: tree.learned(HOMING),
            bombs: tree.own(AIR_RAID, "projectile_count") as u32,
        }
    }

    /// Mine `i` of the cast, with what it leaves when it goes off.
    fn mine(&self, i: u32) -> Spawn {
        let cursor = pyro::cursor(SKILL);
        let spot = self.spot(i, cursor);
        let walk = self.walk(spot);
        let raid = self.plane().filter(|_| walk.armed);
        Spawn {
            layout: vec![Placement {
                frame: self.mine.frame,
                offset: [spot[0] - cursor[0], spot[1] - cursor[1]],
            }],
            heading: Some(self.heading),
            scale: Some([self.scale; 2]),
            orbit: walk.path.map(|path| Orbit {
                path: Some(path),
                ..Orbit::CIRCLE
            }),
            life: Some(walk.life),
            on_end: std::iter::once(self.blast()).chain(raid).collect(),
            ..self.mine.clone()
        }
    }

    fn spot(&self, i: u32, cursor: [f32; 2]) -> [f32; 2] {
        let n = self.count as f32;
        match i {
            0 => cursor,
            1..=INNER => {
                let turn = FULL_TURN / (n - 1.) * (i - 1) as f32;
                along(cursor, self.heading + turn, INNER_OUT)
            }
            _ => {
                let turn = FULL_TURN / (n - INNER as f32) * (i - INNER) as f32;
                along(cursor, self.heading + turn, OUTER_OUT)
            }
        }
    }

    /// Step_0 a frame at a time from `spot`: the speed Begin Step took from deltaSpeed moves it
    /// after the Step that homes, checks and stops it.
    fn walk(&self, spot: [f32; 2]) -> Walk {
        let reach = if self.homing { HOMING_REACH } else { REACH };
        let half = MINE_HALF * self.scale + DUMMY_HALF;
        let apart = |d: f32| (d.abs() - half).max(0.);
        let gap = |at: [f32; 2]| apart(at[0] - self.dummy[0]).hypot(apart(at[1] - self.dummy[1]));
        let off = |at: [f32; 2]| (at[0] - self.dummy[0]).hypot(at[1] - self.dummy[1]);
        let (mut at, mut heading, mut speed) = (spot, self.heading, 0.);
        if self.rolling {
            speed = ROLL_SPEED;
        }
        let (mut age, mut life, mut armed) = (0, LIFETIME, false);
        let (mut first, mut moves) = (None, 0);
        while age + 1 < life {
            age += 1;
            let moving = speed;
            if armed && self.homing {
                if off(at) < HOMING_STOP {
                    speed = 0.;
                } else {
                    heading = toward(at, self.dummy);
                }
            }
            if !armed && (age - 1) % CHECK_EVERY == 0 && gap(at) < reach {
                armed = true;
                life = age + self.fuse();
                if self.homing {
                    speed = HOMING_SPEED;
                }
            }
            if speed > 0. && !self.homing && off(at) <= DUMMY_RADIUS as f32 {
                speed = 0.;
            }
            if moving > 0. {
                at = along(at, heading, moving);
                first.get_or_insert(age);
                moves += 1;
            }
        }
        let path = first.map(|first| Path {
            from: spot,
            wait: first - 1,
            spin: None,
            to: at,
            speed: (at[0] - spot[0]).hypot(at[1] - spot[1]) / moves as f32,
            moves,
        });
        Walk { path, life, armed }
    }

    fn fuse(&self) -> u32 {
        if self.homing {
            HOMING_FUSE
        } else if self.scale < SMALL {
            SMALL_FUSE
        } else {
            FUSE
        }
    }

    /// Destroy_0's explosion, explosionSize big; a bomb's takes the mine's explosionAOE.
    fn blast(&self) -> Spawn {
        let blast = self.mine.on_end.first().cloned();
        Spawn {
            scale: Some([self.blast; 2]),
            share: self.share,
            ..blast.unwrap_or_else(|| pyro::blast(self.blast))
        }
    }

    /// Air Raid's plane, which drops its bombs once and flies on.
    fn plane(&self) -> Option<Spawn> {
        let flies = |life, on_end| Spawn {
            object: PLANE.into(),
            heading: Some(PLANE_HEADING),
            speed: PLANE_SPEED,
            ability: true,
            life: Some(life),
            on_end,
            ..Spawn::default()
        };
        let on = flies(PLANE_LIFE - DROP, Vec::new());
        let bombs = (0..self.bombs).map(|i| self.bomb(i));
        (self.bombs > 0).then(|| Spawn {
            offset: -PLANE_OUT,
            ..flies(DROP, bombs.chain(std::iter::once(on)).collect())
        })
    }

    fn bomb(&self, i: u32) -> Spawn {
        Spawn {
            object: BOMB.into(),
            ability: true,
            fall: Some(Fall {
                height: BOMB_HEIGHT - BOMB_STACK * i as f32,
                height_step: 0.,
                z_speed: 0.,
                gravity: BOMB_GRAVITY,
            }),
            on_end: vec![self.blast()],
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "landmine_parity_tests.rs"]
mod parity;
