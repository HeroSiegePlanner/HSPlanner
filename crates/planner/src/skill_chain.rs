//! The chain an object leaves on the enemy whose touch ends it, as Orb of Frost's icicles leave a
//! Jotunn_Chain_Icicle_obj (OrbOfFrostIcicleChaining, Sep 16 exe). It is a traveling
//! Chain_Lightning_Parent_obj (Create_0 L8 projTravel): Alarm_0 L0x38-L0x4f lists
//! instance_nth_nearest(…, 2 + listed) from its first target until the list holds max_bounces,
//! which on a lone dummy is the dummy every time; StepChainLightningTravelingNew L0x13c-L0x143
//! takes the next one each Step once it is on its target, setting singleHitListClear, so it hits
//! the dummy every 3 frames (the collision cooldown) until the list runs out (L0x156-L0x158:
//! invisible, alarm[10] = 3).
use crate::hitbox::SkillHitbox;
use crate::skill_sim::{Instance, Spawn, child};
use serde::Deserialize;

/// Chaining script L0x28: spd 16 × roomSpd; parent Step_0 L0xf-L0x12 moves it that far a frame
/// toward its target and lands it there once within it.
const STEP: f32 = 16.;
/// Alarm_0 runs at age 1 and that age's Step takes the first target.
const FIRST_JUMP: u32 = 1;
/// Out of targets, alarm[10] = 3: Alarm_10 ends it 3 frames on.
const TAIL: u32 = 3;
/// A circling object tests place_meeting after its Step places it, a frame before the hit check
/// that sees that place: its chain is made a frame earlier than the sim sees the touch.
const MADE_CIRCLING: u32 = 2;
const MADE_FLYING: u32 = 1;

/// What an object leaves on the enemy whose touch ends it: `spawn` on the enemy, jumping
/// `bounces` times (max_bounces).
#[derive(Deserialize, Clone)]
pub(crate) struct Chain {
    pub bounces: u32,
    pub spawn: Spawn,
    /// Made where its carrier snapped onto the enemy, as Gunner Drone's bullet does, so it
    /// starts on the dummy.
    #[serde(default)]
    pub snaps: bool,
    /// Its carrier hits while it circles: its collision event makes the chain, where Orb of
    /// Frost's icicle tests the touch in Step_0 before any hit check sees it.
    #[serde(default)]
    pub carrier_hits: bool,
}

/// Frames from its making to its end of a chain made `from` px from the dummy: its jumps, the
/// frames it travels before landing on the dummy and alarm[10]'s.
pub(crate) fn chain_end(bounces: u32, from: f32) -> u32 {
    let travel = ((from - STEP).max(0.) / STEP).ceil() as u32;
    bounces + FIRST_JUMP + travel + TAIL
}

impl Instance<'_> {
    /// Whether its hit check is off: an ability's, or a chaining object's while it circles, as
    /// Orb of Frost's icicle Step_0 tests place_meeting right after OrbOfFrostIcicleOrbit places
    /// it (L0x20-L0x2a), so a touch ends it before the next Step's hit check sees it.
    pub(crate) fn harmless(&self) -> bool {
        let touch_ends = (self.spawn.chain.as_deref()).is_some_and(|chain| !chain.carrier_hits);
        self.spawn.ability || (touch_ends && self.circling(self.age))
    }

    fn circling(&self, age: u32) -> bool {
        self.spawn.orbit.is_some_and(|orbit| !orbit.broken(age))
    }
}

/// The chain `instance` leaves when its touch ended it: on the dummy, as old as the game's
/// is when the sim first steps it, ending its jumps and alarm[10] later.
pub(crate) fn chained<'a>(
    hitbox: &'static SkillHitbox,
    instance: &Instance<'a>,
    ended: Option<bool>,
    dummy: [f32; 2],
) -> Option<Instance<'a>> {
    let chain = instance
        .spawn
        .chain
        .as_deref()
        .filter(|_| ended == Some(true))?;
    let mut made = child(&chain.spawn, hitbox, instance, dummy, true)?;
    let circling = !chain.carrier_hits && instance.circling(instance.age.saturating_sub(1));
    made.age = if circling { MADE_CIRCLING } else { MADE_FLYING };
    let from = match chain.snaps {
        true => 0.,
        false => (instance.pos[0] - dummy[0]).hypot(instance.pos[1] - dummy[1]),
    };
    made.end = chain_end(chain.bounces, from);
    Some(made)
}

#[cfg(test)]
mod tests {
    use super::{Chain, chain_end};
    use crate::skill_effects::Orbit;
    use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};

    const ICICLE: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";
    const CHAIN: &str = "Jotunn_Chain_Icicle_obj";

    fn play(spawn: Spawn) -> Timeline {
        let fx = SkillFx {
            dummy: 160.,
            fan: 0.,
            skew: 0.,
            random: false,
            spawn: Vec::new(),
        };
        let hitbox = crate::hitbox::skill("orb_of_frost").expect("orb of frost hitboxes");
        replay_use(&fx, hitbox, &[spawn], 1, 0)
    }

    /// An icicle that leaves a chain of `bounces` jumps when its touch ends it.
    fn chaining(bounces: u32, spawn: Spawn) -> Spawn {
        let chain = Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: 1.,
            ..Spawn::default()
        };
        Spawn {
            object: ICICLE.into(),
            life: Some(60),
            ends_on_contact: true,
            chain: Some(Box::new(Chain {
                bounces,
                spawn: chain,
                snaps: false,
                carrier_hits: false,
            })),
            ..spawn
        }
    }

    /// The frames a chain object is drawn in.
    fn chain_frames(timeline: &Timeline) -> Vec<usize> {
        let frames = timeline.frames.iter().enumerate();
        let drawn = frames.filter(|(_, shapes)| shapes.iter().any(|s| s.object.name == CHAIN));
        drawn.map(|(frame, _)| frame).collect()
    }

    #[test]
    fn a_chain_ends_its_jumps_its_travel_and_alarm_10_after_its_making() {
        assert_eq!(chain_end(5, 10.), 9);
        assert_eq!(chain_end(5, 30.), 10);
        assert_eq!(chain_end(9, 40.), 15);
    }

    #[test]
    fn a_flying_icicle_hits_once_then_its_chain_hits_every_3_frames_until_its_jumps_run_out() {
        let flying = chaining(
            5,
            Spawn {
                offset: 100.,
                speed: 9.,
                ..Spawn::default()
            },
        );
        let timeline = play(flying);
        // It reaches the dummy at age 4 (x 136, its box 20 px ahead) and hits; its chain, made
        // that frame 24 px out (a frame of travel), hits at its ages 2, 5 and 8 and ends at 10.
        assert_eq!(timeline.hits, [4, 6, 9, 12]);
        assert_eq!(chain_frames(&timeline).first(), Some(&5));
    }

    #[test]
    fn a_circling_icicle_ends_on_its_touch_without_a_hit_and_leaves_its_chain() {
        let orbit = Orbit {
            radius: 140.,
            speed: 2.,
            at: -20.,
            ..Orbit::CIRCLE
        };
        let circling = chaining(
            5,
            Spawn {
                orbit: Some(orbit),
                ..Spawn::default()
            },
        );
        let timeline = play(circling);
        let icicles = timeline
            .frames
            .iter()
            .flatten()
            .filter(|s| s.object.name == ICICLE);
        let last = icicles.map(|s| s.age).max().expect("an icicle");
        // Its circle meets the dummy at age 5, which ends it unhit; the chain the game made a
        // frame earlier is 2 frames old when the sim first steps it, at frame 6.
        assert_eq!(last, 6);
        assert_eq!(timeline.hits, [6, 9, 12]);
    }
}
