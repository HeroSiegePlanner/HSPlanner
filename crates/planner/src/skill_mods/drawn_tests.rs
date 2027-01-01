//! The hit the preview starts from once a node draws on its damage pools.
use super::{Hit, Mods, Pools, drawn_damage};
use hsplanner_engine::calc::skills::{AttackSkillDamageBreakdown, SkillDamageBreakdown};
use std::collections::HashMap;

fn drawn(skill: &str, node: &str, rank: u32) -> Pools {
    let ranks = HashMap::from([(format!("{skill}:{node}"), rank)]);
    drawn_damage(skill, &Mods::of(skill, &ranks))
}

#[test]
fn only_whole_cast_rolls_leave_the_hit_the_engine_gives_the_preview() {
    // Crackling Ice: 4r% of flakes deal 40r% more, averaged by the engine.
    let crackling = Pools { of_total: 40. };
    assert_eq!(drawn("blizzard", "crackling_ice", 5), crackling);
    // The engine's hit holds neither Molten Aftershock's roll nor Too Hot to Touch's damage.
    assert_eq!(drawn("comet", "molten_aftershock", 5), Pools::default());
    assert_eq!(drawn("volcano", "too_hot_to_touch", 5), Pools::default());
}

#[test]
fn a_hit_loses_only_the_drawn_part_of_the_pool() {
    let pools = Pools { of_total: 50. };
    let drawn = Pools { of_total: 25. };
    assert!((pools.left(drawn) - 125. / 150.).abs() < 1e-9);
    assert_eq!(pools.left(Pools::default()), 1.);
}

fn elemental(hit: i64) -> SkillDamageBreakdown {
    let mut breakdown = SkillDamageBreakdown::default();
    (breakdown.hit_min, breakdown.hit_max) = (hit, hit);
    breakdown
}

fn attack(full: i64, multiplier: f64) -> AttackSkillDamageBreakdown {
    let mut breakdown = AttackSkillDamageBreakdown::default();
    (breakdown.combined_hit_min, breakdown.combined_hit_max) = (full, full);
    breakdown.weapon_multiplier_min = multiplier;
    breakdown.weapon_multiplier_max = multiplier;
    breakdown
}

#[test]
fn a_spell_starts_from_its_whole_hit() {
    let hit = Hit::of(Some(&elemental(100)), None, Pools::default());
    assert_eq!(
        hit,
        Some(Hit {
            damage: 100.,
            elemental: 1.,
            weapon_bonus: 0.,
        })
    );
    assert_eq!(Hit::of(None, None, Pools::default()), None);
}

#[test]
fn an_attack_starts_from_its_full_hit() {
    // 300 weapon and 100 fire.
    let hit = Hit::of(
        Some(&elemental(100)),
        Some(&attack(400, 2.5)),
        Pools::default(),
    );
    let hit = hit.expect("an attack's hit");
    assert!((hit.damage - 400.).abs() < 1e-9);
    assert!((hit.elemental - 0.25).abs() < 1e-6);
    assert!((hit.weapon_bonus - 0.6).abs() < 1e-6);
    let weapon_only = Hit::of(None, Some(&attack(300, 1.)), Pools::default());
    assert_eq!(
        weapon_only,
        Some(Hit {
            damage: 300.,
            elemental: 0.,
            weapon_bonus: 0.,
        })
    );
}

#[test]
fn of_total_damage_leaves_every_part_of_an_attack() {
    let pools = Pools { of_total: 50. };
    let drawn = Pools { of_total: 25. };
    let hit = Hit::split(Some(400.), Some(100.), 1., pools, drawn);
    assert!((hit.damage - 400. * 125. / 150.).abs() < 1e-9);
    assert!((hit.elemental - 0.25).abs() < 1e-6);
}
