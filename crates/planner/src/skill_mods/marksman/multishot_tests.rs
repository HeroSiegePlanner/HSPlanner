use super::arrows;
use crate::skill_mods::{Tree, parity_tests as parity};

fn count(ranks: &[(&str, u32)]) -> u32 {
    let mods = parity::mods("multishot", ranks);
    let tree = Tree {
        nodes: parity::nodes("marksman", "multishot"),
        mods: &mods,
        cast: 0,
    };
    arrows(&tree)
}

#[test]
fn arrow_nova_thins_the_salvo_and_concentration_volley_fills_it_in_gmls_round() {
    // [76] = round(round(4·(1 − (20 + 10r)%))·(1 + 50r'%)): 3, 2, 2 arrows, then 4.5 → 4.
    assert_eq!(count(&[]), 4);
    assert_eq!(count(&[("arrow_nova", 1)]), 3);
    assert_eq!(count(&[("arrow_nova", 3)]), 2);
    assert_eq!(count(&[("concentration_volley", 3)]), 10);
    assert_eq!(count(&[("arrow_nova", 1), ("concentration_volley", 1)]), 4);
    assert_eq!(count(&[("stacked_quiver", 5)]), 14);
}
