use super::parity::made;
use super::{HEADBANG, HEADBANG_VISUAL, STRAND, TORNADO, WHIP_VISUAL};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};

fn objects(ranks: &[(&str, u32)], cast: u64) -> Vec<String> {
    made(ranks, cast).into_iter().map(|s| s.object).collect()
}

#[test]
fn every_third_attack_headbangs_and_hair_whipper_headbangs_every_attack() {
    let whip = [WHIP_VISUAL, "Projectile_Player_obj"];
    let headbang = [HEADBANG_VISUAL, HEADBANG];
    assert_eq!(objects(&[], 0), whip);
    assert_eq!(objects(&[], 1), whip);
    assert_eq!(objects(&[], 2), headbang);
    assert_eq!(objects(&[], 3), whip);
    for cast in 0..3 {
        assert_eq!(objects(&[("hair_whipper", 1)], cast), headbang);
    }
}

#[test]
fn the_swing_is_its_sprite_1_2_wide_and_1_5_tall_grown_by_the_size_bonus() {
    let mods = Mods {
        size_bonus: 0.5,
        ..parity::mods("headbanger", &[])
    };
    let tree = Tree {
        nodes: parity::nodes("bard", "headbanger"),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill("headbanger")
        .expect("skill motion")
        .spawn;
    let swing = super::apply(base, &tree).remove(1);
    let [wide, tall] = swing.scale.expect("a grown swing");
    assert!(
        (wide - 1.8).abs() < 1e-5 && (tall - 2.25).abs() < 1e-5,
        "{wide} x {tall}"
    );
    assert_eq!([swing.frame, swing.life.unwrap_or(0)], [1, 3]);
}

#[test]
fn hair_tornado_sends_a_tornado_along_the_aim_with_its_strands_and_the_area_grows_both() {
    let ranks = [("hair_tornado", 2), ("hair_length", 2)];
    let made = made(&ranks, 0);
    let [visual, _, tornado, strands] = &made[..] else {
        panic!("a visual, the swing, the tornado and its strands");
    };
    // Hair Length 25 % a rank and Hair Tornado 25 % a rank.
    assert_eq!(visual.scale, Some([2.; 2]));
    assert_eq!(tornado.object, TORNADO);
    assert_eq!(
        (tornado.speed, tornado.life, tornado.scale),
        (3., Some(120), Some([2.; 2]))
    );
    assert!(!tornado.ends_on_contact && tornado.tick == 0.);
    let orbit = strands.orbit.expect("the strands circle the tornado");
    assert_eq!(strands.object, STRAND);
    assert!(strands.ability);
    assert_eq!(
        (orbit.count, orbit.radius, orbit.widest),
        (20, 4., Some(36.))
    );
}
