use super::parity::{SKILL, made};
use super::{NOVA, PYRE, SCORCHED};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn near_pair(a: [f32; 2], b: [f32; 2]) -> bool {
    near(a[0], b[0]) && near(a[1], b[1])
}

fn of<'a>(made: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    made.iter().filter(|s| s.object == object).collect()
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("pyro technician")
        .spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.life, data.ability, data.fade),
            (&made.object, made.life, made.ability, made.fade)
        );
        let (want, got) = (&data.layout[0], &made.layout[0]);
        assert!(want.frame == got.frame && near_pair(want.offset, got.offset));
        let scale = |s: &Spawn| s.scale.unwrap_or([1.; 2]);
        assert!(near_pair(scale(data), scale(made)));
        let max = |s: &Spawn| s.grow.and_then(|g| g.max);
        assert_eq!(max(data), max(made));
    }
}

#[test]
fn the_player_blinks_8_px_short_and_stays_until_the_last_object_is_gone() {
    let made = made(&[("burning_surface", 3)]);
    let player = &made[0];
    assert_eq!(player.object, "Player_obj");
    assert!(near_pair(player.layout[0].offset, [152., 0.]));
    // The ground: 60 × 1.45 Steps from frame 1 and 2 more till Alarm_10.
    assert_eq!(player.life, Some(87 + 2));
}

#[test]
fn covering_the_stage_grows_every_nova() {
    let made = made(&[("covering_the_stage", 5), ("circle_of_burning", 1)]);
    let max: Vec<Option<f32>> = of(&made, NOVA).iter().map(|s| s.grow?.max).collect();
    assert_eq!(max.len(), 2);
    assert!(
        max.iter().all(|m| m.is_some_and(|m| near(m, 1.85))),
        "{max:?}"
    );
}

#[test]
fn circle_of_burning_rolls_once_for_all_its_novas_on_the_dummy() {
    let rolled = made(&[("circle_of_burning", 2)]);
    let circle = of(&rolled, NOVA)[1];
    assert_eq!((circle.chance, circle.layout.len()), (Some(0.5), 4));
    assert!(
        circle
            .layout
            .iter()
            .all(|p| near_pair(p.offset, [160., 0.]))
    );
    assert!(circle.share.is_some_and(|s| near(s, 1.66)));
    let sure = made(&[("circle_of_burning", 5)]);
    assert_eq!(of(&sure, NOVA)[1].chance, Some(1.));
}

#[test]
fn the_pyres_fan_out_12_px_round_the_landing_and_only_the_first_hits() {
    let made = made(&[("traveling_pyre", 2)]);
    let pyres = of(&made, PYRE);
    assert_eq!(pyres.len(), 4);
    let at: Vec<[f32; 2]> = pyres.iter().map(|s| s.layout[0].offset).collect();
    for (got, want) in at
        .iter()
        .zip([[164., 0.], [152., -12.], [140., 0.], [152., 12.]])
    {
        assert!(near_pair(*got, want), "{at:?}");
    }
    let hitting: Vec<bool> = pyres.iter().map(|s| !s.ability).collect();
    assert_eq!(hitting, [true, false, false, false]);
    let alone: Vec<Spawn> = made.iter().filter(|s| s.object == PYRE).cloned().collect();
    assert_eq!(parity::play(SKILL, &alone, 1).hits, [3]);
}

#[test]
fn burning_surfaces_ground_lasts_longer_with_each_rank() {
    let life = |rank| of(&made(&[("burning_surface", rank)]), SCORCHED)[0].life;
    let lives: Vec<Option<u32>> = (1..=6).map(life).collect();
    let want = [69, 78, 87, 96, 105, 114].map(|t| Some(t + 2));
    assert_eq!(lives, want);
}
