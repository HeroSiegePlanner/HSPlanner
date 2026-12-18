use super::parity::{
    ARC, BURST, CLASS, ERUPT, QUIVER, RAMPAGE, SKILL, TOUCH, WOUND, expected, made, made_with,
};
use super::{ARC_RING, CASTS, ERUPTION, STACKS, WOUND_OBJ, stacks_before};
use crate::skill_mods::spearnage::SPEAR;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn headings(spawns: &[Spawn]) -> Vec<f32> {
    let heading = |spawn: &Spawn| spawn.orbit.expect("orbit").at;
    spawns.iter().map(heading).collect()
}

/// What a hit of `spawn` can make, by object.
fn made_by(spawn: &Spawn) -> Vec<&str> {
    let made = spawn.procs.iter().map(|p| p.spawn.object.as_str());
    made.collect()
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("caustic").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life, data.active_from),
            (&made.object, made.frame, made.life, made.active_from)
        );
        assert_eq!(data.ends_on_contact, made.ends_on_contact);
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
    }
}

#[test]
fn the_arrows_fan_5_degrees_apart_and_4_with_caustic_rampage() {
    assert_eq!(headings(&made(&[])), [0., -5., 0.]);
    assert_eq!(headings(&made(&[(QUIVER, 1)])), [0., -7.5, -2.5, 2.5]);
    assert_eq!(headings(&made(&[(RAMPAGE, 1)])), [0., -6., -2., 2.]);
    assert_eq!(headings(&made_with(&[], 1, 0, false)).len(), 4);
}

#[test]
fn five_degree_arrows_hit_and_wider_ones_miss() {
    let quiver: Vec<f32> = (1..=4).map(|r| expected(&[(QUIVER, r)])).collect();
    assert_eq!(quiver, [3., 4., 3., 4.]);
    let rampage: Vec<f32> = (1..=4).map(|r| expected(&[(RAMPAGE, r)])).collect();
    assert_eq!(rampage, [3., 4., 3., 4.]);
}

#[test]
fn a_wound_ticks_ten_times_on_the_enemy() {
    let mut arrow = made_with(&[(WOUND, 1)], 0, 0, true);
    arrow.truncate(1);
    let wound = &arrow[0].procs[0];
    assert!(wound.once && wound.spawn.at_enemy && wound.spawn.object == WOUND_OBJ);
    assert!(near(wound.spawn.share.expect("share"), 0.03 * 0.15));
    assert_eq!(parity::play(SKILL, &arrow, 1).hits.len(), 1 + 10);
}

#[test]
fn erupting_spearheads_arm_every_arrow_of_a_use_or_none() {
    let blast = |arrow: &Spawn| {
        arrow
            .procs
            .iter()
            .find(|p| p.spawn.object == ERUPTION)
            .cloned()
    };
    for arrow in &made_with(&[(ERUPT, 1)], 0, 0, true) {
        let proc = blast(arrow).expect("an eruption");
        assert!(proc.once && near(proc.spawn.share.expect("share"), 0.03 * 0.15));
    }
    let rolled = made(&[(ERUPT, 8)]);
    let armed = rolled.iter().filter(|arrow| blast(arrow).is_some()).count();
    assert!(
        armed == 0 || armed == rolled.len(),
        "{armed} of {}",
        rolled.len()
    );
}

#[test]
fn a_wound_holds_the_explosion_the_arrow_has_not_spent_yet() {
    let arrow = &made_with(&[(WOUND, 1), (ERUPT, 1)], 0, 0, true)[0];
    assert_eq!(made_by(arrow), [WOUND_OBJ, ERUPTION]);
    assert_eq!(made_by(&arrow.procs[0].spawn), [ERUPTION]);
    assert!(made_by(&arrow.procs[1].spawn).is_empty());
}

#[test]
fn caustic_arc_rings_the_enemy_with_spears_of_which_one_lands() {
    let arrow = &made_with(&[(ARC, 2)], 0, 0, true)[0];
    let ring = arrow.procs.iter().find(|p| p.spawn.object == ARC_RING);
    let ring = &ring.expect("a ring").spawn;
    assert_eq!(ring.on_end.len(), 4);
    assert!(ring.on_end.iter().all(|spear| spear.object == SPEAR));
    let landing: Vec<bool> = ring.on_end.iter().map(|spear| !spear.ability).collect();
    assert_eq!(landing, [true, false, false, false]);
    assert!(near(expected(&[(ARC, 2)]), 3. + 3. * 0.16));
}

#[test]
fn venom_stacks_carry_from_cast_to_cast_in_cycles_of_eleven() {
    let before = |ranks: &[(&str, u32)], cast: u64| {
        let mods = parity::mods(SKILL, ranks);
        let nodes = parity::nodes(CLASS, SKILL);
        stacks_before(&Tree {
            nodes,
            mods: &mods,
            cast,
        })
    };
    let both = [(TOUCH, 1), (BURST, 1)];
    let found: Vec<u32> = (0..5).map(|cast| before(&both, cast)).collect();
    assert_eq!(found, [0, 3, 6, 9, 3 * 4 % (STACKS + 1)]);
    assert_eq!(before(&[(TOUCH, 1)], 3), 0);
    let mut turn: Vec<u32> = (0..CASTS).map(|cast| before(&both, cast)).collect();
    turn.sort_unstable();
    assert_eq!(turn, (0..=STACKS).collect::<Vec<_>>());
}
