// Pools of one hit: which bonuses add up, which multiply, and what each of them reaches.
use super::skill_data_tests::{hit, input, weapon_part};
use super::BuildPerformance;
use crate::calc::commands::calc_build_performance;
use crate::calc::data;
use crate::calc::rank::normalize_skill_name;
use crate::calc::skills::ELEMENTS;
use crate::calc::types::CustomStat;

type Stats = &'static [(&'static str, &'static str)];

/// A weapon roll that dwarfs the flat damage the other tests add after Enhanced Damage.
const ROLL: (&str, &str) = ("str_to_unarmed_damage", "1000000000");
/// What a hit that already has the first stats grows by with the second ones.
const POOLS: &[(&str, &str, Stats, Stats, f64)] = &[
    (
        "pyromancer",
        "meteor",
        &[("extra_damage_bleeding", "100")],
        &[("damage", "30")],
        1.3,
    ),
    (
        "viking",
        "zeal",
        &[("extra_damage_bleeding", "100")],
        &[("damage", "30")],
        1.3,
    ),
    (
        "viking",
        "zeal",
        &[("damage", "30")],
        &[("reapers_culling", "100")],
        2.3 / 1.3,
    ),
    (
        "pyromancer",
        "meteor",
        &[("damage", "30")],
        &[("reapers_culling", "100")],
        1.0,
    ),
    (
        "marksman",
        "rocket_turret",
        &[("magic_skill_damage", "200")],
        &[("sentry_damage", "50")],
        3.5 / 3.0,
    ),
    (
        "exo",
        "lunar_orbit",
        &[("damage", "30")],
        &[("orbital_skill_damage_more", "45")],
        1.75 / 1.3,
    ),
    (
        "pyromancer",
        "meteor",
        &[("damage", "30")],
        &[("spell_damage_more", "15")],
        1.45 / 1.3,
    ),
    (
        "pyromancer",
        "meteor",
        &[("fire_skill_damage", "200"), ("magic_skill_damage", "100")],
        &[("fire_skill_damage_more", "8")],
        4.16 / 4.0,
    ),
    (
        "viking",
        "zeal",
        &[("attack_damage", "300")],
        &[("attack_damage_more", "5")],
        4.15 / 4.0,
    ),
    (
        "viking",
        "zeal",
        &[ROLL, ("enhanced_damage", "400")],
        &[("enhanced_damage_more", "8")],
        5.32 / 5.0,
    ),
    // Low life and Deadly Blow end a physical hit in one sum, after conversion.
    (
        "viking",
        "zeal",
        &[],
        &[
            ("deadly_blow_chance", "100"),
            ("deadly_blow_effectiveness", "50"),
        ],
        1.525,
    ),
    (
        "viking",
        "zeal",
        &[("deadly_blow_chance", "100")],
        &[("extra_damage_low_life", "30")],
        1.65 / 1.35,
    ),
    (
        "viking",
        "zeal",
        &[("physical_to_fire", "100")],
        &[
            ("deadly_blow_chance", "100"),
            ("extra_damage_low_life", "30"),
        ],
        1.0,
    ),
    // Ranged projectiles take Ranged Projectile Damage alone, the others the two general ones.
    (
        "marksman",
        "multishot",
        &[],
        &[
            ("projectile_damage_increase", "30"),
            ("spell_projectile_damage", "30"),
        ],
        1.0,
    ),
    (
        "stormweaver",
        "charged_bolts",
        &[("magic_skill_damage", "200")],
        &[("spell_projectile_damage", "24")],
        3.24 / 3.0,
    ),
    (
        "illusionist",
        "sand_guardians",
        &[("magic_skill_damage", "200")],
        &[("guardian_damage", "70")],
        3.7 / 3.0,
    ),
    // Minimum and Maximum Damage change the weapon roll and nothing else.
    (
        "pyromancer",
        "meteor",
        &[],
        &[
            ("maximum_damage_flat", "1000000000"),
            ("maximum_damage_pct", "100"),
        ],
        1.0,
    ),
    (
        "viking",
        "zeal",
        &[("maximum_damage_flat", "100000000000")],
        &[("enhanced_damage", "400")],
        5.0,
    ),
    ("viking", "zeal", &[], &[("maximum_damage_pct", "100")], 1.0),
    (
        "viking",
        "zeal",
        &[("damage", "30")],
        &[("damage_unarmed", "18")],
        1.48 / 1.3,
    ),
    // Annihilation has a cooldown and 300% over the weapon hit, Zeal has no cooldown.
    (
        "marauder",
        "annihilation",
        &[],
        &[("less_dmg_with_cd_skills", "-80")],
        1.6 / 4.0,
    ),
    (
        "viking",
        "zeal",
        &[],
        &[("less_dmg_with_cd_skills", "-80")],
        1.0,
    ),
    // Area of Effect Spell Damage works on every area skill: 606% over the weapon hit here.
    (
        "viking",
        "seismic_slam",
        &[],
        &[("spell_aoe_damage", "40")],
        (1.0 + 6.06 * 1.4) / 7.06,
    ),
    (
        "pyromancer",
        "phoenix_flight",
        &[("extra_damage_bleeding", "100")],
        &[("charging_damage", "40")],
        2.4 / 2.0,
    ),
    // Shaman totems belong to all five elements.
    (
        "shaman",
        "fire_totem",
        &[],
        &[
            ("arcane_skill_damage", "50"),
            ("cold_skill_damage", "50"),
            ("fire_skill_damage", "50"),
            ("lightning_skill_damage", "50"),
            ("poison_skill_damage", "50"),
        ],
        3.5,
    ),
    (
        "shaman",
        "fire_totem",
        &[("flat_fire_skill_damage", "100000000000")],
        &[
            ("flat_arcane_skill_damage", "100000000000"),
            ("flat_cold_skill_damage", "100000000000"),
            ("flat_lightning_skill_damage", "100000000000"),
            ("flat_poison_skill_damage", "100000000000"),
        ],
        5.0,
    ),
    // A summon's own attack takes Summon Damage a second time, with its melee or projectile bonus.
    (
        "necromancer",
        "raise_skeleton",
        &[],
        &[("summon_damage", "40")],
        1.4 * 1.4,
    ),
    (
        "necromancer",
        "raise_skeleton",
        &[("summon_damage", "40")],
        &[("summon_melee_damage", "32")],
        1.72 / 1.4,
    ),
    (
        "necromancer",
        "raise_skeleton",
        &[],
        &[("summon_projectile_damage", "50")],
        1.0,
    ),
    (
        "necromancer",
        "raise_skeleton_mage",
        &[],
        &[("summon_projectile_damage", "50")],
        1.5,
    ),
    (
        "necromancer",
        "raise_skeleton_mage",
        &[],
        &[("summon_melee_damage", "50")],
        1.0,
    ),
    // Viking strikes in melee, Pyromancer and Marksman from afar.
    (
        "illusionist",
        "temporal_heroes",
        &[],
        &[("summon_projectile_damage", "30")],
        1.2,
    ),
    (
        "illusionist",
        "sand_guardians",
        &[],
        &[("summon_damage", "40")],
        1.4,
    ),
    // The pit's fighters: 170% + 30% a level of the weapon, then the summon factor on the whole.
    (
        "bard",
        "moshpit_massacre",
        &[ROLL],
        &[("summon_damage", "40")],
        1.4 * (1.0 + 6.7 * 1.4) / 7.7,
    ),
    (
        "bard",
        "moshpit_massacre",
        &[ROLL],
        &[("summon_melee_damage", "50")],
        1.5,
    ),
];
/// Skills on more than one damage type's list (`abilityDamageType`): "+X to <Type> Skills" of
/// each raises their rank.
const MANY_TYPES: &[(&str, &[&str])] = &[
    (
        "physical",
        &[
            "noxious_strike",
            "caustic_spearhead",
            "spearnage",
            "pyro_technician",
            "flash_freeze",
            "frost_sunder",
            "homing_missile",
            "arrow_rampage",
            "cloud_of_sand",
            "phantom_blade",
            "vengeance",
            "lightning_fury",
            "buckshot",
            "explosive_barrel",
            "cannonball",
            "explosive_bullets",
            "freezing_chain_shot",
            "maelstrom_of_frost",
            "inferno_slash",
            "searing_chains",
            "rogue_chainsaw",
            "tree_trunk_triumph",
            "blade_barrier",
            "shadow_step",
            "shield_wall",
            "ymirs_champion",
        ],
    ),
    ("arcane", TOTEMS),
    ("cold", TOTEMS),
    ("fire", TOTEMS),
    ("lightning", TOTEMS),
    ("poison", TOTEMS),
];
const TOTEMS: &[&str] = &["earth_totem", "storm_totem", "fire_totem", "chaos_totem"];

fn dealt(class: &str, skill: &str, stats: &[&[(&str, &str)]]) -> BuildPerformance {
    let mut build = input(class, skill, &[], Some("bleeding"));
    build.enemy_conditions.insert("low_life".into(), true);
    let free = &[("skill_restrictions_removed", "1000000")];
    let stats = stats.iter().copied().flatten().chain(free);
    build
        .custom_stats
        .extend(stats.map(|(key, value)| CustomStat {
            stat_key: key.to_string(),
            value: value.to_string(),
        }));
    calc_build_performance(build)
}

#[test]
fn a_bonus_adds_to_its_own_pool_and_multiplies_the_others() {
    let wrong: Vec<String> = (POOLS.iter())
        .filter_map(|(class, skill, before, added, expected)| {
            let grown = hit(&dealt(class, skill, &[before, added]));
            let ratio = grown / hit(&dealt(class, skill, &[before]));
            ((ratio / expected - 1.0).abs() > 1e-4)
                .then(|| format!("{skill} {added:?}: {ratio:.4}, not {expected:.4}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn total_critical_damage_raises_only_the_critical_damage_stat() {
    let crits: Stats = &[
        ("crit_chance", "100"),
        ("crit_damage", "150"),
        ("crit_damage_more", "10"),
    ];
    let zeal = dealt("viking", "zeal", &[crits]);
    let expected = 1.0 + 0.95 * 1.1 * zeal.stats["crit_damage"].1 / 100.0;
    assert!((zeal.attack_damage.unwrap().crit_multiplier_avg - expected).abs() < 1e-9);
}

#[test]
fn skill_damage_leaves_the_constant_part_of_every_skill_alone() {
    let free = ("skill_restrictions_removed", "1000000");
    let mut wrong = Vec::new();
    for (class, skills) in &data::data().skills_by_class {
        for skill in skills {
            let elemental = (skill.damage_type.as_deref()).is_some_and(|t| ELEMENTS.contains(&t));
            let Some(formula) = skill.damage_formula.filter(|_| elemental) else {
                continue;
            };
            let part = |stats: &[(&str, &str)]| {
                let mut build = input(class, &skill.id, &[], None);
                build.custom_stats = (stats.iter())
                    .map(|(key, value)| CustomStat {
                        stat_key: key.to_string(),
                        value: value.to_string(),
                    })
                    .collect();
                calc_build_performance(build)
                    .damage
                    .map_or(0.0, |d| d.hit_max as f64)
            };
            let (plain, grown) = (part(&[free]), part(&[free, ("magic_skill_damage", "1000")]));
            let constant = plain - (grown - plain) / 10.0;
            if (constant - formula.base).abs() > 1.5 {
                wrong.push(format!("{}: {constant:.1}, not {}", skill.id, formula.base));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn synergies_leave_the_constant_part_alone_too() {
    // Bone Fragments at rank 1 with Impale at 20 and one point of Intelligence:
    // 13.75 + 6.25 × (1 + 207.5%), rounded up.
    let mut build = input("demonspawn", "bone_fragments", &[], None);
    build.custom_stats.clear();
    build.skill_ranks = [("bone_fragments", 1), ("impale", 20)]
        .map(|(skill, rank)| (skill.to_string(), rank))
        .into();
    let plain = calc_build_performance(build).damage.unwrap();
    assert_eq!(plain.synergy_max_pct, 207.5);
    assert_eq!(plain.hit_max, 33);
}

#[test]
fn every_damage_type_of_a_skill_raises_its_rank() {
    let mut wrong = Vec::new();
    for (class, skills) in &data::data().skills_by_class {
        for skill in skills {
            let rank = |stats: &[(&str, &str)]| {
                let perf = dealt(class, &skill.id, &[stats]);
                let passive = &perf.rank_bonuses[&normalize_skill_name(&skill.name)];
                let attack = perf.attack_damage.map(|d| d.effective_rank_max);
                let shown = perf.damage.map(|d| d.effective_rank_max).or(attack);
                shown.unwrap_or(passive.1)
            };
            for (damage_type, listed) in MANY_TYPES {
                if !listed.contains(&skill.id.as_str()) {
                    continue;
                }
                let raised = rank(&[(&format!("{damage_type}_skills"), "10")]);
                if raised != rank(&[]) + 10.0 {
                    wrong.push(format!("{} {damage_type}: {raised:?}", skill.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_weapon_percent_without_a_type_takes_no_skill_damage() {
    // Astrope's Gift and Rebound list Lightning alone, so their weapon percent has no type.
    for skill in ["astropes_gift", "rebound"] {
        let part = |stats: &[(&str, &str)]| {
            weapon_part("amazon", skill, &dealt("amazon", skill, &[stats])).unwrap()
        };
        let raised = ["melee_damage", "ranged_projectile_damage"].map(|key| (key, "50"));
        assert_eq!(part(&raised), part(&[]), "{skill}");
    }
}
