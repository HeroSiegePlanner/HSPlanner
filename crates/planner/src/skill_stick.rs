//! Body and Soul's stuck blades (Sep 16 exe, Samurai_Blade_Barrier_obj Step_0). After its hit
//! check (event_inherited, L0x21), a blade whose bodyTimer ran out acts (L0x23-L0x5d): home, it
//! seeks the nearest enemy whose box is under 128 px from its own (L0x31-L0x35); out, it heads for
//! it at deltaSpeed, its orbit speed in px, and within 8 px of its centre sticks to it (L0x3c-L0x43)
//! for 2 s, set on it every Step with its hit list forgotten every tick_frequency 0.33 s
//! (L0x4b-L0x51); then it heads for the player until its box is under 8 px from the player's and
//! waits 3 s (L0x28-L0x2e). bodyTimer starts at 0.5 s (Create) and counts down every Step (L0x61).
//! A blade away when its Step starts skips its Orbit_Parent_obj Step (skipStep, L0x1b-L0x1e): its
//! turn stands still. Its built-in speed is the deltaSpeed of the Step before (Player_Damage_
//! Parent_obj Begin Step L4), so each move is last Step's speed along this Step's way. The leash
//! that lets go of an enemy over 320 px from the player (L0x46-L0x49) never holds the dummy.
use crate::skill_homing::{box_gap, point_direction};
use serde::Deserialize;

/// The player's box: its 24 px mask, the origin 6 px under its top.
const PLAYER_BOX: [f32; 2] = [0., 6.];

#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Stick {
    /// Frames before its first seek and after each return.
    pub first: f32,
    pub rest: f32,
    /// px between its box and the enemy's under which it seeks the enemy.
    pub seek: f32,
    /// px from the enemy's centre, and between its box and the player's, that end its legs.
    pub near: f32,
    /// Frames it stays stuck, and between its hit-list clears meanwhile.
    pub stays: f32,
    pub tick: f32,
    /// px a Step out and back.
    pub speed: f32,
    /// Half its box.
    pub half: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Phase {
    #[default]
    Home,
    Out,
    Stuck,
    Back,
}

/// Where a blade is in its round, its bodyTimer and bodyStickTimer, the place it is set on, and
/// its way, deltaSpeed and built-in speed.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Sticking {
    phase: Phase,
    timer: f32,
    left: f32,
    at: Option<[f32; 2]>,
    way: f32,
    delta: f32,
    pace: f32,
}

fn moved(at: [f32; 2], way: f32, px: f32) -> [f32; 2] {
    let (sin, cos) = way.to_radians().sin_cos();
    [at[0] + cos * px, at[1] - sin * px]
}

impl Sticking {
    pub(crate) fn of(stick: Option<Stick>) -> Self {
        let timer = stick.map_or(0., |stick| stick.first);
        Self {
            timer,
            ..Self::default()
        }
    }

    /// Away when its Step starts: its orbit stands still.
    pub(crate) fn away(&self) -> bool {
        self.phase != Phase::Home
    }

    /// Its hit-list clears while stuck.
    pub(crate) fn tick(&self, stick: Stick) -> Option<f32> {
        (self.phase == Phase::Stuck).then_some(stick.tick)
    }

    /// Where last Step's move leaves it from `pos`, or from the enemy it is set on; then this
    /// Step's built-in speed takes over.
    pub(crate) fn moved(&mut self, pos: [f32; 2]) -> [f32; 2] {
        let to = moved(self.at.take().unwrap_or(pos), self.way, self.pace);
        self.pace = self.delta;
        to
    }

    /// After its hit check at `pos`: what it does about `enemy` once its timer has run out.
    pub(crate) fn act(&mut self, stick: Stick, pos: [f32; 2], enemy: [f32; 2]) {
        if self.timer <= 0. {
            self.phase = match self.phase {
                Phase::Home if box_gap(pos, enemy, stick.half) < stick.seek => Phase::Out,
                Phase::Home => Phase::Home,
                Phase::Out => self.head(stick, pos, enemy),
                Phase::Stuck => self.stay(stick, enemy),
                Phase::Back => self.home(stick, pos),
            };
        }
        self.timer -= 1.;
    }

    fn head(&mut self, stick: Stick, pos: [f32; 2], enemy: [f32; 2]) -> Phase {
        (self.delta, self.way) = (stick.speed, point_direction(pos, enemy));
        if (enemy[0] - pos[0]).hypot(enemy[1] - pos[1]) >= stick.near {
            return Phase::Out;
        }
        (self.delta, self.left) = (0., stick.stays);
        Phase::Stuck
    }

    fn stay(&mut self, stick: Stick, enemy: [f32; 2]) -> Phase {
        self.at = Some(enemy);
        self.left -= 1.;
        if self.left > 0. {
            return Phase::Stuck;
        }
        self.delta = stick.speed;
        Phase::Back
    }

    fn home(&mut self, stick: Stick, pos: [f32; 2]) -> Phase {
        (self.delta, self.way) = (stick.speed, point_direction(pos, [0., 0.]));
        if box_gap(pos, PLAYER_BOX, stick.half) >= stick.near {
            return Phase::Back;
        }
        (self.delta, self.timer) = (0., stick.rest);
        Phase::Home
    }
}

#[cfg(test)]
mod tests {
    use super::{Phase, Stick, Sticking};

    const STICK: Stick = Stick {
        first: 30.,
        rest: 180.,
        seek: 128.,
        near: 8.,
        stays: 120.,
        tick: 19.8,
        speed: 7.,
        half: 29.,
    };
    const DUMMY: [f32; 2] = [84., 0.];
    const SLOT: [f32; 2] = [64., 0.];

    /// The phase of each Step from the first, of a blade whose orbit keeps it 64 px right of the player.
    fn round(steps: usize) -> Vec<Phase> {
        let mut sticking = Sticking::of(Some(STICK));
        let mut pos = SLOT;
        let mut phases = Vec::new();
        for step in 0..steps {
            if step > 0 {
                pos = sticking.moved(pos);
                if !sticking.away() {
                    pos = SLOT;
                }
            }
            phases.push(sticking.phase);
            sticking.act(STICK, pos, DUMMY);
        }
        phases
    }

    #[test]
    fn a_blade_seeks_after_half_a_second_sticks_two_seconds_and_waits_three_after_its_return() {
        let phases = round(600);
        let from =
            |start: usize, phase| start + phases[start..].iter().position(|p| *p == phase).unwrap();
        let out = from(0, Phase::Out);
        assert_eq!(out, 31);
        let stuck = from(out, Phase::Stuck);
        let back = from(stuck, Phase::Back);
        assert_eq!(back - stuck, 120);
        let home = from(back, Phase::Home);
        assert_eq!(from(home, Phase::Out) - home, 180);
    }
}
