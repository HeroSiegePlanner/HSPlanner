use super::parity::{SKILL, made};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

const NOTE: &str = "Bard_Slaying_Riffs_obj";
const SHOCKWAVE: &str = "Bard_Progenies_Shockwave_obj";
const SMALL: &str = "Bard_Progenies_Amplifier_Small_obj";
const PULSE: &str = "Bard_Sonar_Pulse_obj";
const CORD: &str = "Bard_Progenies_Tripping_Electric_Cord_obj";

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn of<'a>(made: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    made.iter().filter(|s| s.object == object).collect()
}

fn dummy() -> f32 {
    crate::skill_sim::skill(SKILL).expect("progenies").dummy
}

#[test]
fn the_base_throws_five_notes_down_at_the_dummy_every_second() {
    let made = made(&[]);
    let notes = of(&made, NOTE);
    let frames: Vec<u32> = notes.iter().map(|n| n.layout[0].frame).collect();
    assert_eq!(frames, (5..1200).step_by(60).collect::<Vec<u32>>());
    assert!(notes.iter().all(|n| n.layout.len() == 5));
    let [x, y] = notes[0].layout[0].offset;
    assert!(near(x, dummy()) && near(y, -TARGET_ABOVE), "{x}, {y}");
    assert!(near(notes[0].heading.unwrap_or(0.), -90.));
}

#[test]
fn black_metal_adds_two_notes_a_rank_and_crushing_halves_them_into_chains() {
    let notes = |ranks: &[(&str, u32)]| of(&made(ranks), NOTE)[0].layout.len();
    assert_eq!(notes(&[("black_metals_reach", 3)]), 11);
    let crushed = made(&[("black_metals_reach", 1), ("crushing_sound_levels", 1)]);
    assert!(of(&crushed, NOTE).is_empty());
    let chains = of(&crushed, SHOCKWAVE);
    assert_eq!(chains.len(), 20);
    assert_eq!(chains[0].layout.len(), 3 * 6);
    let [x, y] = chains[0].layout[0].offset;
    assert!(near(x, dummy()) && near(y, 112. - TARGET_ABOVE), "{x}, {y}");
}

#[test]
fn orbital_shortens_the_salvos_down_to_a_tenth_of_a_second() {
    for (rank, salvos) in [(1, 25), (2, 34), (3, 50), (4, 100), (5, 200), (6, 200)] {
        let made = made(&[("orbital_soundwaves", rank)]);
        assert_eq!(of(&made, NOTE).len(), salvos, "r{rank}");
    }
}

#[test]
fn increasing_lands_its_small_amplifiers_round_the_cursor() {
    let made = made(&[("increasing_sound_levels", 3)]);
    let small = of(&made, SMALL);
    assert_eq!(small.len(), 3);
    let [x, y] = small[2].layout[0].offset;
    let (sin, cos) = 240f32.to_radians().sin_cos();
    assert!(near(x, dummy() + 132. * cos) && near(y, -TARGET_ABOVE - 132. * sin));
    let pulses = of(&made, PULSE);
    assert_eq!(pulses[0].layout.len(), 20);
    assert_eq!(pulses[0].layout[0].frame, 32);
    assert_eq!(pulses[0].scale, Some([1.; 2]));
}

#[test]
fn the_cord_forgets_its_hits_sooner_each_rank_and_from_rank_4_never() {
    for (rank, tick) in [(1, 22.5), (2, 15.), (3, 7.5), (4, 0.), (5, -7.5)] {
        let made = made(&[("tripping_electric_cord", rank)]);
        let cord = of(&made, CORD);
        assert!(near(cord[0].tick, tick), "r{rank}: {}", cord[0].tick);
    }
}
