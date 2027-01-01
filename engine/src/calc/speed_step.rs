//! The game rounds a use animation up to whole frames, so cast and attack speed
//! pay off in steps. Finds how far the main skill is from the next one.
use super::{
    commands::calc_build_stats,
    data,
    planner::{prepare_input, PlannerInput},
    skill_cost::animation_locked,
    types::CustomStat,
};

/// Reaches the next step even where diminishing returns slow the stat down.
const MAX_POINTS: i32 = 600;
const RATE_EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeedStep {
    pub skill_id: String,
    pub stat: &'static str,
    /// Whole points of the stat missing to the next faster rate.
    pub missing: u32,
    /// Whole points the build can lose without slowing down.
    pub spare: u32,
}

/// None when more speed would not let the main skill be used more often.
/// Counted at top rolls, through the whole stat pipeline, so multipliers and
/// diminishing returns are part of the answer.
pub fn speed_step(input: &PlannerInput) -> Option<SpeedStep> {
    let build = prepare_input(input);
    let id = build.main_skill_id.clone()?;
    let skill = data::get_skills_by_class(build.class_id.as_deref()?)
        .iter()
        .find(|skill| skill.id == id)
        .filter(|skill| animation_locked(skill))?;
    let stat = match skill.speed_path.as_deref() {
        Some("attack") => "increased_attack_speed",
        _ => "faster_cast_rate",
    };
    let rate = |points: i32| {
        let mut build = build.clone();
        build.custom_stats.push(CustomStat {
            stat_key: stat.into(),
            value: points.to_string(),
        });
        calc_build_stats(build).skill_costs.get(&id)?.cast_rate_max
    };
    let now = rate(0)?;
    let missing = first_point(|points| rate(points).is_some_and(|r| r > now + RATE_EPSILON))?;
    let slower = first_point(|points| rate(-points).is_none_or(|r| r < now - RATE_EPSILON));
    Some(SpeedStep {
        skill_id: id.clone(),
        stat,
        missing,
        spare: slower.map_or(0, |points| points - 1),
    })
}

/// The first point in 1..=MAX_POINTS that passes, for a test that stays passed.
fn first_point(passes: impl Fn(i32) -> bool) -> Option<u32> {
    let (mut low, mut high) = (0, MAX_POINTS);
    if !passes(high) {
        return None;
    }
    while high - low > 1 {
        let middle = (low + high) / 2;
        if passes(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    Some(high as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::types::EquippedItem;

    fn caster(class: &str, skill: &str, stats: &[(&str, i32)]) -> PlannerInput {
        let mut input = PlannerInput {
            active_skill_ids: vec![skill.into()],
            ..Default::default()
        };
        input.build.class_id = Some(class.into());
        input.build.level = 100;
        input.build.skill_ranks.insert(skill.into(), 20);
        input.build.custom_stats = stats
            .iter()
            .map(|(key, value)| CustomStat {
                stat_key: (*key).into(),
                value: value.to_string(),
            })
            .collect();
        input
    }

    fn bone_fragments(stats: &[(&str, i32)]) -> Option<(u32, u32)> {
        let step = speed_step(&caster("demonspawn", "bone_fragments", stats))?;
        assert_eq!(step.stat, "faster_cast_rate");
        Some((step.missing, step.spare))
    }

    #[test]
    fn cast_rate_between_225_and_248_changes_nothing() {
        assert_eq!(bone_fragments(&[("faster_cast_rate", 224)]), Some((1, 20)));
        assert_eq!(bone_fragments(&[("faster_cast_rate", 225)]), Some((24, 0)));
        assert_eq!(bone_fragments(&[("faster_cast_rate", 230)]), Some((19, 5)));
        assert_eq!(bone_fragments(&[("faster_cast_rate", 248)]), Some((1, 23)));
    }

    #[test]
    fn multipliers_and_diminishing_returns_count_in_the_points() {
        // 100% and 50% more make 150%; the next step needs 152.3%.
        let more = [("faster_cast_rate", 100), ("faster_cast_rate_more", 50)];
        assert_eq!(bone_fragments(&more).unwrap().0, 2);
        // 400% counts as 368.8%; the next step at 378.9% takes 438.6%.
        assert_eq!(bone_fragments(&[("faster_cast_rate", 400)]).unwrap().0, 39);
    }

    #[test]
    fn attack_skills_step_on_attack_speed() {
        let mut input = caster(
            "amazon",
            "noxious_strike",
            &[("increased_attack_speed", 60)],
        );
        input.build.inventory.insert(
            "weapon".into(),
            EquippedItem {
                base_id: "base_polearm_spear".into(),
                ..Default::default()
            },
        );
        let step = speed_step(&input).expect("the animation decides");
        assert_eq!(step.stat, "increased_attack_speed");
        let with = |points: i32| {
            let mut input = input.clone();
            input.build.custom_stats[0].value = (60 + points).to_string();
            speed_step(&input).unwrap()
        };
        let (missing, spare) = (step.missing as i32, step.spare as i32);
        assert_eq!(with(missing).spare, 0);
        assert_eq!(with(-spare).spare, 0);
        assert_eq!(with(-spare).missing as i32, missing + spare);
    }

    #[test]
    fn cooldowns_and_free_recasts_have_no_step() {
        let fast = [("faster_cast_rate", 100)];
        assert_eq!(speed_step(&caster("exo", "supernova", &fast)), None);
        assert_eq!(speed_step(&caster("jotunn", "portal_of_ice", &fast)), None);
        assert_eq!(speed_step(&PlannerInput::default()), None);
    }
}
