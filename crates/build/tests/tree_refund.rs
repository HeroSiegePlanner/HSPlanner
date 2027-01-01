use hsplanner_build::{
    BuildSnapshot, gear,
    tree_refund::{TreeRefunds, tree_refunds, without_nodes},
};
use hsplanner_engine::{
    calc::{data, planner::combined_dps},
    task_control::Cancellation,
};
use std::sync::atomic::{AtomicU32, Ordering};

const PHYSICAL: &str = "+4% Increased Physical Damage";
const SPEED: &str = "+3% Increased Attack Speed";
const LIFE: &str = "+15 to Maximum Life";
const GRIP: &str = "Enables Dual Wielding any combination of one handed and two handed melee weapons. Applicable for Swords, Maces and Axes";

fn node_with(line: &str) -> u32 {
    data::tree_nodes()
        .iter()
        .filter(|(_, node)| node.lines.iter().chain(&node.note).any(|l| l == line))
        .filter_map(|(id, _)| id.parse().ok())
        .min()
        .unwrap_or_else(|| panic!("no node with {line:?}"))
}

fn attacker(nodes: &[u32]) -> BuildSnapshot {
    let mut build = BuildSnapshot {
        level: 60,
        ..Default::default()
    };
    build.set_class("amazon");
    let skills = data::get_skills_by_class("amazon");
    let skill = skills.iter().find(|s| s.damage_formula.is_some()).unwrap();
    build.skill_ranks.insert(skill.id.clone(), 20);
    build.active_skill_ids = vec![skill.id.clone()];
    let weapon = gear::make_item("base_sword_war_sword").unwrap();
    build.inventory.insert("weapon".into(), weapon);
    build.set_tree_nodes(nodes);
    build
}

fn measure(build: &BuildSnapshot, branches: &[&[u32]]) -> TreeRefunds {
    let branches: Vec<Vec<u32>> = branches.iter().map(|nodes| nodes.to_vec()).collect();
    let total = branches.len() as u32;
    let done = AtomicU32::new(0);
    let report = tree_refunds(build, branches, &Cancellation::default(), |at, _| {
        done.fetch_max(at, Ordering::Relaxed);
    });
    assert_eq!(done.into_inner(), total);
    report.unwrap()
}

/// The share of DPS lost per point when the build really gives these nodes back.
fn share(build: &BuildSnapshot, nodes: &[u32]) -> f64 {
    let base = combined_dps(&build.planner_input());
    let left = combined_dps(&without_nodes(build, nodes).planner_input());
    (base - left) / base / nodes.len() as f64
}

#[test]
fn the_weakest_points_come_first_and_what_dps_ignores_stays_apart() {
    let [physical, speed, life] = [PHYSICAL, SPEED, LIFE].map(node_with);
    let build = attacker(&[physical, speed, life]);
    let branches: [&[u32]; 4] = [&[speed], &[physical], &[life], &[life, physical]];

    let report = measure(&build, &branches);

    assert_eq!(report.base_dps, combined_dps(&build.planner_input()));
    assert_eq!(report.weakest.len(), 3);
    for refund in &report.weakest {
        assert!(refund.share_per_point > 0., "{refund:?}");
        assert_eq!(refund.share_per_point, share(&build, &refund.nodes));
    }
    assert!(report.weakest.is_sorted_by_key(|r| r.share_per_point));
    assert_eq!(report.unchanged.len(), 1);
    assert_eq!(report.unchanged[0].nodes, [life]);
}

#[test]
fn a_node_that_allows_the_offhand_counts_with_the_offhand() {
    let grip = node_with(GRIP);
    let mut build = attacker(&[grip]);
    let mut second = gear::make_item("base_mace_ogre_maul").unwrap();
    gear::set_socket_count(&mut second, 1);
    gear::set_socket(&mut second, 0, Some("gem_angelic_gem")).unwrap();
    build.inventory.insert("offhand".into(), second);
    build.validate_offhand();
    assert!(
        build.inventory.contains_key("offhand"),
        "the node allows it"
    );
    assert!(
        !without_nodes(&build, &[grip])
            .inventory
            .contains_key("offhand")
    );

    let report = measure(&build, &[&[grip]]);

    assert_eq!(report.weakest[0].share_per_point, share(&build, &[grip]));
}

#[test]
fn a_build_without_damage_calls_no_node_weak() {
    let node = node_with(PHYSICAL);
    let mut build = attacker(&[node]);
    build.active_skill_ids.clear();
    build.inventory.clear();

    let report = measure(&build, &[&[node]]);

    assert_eq!((report.base_dps, report.weakest.len()), (0., 0));
    assert_eq!(report.unchanged.len(), 1);
}

#[test]
fn a_cancelled_measurement_gives_no_answer() {
    let cancellation = Cancellation::default();
    cancellation.cancel();

    let report = tree_refunds(&attacker(&[]), vec![vec![3]], &cancellation, |_, _| {});

    assert_eq!(report.unwrap_err(), "Operation cancelled.");
}
