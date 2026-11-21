//! Pieces Butcher's skills share (Sep 16 exe): the chain hook, Butcher_Chain_Rip_obj, that Chain
//! Rip throws at each enemy it finds and Carcass Rip at the next one, as Chain Swing's Step_0
//! (0x14742eb14) throws it too; and the blood ripple Brutalizing Slash and Slicing Throw leave.
use super::jotunn::along;
use crate::skill_effects::{Breakout, Drift, Orbit, Pull};
use crate::skill_sim::{DUMMY_RADIUS, Spawn};

/// Butcher_Slicing_Throw_Blood_Ripple_obj (object 723; Create_0 0x147457c50): made on the enemy,
/// alarm[0] = 1 shows it, deadlyFrames 0.25 s, no tick; Other_7 ends it with Butcher_Slicing_
/// Throw_Blood_Ripple_spr's 16 frames at 60 fps. PC00Skills case 836 (Brutalizing Slash) and
/// ProjectileCollision21Butcher case 825 (Slicing Throw's Bloody Combustion) make it.
pub(super) const RIPPLE: &str = "Butcher_Slicing_Throw_Blood_Ripple_obj";
const RIPPLE_DEADLY: u32 = 15;
const RIPPLE_LIFE: u32 = 16;

/// Butcher_Chain_Rip_obj (object 708, a Player_Damage_Parent_obj child; Create_0 0x147415a80):
/// singleHit, alarm[1] = 1 and unseen until Alarm_1; it hits with Butcher_Hook_spr's manual box
/// and its Draw_0 (0x14741af70) draws Butcher_Chain_spr from its host out to it.
pub(super) const HOOK: &str = "Butcher_Chain_Rip_obj";
/// Alarm_1 L0x1b (0x1474166c0): hookSpeed += floor(lengthToTarget / 32), the distance from where
/// the hook is made to its enemy.
const SPEED_STEP: f64 = 32.;
/// Step_0 L0x3d (0x147417d70): it reels back in until 0.35 of lengthToTarget is left, drops the
/// enemy there (L0x3e-L0x45) and ends (L0x49).
const LEFT: f64 = 0.35;
/// Step_0 runs the parent's hit check first (L1), then places the hook `length` out (L0x22-L0x23)
/// and only then reels (L0x29): a check sees the reel of two Steps before, the host from the
/// second Step.
const LAG: u32 = 2;
const BACK: f32 = 180.;
/// Draw_Player_Buff_obj: an unseen carrier for the pull line.
pub(super) const UNSEEN: &str = "Draw_Player_Buff_obj";

/// Whether collision_circle_list(`centre`, `radius`, Enemy_Parent_obj) with prec false finds an
/// enemy at `enemy`: the circle against its 24 px box, as Chain Rip's search and Chain Swing's
/// landing (Step_0 L0x5b) test it.
pub(super) fn finds(centre: [f32; 2], radius: f32, enemy: [f32; 2]) -> bool {
    let r = DUMMY_RADIUS as f32;
    let near = |c: f32, e: f32| c.clamp(e - r, e + r - 1.) - c;
    near(centre[0], enemy[0]).hypot(near(centre[1], enemy[1])) <= radius
}

/// A hook's reel: `speed` px a Step out to an enemy `length` px from its host, and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reel {
    pub speed: f32,
    pub length: f32,
}

impl Reel {
    /// A hook thrown at `speed` from `made` px off its enemy, who stands `length` px from its host.
    pub(super) fn new(speed: f32, made: f32, length: f32) -> Self {
        let bonus = (f64::from(made) / SPEED_STEP).floor() as f32;
        Self {
            speed: speed + bonus,
            length,
        }
    }

    /// The Step that reaches the enemy (L0x29-L0x2e): the first whose reel is out to it.
    pub(super) fn caught(self) -> u32 {
        let (speed, length) = (f64::from(self.speed), f64::from(self.length));
        let (mut out, mut steps) = (0., 0);
        while steps == 0 || out < length {
            out += speed;
            steps += 1;
        }
        steps
    }

    /// The Step that drops the enemy and ends the hook (L0x31, L0x3d-L0x49).
    pub(super) fn dropped(self) -> u32 {
        let (speed, length) = (f64::from(self.speed), f64::from(self.length));
        let (mut out, mut steps) = (length, 0);
        while steps == 0 || out > LEFT * length {
            out -= speed;
            steps += 1;
        }
        self.caught() + steps
    }

    /// Where the hook drops its enemy, from `host` along `dir`.
    pub(super) fn drop_point(self, host: [f32; 2], dir: f32) -> [f32; 2] {
        along(host, dir, (LEFT * f64::from(self.length)) as f32)
    }
}

/// A hook made at its host `host` and thrown along `dir` on `reel`, `scale` big: at the host for
/// its first checks, then out `speed` px a Step to the enemy and back in, gone after the Step
/// that drops it.
pub(super) fn hook(host: [f32; 2], dir: f32, reel: Reel, scale: f32) -> Spawn {
    let speed = reel.speed;
    Spawn {
        object: HOOK.into(),
        orbit: Some(Orbit {
            radius: -(LAG as f32) * speed,
            spread: speed,
            widest: Some(reel.length),
            at: dir,
            from: LAG,
            breakout: Some(Breakout {
                at: reel.caught() + LAG + 1,
                speed,
            }),
            fly: BACK,
            drift: Some(Drift {
                from: host,
                step: [0.; 2],
            }),
            ..Orbit::CIRCLE
        }),
        life: Some(reel.dropped() + 1),
        scale: (scale != 1.).then_some([scale; 2]),
        ..Spawn::default()
    }
}

/// A blood ripple on the enemy, `scale` big, dealing `share` of the skill's hit once.
pub(super) fn blood_ripple(scale: f32, share: Option<f32>) -> Spawn {
    Spawn {
        object: RIPPLE.into(),
        at_enemy: true,
        scale: (scale != 1.).then_some([scale; 2]),
        deadly: Some(RIPPLE_DEADLY),
        life: Some(RIPPLE_LIFE),
        share,
        ..Spawn::default()
    }
}

/// The pull line while a hook drags its enemy in: from the Step after the catch to the drop,
/// toward where it drops it (Step_0 L0x34-L0x39, L0x3e-L0x45).
pub(super) fn drag(host: [f32; 2], dir: f32, reel: Reel) -> Spawn {
    let caught = reel.caught();
    Spawn {
        object: UNSEEN.into(),
        frame: caught + 1,
        ability: true,
        scale: Some([0.; 2]),
        life: Some(0),
        pull: Some(Pull {
            frames: reel.dropped() - caught,
            beyond: 0.,
            at: Some(reel.drop_point(host, dir)),
        }),
        ..Spawn::default()
    }
}
