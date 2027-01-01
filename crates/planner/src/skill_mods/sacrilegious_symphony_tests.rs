use super::NOTE;
use super::parity::{SKILL, made, made_as};
use crate::skill_sim::Spawn;

const CHANNEL: &str = "Bard_Sacrilegious_Symphony_Note_obj";
const PULSE: &str = "Bard_Sacrilegious_Symphony_obj";
const INSANITY: &str = "Bard_Sacrilegious_Symphony_Note_Insanity_obj";

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn of<'a>(made: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    made.iter().filter(|s| s.object == object).collect()
}

/// The frames the salvos go out on.
fn salvos(made: &[Spawn]) -> Vec<u32> {
    let mut frames: Vec<u32> = of(made, NOTE).iter().map(|n| n.layout[0].frame).collect();
    frames.dedup();
    frames
}

/// When and where each of the pulses comes.
fn pulses(made: &[Spawn]) -> Vec<(u32, [f32; 2])> {
    let pulse = of(made, PULSE);
    let placed = pulse.iter().flat_map(|p| p.layout.iter());
    placed.map(|p| (p.frame, p.offset)).collect()
}

#[test]
fn the_base_use_throws_five_salvos_while_its_channel_swings_then_pulses_once() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("sacrilegious symphony")
        .spawn;
    let made = made(&[]);
    let channel = of(&made, CHANNEL);
    assert_eq!(channel.len(), 1);
    assert_eq!(channel[0].life, data[0].life);
    assert_eq!(salvos(&made), [19, 39, 59, 79, 99]);
    let notes = of(&made, NOTE);
    assert_eq!(notes.len(), 25);
    let [x, y] = notes[0].layout[0].offset;
    assert!(near(x, 8.) && near(y, 0.), "{x}, {y}");
    let note = notes[0];
    assert_eq!(
        (note.speed, note.life, note.ends_on_contact),
        (6., Some(48), true)
    );
    assert_eq!(pulses(&made), [(108, [0., 0.])]);
    assert_eq!(of(&made, PULSE)[0].scale, Some([3., 3.]));
}

#[test]
fn anxiety_speeds_the_swing_so_fewer_salvos_go_out() {
    for (rank, active, out) in [(1, 99, 5), (2, 92, 4), (5, 78, 3), (8, 68, 3)] {
        let made = made(&[("symphony_of_anxiety", rank)]);
        assert_eq!(salvos(&made).len(), out, "r{rank}");
        assert_eq!(pulses(&made)[0].0, active + 1, "r{rank}");
    }
}

#[test]
fn encore_echoes_the_pulse_every_tenth_of_a_second_instead() {
    let frames: Vec<u32> = pulses(&made(&[("sacrilegious_encore", 2)]))
        .iter()
        .map(|p| p.0)
        .collect();
    assert_eq!(frames, [113, 119, 125, 131]);
}

#[test]
fn destructions_waves_move_on_along_the_aim_by_the_pulses_reach() {
    let got = pulses(&made(&[
        ("symphony_of_destruction", 1),
        ("echoing_riffs", 2),
    ]));
    assert_eq!(got.len(), 6);
    let step = 112. * 3. * 1.3;
    for (j, (frame, [x, y])) in got.into_iter().enumerate() {
        assert_eq!(frame, 108 + 30 * j as u32);
        assert!(near(x, step * j as f32) && near(y, 0.), "{j}: {x}, {y}");
    }
}

#[test]
fn spiraling_trades_the_loader_for_a_spiral_of_notes_hitting_on_their_own() {
    let made = made_as(&[("spiraling_to_insanity", 1)], 30., 0.);
    assert_eq!(made.len(), 15);
    for (i, note) in made.iter().enumerate() {
        let orbit = note.orbit.expect("an orbit");
        assert_eq!(note.object, INSANITY);
        assert!(near(orbit.radius, 8. + 16. * i as f32));
        assert!(near(orbit.at, 24. * i as f32 + 30.));
        assert!(orbit.clears && orbit.late && orbit.count == 1);
        assert_eq!((note.frame, note.life), (1, Some(180)));
    }
}
