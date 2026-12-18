//! What the replay keeps while instances step (moved out of skill_sim.rs): the hitboxes, the
//! dummy, the dice, the record, and the hit map of each singleHitPackId.
use crate::hitbox::SkillHitbox;
use crate::skill_chain::chained;
use crate::skill_effects::{Dice, Effects, Proc};
use crate::skill_hops::Hops;
use crate::skill_motion::Trail;
use crate::skill_sim::{Frame, Instance, child};
use std::collections::HashMap;

pub(crate) struct Stage<'d> {
    pub(crate) hitbox: &'static SkillHitbox,
    pub(crate) dummy: [f32; 2],
    pub(crate) dice: &'d mut Dice,
    pub(crate) effects: Effects,
    pub(crate) hits: Vec<u32>,
    /// Whether each pack's objects hit the dummy since their last clear.
    packs: HashMap<u32, bool>,
}

impl<'d> Stage<'d> {
    pub(crate) fn new(hitbox: &'static SkillHitbox, dummy: [f32; 2], dice: &'d mut Dice) -> Self {
        Stage {
            hitbox,
            dummy,
            dice,
            effects: Effects::default(),
            hits: Vec::new(),
            packs: HashMap::new(),
        }
    }

    /// Hands an object its pack's hit map before it steps, so one hit lands between them.
    pub(crate) fn lend(&self, instance: &mut Instance) {
        if let Some(pack) = instance.pack {
            instance.clock.hit_map = self.packs.get(&pack).copied().unwrap_or(false);
        }
    }

    /// Keeps what an object's step did to its pack's hit map: a hit, or a clear.
    pub(crate) fn keep(&mut self, instance: &Instance) {
        if let Some(pack) = instance.pack {
            self.packs.insert(pack, instance.clock.hit_map);
        }
    }

    /// What one step of an instance leaves: its hit with its pull and procs, then what it creates
    /// on falling low and on ending.
    pub(crate) fn leaves<'a>(
        &mut self,
        frame: u32,
        instance: &mut Instance<'a>,
        step: &Frame,
        born: &mut Vec<Instance<'a>>,
    ) {
        let (spawn, dummy) = (instance.spawn, self.dummy);
        if step.hit {
            self.hits.push(frame);
            let grown = instance.grown();
            self.effects
                .hit(frame, spawn, instance.bonus, grown, instance.frostbites);
            if let Some(pull) = spawn.pull {
                self.effects.pull(frame, pull, instance.pos, dummy);
            }
            let hits = instance.course.hits();
            let piled = self.effects.pile(spawn, hits);
            let open =
                spawn.proc_hits.is_none_or(|left| hits <= left) && instance.age >= instance.cooled;
            if open {
                instance.cooled = instance.age + spawn.proc_cooldown;
            }
            for proc in Proc::of_hit(&spawn.procs, hits, piled).filter(|_| open) {
                if !self.dice.roll(proc.chance) {
                    continue;
                }
                let made = std::iter::once(&proc.spawn).chain(&proc.spawn.with);
                born.extend(
                    made.filter_map(|made| child(made, self.hitbox, instance, dummy, true)),
                );
                if proc.spawn.ends_creator {
                    instance.end = instance.age;
                }
                if let Some(pull) = proc.pull {
                    self.effects.pull(frame, pull, instance.pos, dummy);
                }
            }
        }
        let moves = instance.age.saturating_sub(1);
        if let Some(drop) = Trail::dropped(spawn, moves) {
            born.extend(child(drop, self.hitbox, instance, dummy, false));
        }
        let low = spawn.on_low.iter().filter(|_| step.low);
        born.extend(low.filter_map(|low| child(low, self.hitbox, instance, dummy, false)));
        if let Some((bounce, carry)) = step.bounce {
            let lands = Hops::lands(spawn, bounce);
            let made = lands.filter_map(|land| child(land, self.hitbox, instance, dummy, false));
            born.extend(made.map(|made| Instance { carry, ..made }));
        }
        if step.touched {
            let touches = spawn
                .on_touch
                .iter()
                .filter(|touch| self.dice.comes_up(touch));
            born.extend(
                touches.filter_map(|touch| child(touch, self.hitbox, instance, dummy, true)),
            );
        }
        if let Some(by_contact) = step.ended {
            let ends = spawn.on_end.iter().filter(|end| self.dice.comes_up(end));
            born.extend(ends.filter_map(|end| {
                child(
                    end,
                    self.hitbox,
                    instance,
                    dummy,
                    by_contact || spawn.carries,
                )
            }));
        }
        born.extend(chained(self.hitbox, instance, step.ended, dummy));
    }
}
