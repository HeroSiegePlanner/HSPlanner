use super::cast;
use super::parity::{
    BIGGER, BLOOD, CIRCULAR, COMEBACK, DUMMY, GIGA, SKILL, WOODSHOP, made_with, played, with_mods,
};
use crate::skill_mods::parity_tests as parity;

/// The trap's hits on the dummy 160 px out: falling onto it, landing, then a tick every 24 Steps,
/// three Steps later past each hop.
const BASE_HITS: [u32; 10] = [23, 29, 53, 77, 104, 128, 152, 179, 203, 227];

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

#[test]
fn the_base_trap_hits_as_it_lands_and_on_each_tick() {
    assert_eq!(played(&[], 0).hits, BASE_HITS);
}

#[test]
fn the_trap_lands_on_the_dummy_grows_once_grounded_and_shrinks_out() {
    let timeline = played(&[], 0);
    let at = |age: usize| &timeline.frames[age - 1][0];
    let landing = [at(29), at(30)].map(|s| (s.pos[0], s.height));
    assert!(
        near(landing[0].0, 154.26) && near(landing[0].1, 0.25),
        "{landing:?}"
    );
    assert!(
        near(landing[1].0, 160.2) && near(landing[1].1, 5.),
        "{landing:?}"
    );
    let grown = [30, 41, 42, 43].map(|age| at(age).scale[0]);
    let expected = [0.575, 0.65, 0.725, 0.8];
    assert!(
        grown.iter().zip(expected).all(|(&a, b)| near(a, b)),
        "{grown:?}"
    );
    assert!(near(at(244).scale[0], 0.725) && near(at(244).fade, 0.1));
    assert_eq!(timeline.frames.len(), 253);
}

#[test]
fn larger_traps_last_one_more_tick() {
    for node in [BIGGER, GIGA] {
        let hits = played(&[(node, 1)], 0).hits;
        assert_eq!((hits.len(), hits.last()), (11, Some(&254)), "{node}");
    }
}

#[test]
fn a_comeback_trap_heads_back_after_its_shorter_timer() {
    assert_eq!(played(&[(COMEBACK, 1)], 0).hits, BASE_HITS[..6]);
    let hits = played(&[(COMEBACK, 1), (GIGA, 1)], 0).hits;
    assert_eq!((hits.len(), hits.last()), (16, Some(&377)));
}

#[test]
fn woodshop_and_items_add_traps_to_the_fan() {
    assert_eq!(played(&[(WOODSHOP, 1)], 0).hits.len(), 30);
    assert_eq!(played(&[], 1).hits.len(), 20);
    assert_eq!(played(&[(GIGA, 1)], 1).hits.len(), 22);
}

#[test]
fn circular_cutting_trades_the_trap_for_blades_round_the_player() {
    let made = made_with(&[(CIRCULAR, 1)], 2);
    let orbit = made[0].orbit.expect("blades circle the player");
    assert_eq!((made.len(), orbit.count, orbit.from), (1, 5, 2));
    assert_eq!(played(&[(CIRCULAR, 1)], 0).hits, [87, 172]);
}

#[test]
fn blood_hungry_blades_swell_only_the_previewed_trap() {
    let mods = parity::mods(SKILL, &[(BLOOD, 1)]);
    let preview = with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], false));
    assert!(preview[0].swell.is_some());
    assert!(made_with(&[(BLOOD, 1)], 0)[0].swell.is_none());
}
