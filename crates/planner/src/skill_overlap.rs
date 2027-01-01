//! Whether a simulated object's collision mask, turned and scaled, covers the dummy's circle.
use crate::hitbox::{self, HitObject, Mask};
use crate::skill_sim::DUMMY_RADIUS;

/// Whether a pixel of the dummy's circle falls on the object's collision mask.
pub(crate) fn overlaps(
    object: &HitObject,
    scale: [f32; 2],
    pos: [f32; 2],
    angle: f32,
    dummy: [f32; 2],
) -> bool {
    if scale[0] <= 0. || scale[1] <= 0. {
        return false;
    }
    let reach = object.reach * scale[0].max(scale[1]) + DUMMY_RADIUS as f32 + 1.;
    if object.reach > 0. && (dummy[0] - pos[0]).hypot(dummy[1] - pos[1]) > reach {
        return false;
    }
    let (sin, cos) = angle.to_radians().sin_cos();
    let mask = object.mask.as_deref().and_then(hitbox::mask);
    let r = DUMMY_RADIUS;
    (-r..=r).any(|j| {
        (-r..=r).any(|i| {
            if i * i + j * j > r * r {
                return false;
            }
            let (wx, wy) = (dummy[0] + i as f32 - pos[0], dummy[1] + j as f32 - pos[1]);
            // Undo GameMaker's turn (counter-clockwise, y down), then the scale.
            let x = (wx * cos - wy * sin) / scale[0] + object.origin[0];
            let y = (wx * sin + wy * cos) / scale[1] + object.origin[1];
            match (mask, object.bounds) {
                (Some(mask), _) => on_mask(mask, x - object.at[0], y - object.at[1]),
                (None, Some([x0, y0, x1, y1])) => {
                    (x0..x1 + 1.).contains(&x) && (y0..y1 + 1.).contains(&y)
                }
                (None, None) => false,
            }
        })
    })
}

fn on_mask(mask: &Mask, x: f32, y: f32) -> bool {
    if x < 0. || y < 0. {
        return false;
    }
    let col = x as u16;
    mask.rows.get(y as usize).is_some_and(|runs| {
        runs.as_chunks::<2>()
            .0
            .iter()
            .any(|&[start, end]| start <= col && col < end)
    })
}
