use super::parity::{SKILL, made};
use super::{BOLT, SPEAR, turn};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

/// What the first hit of `swing` makes, by object.
fn made_by(swing: &Spawn) -> Vec<&str> {
    swing
        .procs
        .iter()
        .map(|p| p.spawn.object.as_str())
        .collect()
}

#[test]
fn every_third_use_throws_and_noxious_sequence_throws_on() {
    let throws = |ranks: &[(&str, u32)], n: u64| made(ranks, n)[0].procs.len();
    assert_eq!(
        (0..6).map(|n| throws(&[], n)).collect::<Vec<_>>(),
        [0, 0, 3, 0, 0, 3]
    );
    let sequence = [("noxious_sequence", 2)];
    let turn_of_five: Vec<usize> = (0..5).map(|n| throws(&sequence, n)).collect();
    assert_eq!(turn_of_five, [0, 0, 3, 3, 3]);
    assert_eq!(turn(&parity::mods(SKILL, &sequence)), 5);
    assert_eq!(made_by(&made(&[], 2)[0]), [BOLT; 3]);
    let spears = made(&[("spinning_speartips", 1)], 2);
    assert_eq!(made_by(&spears[0]), [BOLT, BOLT, BOLT, SPEAR, SPEAR]);
}

#[test]
fn the_preview_replays_whole_turns() {
    let casts = |ranks: &[(&str, u32)], uses| {
        crate::skill_mods::casts(SKILL, &parity::mods(SKILL, ranks), uses)
    };
    assert_eq!([casts(&[], 1), casts(&[], 8)], [6, 12]);
    assert_eq!(casts(&[("noxious_sequence", 2)], 8), 10);
}
