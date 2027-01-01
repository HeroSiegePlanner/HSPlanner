//! What the allocated tree nodes add to DPS, measured by taking each of them back.
use std::sync::atomic::{AtomicU32, Ordering};

use hsplanner_engine::{
    calc::planner::combined_dps,
    suggest_engine::{algo::INVALID_DPS, command::suggest_pool},
    task_control::Cancellation,
};
use rayon::prelude::*;

use crate::BuildSnapshot;

/// Smaller shares of the build's DPS are rounding, not an effect of the node.
const NOISE: f64 = 1e-9;

/// Nodes that leave together, and the share of the build's DPS each of their points adds.
#[derive(Debug, Clone, PartialEq)]
pub struct Refund {
    pub nodes: Vec<u32>,
    pub share_per_point: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeRefunds {
    pub base_dps: f64,
    /// Nodes that change DPS, weakest points first.
    pub weakest: Vec<Refund>,
    /// Nodes that don't: defence, utility, or effects the planner does not count.
    pub unchanged: Vec<Refund>,
}

/// The build with these nodes taken back, and without an offhand that needed them.
pub fn without_nodes(snapshot: &BuildSnapshot, nodes: &[u32]) -> BuildSnapshot {
    let mut build = snapshot.clone();
    let mut rest = build.allocated_tree_nodes.clone();
    rest.retain(|id| !nodes.contains(id));
    build.set_tree_nodes(&rest);
    build
}

/// Measures every branch on its own; a branch is a node with all that only it connects.
pub fn tree_refunds(
    snapshot: &BuildSnapshot,
    branches: Vec<Vec<u32>>,
    cancellation: &Cancellation,
    progress: impl Fn(u32, u32) + Sync,
) -> Result<TreeRefunds, String> {
    let dps_without = |nodes: &[u32]| {
        cancellation.check()?;
        let dps = combined_dps(&without_nodes(snapshot, nodes).planner_input());
        if !dps.is_finite() {
            return Err(INVALID_DPS.to_owned());
        }
        Ok(dps)
    };
    let total = branches.len() as u32;
    let done = AtomicU32::new(0);
    progress(0, total);
    let base_dps = dps_without(&[])?;
    let measure = |nodes: Vec<u32>| {
        let lost = base_dps - dps_without(&nodes)?;
        progress(done.fetch_add(1, Ordering::Relaxed) + 1, total);
        let share_per_point = if lost.abs() <= base_dps * NOISE {
            0.
        } else {
            lost / base_dps / nodes.len() as f64
        };
        Ok(Refund {
            nodes,
            share_per_point,
        })
    };
    let refunds: Result<Vec<_>, String> =
        suggest_pool().install(|| branches.into_par_iter().map(measure).collect());
    let (mut unchanged, mut weakest): (Vec<_>, Vec<_>) = refunds?
        .into_iter()
        .partition(|refund| refund.share_per_point == 0.);
    weakest.sort_by(|a, b| {
        let share = a.share_per_point.total_cmp(&b.share_per_point);
        share.then_with(|| a.nodes.cmp(&b.nodes))
    });
    unchanged.sort_by(|a, b| (a.nodes.len(), &a.nodes).cmp(&(b.nodes.len(), &b.nodes)));
    Ok(TreeRefunds {
        base_dps,
        weakest,
        unchanged,
    })
}
