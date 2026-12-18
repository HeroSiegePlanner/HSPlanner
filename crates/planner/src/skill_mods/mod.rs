//! What the build changes about one use of a skill in the preview: its subskills and the stats
//! that stretch or widen it. Each skill whose modifiers are modelled has its own module.
use crate::hitbox::{self, SkillStats};
use crate::skill_sim::Spawn;
use hsplanner_build::BuildSnapshot;
use hsplanner_engine::calc::data;
use hsplanner_engine::calc::skills::{AttackSkillDamageBreakdown, SkillDamageBreakdown};
use hsplanner_engine::calc::stats::ComputedStats;
use hsplanner_engine::calc::types::{AppliedStateValue, SubskillEffectSpec, SubskillNodeSpec};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

mod absolute_mayhem;
mod age_proliferation;
mod annihilation;
mod armageddon;
mod asteroid;
mod astropes_gift;
mod avalanche;
mod black_hole;
mod blazing_trail;
mod blender;
mod blizzard;
mod blood_bolts;
mod blood_surge;
mod bombardment;
mod bone_barrage;
mod bone_fragments;
mod bone_storm;
mod bouncing_grenade;
mod breath_of_fire;
mod breath_of_ice;
mod brutalizing_slash;
mod bullet_hell;
mod butcher;
mod butchers_hook;
mod caustic_spearhead;
mod chain_rip;
mod chain_swing;
mod chain_trap;
mod charge;
mod circle_of_guardians;
mod comet;
#[cfg(test)]
mod coverage_tests;
mod crazy_grapple;
mod crowd_dive;
mod death_from_above;
mod demon_slayer;
mod demons_calling;
mod demonspawn;
mod fast_slices;
mod fire_nova;
mod fireball;
mod flash_freeze;
mod freezing_leap;
mod frost_sunder;
mod frozen_boulder;
mod furious_strike;
mod headbanger;
mod heavy_ball;
mod hydra;
mod impale;
mod inferno_slash;
mod jotunn;
mod leap;
mod leaping_ambush;
mod lunar_orbit;
mod madness_control;
mod marksman;
mod melee;
mod moshpit_massacre;
mod necromancer;
mod nomad;
mod noxious_strike;
mod orb_of_frost;
mod paladin;
#[cfg(test)]
mod parity_tests;
mod phoenix_flight;
mod pirate;
mod plague_doctor;
mod portal_of_ice;
mod possessed_bullet;
#[cfg(test)]
mod proc_odds;
mod progenies_of_the_great_cataclysm;
mod prophet;
mod pyro;
mod pyro_technician;
mod rebound;
mod redneck;
mod retiarius_net;
mod sacrilegious_symphony;
mod samurai;
mod sand_guardians;
mod scorching_aura;
mod scorching_whip;
mod serrated_chains;
mod shaman;
mod shield_lancer;
mod shredder_trap;
mod slaying_riffs;
mod slice_of_shadows;
mod slicing_throw;
mod solar_dash;
mod solar_flare;
mod spearnage;
mod spinal_tap;
mod storm_dash;
mod stormweaver;
mod submerged_knives;
mod supernova;
mod temporal_heroes;
mod the_big_boom;
mod thunder_fury;
mod trigger_finger;
mod tsunami;
#[cfg(test)]
mod use_frames_tests;
mod viking;
mod visceral_growl;
mod volcano;
mod white_mage;

/// Every modelled skill, the older classes' table first and then one table per class module.
const TABLES: [&[Modelled]; 15] = [
    MODELLED,
    marksman::MODELLED,
    necromancer::MODELLED,
    nomad::MODELLED,
    paladin::MODELLED,
    pirate::MODELLED,
    plague_doctor::MODELLED,
    prophet::MODELLED,
    redneck::MODELLED,
    samurai::MODELLED,
    shaman::MODELLED,
    shield_lancer::MODELLED,
    stormweaver::MODELLED,
    viking::MODELLED,
    white_mage::MODELLED,
];

const MODELLED: &[Modelled] = &[
    ("black_hole", "exo", black_hole::apply, &[]),
    ("asteroid", "exo", asteroid::apply, &[]),
    ("tsunami", "exo", tsunami::apply, &[]),
    ("supernova", "exo", supernova::apply, &[]),
    ("scorching_whip", "exo", scorching_whip::apply, &[]),
    ("lunar_orbit", "exo", lunar_orbit::apply, &[]),
    (
        "solar_flare",
        "exo",
        solar_flare::apply,
        &["burst_of_power"],
    ),
    ("solar_dash", "exo", solar_dash::apply, &[]),
    ("fireball", "pyromancer", fireball::apply, &[]),
    ("breath_of_fire", "pyromancer", breath_of_fire::apply, &[]),
    ("hydra", "pyromancer", hydra::apply, &[]),
    ("comet", "pyromancer", comet::apply, &["molten_aftershock"]),
    ("fire_nova", "pyromancer", fire_nova::apply, &[]),
    ("volcano", "pyromancer", volcano::apply, &[]),
    ("armageddon", "pyromancer", armageddon::apply, &[]),
    ("inferno_slash", "pyromancer", inferno_slash::apply, &[]),
    ("phoenix_flight", "pyromancer", phoenix_flight::apply, &[]),
    ("blazing_trail", "pyromancer", blazing_trail::apply, &[]),
    ("scorching_aura", "pyromancer", scorching_aura::apply, &[]),
    ("breath_of_ice", "jotunn", breath_of_ice::apply, &[]),
    ("avalanche", "jotunn", avalanche::apply, &[]),
    (
        "frozen_boulder",
        "jotunn",
        frozen_boulder::apply,
        &["demolishing_frostone"],
    ),
    ("orb_of_frost", "jotunn", orb_of_frost::apply, &[]),
    ("blizzard", "jotunn", blizzard::apply, &["crackling_ice"]),
    ("flash_freeze", "jotunn", flash_freeze::apply, &[]),
    ("frost_sunder", "jotunn", frost_sunder::apply, &[]),
    ("freezing_leap", "jotunn", freezing_leap::apply, &[]),
    ("portal_of_ice", "jotunn", portal_of_ice::apply, &[]),
    ("furious_strike", "butcher", furious_strike::apply, &[]),
    (
        "brutalizing_slash",
        "butcher",
        brutalizing_slash::apply,
        &[],
    ),
    ("chain_rip", "butcher", chain_rip::apply, &[]),
    ("slicing_throw", "butcher", slicing_throw::apply, &[]),
    ("butchers_hook", "butcher", butchers_hook::apply, &[]),
    ("chain_swing", "butcher", chain_swing::apply, &[]),
    ("submerged_knives", "butcher", submerged_knives::apply, &[]),
    ("blender", "butcher", blender::apply, &[]),
    ("spinal_tap", "demonspawn", spinal_tap::apply, &[]),
    ("impale", "demonspawn", impale::apply, &[]),
    ("bone_fragments", "demonspawn", bone_fragments::apply, &[]),
    ("bone_barrage", "demonspawn", bone_barrage::apply, &[]),
    ("blood_bolts", "demonspawn", blood_bolts::apply, &[]),
    ("blood_surge", "demonspawn", blood_surge::apply, &[]),
    ("bone_storm", "demonspawn", bone_storm::apply, &[]),
    ("trigger_finger", "demon_slayer", trigger_finger::apply, &[]),
    (
        "absolute_mayhem",
        "demon_slayer",
        absolute_mayhem::apply,
        &[],
    ),
    (
        "possessed_bullet",
        "demon_slayer",
        possessed_bullet::apply,
        &[],
    ),
    ("bullet_hell", "demon_slayer", bullet_hell::apply, &[]),
    ("demons_calling", "demon_slayer", demons_calling::apply, &[]),
    ("shredder_trap", "demon_slayer", shredder_trap::apply, &[]),
    (
        "slice_of_shadows",
        "demon_slayer",
        slice_of_shadows::apply,
        &[],
    ),
    ("fast_slices", "demon_slayer", fast_slices::apply, &[]),
    ("spearnage", "amazon", spearnage::apply, &[]),
    ("leaping_ambush", "amazon", leaping_ambush::apply, &[]),
    ("death_from_above", "amazon", death_from_above::apply, &[]),
    ("storm_dash", "amazon", storm_dash::apply, &[]),
    ("caustic_spearhead", "amazon", caustic_spearhead::apply, &[]),
    ("noxious_strike", "amazon", noxious_strike::apply, &[]),
    ("astropes_gift", "amazon", astropes_gift::apply, &[]),
    ("rebound", "amazon", rebound::apply, &[]),
    ("thunder_fury", "amazon", thunder_fury::apply, &[]),
    ("headbanger", "bard", headbanger::apply, &[]),
    ("visceral_growl", "bard", visceral_growl::apply, &[]),
    ("pyro_technician", "bard", pyro_technician::apply, &[]),
    ("crowd_dive", "bard", crowd_dive::apply, &[]),
    ("slaying_riffs", "bard", slaying_riffs::apply, &[]),
    (
        "sacrilegious_symphony",
        "bard",
        sacrilegious_symphony::apply,
        &[],
    ),
    (
        "progenies_of_the_great_cataclysm",
        "bard",
        progenies_of_the_great_cataclysm::apply,
        &[],
    ),
    ("moshpit_massacre", "bard", moshpit_massacre::apply, &[]),
    ("sand_guardians", "illusionist", sand_guardians::apply, &[]),
    (
        "circle_of_guardians",
        "illusionist",
        circle_of_guardians::apply,
        &[],
    ),
    (
        "age_proliferation",
        "illusionist",
        age_proliferation::apply,
        &[],
    ),
    (
        "temporal_heroes",
        "illusionist",
        temporal_heroes::apply,
        &[],
    ),
    ("serrated_chains", "marauder", serrated_chains::apply, &[]),
    ("heavy_ball", "marauder", heavy_ball::apply, &[]),
    ("annihilation", "marauder", annihilation::apply, &[]),
    ("retiarius_net", "marauder", retiarius_net::apply, &[]),
    ("chain_trap", "marauder", chain_trap::apply, &[]),
    ("crazy_grapple", "marauder", crazy_grapple::apply, &[]),
    ("madness_control", "marauder", madness_control::apply, &[]),
    ("the_big_boom", "marauder", the_big_boom::apply, &[]),
    ("bombardment", "marauder", bombardment::apply, &[]),
    ("bouncing_grenade", "marauder", bouncing_grenade::apply, &[]),
];

/// A modelled skill: its id, its class, how its modifiers rewrite one use's spawns, and the nodes
/// whose whole-cast bonus it rolls per cast while the engine averages it into the hit. Nodes
/// whose damage the game keeps to their own objects carry `ownDamage` in the data instead.
type Modelled = (
    &'static str,
    &'static str,
    fn(&[Spawn], &Tree) -> Vec<Spawn>,
    &'static [&'static str],
);

/// Learned subskill ranks of the previewed skill, by node id, and the build's stats that stretch it.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Mods {
    ranks: BTreeMap<String, u32>,
    /// Skill Duration % from outside the skill's subtree.
    pub duration_pct: f32,
    /// Scale the build's size stats add to an object that takes the size bonus.
    pub size_bonus: f32,
    /// Share of the hit in the skill's elemental part: all of a spell's, part of an attack's.
    pub elemental: f32,
    /// Share of an attack's other part that its weapon bonus adds.
    pub weapon_bonus: f32,
}

impl Default for Mods {
    fn default() -> Self {
        Self {
            ranks: BTreeMap::new(),
            duration_pct: 0.,
            size_bonus: 0.,
            elemental: 1.,
            weapon_bonus: 0.,
        }
    }
}

impl Mods {
    /// The learned nodes of `skill_id` among the build's `skill:node` ranks.
    pub(crate) fn of(skill_id: &str, subskill_ranks: &HashMap<String, u32>) -> Self {
        let prefix = format!("{skill_id}:");
        let ranks = subskill_ranks
            .iter()
            .filter(|(_, rank)| **rank > 0)
            .filter_map(|(key, rank)| Some((key.strip_prefix(&prefix)?.to_owned(), *rank)))
            .collect();
        Self {
            ranks,
            ..Self::default()
        }
    }

    /// What the build changes about `skill_id`: nothing unless its modifiers are modelled, else
    /// its nodes, the Skill Duration and the size bonus the calculation gave it.
    pub(crate) fn for_build(
        skill_id: &str,
        snapshot: &BuildSnapshot,
        computed: Option<&ComputedStats>,
    ) -> Self {
        if !models(skill_id) {
            return Self::default();
        }
        let mut mods = Self::of(skill_id, &snapshot.subskill_ranks);
        if let Some(computed) = computed {
            // A NaN would miss the timeline cache on every frame and restart the loop.
            let finite = |value: f64| if value.is_finite() { value as f32 } else { 0. };
            let stats = SkillStats::new(snapshot, computed, skill_id);
            mods.duration_pct = finite(stats.shared("skill_duration"));
            mods.size_bonus =
                finite(hitbox::preview(snapshot, computed, skill_id).map_or(0., |p| p.bonus));
        }
        mods
    }

    pub(crate) fn rank(&self, node: &str) -> u32 {
        self.ranks.get(node).copied().unwrap_or(0)
    }
}

/// Whether `skill_id`'s use follows the walking player rather than the standing one.
pub(crate) fn player_walks(skill_id: &str, mods: &Mods) -> bool {
    skill_id == "blazing_trail" && blazing_trail::player_walks(mods)
}

/// Whether the preview follows this skill's modifiers.
pub(crate) fn models(skill_id: &str) -> bool {
    modelled(skill_id).is_some()
}

fn modelled(skill_id: &str) -> Option<&'static Modelled> {
    TABLES
        .into_iter()
        .flatten()
        .find(|(id, ..)| *id == skill_id)
}

/// Frames from one use to the next of a skill its own timer repeats, an aura's pulse, or that
/// a channel holds until it is cast again.
pub(crate) fn pulse_frames(skill_id: &str, mods: &Mods) -> Option<usize> {
    let frames = match skill_id {
        "scorching_aura" => scorching_aura::pulse_frames(&tree(skill_id, mods, 0)),
        "blood_surge" => blood_surge::held_frames(&tree(skill_id, mods, 0))?,
        "bone_storm" => bone_storm::held_frames(&tree(skill_id, mods, 0))?,
        "crematus" => plague_doctor::crematus_held_frames(&tree(skill_id, mods, 0))?,
        _ => return None,
    };
    Some(frames as usize)
}

/// Uses to replay, raised to whole turns of a skill whose casts carry state from one to the next
/// or roll on their own before their objects exist.
pub(crate) fn casts(skill_id: &str, mods: &Mods, uses: u64) -> u64 {
    let turn = match skill_id {
        "lunar_orbit" => lunar_orbit::CASTS,
        "solar_flare" => solar_flare::CASTS,
        "solar_dash" => solar_dash::CASTS,
        "fireball" => fireball::CASTS,
        "breath_of_fire" => breath_of_fire::CASTS,
        "hydra" => hydra::CASTS,
        "comet" => comet::CASTS,
        "fire_nova" => fire_nova::CASTS,
        "volcano" => volcano::CASTS,
        "armageddon" => armageddon::CASTS,
        "inferno_slash" => inferno_slash::CASTS,
        "phoenix_flight" => phoenix_flight::CASTS,
        "blazing_trail" => blazing_trail::CASTS,
        "scorching_aura" => scorching_aura::CASTS,
        "breath_of_ice" => breath_of_ice::CASTS,
        "avalanche" => avalanche::CASTS,
        "frozen_boulder" => frozen_boulder::CASTS,
        "orb_of_frost" => orb_of_frost::CASTS,
        "blizzard" => blizzard::CASTS,
        "flash_freeze" => flash_freeze::CASTS,
        "frost_sunder" => frost_sunder::CASTS,
        "freezing_leap" => freezing_leap::CASTS,
        "portal_of_ice" => portal_of_ice::CASTS,
        "furious_strike" => furious_strike::CASTS,
        "brutalizing_slash" => brutalizing_slash::CASTS,
        "chain_rip" => chain_rip::CASTS,
        "slicing_throw" => slicing_throw::CASTS,
        "butchers_hook" => butchers_hook::CASTS,
        "chain_swing" => chain_swing::CASTS,
        "submerged_knives" => submerged_knives::CASTS,
        "blender" => blender::CASTS,
        "spinal_tap" => spinal_tap::CASTS,
        "impale" => impale::CASTS,
        "bone_fragments" => bone_fragments::CASTS,
        "possessed_bullet" => possessed_bullet::CASTS,
        "bullet_hell" => bullet_hell::CASTS,
        "demons_calling" => demons_calling::CASTS,
        "slice_of_shadows" => slice_of_shadows::CASTS,
        "fast_slices" => fast_slices::CASTS,
        "death_from_above" => death_from_above::CASTS,
        "caustic_spearhead" => caustic_spearhead::CASTS,
        "noxious_strike" => noxious_strike::casts(mods),
        "headbanger" => headbanger::CASTS,
        "slaying_riffs" => slaying_riffs::CASTS,
        "temporal_heroes" => temporal_heroes::CASTS,
        "circle_of_guardians" => circle_of_guardians::CASTS,
        "arrow_rampage" => marksman::RAMPAGE_CASTS,
        "bone_shred" => necromancer::BONE_SHRED_CASTS,
        "meat_bomb" => necromancer::MEAT_BOMB_CASTS,
        "corpse_explosion" => necromancer::CORPSE_EXPLOSION_CASTS,
        "poison_breath" => necromancer::POISON_BREATH_CASTS,
        "raise_skeleton" => necromancer::RAISE_SKELETON_CASTS,
        "raise_skeleton_mage" => necromancer::RAISE_SKELETON_MAGE_CASTS,
        "summon_damned_legion" => necromancer::SUMMON_DAMNED_LEGION_CASTS,
        "summon_vengeful_spirit" => necromancer::SUMMON_VENGEFUL_SPIRIT_CASTS,
        "blade_strike" => nomad::BLADE_STRIKE_CASTS,
        "cloud_of_sand" => nomad::CLOUD_OF_SAND_CASTS,
        "eye_of_ra" => nomad::EYE_OF_RA_CASTS,
        "flying_scimitar" => nomad::FLYING_SCIMITAR_CASTS,
        "phantom_blade" => nomad::PHANTOM_BLADE_CASTS,
        "sand_carver" => nomad::SAND_CARVER_CASTS,
        "sand_gush" => nomad::SAND_GUSH_CASTS,
        "sand_tremors" => nomad::SAND_TREMORS_CASTS,
        "scimitar_charge" => nomad::SCIMITAR_CHARGE_CASTS,
        "holy_bolt" => paladin::HOLY_BOLT_CASTS,
        "holy_hammer" => paladin::HOLY_HAMMER_CASTS,
        "divine_storm" => paladin::DIVINE_STORM_CASTS,
        "ball_lightning" => paladin::BALL_LIGHTNING_CASTS,
        "vengeance" => paladin::VENGEANCE_CASTS,
        "lightning_fury" => paladin::LIGHTNING_FURY_CASTS,
        "crematus" => plague_doctor::CREMATUS_CASTS,
        "carrion_worm" => prophet::CARRION_WORM_CASTS,
        "chainsaw_slash" => redneck::CHAINSAW_SLASH_CASTS,
        "moonshine_molotov" => redneck::MOONSHINE_MOLOTOV_CASTS,
        "rogue_chainsaw" => redneck::ROGUE_CHAINSAW_CASTS,
        "tree_trunk_triumph" => redneck::TREE_TRUNK_TRIUMPH_CASTS,
        "thorned_branch" => prophet::THORNED_BRANCH_CASTS,
        "shuriken_throw" => samurai::shuriken_throw_casts(mods),
        "rock_fragments" => shaman::rock_fragments_casts(mods),
        "lance_thrust" => shield_lancer::LANCE_THRUST_CASTS,
        "crushing_lance" => shield_lancer::CRUSHING_LANCE_CASTS,
        "apocalyptic_thunder" => stormweaver::APOCALYPTIC_THUNDER_CASTS,
        "charged_bolts" => stormweaver::charged_bolts_casts(mods),
        "storm_cloud" => stormweaver::storm_cloud_casts(mods),
        "storm_bolt" => stormweaver::storm_bolt_casts(mods),
        _ => pirate::casts(skill_id).unwrap_or(1),
    };
    uses.next_multiple_of(turn)
}

/// One use's spawns with the build's modifiers; a skill without modelled modifiers keeps its data.
pub(crate) fn apply<'a>(skill_id: &str, spawns: &'a [Spawn], mods: &Mods) -> Cow<'a, [Spawn]> {
    apply_cast(skill_id, spawns, mods, 0)
}

/// The `cast`-th use's spawns with the build's modifiers.
pub(crate) fn apply_cast<'a>(
    skill_id: &str,
    spawns: &'a [Spawn],
    mods: &Mods,
    cast: u64,
) -> Cow<'a, [Spawn]> {
    let Some((_, _, rewrite, _)) = modelled(skill_id) else {
        return Cow::Borrowed(spawns);
    };
    Cow::Owned(rewrite(spawns, &tree(skill_id, mods, cast)))
}

/// A modelled skill's subskills under `mods`, for its `cast`-th use.
fn tree<'a>(skill_id: &str, mods: &'a Mods, cast: u64) -> Tree<'a> {
    let class = modelled(skill_id).map_or("", |(_, class, ..)| class);
    let nodes = data::get_skills_by_class(class)
        .iter()
        .find(|skill| skill.id == skill_id)
        .and_then(|skill| skill.subskills.as_deref())
        .unwrap_or_default();
    Tree { nodes, mods, cast }
}

/// The learned nodes of one skill, the planner values they carry and which use is cast.
struct Tree<'a> {
    nodes: &'a [SubskillNodeSpec],
    mods: &'a Mods,
    /// Uses cast before this one, for state a cast leaves to the next.
    cast: u64,
}

/// A planner value at `rank`: its base plus its per-rank step.
fn at(base: Option<f64>, per_rank: Option<f64>, rank: u32) -> f32 {
    (base.unwrap_or(0.) + per_rank.unwrap_or(0.) * f64::from(rank)) as f32
}

/// One stat of a node's effects or proc effects at `rank`, in percent.
fn of(effects: Option<&SubskillEffectSpec>, key: &str, rank: u32) -> f32 {
    effects.map_or(0., |effects| {
        let get = |map: &Option<HashMap<String, f64>>| map.as_ref()?.get(key).copied();
        at(get(&effects.base), get(&effects.per_rank), rank)
    })
}

impl Tree<'_> {
    fn learned(&self, node: &str) -> bool {
        self.mods.rank(node) > 0
    }

    fn node(&self, id: &str) -> Option<(&SubskillNodeSpec, u32)> {
        let rank = self.mods.rank(id);
        let node = self.nodes.iter().find(|node| node.id == id)?;
        (rank > 0).then_some((node, rank))
    }

    /// A planner stat summed over the learned nodes, in percent.
    fn stat(&self, key: &str) -> f32 {
        self.nodes
            .iter()
            .map(|node| node.planner_stat(key, self.mods.rank(&node.id)))
            .sum::<f64>() as f32
    }

    /// One stat of a learned node's own effects, its proc left out, in percent.
    fn own(&self, node: &str, key: &str) -> f32 {
        self.node(node)
            .map_or(0., |(node, rank)| of(node.effects.as_ref(), key, rank))
    }

    /// A learned node's proc: its chance per roll (0 to 1) and one of its effects, in percent.
    fn proc(&self, node: &str, effect: &str) -> Option<(f32, f32)> {
        let (node, rank) = self.node(node)?;
        let proc = node.proc.as_ref()?;
        let chance = at(proc.chance.base, proc.chance.per_rank, rank) / 100.;
        Some((chance, of(proc.effects.as_ref(), effect, rank)))
    }

    /// The amount of `state` a learned node's proc applies, in percent.
    fn applies(&self, node: &str, state: &str) -> f32 {
        let amount = self.node(node).and_then(|(node, rank)| {
            let states = node.proc.as_ref()?.applies_states.as_ref()?;
            states.iter().find_map(|applied| match applied {
                AppliedStateValue::Full {
                    state: name,
                    amount: Some(amount),
                    ..
                } if name == state => Some(amount.at(rank) as f32),
                _ => None,
            })
        });
        amount.unwrap_or(0.)
    }
}

/// Percent in the two additive pools that planner damage joins in a hit: skill damage and
/// of_total_damage.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Pools {
    pub skill: f64,
    pub of_total: f64,
}

impl Pools {
    /// What is left of the skill-damage and of_total_damage parts of a hit with these pools once
    /// `drawn` leaves them.
    fn left(self, drawn: Pools) -> [f64; 2] {
        let left = |pool: f64, part: f64| {
            if part == 0. || pool <= -100. {
                1.
            } else {
                ((100. + pool - part) / (100. + pool)).max(0.)
            }
        };
        [
            left(self.skill, drawn.skill),
            left(self.of_total, drawn.of_total),
        ]
    }
}

/// The hit the preview's numbers start from, without the planner damage it draws itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Hit {
    /// An attack's full hit, weapon and elemental parts, or a spell's.
    pub damage: f64,
    /// Share of it in the skill's elemental part.
    pub elemental: f32,
    /// Share of the rest that the attack's weapon bonus adds.
    pub weapon_bonus: f32,
}

impl Hit {
    /// From the engine's elemental and attack breakdowns, `drawn` taken out.
    pub(crate) fn of(
        elemental: Option<&SkillDamageBreakdown>,
        attack: Option<&AttackSkillDamageBreakdown>,
        drawn: Pools,
    ) -> Option<Self> {
        let mean = |min: i64, max: i64| (min + max) as f64 / 2.;
        let sources = elemental.map(|d| &d.extra_damage_sources);
        let sources = sources.or(attack.map(|a| &a.extra_damage_sources));
        let pools = Pools {
            skill: elemental.map_or(0., |d| {
                (d.skill_damage_min_pct + d.skill_damage_max_pct) / 2.
            }),
            of_total: (sources.into_iter().flatten())
                .filter(|source| source.label == "Subtree")
                .map(|source| source.pct)
                .sum(),
        };
        let part = elemental.map(|d| mean(d.hit_min, d.hit_max));
        let full = attack.map(|a| mean(a.combined_hit_min, a.combined_hit_max));
        let multiplier = attack.map_or(1., |a| {
            (a.weapon_multiplier_min + a.weapon_multiplier_max) / 2.
        });
        (part.is_some() || full.is_some())
            .then(|| Self::split(full, part, multiplier, pools, drawn))
    }

    /// An attack's `full` hit, or a spell's elemental `part`: skill damage reaches only the
    /// elemental part, of_total_damage every part.
    fn split(
        full: Option<f64>,
        part: Option<f64>,
        multiplier: f64,
        pools: Pools,
        drawn: Pools,
    ) -> Self {
        let [skill, of_total] = pools.left(drawn);
        let kept = part.unwrap_or(0.) * skill;
        let whole = full.map_or(kept, |full| (full - part.unwrap_or(0.)).max(0.) + kept);
        let elemental = if whole > 0. { kept / whole } else { 1. };
        let weapon_bonus = if multiplier > 0. {
            1. - 1. / multiplier
        } else {
            0.
        };
        Self {
            damage: whole * of_total,
            elemental: elemental as f32,
            weapon_bonus: weapon_bonus.max(0.) as f32,
        }
    }
}

/// Planner damage of `skill_id`'s learned nodes whose whole-cast roll the preview draws itself
/// although the engine averages it into the hit.
pub(crate) fn drawn_damage(skill_id: &str, mods: &Mods) -> Pools {
    let Some((_, class, _, drawn)) = modelled(skill_id) else {
        return Pools::default();
    };
    let skills = data::get_skills_by_class(class);
    let Some(skill) = skills.iter().find(|skill| skill.id == skill_id) else {
        return Pools::default();
    };
    let key = format!(
        "{}_skill_damage",
        skill.damage_type.as_deref().unwrap_or_default()
    );
    let nodes = skill.subskills.iter().flatten();
    let drawn_nodes = nodes.filter(|node| drawn.contains(&node.id.as_str()));
    drawn_nodes.fold(Pools::default(), |pools, node| {
        let rank = mods.rank(&node.id);
        let of_total = if node.counts_dummy_hits() {
            0.
        } else {
            node.planner_stat("of_total_damage", rank)
        };
        Pools {
            skill: pools.skill + node.planner_stat(&key, rank),
            of_total: pools.of_total + of_total,
        }
    })
}

#[cfg(test)]
#[path = "drawn_tests.rs"]
mod tests;
