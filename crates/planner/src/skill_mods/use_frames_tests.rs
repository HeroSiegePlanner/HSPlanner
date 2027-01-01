//! The use periods the `use_frames` rows set for the nodes that change how long a use locks the
//! player, and a dump of their casts a second and DPS (`HS_USE_FRAMES_OUT`).
use super::charge::Stops;
use crate::skill_mods::parity_tests as parity;

/// Class, skill and node of every node whose use period a `use_frames` row sets.
const NODES: [(&str, &str, &str); 18] = [
    ("amazon", "leaping_ambush", "ground_stomper"),
    ("exo", "solar_dash", "interstellar_traveller"),
    ("exo", "solar_dash", "cooldown_lap"),
    ("exo", "solar_dash", "shooting_star"),
    ("exo", "solar_dash", "the_sun_goddess"),
    ("exo", "solar_dash", "photon_dash"),
    ("exo", "lunar_orbit", "crescent_moon"),
    ("exo", "lunar_orbit", "full_moon"),
    ("marauder", "crazy_grapple", "high_rpm_reel"),
    ("marauder", "serrated_chains", "gladiators_dash"),
    ("marksman", "vault", "high_leap"),
    ("nomad", "scimitar_charge", "deadly_rush"),
    ("paladin", "ball_lightning", "hovering_bolt"),
    ("paladin", "ball_lightning", "pulsating_thunderball"),
    ("pyromancer", "phoenix_flight", "swift_flight"),
    ("pyromancer", "hydra", "flaming_reflexes"),
    ("viking", "charge", "berserking_ram"),
    ("viking", "throw", "bouncing_around"),
];
/// The Solar Dash nodes that change the dash's speed or where it stops.
const DASH_SPEED: [&str; 5] = [
    "interstellar_traveller",
    "cooldown_lap",
    "shooting_star",
    "the_sun_goddess",
    "photon_dash",
];
/// Cooldown Lap past r6 (granted ranks) turns the dash speed negative: not derived.
const LAP_TOP: u32 = 6;
/// The talent cases' [146] = pSt[40] + 16: the leap takes off 16 px up.
const LEAP_FROM: f64 = 16.;
/// What a `period_frames` row left in the data must say.
const KEPT: &str = "Kept as a note, not use_frames";

/// One dump line: the engine's uses a second and DPS of `skill` with `ranks` learned.
fn line(class: &str, skill: &str, ranks: &[(&str, u32)]) -> String {
    let perf = parity::performance(class, skill, ranks, None);
    let rate = perf.skill_costs[skill].cast_rate_max.unwrap_or(0.);
    let dps = perf.combined_dps_max.unwrap_or(0.);
    format!("{class} {skill} {ranks:?}: rate {rate:.4}, dps {dps:.1}")
}

/// The highest rank of `node`, granted ranks included.
fn top(class: &str, skill: &str, node: &str) -> u32 {
    let nodes = parity::nodes(class, skill);
    let spec = nodes.iter().find(|n| n.id == node).expect("a node");
    spec.max_rank + parity::GRANTED
}

/// The ranks a Solar Dash node is held to the sim at.
fn dash_ranks(node: &str) -> u32 {
    let top = top("exo", "solar_dash", node);
    if node == "cooldown_lap" { LAP_TOP } else { top }
}

/// Frames the Solar Dash mover lives in the sim with `ranks` learned: its use period, since the
/// charge adds no trigger frames.
fn solar_dash_frames(ranks: &[(&str, u32)]) -> f64 {
    let mods = parity::mods("solar_dash", ranks);
    let base = &crate::skill_sim::skill("solar_dash")
        .expect("solar dash")
        .spawn;
    let spawns = crate::skill_mods::apply("solar_dash", base, &mods);
    f64::from(spawns[0].life.expect("a dash"))
}

/// Frames the moons of one use of Crescent Moon's toggle take in the sim, one an interval.
fn crescent_moon_frames(ranks: &[(&str, u32)]) -> f64 {
    let mods = parity::mods("lunar_orbit", ranks);
    let base = &crate::skill_sim::skill("lunar_orbit")
        .expect("lunar orbit")
        .spawn;
    let moons = crate::skill_mods::apply("lunar_orbit", base, &mods);
    moons.len() as f64 * f64::from(moons[1].frame - moons[0].frame)
}

/// The engine's `usePeriod.extraFrames` for `skill` with `ranks` learned.
fn engine_frames(class: &str, skill: &str, ranks: &[(&str, u32)]) -> f64 {
    let skills = hsplanner_engine::calc::data::get_skills_by_class(class);
    let spec = skills.iter().find(|s| s.id == skill).expect("a skill");
    let ranks = ranks
        .iter()
        .map(|(node, rank)| (format!("{skill}:{node}"), *rank))
        .collect();
    let learned = hsplanner_engine::calc::subskill::learned_use_period(spec, &ranks);
    learned.use_period.as_ref().map_or(0., |p| p.extra_frames)
}

/// skillsLeap (L0x18-L0x1d, L0x101-L0x103): v = sqrt(2 g ([144] + 64)) from [146] px up; the dash
/// of d / T a Step reaches the target ceil(T) Steps in, T = (v + sqrt(v² + 2 g [146])) / g.
fn leap_frames(gravity: f64, lift: f64) -> f64 {
    let v = (2. * gravity * (lift + 64.)).sqrt();
    ((v + (v * v + 2. * gravity * LEAP_FROM).sqrt()) / gravity).ceil()
}

/// An in-place hop (no dash) ends when its height lands, the speed falling before each Step.
fn hop_frames(gravity: f64, lift: f64, from: f64) -> f64 {
    let (mut speed, mut height, mut steps) = ((2. * gravity * (lift + 64.)).sqrt(), from, 0.);
    while height > 0. {
        speed -= gravity;
        height += speed;
        steps += 1.;
    }
    steps
}

/// A skillsCharge run from `start` px a frame up to `cap` against the dummy 160 px out.
fn charge_frames(start: f32, cap: f32, stops: Stops) -> f64 {
    let (speed, accel) = super::charge::ramp(start, cap);
    let mover = crate::skill_sim::Spawn {
        speed,
        accel: Some(accel),
        ..Default::default()
    };
    f64::from(super::charge::frames(&mover, 160., stops))
}

#[test]
fn the_engines_solar_dash_period_follows_the_sims_dash() {
    // No playerEffect[142] for talent 348, so the dash alone sets the period: every node alone
    // and every pair of the speed nodes (their movement speeds add). Three or more are a gap: no
    // gated row applies, so the base 39 stays, or Photon Dash's 3-frame floor.
    let mut wrong = Vec::new();
    let mut check = |ranks: &[(&str, u32)]| {
        let (sim, engine) = (
            solar_dash_frames(ranks),
            engine_frames("exo", "solar_dash", ranks),
        );
        if sim != engine {
            wrong.push(format!("{ranks:?}: sim {sim}, engine {engine}"));
        }
    };
    for node in parity::nodes("exo", "solar_dash") {
        let top = dash_ranks(&node.id).min(node.max_rank + parity::GRANTED);
        for rank in 0..=top {
            check(&[(node.id.as_str(), rank)]);
        }
    }
    for (i, a) in DASH_SPEED.iter().enumerate() {
        for b in &DASH_SPEED[i + 1..] {
            for ra in 1..=dash_ranks(a) {
                for rb in 1..=dash_ranks(b) {
                    check(&[(*a, ra), (*b, rb)]);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn crescent_moons_use_lasts_as_long_as_its_moons_take() {
    // Past rank 3 (granted ranks) no interval is left: one moon, priced for its life.
    for crescent in 1..=3 {
        for full in 0..=top("exo", "lunar_orbit", "full_moon") {
            let ranks = [("crescent_moon", crescent), ("full_moon", full)];
            let engine = engine_frames("exo", "lunar_orbit", &ranks);
            assert_eq!(engine, crescent_moon_frames(&ranks), "{ranks:?}");
        }
    }
}

#[test]
fn the_solar_dash_use_rate_waits_for_the_dash_or_the_cast() {
    let rate = |ranks: &[(&str, u32)]| {
        let perf = parity::performance("exo", "solar_dash", ranks, None);
        perf.skill_costs["solar_dash"]
            .cast_rate_max
            .expect("a use rate")
    };
    // The 39-frame loop outlasts the 35-frame cast at 1.75 casts a second; Photon Dash's stop
    // does not, so the cast binds, with three speed nodes too.
    assert!((rate(&[]) - 60. / 39.).abs() < 1e-9);
    assert!((rate(&[("cooldown_lap", 5)]) - 60. / 66.).abs() < 1e-9);
    let goddess = [("the_sun_goddess", 1), ("interstellar_traveller", 5)];
    assert!((rate(&goddess) - 60. / 40.).abs() < 1e-9);
    assert!((rate(&[("photon_dash", 1)]) - 1.75).abs() < 1e-9);
    let maxed = [
        ("photon_dash", 3),
        ("interstellar_traveller", 5),
        ("shooting_star", 5),
    ];
    assert!((rate(&maxed) - 1.75).abs() < 1e-9);
}

#[test]
fn ball_lightnings_bounces_and_hover_add_whole_leaps() {
    // TalentsPaladin case 152: g = 0.35 + 0.5, Hovering Bolt quarters the 0.5; skillsLeap case
    // 152 leaps again ahead on every bounce.
    let (leap, hover) = (leap_frames(0.85, 16.), leap_frames(0.475, 16.));
    assert_eq!((leap, hover), (29., 39.));
    let period = |ranks: &[(&str, u32)]| engine_frames("paladin", "ball_lightning", ranks);
    assert_eq!(period(&[]), leap);
    for rank in 1..=top("paladin", "ball_lightning", "hovering_bolt") {
        assert_eq!(period(&[("hovering_bolt", rank)]), hover);
    }
    for rank in 1..=top("paladin", "ball_lightning", "pulsating_thunderball") {
        let bounces = f64::from(rank + 1);
        let alone = [("pulsating_thunderball", rank)];
        let hovering = [("pulsating_thunderball", rank), ("hovering_bolt", 1)];
        assert_eq!(period(&alone), leap * bounces);
        assert_eq!(period(&hovering), hover * bounces);
    }
}

#[test]
fn ground_stompers_hops_in_place_add_28_frames_each() {
    // skillsLeap case 166 on landing: [146] = 32, [144] = 4, [155] = 0.5, no dash.
    let hop = hop_frames(0.85, 4., 32.);
    assert_eq!(hop, 28.);
    let period = |rank| engine_frames("amazon", "leaping_ambush", &[("ground_stomper", rank)]);
    for rank in 0..=top("amazon", "leaping_ambush", "ground_stomper") {
        assert_eq!(period(rank), 28. + hop * f64::from(rank), "r{rank}");
    }
}

#[test]
fn high_leap_lifts_the_vault_by_whole_steps() {
    // TalentsMarksman case 39: [144] = -96 + floor(64 (1 + 0.1r)) under g 0.35.
    let lift = |rank: u32| -96. + (64. * (1. + 0.1 * f64::from(rank))).floor();
    let gain = |rank| leap_frames(0.35, lift(rank)) - leap_frames(0.35, lift(0));
    for rank in 0..=top("marksman", "vault", "high_leap") {
        let period = engine_frames("marksman", "vault", &[("high_leap", rank)]);
        assert_eq!(period, 27. + gain(rank), "r{rank}");
    }
    assert_eq!(gain(5), 10.);
}

#[test]
fn high_rpm_reel_lands_the_grapple_ball_sooner() {
    // Create_0 zSpeed 6, case 259 gravityPower 0.725 (1 + 0.15r), Alarm_0's lob over T.
    let ball = |rank: u32| {
        let g = 0.725 * (1. + 0.15 * f64::from(rank));
        ((6. + (36. + 2. * g).sqrt()) / g).floor()
    };
    for rank in 0..=top("marauder", "crazy_grapple", "high_rpm_reel") {
        let ranks = [("high_rpm_reel", rank)];
        let period = engine_frames("marauder", "crazy_grapple", &ranks);
        assert_eq!(period, 44. + ball(rank) - ball(0), "r{rank}");
    }
    assert_eq!(ball(5), 9.);
}

#[test]
fn the_speed_nodes_shorten_the_charges_run() {
    // TalentsNomad case 84: 12 (1 + 0.12r) up to 20 (1 + 0.12r) over the 160 px to the cursor.
    let through = Stops {
        contact: false,
        distance: Some(160.),
    };
    for rank in 0..=top("nomad", "scimitar_charge", "deadly_rush") {
        let k = 1. + 0.12 * rank as f32;
        let run = charge_frames(12. * k, 20. * k, through);
        let period = engine_frames("nomad", "scimitar_charge", &[("deadly_rush", rank)]);
        assert_eq!(period, run, "r{rank}");
    }
    // TalentsViking case 11: capped at 12 (1 + 0.2r), started at 0.75 of it, stopped on contact;
    // the rows take the run's gain off the base 15.
    let contact = Stops {
        contact: true,
        distance: None,
    };
    let run = |rank: u32| {
        let cap = 12. * (1. + 0.2 * rank as f32);
        charge_frames(0.75 * cap, cap, contact)
    };
    for rank in 0..=top("viking", "charge", "berserking_ram") {
        let period = engine_frames("viking", "charge", &[("berserking_ram", rank)]);
        assert_eq!(period, 15. + run(rank) - run(0), "r{rank}");
    }
}

#[test]
fn every_period_frames_row_left_says_why_it_stays() {
    let mut classes: Vec<&str> = NODES.iter().map(|(class, _, _)| *class).collect();
    classes.dedup();
    let mut dead = Vec::new();
    for class in classes {
        for skill in hsplanner_engine::calc::data::get_skills_by_class(class) {
            let nodes = skill.subskills.iter().flatten();
            let rows = nodes.flat_map(|node| {
                let effects = node.dummy.iter().flat_map(|dummy| &dummy.effects);
                effects.map(move |effect| (node.id.as_str(), effect))
            });
            for (node, effect) in rows.filter(|(_, e)| e.kind == "period_frames") {
                if !effect.note.as_deref().unwrap_or_default().contains(KEPT) {
                    dead.push(format!("{class} {}:{node}", skill.id));
                }
            }
        }
    }
    assert!(dead.is_empty(), "{dead:?}");
}

#[test]
#[ignore]
fn dump_the_use_rates() {
    let Ok(path) = std::env::var("HS_USE_FRAMES_OUT") else {
        return;
    };
    let lines: Vec<String> = NODES
        .iter()
        .flat_map(|&(class, skill, node)| {
            (0..=top(class, skill, node)).map(move |r| line(class, skill, &[(node, r)]))
        })
        .collect();
    std::fs::write(path, lines.join("\n")).expect("dump written");
}
