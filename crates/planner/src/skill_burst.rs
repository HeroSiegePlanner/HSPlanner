//! Visual effects an object lays out in rings round itself, as Butcher_Submerged_Knives_obj's
//! Alarm_0 (Sep 16 exe 0x147470880, L9-L0x1b) lays out its Visual_Effect_Destroy_obj knives: the
//! preview bakes them into one image a frame (skill_sprites::burst).
use image::RgbaImage;
use serde::Deserialize;

/// Rings the preview bakes at most: past them a burst runs out of the view.
const MAX_RINGS: u32 = 16;

/// Rings of copies of a layer's sprite round its object: round(width × scale / gap) rings, ring i
/// `gap` × i px out with `first` + `more` × i copies, its first `turn` × i degrees on.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Burst {
    /// Game px between rings.
    pub gap: f32,
    /// Copies on the innermost ring, all at the object.
    pub first: u32,
    /// Copies each ring adds.
    pub more: u32,
    /// Degrees each ring turns its first copy on.
    pub turn: f32,
    /// Width of the object's sprite at scale 1, which the rings fill.
    pub width: f32,
    /// Rounds the ring count up, as Demonspawn_Impale_Hitbox_obj's Alarm_0 does.
    #[serde(default)]
    pub ceil: bool,
    /// Copies each ring adds on top of what the ring before added: ring i holds first + more·i +
    /// accel·i(i − 1)/2, as Death from Above's spear rings grow by 1 + i.
    #[serde(default)]
    pub accel: u32,
    /// Degrees each copy is turned, its own image_angle.
    #[serde(default)]
    pub angle: f32,
    /// Each copy's own scale.
    #[serde(default = "super::unscaled")]
    pub size: [f32; 2],
}

impl Burst {
    /// Rings round an object of `scale` (round(sprite_width / gap), L10), as many as are baked.
    pub(crate) fn rings(self, scale: f32) -> u32 {
        let rings = self.width * scale / self.gap;
        let rings = if self.ceil {
            rings.ceil()
        } else {
            rings.round()
        };
        (rings.max(0.) as u32).min(MAX_RINGS)
    }

    /// Where each copy of `rings` rings stands from the object, y down, in the order the game
    /// makes them: ring by ring, 360 / count degrees apart (L0xe-L0x12).
    pub(crate) fn spots(self, rings: u32) -> Vec<[f32; 2]> {
        (0..rings)
            .flat_map(|i| {
                let count = self.first + self.more * i + self.accel * i * i.saturating_sub(1) / 2;
                let out = self.gap * i as f32;
                (0..count).map(move |j| {
                    let angle = 360. / count as f32 * j as f32 + self.turn * i as f32;
                    let (sin, cos) = angle.to_radians().sin_cos();
                    [cos * out, -sin * out]
                })
            })
            .collect()
    }

    /// How far the outermost of `rings` rings stands from the object.
    pub(crate) fn reach(self, rings: u32) -> f32 {
        self.gap * rings.saturating_sub(1) as f32
    }

    /// `frame` copied onto every spot of `rings` rings, the lower copies over the higher as
    /// GameMaker's depth sorts them; the object stands `reach` px right of and below the
    /// frame's own origin in it.
    pub(crate) fn lay(self, frame: &RgbaImage, rings: u32) -> RgbaImage {
        let reach = self.reach(rings);
        let mut spots = self.spots(rings);
        spots.sort_by(|a, b| a[1].total_cmp(&b[1]));
        let (w, h) = frame.dimensions();
        let side = (2. * reach) as u32;
        let mut canvas = RgbaImage::new(side + w, side + h);
        for [x, y] in spots {
            let [x, y] = [(x + reach).round() as i64, (y + reach).round() as i64];
            image::imageops::overlay(&mut canvas, frame, x, y);
        }
        canvas
    }
}

#[cfg(test)]
mod tests {
    use super::Burst;
    use image::RgbaImage;

    /// Submerged Knives' knives: 16 px rings, 4 + 2i knives turned 12° a ring, over 112 px.
    const KNIVES: Burst = Burst {
        gap: 16.,
        first: 4,
        more: 2,
        turn: 12.,
        width: 112.,
        ceil: false,
        accel: 0,
        angle: 0.,
        size: [1.; 2],
    };

    /// Impale's spikes: 30 px rings, 6 + 2i spikes turned 20° a ring, over half its 32 px sprite.
    const SPIKES: Burst = Burst {
        gap: 30.,
        first: 6,
        more: 2,
        turn: 20.,
        width: 16.,
        ceil: true,
        accel: 0,
        angle: 0.,
        size: [1.; 2],
    };

    #[test]
    fn a_knife_burst_fills_seven_rings_of_four_to_sixteen_knives() {
        assert_eq!(KNIVES.rings(1.), 7);
        let spots = KNIVES.spots(7);
        assert_eq!(spots.len(), 4 + 6 + 8 + 10 + 12 + 14 + 16);
        assert!(
            spots[..4]
                .iter()
                .all(|s| s[0].abs() < 1e-4 && s[1].abs() < 1e-4)
        );
        // The second ring's first knife: 16 px out, 12° up from the right.
        let [x, y] = spots[4];
        assert!((x.hypot(y) - 16.).abs() < 1e-4);
        assert!(((-y).atan2(x).to_degrees() - 12.).abs() < 1e-3);
        let farthest = spots.iter().map(|s| s[0].hypot(s[1])).fold(0., f32::max);
        assert!((farthest - 96.).abs() < 1e-3);
    }

    #[test]
    fn a_burst_lays_its_copies_round_the_centre_the_lowest_on_top() {
        let red = image::Rgba([255, 0, 0, 255]);
        let blue = image::Rgba([0, 0, 255, 255]);
        // A 12 × 17 copy, red but for its blue bottom row, its corner where its origin goes.
        let frame = RgbaImage::from_fn(12, 17, |_, y| if y == 16 { blue } else { red });
        let laid = KNIVES.lay(&frame, 2);
        assert_eq!(laid.dimensions(), (44, 49));
        // The innermost copies stand 16 px in from the corner.
        assert_eq!(*laid.get_pixel(16, 16), red);
        // The second ring's copy at 312°, 12 px lower, is drawn over their blue foot.
        assert_eq!(*laid.get_pixel(27, 32), red);
        // Its copy at 252°, 15 px down, is the lowest: its foot shows.
        assert_eq!(*laid.get_pixel(20, 47), blue);
    }

    #[test]
    fn a_wider_object_lays_out_more_rings_up_to_the_baked_most() {
        assert_eq!(KNIVES.rings(1.15), 8);
        assert_eq!(KNIVES.rings(1.75), 12);
        assert_eq!(KNIVES.rings(10.), 16);
        assert_eq!(KNIVES.rings(0.), 0);
    }

    #[test]
    fn an_impale_burst_rounds_its_rings_up() {
        assert_eq!(SPIKES.rings(1.), 1);
        assert_eq!(SPIKES.rings(3.), 2);
        assert_eq!(SPIKES.rings(3.75), 2);
        assert_eq!(SPIKES.rings(4.5), 3);
        assert_eq!(SPIKES.spots(2).len(), 6 + 8);
    }
}
