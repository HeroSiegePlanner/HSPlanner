//! Plague Doctor's Plague Master: TalentsPlagueDoctor case 288 (Sep 16 exe) puts a
//! Plague_Doctor_Plague_Spread_obj on the cursor, whose first touch of a poisoned enemy makes a
//! Plague_Doctor_Plague_Master_obj there with its modifiers (Collision_Enemy_Parent_obj L0x1a).
//! Each hit of either rolls Pathogens' 4r % and Bulbonic Plague's 7r % for an object on the enemy
//! (ProjectileCollision16PlagueDoctor cases 752, L0x40-L0x4e, and 753, L0x52-L0x63) dealing
//! floor(the hit's damage × 25r % or 40r %) and inheriting every case but its own:
//! Plague_Doctor_Plague_Master_Pathogens_obj hits every 30 frames for 60, then shrinks 0.075 a
//! frame (Create_0, Alarm_10, Step_0); Plague_Doctor_Plague_Master_Bulbonic_obj, 1.5 big on its
//! host, every 30 frames for 135 (Create_0). A pathogen's hits may so roll the plague and the
//! plague's hits pathogens, which roll neither.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const PATHOGENS: &str = "pathogens";
const BULBONIC: &str = "bulbonic_plague";
const PATHOGENS_OBJ: &str = "Plague_Doctor_Plague_Master_Pathogens_obj";
const BULBONIC_OBJ: &str = "Plague_Doctor_Plague_Master_Bulbonic_obj";
const PERCENT: f32 = 0.01;
const TICK: f32 = 30.;
const PATHOGENS_LIFE: u32 = 60;
const SHRINK: f32 = 0.075;
const BULBONIC_LIFE: u32 = 135;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let kinds = Kinds::new(tree);
    spawns.iter().map(|spread| kinds.carried(spread)).collect()
}

/// Pathogens' and Bulbonic Plague's odds and shares of the hit that rolls them.
struct Kinds {
    pathogens: Option<(f32, f32)>,
    plague: Option<(f32, f32)>,
}

impl Kinds {
    fn new(tree: &Tree) -> Self {
        let part = |(chance, value): (f32, f32)| (chance, value * PERCENT);
        Self {
            pathogens: tree.proc(PATHOGENS, "of_total_damage").map(part),
            plague: tree.proc(BULBONIC, "splash_of_total_damage").map(part),
        }
    }

    /// `spawn` and what it makes, every hit of theirs rolling both.
    fn carried(&self, spawn: &Spawn) -> Spawn {
        let made = spawn.procs.iter().map(|proc| Proc {
            spawn: self.carried(&proc.spawn),
            ..proc.clone()
        });
        let rolled = [self.pathogens(1., true), self.plague(1., true)];
        Spawn {
            procs: made.chain(rolled.into_iter().flatten()).collect(),
            ..spawn.clone()
        }
    }

    /// Pathogens rolled by a hit dealing `share`, its hits rolling the plague when `deeper`.
    fn pathogens(&self, share: f32, deeper: bool) -> Option<Proc> {
        let (chance, part) = self.pathogens?;
        let share = share * part;
        let spawn = Spawn {
            object: PATHOGENS_OBJ.into(),
            at_enemy: true,
            share: Some(share),
            life: Some(PATHOGENS_LIFE),
            fade: (1. / SHRINK).ceil() as u32,
            shrink: SHRINK,
            tick: TICK,
            procs: deeper
                .then(|| self.plague(share, false))
                .flatten()
                .into_iter()
                .collect(),
            ..Spawn::default()
        };
        Some(proc(chance, spawn))
    }

    /// The plague rolled by a hit dealing `share`, its hits rolling pathogens when `deeper`.
    fn plague(&self, share: f32, deeper: bool) -> Option<Proc> {
        let (chance, part) = self.plague?;
        let share = share * part;
        let spawn = Spawn {
            object: BULBONIC_OBJ.into(),
            at_enemy: true,
            share: Some(share),
            life: Some(BULBONIC_LIFE),
            tick: TICK,
            procs: deeper
                .then(|| self.pathogens(share, false))
                .flatten()
                .into_iter()
                .collect(),
            ..Spawn::default()
        };
        Some(proc(chance, spawn))
    }
}

fn proc(chance: f32, spawn: Spawn) -> Proc {
    Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    }
}

#[cfg(test)]
#[path = "plague_master_parity_tests.rs"]
mod parity;
