//! How a simulated object's scale changes: its Step's growth and its fade's shrink.
use crate::skill_sim::Spawn;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Grow {
    /// Scale added per frame.
    pub step: f32,
    /// Share of the gap to `max` closed per frame.
    pub lerp: f32,
    pub max: Option<f32>,
    pub x_only: bool,
    /// Height added per frame while the width is under `max`, as Breath of Ice's Step_0 grows
    /// both only then: a width at or past `max` keeps both as they are.
    pub y_step: Option<f32>,
    /// Its fade takes the shrink off its height alone.
    pub fade_y: bool,
    /// Its step is a share of its current `max`, as Orb of Frost's Step_0 grows it by 0.02 ×
    /// maxScale a frame.
    pub per_max: bool,
}

/// The scale after one move from `scale`: shrunk while it fades, else grown toward `max`.
pub(crate) fn next(spawn: &Spawn, scale: [f32; 2], max: Option<f32>, fading: bool) -> [f32; 2] {
    let grow = spawn.grow.unwrap_or_default();
    if fading && spawn.shrink > 0. {
        let less = |s: f32| (s - spawn.shrink).max(0.);
        return if grow.fade_y {
            [scale[0], less(scale[1])]
        } else {
            scale.map(less)
        };
    }
    if fading || spawn.grow.is_none() {
        return scale;
    }
    let step = match max {
        Some(m) if grow.per_max => grow.step * m,
        _ => grow.step,
    };
    let next = |s: f32| {
        let s = s + step + max.map_or(0., |m| (m - s) * grow.lerp);
        max.map_or(s, |m| s.min(m))
    };
    match grow.y_step {
        Some(_) if max.is_some_and(|m| scale[0] >= m) => scale,
        Some(y_step) => [next(scale[0]), scale[1] + y_step],
        None if grow.x_only => [next(scale[0]), scale[1]],
        None => scale.map(next),
    }
}

#[cfg(test)]
mod tests {
    use super::{Grow, next};
    use crate::skill_sim::Spawn;

    fn breath(max: f32) -> Spawn {
        Spawn {
            grow: Some(Grow {
                step: 0.035,
                y_step: Some(0.01),
                max: Some(max),
                fade_y: true,
                ..Grow::default()
            }),
            shrink: 0.2,
            ..Spawn::default()
        }
    }

    #[test]
    fn a_breath_grows_both_ways_only_while_its_width_is_under_its_cap() {
        let grown = next(&breath(3.5), [0.75, 1.], Some(3.5), false);
        assert!((grown[0] - 0.785).abs() < 1e-6 && (grown[1] - 1.01).abs() < 1e-6);
        let capped = next(&breath(3.5), [3.5, 1.4], Some(3.5), false);
        assert_eq!(capped, [3.5, 1.4]);
        // A cascaded breath keeps the parent's maxScale 0 and never grows.
        assert_eq!(next(&breath(0.), [0.75, 1.], Some(0.), false), [0.75, 1.]);
    }

    #[test]
    fn a_step_per_max_grows_with_its_raised_cap() {
        let orb = Spawn {
            grow: Some(Grow {
                step: 0.02,
                max: Some(1.),
                per_max: true,
                ..Grow::default()
            }),
            ..Spawn::default()
        };
        let grown = next(&orb, [0.5; 2], Some(1.5), false);
        assert!(grown.iter().all(|s| (s - 0.53).abs() < 1e-6), "{grown:?}");
    }

    #[test]
    fn a_breath_fades_by_its_height_alone() {
        let fading = next(&breath(3.5), [1.8, 1.3], Some(3.5), true);
        assert!(fading[0] == 1.8 && (fading[1] - 1.1).abs() < 1e-6);
        let plain = Spawn {
            shrink: 0.1,
            ..Spawn::default()
        };
        let both = next(&plain, [1., 1.], None, true);
        assert!(both.iter().all(|s| (s - 0.9).abs() < 1e-6));
    }
}
