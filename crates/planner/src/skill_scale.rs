//! How a simulated object's scale changes: its Step's growth and its fade's shrink.
use crate::skill_sim::Spawn;
use serde::Deserialize;

/// The shortest tick a rise leaves, 0.1 s.
const MIN_TICK: f32 = 6.;

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Grow {
    /// Scale added per frame.
    pub step: f32,
    /// Share of the gap to `max` closed per frame.
    pub lerp: f32,
    pub max: Option<f32>,
    /// Grows its width alone; with `thins`, its width alone holds its growth, as Stormbolt_Surge's
    /// Step_0 grows both while its width is under 1 (L0x5-L0x7).
    pub x_only: bool,
    /// Height added per frame while the width is under `max`, as Breath of Ice's Step_0 grows
    /// both only then: a width at or past `max` keeps both as they are.
    pub y_step: Option<f32>,
    /// Its fade takes the shrink off its height alone.
    pub fade_y: bool,
    /// Its step is a share of its current `max`, as Orb of Frost's Step_0 grows it by 0.02 ×
    /// maxScale a frame.
    pub per_max: bool,
    /// Grows only on the ground and only while under `max`, keeping what a hit added past it, as
    /// Shredder Trap's Step_0 stops at L6 while yy > 0 and grows under maxScale (L0x34-L0x38).
    pub grounded: bool,
    /// Grows both, uncapped, only while both are under `max`, and takes the spawn's `shrink` off
    /// its height on each frame it does not grow, as Lightning Surge's Step_0 does (lines 7-24).
    pub thins: bool,
    /// Grows its whole step at once every this many frames, as Storm Growth's tornado adds its
    /// sizeScale each time its 0.25 s growthTimer runs out; every frame when 0.
    pub every: u32,
    /// Frames before its first `every` growth, as Fissures' first pulse comes 0.2 s in; `every`
    /// when unset.
    pub first: Option<u32>,
}

impl Grow {
    /// Whether it grows on the move that ends `moved` frames into its life.
    pub(crate) fn grows_at(&self, moved: u32) -> bool {
        let first = self.first.unwrap_or(self.every);
        let late = moved.checked_sub(first);
        self.every <= 1 || late.is_some_and(|late| late.is_multiple_of(self.every))
    }
}

/// Its scale taken up by `scale` of itself every `every` frames from `first`, past any maximum,
/// and its tick down by `tick` of itself, as Ascendant Flame's [687] does in
/// White_Mage_Heavenly_Fire_obj's Step_0 (L0x13-L0x21), its tick no shorter than 0.1 s.
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Ascend {
    pub first: u32,
    pub every: u32,
    pub scale: f32,
    pub tick: f32,
}

impl Ascend {
    /// Whether it rises on the frame `age` frames into its life.
    pub(crate) fn due(&self, age: u32) -> bool {
        age.checked_sub(self.first)
            .is_some_and(|late| late.is_multiple_of(self.every.max(1)))
    }

    /// Its tick `age` frames into its life, from `tick`.
    pub(crate) fn tick(&self, tick: f32, age: u32) -> f32 {
        let rises = age
            .checked_sub(self.first)
            .map_or(0, |late| late / self.every.max(1) + 1);
        (tick * (1. - self.tick).powi(rises as i32)).max(MIN_TICK)
    }
}

/// The scale after one move from `scale`: shrunk while it fades, else grown toward `max`.
pub(crate) fn next(
    spawn: &Spawn,
    scale: [f32; 2],
    max: Option<f32>,
    fading: bool,
    aloft: bool,
) -> [f32; 2] {
    let grow = spawn.grow.unwrap_or_default();
    if fading && spawn.shrink > 0. {
        let less = |s: f32| (s - spawn.shrink).max(0.);
        return if grow.fade_y {
            [scale[0], less(scale[1])]
        } else {
            scale.map(less)
        };
    }
    let held = grow.grounded && (aloft || max.is_some_and(|m| scale[0] >= m));
    if fading || spawn.grow.is_none() || held {
        return scale;
    }
    let step = match max {
        Some(m) if grow.per_max => grow.step * m,
        _ => grow.step,
    };
    if grow.thins {
        return match max {
            Some(m) if scale[0] < m && (grow.x_only || scale[1] < m) => {
                [scale[0] + step, scale[1] + grow.y_step.unwrap_or(0.)]
            }
            _ => [scale[0], scale[1] - spawn.shrink],
        };
    }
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
        let grown = next(&breath(3.5), [0.75, 1.], Some(3.5), false, false);
        assert!((grown[0] - 0.785).abs() < 1e-6 && (grown[1] - 1.01).abs() < 1e-6);
        let capped = next(&breath(3.5), [3.5, 1.4], Some(3.5), false, false);
        assert_eq!(capped, [3.5, 1.4]);
        // A cascaded breath keeps the parent's maxScale 0 and never grows.
        assert_eq!(
            next(&breath(0.), [0.75, 1.], Some(0.), false, false),
            [0.75, 1.]
        );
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
        let grown = next(&orb, [0.5; 2], Some(1.5), false, false);
        assert!(grown.iter().all(|s| (s - 0.53).abs() < 1e-6), "{grown:?}");
    }

    #[test]
    fn a_surge_grows_while_both_are_under_its_cap_and_thins_otherwise_until_its_height_is_gone() {
        let surge = Spawn {
            grow: Some(Grow {
                step: 0.0925,
                y_step: Some(0.0725),
                max: Some(1.),
                thins: true,
                ..Grow::default()
            }),
            shrink: 0.1,
            ..Spawn::default()
        };
        let frames: Vec<[f32; 2]> = std::iter::successors(Some([0.2, 1.55]), |&scale| {
            Some(next(&surge, scale, Some(1.), false, false))
        })
        .take(40)
        .collect();
        assert!(frames[6][0] == 0.2 && (frames[6][1] - 0.95).abs() < 1e-5);
        assert!((frames[7][0] - 0.2925).abs() < 1e-5 && (frames[7][1] - 1.0225).abs() < 1e-5);
        let gone = frames.iter().position(|scale| scale[1] <= 0.);
        assert_eq!(gone, Some(32));
        assert!((frames[31][0] - 1.0325).abs() < 1e-4, "{:?}", frames[31]);
    }

    #[test]
    fn a_breath_fades_by_its_height_alone() {
        let fading = next(&breath(3.5), [1.8, 1.3], Some(3.5), true, false);
        assert!(fading[0] == 1.8 && (fading[1] - 1.1).abs() < 1e-6);
        let plain = Spawn {
            shrink: 0.1,
            ..Spawn::default()
        };
        let both = next(&plain, [1., 1.], None, true, false);
        assert!(both.iter().all(|s| (s - 0.9).abs() < 1e-6));
    }
}
