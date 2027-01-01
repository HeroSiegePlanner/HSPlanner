//! Plague Doctor's Plague of Rats: TalentsPlagueDoctor case 281 (Sep 16 exe, L0x168-L0x244) sends
//! n = 3 + Horde of Rats' 3r + Ratsunami's 4r + Ratpocalypse's 5r Plague_Doctor_Plague_of_Rats_obj
//! from the player (Alarm_0 puts them at y + 6), the j-th aimed at D + o_j with o cycling 0, +10,
//! +20, -20, -10 (L0x23a-L0x23d) and woken by alarm[0] 1 + 3j (L0x233), at 5 px a frame × (1 +
//! Plaguemausers' 15r %), 1 + Lab Grown Rats' 15r % big; no event turns their masks (image_angle 0).
//! projType 1 stops each where its centre meets the first enemy, ending it 3 frames later;
//! Ratsunami's projType 0 (L0x1c4) lets them pass.
//! Ratpocalypse (L0x1d6-L0x1d8, L0x20b-L0x233) sends 9 waves instead: wave w puts its n rats on a
//! 280 px circle round the cursor at D + 360j/n + 20w, each heading for the centre, woken 1 + 6w.
//! Rat Den (L0x1c7-L0x1c8, L0x1e7-L0x206) sends none: it puts Plague_Doctor_Plague_of_Rats_Den_obj
//! on the cursor for 180·(1 + 0.4r) frames, whose Alarm_1, first at 17 and then every 67 frames,
//! sends the n rats 10 px out toward the nearest enemy within 240 px, cycling the same offsets and
//! woken 1 + 3j, each with the cast's projType.
//! A rat ending rolls Plague Carriers' 8r % + Spreading Infestation's 10r % where it
//! dies (Destroy_0 L0x19-L0x56; Spreading Infestation, L0x1ca-L0x1d3, needs Plague Carriers): 5
//! Plague_Doctor_Plague_of_Rats_Carrier_obj 72° apart from its heading, thrown 16 px up at 2 px a
//! frame under 0.075 gravity and 3 px a frame, stopping where they land and shrinking 0.05 a frame
//! (Create_0, Step_0), and Spreading Infestation's r piercing rats at 0.4 its speed, the i-th
//! toward the (i + 1)-th nearest enemy, else 360i/r from its heading.
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_sim::{Fall, Placement, Spawn};
use std::iter::once;

const COUNTS: [&str; 3] = ["horde_of_rats", "ratsunami", "ratpocalypse"];
const LAB: &str = "lab_grown_rats";
const MAUSERS: &str = "plaguemausers";
const RATSUNAMI: &str = "ratsunami";
const RATPOCALYPSE: &str = "ratpocalypse";
const DEN: &str = "rat_den";
const CARRIERS: &str = "plague_carriers";
const INFESTATION: &str = "spreading_infestation";
const PERCENT: f32 = 0.01;
const RATS: u32 = 3;
const OFFSETS: [f32; 5] = [0., 10., 20., -20., -10.];
const STAGGER: u32 = 3;
const FULL_TURN: f32 = 360.;
const HALF_TURN: f32 = 180.;
const WAVES: u32 = 9;
const RING: f32 = 280.;
const WAVE_TURN: f32 = 20.;
const WAVE_EVERY: u32 = 6;
const DEN_OBJ: &str = "Plague_Doctor_Plague_of_Rats_Den_obj";
const DEN_LIFE: f32 = 180.;
/// Sub-talent 12's column 9 per rank: the den lasts 40 % longer, not the planner's 20 %.
const DEN_LONGER: f32 = 0.4;
const FIRST_SALVO: u32 = 17;
const SALVO_EVERY: u32 = 67;
const DEN_OUT: f32 = 10.;
/// The dummy straight below the den on the cursor.
const DOWN: f32 = -90.;
const CARRIER: &str = "Plague_Doctor_Plague_of_Rats_Carrier_obj";
const CARRIERS_MADE: u32 = 5;
const CARRIER_SPEED: f32 = 3.;
const THROW: Fall = Fall {
    height: 16.,
    height_step: 0.,
    z_speed: 2.,
    gravity: 0.075,
};
const SHRINK: f32 = 0.05;
const INFESTED_SPEED: f32 = 0.4;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [rat] = spawns else {
        return spawns.to_vec();
    };
    let rats = Rats::new(rat, tree);
    if tree.learned(DEN) {
        rats.den(tree)
    } else if tree.learned(RATPOCALYPSE) {
        rats.waves()
    } else {
        (0..rats.n).map(|j| rats.salvo(j)).collect()
    }
}

/// One cast's rats: how many, how fast and big, whether they pass through enemies, and the
/// carriers' odds and Spreading Infestation's rats when one dies on an enemy.
struct Rats<'a> {
    rat: &'a Spawn,
    n: u32,
    speed: f32,
    scale: f32,
    pierces: bool,
    burst: Option<(f32, u32)>,
}

impl<'a> Rats<'a> {
    fn new(rat: &'a Spawn, tree: &Tree) -> Self {
        let extra = COUNTS
            .map(|node| tree.own(node, "projectile_count"))
            .iter()
            .sum::<f32>();
        let infested = tree.proc(INFESTATION, "projectile_count");
        let burst = tree.proc(CARRIERS, "").map(|(chance, _)| {
            let (more, rats) = infested.unwrap_or_default();
            (chance + more, rats.round().max(0.) as u32)
        });
        Self {
            rat,
            n: RATS + extra.round().max(0.) as u32,
            speed: rat.speed * (1. + tree.own(MAUSERS, "projectile_speed_pct") * PERCENT),
            scale: 1. + tree.own(LAB, "projectile_size") * PERCENT,
            pierces: tree.learned(RATSUNAMI),
            burst,
        }
    }

    fn salvo(&self, j: u32) -> Spawn {
        let placed = |p: &Placement| Placement {
            frame: p.frame + STAGGER * j,
            ..*p
        };
        Spawn {
            layout: self.rat.layout.iter().map(placed).collect(),
            ..self.sent(offset(j))
        }
    }

    fn waves(&self) -> Vec<Spawn> {
        let ring = |(w, j): (u32, u32)| {
            let at = FULL_TURN / self.n as f32 * j as f32 + WAVE_TURN * w as f32;
            let (sin, cos) = at.to_radians().sin_cos();
            let offset = [RING * cos, -RING * sin];
            self.on_cursor(WAVE_EVERY * w, offset, at + HALF_TURN)
        };
        let all = (0..WAVES).flat_map(|w| (0..self.n).map(move |j| (w, j)));
        all.map(ring).collect()
    }

    fn den(&self, tree: &Tree) -> Vec<Spawn> {
        let longer = 1. + DEN_LONGER * tree.mods.rank(DEN) as f32;
        let life = (DEN_LIFE * longer).round() as u32;
        let den = Spawn {
            object: DEN_OBJ.into(),
            target: true,
            ability: true,
            layout: vec![Placement {
                frame: 0,
                offset: [0.; 2],
            }],
            life: Some(life),
            ..Spawn::default()
        };
        let salvos = (0..).map(|k| FIRST_SALVO + SALVO_EVERY * k);
        let salvos = salvos.take_while(|&at| at < life);
        let rats = salvos.flat_map(|at| (0..self.n).map(move |j| (at, j)));
        let sent = |(at, j)| self.on_cursor(at + STAGGER * j, [0., DEN_OUT], DOWN + offset(j));
        once(den).chain(rats.map(sent)).collect()
    }

    fn on_cursor(&self, frame: u32, offset: [f32; 2], heading: f32) -> Spawn {
        Spawn {
            target: true,
            layout: vec![Placement { frame, offset }],
            ..self.sent(heading)
        }
    }

    fn sent(&self, heading: f32) -> Spawn {
        Spawn {
            heading: Some(heading),
            speed: self.speed,
            scale: (self.scale > 1.).then_some([self.scale; 2]),
            hops: self.rat.hops.clone().filter(|_| !self.pierces),
            on_end: self.dying(heading),
            ..self.rat.clone()
        }
    }

    /// What a rat that stops on an enemy may leave where it dies.
    fn dying(&self, heading: f32) -> Vec<Spawn> {
        let Some((chance, infested)) = self.burst.filter(|_| !self.pierces) else {
            return Vec::new();
        };
        let turn = |i: u32, of: u32| heading + FULL_TURN / of as f32 * i as f32;
        let carriers = (0..CARRIERS_MADE).map(|i| self.carrier(turn(i, CARRIERS_MADE)));
        let rats = (0..infested).map(|i| self.infested(i, turn(i, infested)));
        vec![Spawn {
            object: CARRIER.into(),
            chance: Some(chance.min(1.)),
            ability: true,
            scale: Some([0.; 2]),
            life: Some(0),
            on_end: carriers.chain(rats).collect(),
            ..Spawn::default()
        }]
    }

    fn carrier(&self, heading: f32) -> Spawn {
        let hops = Hops {
            halts: true,
            linger: (self.scale / SHRINK).ceil() as u32,
            ..Hops::default()
        };
        Spawn {
            object: CARRIER.into(),
            heading: Some(heading),
            faces: Some(0.),
            speed: CARRIER_SPEED,
            fall: Some(THROW),
            hops: Some(Box::new(hops)),
            scale: Some([self.scale; 2]),
            ..Spawn::default()
        }
    }

    fn infested(&self, i: u32, heading: f32) -> Spawn {
        Spawn {
            aim: i == 0,
            heading: Some(heading),
            speed: self.speed * INFESTED_SPEED,
            scale: (self.scale > 1.).then_some([self.scale; 2]),
            layout: Vec::new(),
            hops: None,
            ..self.rat.clone()
        }
    }
}

fn offset(j: u32) -> f32 {
    OFFSETS[j as usize % OFFSETS.len()]
}

#[cfg(test)]
#[path = "plague_of_rats_parity_tests.rs"]
mod parity;
