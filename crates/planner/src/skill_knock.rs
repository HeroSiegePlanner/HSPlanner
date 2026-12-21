//! The dummy thrown up by hits (Sep 16 exe). ProjectileCollision00Skills' projEffect[139] block
//! (L0x689-L0x69d) writes buff 47 = [139] % of the hit on an enemy no higher than 16 and, for a
//! hit without [110], throws it up itself (jump 8, zSpeed 8, gravityPower 0.35). Then
//! ProjectileCrowdControlCollision (L0x4e-L0x51) throws it with [110]: zSpeed = [110] / 10 and
//! jump = max([110] - jump, 0), again only at most 16 high. Attack_Dummy's Step_0 runs
//! enemyGravity while jump > 0, before the hits of its frame; landing with buff 47 sets the buff
//! off as an explosion and removes it.
use serde::Deserialize;

use crate::skill_effects::Damage;

/// Enemy_Parent_obj's Create gravityPower.
const GRAVITY: f32 = 0.225;
/// The [139] block's own throw: jump, zSpeed and gravityPower.
const THROWN: [f32; 3] = [8., 8., 0.35];
const LOW: f32 = 16.;
const LIFT_SPEED: f32 = 0.1;
/// Buff 47 lasts 5 s.
const BUFF_FRAMES: u32 = 300;
/// Frames from the landing to its explosion's hit.
const BLAST_DELAY: u32 = 4;

/// What a hit does to the dummy's height.
#[derive(Deserialize, Default, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Knock {
    /// projEffect[110].
    pub lift: f32,
    /// projEffect[139] / 100: buff 47's share of the hit.
    pub landing: f32,
}

/// The dummy's height, the frame it was stepped to and buff 47 with the frame it runs out.
#[derive(Default)]
pub(crate) struct Air {
    height: f32,
    speed: f32,
    gravity: Option<f32>,
    frame: u32,
    buff: Option<(f32, u32)>,
}

impl Air {
    /// One hit of `share` in `frame`, after the dummy's step of that frame.
    pub(crate) fn hit(&mut self, frame: u32, knock: Knock, share: f32, damage: &mut Vec<Damage>) {
        self.step_to(frame, damage);
        if knock.landing > 0. && self.height <= LOW {
            let held = self.buff.filter(|&(_, until)| frame < until);
            let share = held.map_or(0., |(held, _)| held).max(share * knock.landing);
            self.buff = Some((share, frame + BUFF_FRAMES));
            if knock.lift <= 0. {
                let [height, speed, gravity] = THROWN;
                (self.height, self.speed, self.gravity) = (height, speed, Some(gravity));
            }
        }
        if knock.lift > 0. && self.height <= LOW {
            self.speed = knock.lift * LIFT_SPEED;
            self.height = (knock.lift - self.height).max(0.);
        }
    }

    /// Steps the dummy still holding buff 47 until it runs out, so a late landing counts.
    pub(crate) fn settle(&mut self, damage: &mut Vec<Damage>) {
        if let Some((_, until)) = self.buff {
            self.step_to(until, damage);
        }
    }

    fn step_to(&mut self, frame: u32, damage: &mut Vec<Damage>) {
        while self.frame < frame && self.height > 0. {
            self.frame += 1;
            self.speed -= self.gravity.unwrap_or(GRAVITY);
            self.height = (self.height + self.speed).max(0.);
            let landed = self.height <= 0.;
            if let Some((share, until)) = self.buff.take_if(|_| landed)
                && self.frame < until
            {
                damage.push(Damage {
                    frame: self.frame + BLAST_DELAY,
                    share,
                    frost: false,
                });
            }
        }
        self.frame = self.frame.max(frame);
    }
}

#[cfg(test)]
mod tests {
    use super::{Air, Knock};

    fn landings(hits: &[(u32, f32, f32)]) -> Vec<(u32, f32)> {
        let (mut air, mut damage) = (Air::default(), Vec::new());
        for &(frame, lift, landing) in hits {
            air.hit(frame, Knock { lift, landing }, 1., &mut damage);
        }
        air.settle(&mut damage);
        damage.iter().map(|d| (d.frame, d.share)).collect()
    }

    #[test]
    fn a_lift_lands_after_its_flight_and_sets_off_the_buff() {
        assert_eq!(landings(&[(10, 20., 0.5)]), [(10 + 25 + 4, 0.5)]);
        assert_eq!(landings(&[(10, 60., 1.75)]), [(10 + 62 + 4, 1.75)]);
        assert_eq!(landings(&[(10, 0., 0.3)]), [(10 + 46 + 4, 0.3)]);
        assert!(landings(&[(10, 20., 0.)]).is_empty());
    }

    #[test]
    fn a_hit_high_up_neither_throws_nor_buffs_but_one_low_or_at_the_landing_does() {
        assert_eq!(landings(&[(10, 20., 0.5), (15, 20., 2.)]), [(39, 0.5)]);
        let low = landings(&[(10, 20., 0.5), (31, 20., 2.)]);
        assert!(low.len() == 1 && low[0].0 > 39 && low[0].1 == 2.);
        let again = landings(&[(10, 20., 0.5), (35, 20., 0.5)]);
        assert_eq!(again, [(39, 0.5), (64, 0.5)]);
    }
}
