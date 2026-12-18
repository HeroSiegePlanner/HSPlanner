use super::parity::made;
use super::{COLOSSUS_LOOK, CROWD, FIGHTER, ZONE};
use crate::skill_sim::Spawn;

const HITBOX: &str = "Hitbox_Summon_obj";

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

fn of<'a>(made: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    made.iter().filter(|s| s.object == object).collect()
}

/// The pit's scale and each crowd ring's radius and size.
fn pit(ranks: &[(&str, u32)]) -> (f32, Vec<(f32, u32)>) {
    let made = made(ranks);
    let zone = of(&made, ZONE)[0].scale.expect("scaled")[0];
    let rings = of(&made, CROWD).into_iter().map(|ring| {
        let orbit = ring.orbit.expect("orbit");
        (orbit.radius, orbit.count)
    });
    (zone, rings.collect())
}

#[test]
fn the_pit_rings_three_crowds_of_three_round_the_player() {
    let (zone, rings) = pit(&[]);
    assert!(near(zone, 10.), "{zone}");
    let expected = [133.33, 186.67, 240.];
    for ((radius, count), want) in rings.iter().zip(expected) {
        assert!(near(*radius, want) && *count == 3, "{rings:?}");
    }
    let made = made(&[]);
    assert_eq!(of(&made, FIGHTER).len(), 1);
    assert_eq!(of(&made, HITBOX).len(), 1);
}

#[test]
fn pit_crowd_adds_two_to_each_ring() {
    let (_, rings) = pit(&[("pit_crowd", 2)]);
    assert!(rings.iter().all(|&(_, count)| count == 7), "{rings:?}");
}

#[test]
fn the_area_nodes_resize_the_pit_and_its_rings() {
    let (zone, rings) = pit(&[("make_it_bigger", 2)]);
    assert!(
        near(zone, 13.) && near(rings[0].0, 80. + 244. / 3.),
        "{zone} {rings:?}"
    );
    let (zone, rings) = pit(&[("brutal_intimacy", 2)]);
    assert!(near(zone, 7.) && near(rings[2].0, 156.), "{zone} {rings:?}");
}

#[test]
fn total_anarchy_drops_the_pit_and_keeps_the_fighter() {
    let made = made(&[("total_anarchy", 1)]);
    assert!(of(&made, ZONE).is_empty() && of(&made, CROWD).is_empty());
    assert_eq!(of(&made, FIGHTER).len(), 1);
    assert_eq!(of(&made, HITBOX).len(), 1);
}

#[test]
fn the_colossus_punches_in_the_fighters_place() {
    let made = made(&[("pitfighting_colossus", 1)]);
    assert!(of(&made, FIGHTER).is_empty());
    assert_eq!(of(&made, COLOSSUS_LOOK).len(), 1);
}
