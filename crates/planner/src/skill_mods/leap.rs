//! skillsLeap's jump (playerJumpGravity): the player starts `takeoff` px up and rises
//! sqrt(2 g rise) px a frame under gravity g, landing once its height is 0 or less. The preview's
//! player cannot move: an unseen mover jumps for it.
use crate::skill_effects::{Drift, Orbit};
use crate::skill_sim::{Fall, Placement, Spawn};

const MAX_FLIGHT: u32 = 600;
/// The mover, drawn as the leaping player.
pub(super) const PLAYER: &str = "Player_obj";

#[derive(Clone, Copy)]
pub(super) struct Jump {
    /// playerEffect[146]: the height it starts at.
    pub takeoff: f64,
    /// 64 + playerEffect[144].
    pub rise: f64,
    /// The jump gravity pSt[42] (0.35) + playerEffect[155].
    pub gravity: f64,
}

impl Jump {
    fn rise_speed(self) -> f64 {
        (2. * self.gravity * self.rise).sqrt()
    }

    /// The player's height `frame` frames into the jump.
    pub(super) fn height(self, frame: u32) -> f64 {
        let n = f64::from(frame);
        self.takeoff + n * self.rise_speed() - self.gravity * n * (n + 1.) / 2.
    }

    /// The frame of the jump the player lands on; skillsLeap lands it the frame after.
    pub(super) fn landing(self) -> u32 {
        (1..MAX_FLIGHT)
            .find(|&frame| self.height(frame) <= 0.)
            .unwrap_or(MAX_FLIGHT)
    }

    /// The player in the air from `frame`, a straight line from `from` to `to` under the jump's
    /// arc, gone as it lands.
    pub(super) fn mover(self, frame: u32, from: [f32; 2], to: [f32; 2]) -> Spawn {
        let frames = self.landing() as f32;
        let step = [(to[0] - from[0]) / frames, (to[1] - from[1]) / frames];
        let first = [from[0] + step[0], from[1] + step[1]];
        Spawn {
            object: PLAYER.into(),
            ability: true,
            layout: vec![Placement {
                frame,
                offset: first,
            }],
            orbit: Some(Orbit {
                drift: Some(Drift { from: first, step }),
                ..Orbit::CIRCLE
            }),
            fall: Some(Fall {
                height: self.height(1) as f32,
                z_speed: (self.rise_speed() - self.gravity) as f32,
                gravity: self.gravity as f32,
                ..Fall::default()
            }),
            ..Spawn::default()
        }
    }
}
