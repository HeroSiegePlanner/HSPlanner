//! Blender's Attachment Malfunction (Sep 16 exe). ProjectileCollision21Butcher case 838
//! (0x14527b864) sends a blade that is home, on a hit that rolls irandom(99) < [838], toward a point
//! 260 px past it on the way from the player through it (L0xa8-L0xac). Butcher_Blender_obj Step_0
//! L0x29-L0x38 flies it there 8 px a Step and back to its place 15 px a Step, each leg ending within
//! 8 px; the built-in speed is the deltaSpeed of the Step before (Player_Damage_Parent_obj Begin
//! Step L4) and stays 15 once it is back, so from then on each Step's placing is moved 15 px along
//! its last way home.
use crate::skill_effects::Dice;
use serde::Deserialize;

/// The legs of an excursion and what starts one.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Attach {
    pub chance: f32,
    /// px past the object, on the way from the player through it, of the point it flies to.
    pub reach: f32,
    pub out: f32,
    pub back: f32,
    pub near: f32,
    /// Its place on the way back when it is not where its orbit puts it: this point, `radius` px
    /// round it along the turn (a Blenderang blade's host).
    #[serde(default)]
    pub home: Option<[f32; 3]>,
    /// For parity: which rolls come up, by their order (bit i: the i-th roll), the dice unused.
    #[serde(default)]
    pub plan: Option<u32>,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum Leg {
    #[default]
    Home,
    Out([f32; 2]),
    Back,
}

/// An object's excursions: where it is on one, its speed and way, and the rolls it made.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Attaching {
    leg: Leg,
    pace: f32,
    way: f32,
    rolls: u32,
}

fn toward(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

fn moved(at: [f32; 2], way: f32, px: f32) -> [f32; 2] {
    let (sin, cos) = way.to_radians().sin_cos();
    [at[0] + cos * px, at[1] - sin * px]
}

impl Attaching {
    /// Where its Step leaves it, from `pos`, its orbit putting it at `slot` turned `turn`: home,
    /// the slot moved by the speed it kept; away, a move of last Step's speed along this Step's way.
    pub(crate) fn place(
        &mut self,
        attach: Attach,
        pos: [f32; 2],
        slot: [f32; 2],
        turn: f32,
    ) -> [f32; 2] {
        let speed = self.pace;
        let target = match self.leg {
            Leg::Home => return moved(slot, self.way, speed),
            Leg::Out(target) => target,
            Leg::Back => match attach.home {
                Some([x, y, radius]) => moved([x, y], turn, radius),
                None => slot,
            },
        };
        self.way = toward(pos, target);
        let (gap, leg) = ((target[0] - pos[0]).hypot(target[1] - pos[1]), self.leg);
        self.pace = if matches!(leg, Leg::Out(_)) {
            attach.out
        } else {
            attach.back
        };
        if gap < attach.near {
            self.leg = if leg == Leg::Back {
                Leg::Home
            } else {
                Leg::Back
            };
        }
        moved(pos, self.way, speed)
    }

    /// After its hit check at `pos`: a hit while it is home rolls an excursion.
    pub(crate) fn react(&mut self, attach: Attach, pos: [f32; 2], hit: bool, dice: &mut Dice) {
        if !hit || self.leg != Leg::Home {
            return;
        }
        let comes = match attach.plan {
            Some(plan) => self.rolls < u32::BITS && plan & (1 << self.rolls) != 0,
            None => dice.roll(attach.chance),
        };
        self.rolls += 1;
        if comes {
            let past = moved(pos, toward([0.; 2], pos), attach.reach);
            self.leg = Leg::Out(past);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Attach, Attaching, Leg};
    use crate::skill_effects::Dice;

    const ATTACH: Attach = Attach {
        chance: 1.,
        reach: 260.,
        out: 8.,
        back: 15.,
        near: 8.,
        home: None,
        plan: None,
    };

    #[test]
    fn a_hit_sends_it_past_itself_away_from_the_player_and_it_keeps_its_last_speed_home() {
        let mut attaching = Attaching::default();
        let mut dice = Dice::of_use(0);
        // From 1 px right of 6 px under the player: 260 px on along that way.
        let start = [1., 6.];
        attaching.react(ATTACH, start, true, &mut dice);
        let Leg::Out(target) = attaching.leg else {
            panic!("not sent off");
        };
        assert!(((target[0] - start[0]).hypot(target[1] - start[1]) - 260.).abs() < 1e-3);
        assert!(target[1] > 250.);
        // The first Step moves at the speed of the Step before (none), then 8 px a Step.
        let first = attaching.place(ATTACH, start, start, 0.);
        assert_eq!(first, start);
        let second = attaching.place(ATTACH, first, start, 0.);
        assert!(((second[0] - first[0]).hypot(second[1] - first[1]) - 8.).abs() < 1e-3);
        // Out and back, then home 15 px off its place along its way back.
        let mut pos = second;
        for _ in 0..80 {
            pos = attaching.place(ATTACH, pos, start, 0.);
        }
        assert_eq!(attaching.leg, Leg::Home);
        let home = attaching.place(ATTACH, pos, start, 0.);
        assert!(((home[0] - start[0]).hypot(home[1] - start[1]) - 15.).abs() < 1e-3);
        assert!(home[1] < start[1], "{home:?}");
    }

    #[test]
    fn a_plan_decides_the_rolls_by_their_order_and_only_a_blade_at_home_rolls() {
        let plan = Attach {
            plan: Some(0b10),
            ..ATTACH
        };
        let mut attaching = Attaching::default();
        let mut dice = Dice::of_use(0);
        attaching.react(plan, [1., 6.], true, &mut dice);
        assert_eq!((attaching.leg, attaching.rolls), (Leg::Home, 1));
        attaching.react(plan, [1., 6.], false, &mut dice);
        assert_eq!(attaching.rolls, 1);
        attaching.react(plan, [1., 6.], true, &mut dice);
        assert!(matches!(attaching.leg, Leg::Out(_)));
        attaching.react(plan, [1., 6.], true, &mut dice);
        assert_eq!(attaching.rolls, 2);
    }
}
