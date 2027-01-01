//! One target's hit map as the game's damage objects keep it (METODA rule 20, `tick_hits`), moved
//! out of skill_sim.rs.

/// After a contact a damage object checks collision again only every 3 frames.
const CHECK_EVERY: u32 = 3;

#[derive(Default)]
pub(crate) struct HitClock {
    tick: f32,
    cooldown: u32,
    pub(crate) hit_map: bool,
}

impl HitClock {
    /// One active frame; true when it lands a new hit.
    pub(crate) fn frame(&mut self, overlap: bool, tick_frames: f32) -> bool {
        self.cooldown = self.cooldown.saturating_sub(1);
        let mut hit = false;
        if self.cooldown == 0 && overlap {
            self.cooldown = CHECK_EVERY;
            hit = !self.hit_map;
            self.hit_map = true;
        }
        if tick_frames > 0. {
            if self.tick > 0. {
                self.tick -= 1.;
                if self.tick <= 0. {
                    self.hit_map = false;
                }
            } else {
                self.tick = tick_frames;
            }
        }
        hit
    }
}
