use super::parity::{SKILL, made, made_as};
use super::{LANDING, NOTE, SATANIC_NOTE, landing};
use crate::skill_homing::point_direction;
use crate::skill_mods::charge::BELOW;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const PULSE: &str = "Bard_Slaying_Riffs_Pulse_obj";

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn notes(made: &[Spawn]) -> Vec<&Spawn> {
    made.iter().filter(|s| s.object == NOTE).collect()
}

/// How far a note starts from `from`.
fn out_of(note: &Spawn, from: [f32; 2]) -> f32 {
    let [x, y] = note.layout[0].offset;
    (x - from[0]).hypot(y - from[1])
}

#[test]
fn the_lob_is_the_skills_data_and_its_pulse_comes_where_it_lands() {
    let data = &crate::skill_sim::skill(SKILL).expect("slaying riffs").spawn[0];
    let made = made(&[]);
    let lob = &made[0];
    assert_eq!(
        (&lob.object, lob.heading, lob.speed),
        (&data.object, data.heading, data.speed)
    );
    let timeline = parity::play(SKILL, &made[..1], 1);
    let pulsing = |shapes: &Vec<crate::skill_sim::Shape>| {
        shapes
            .iter()
            .find(|s| s.object.name == PULSE)
            .map(|s| s.pos)
    };
    // Made as the lob lands, the pulse steps from the next frame.
    let first = timeline
        .frames
        .iter()
        .position(|shapes| pulsing(shapes).is_some());
    assert_eq!(first, Some(LANDING as usize + 1));
    let pos = pulsing(&timeline.frames[LANDING as usize + 1]).expect("a pulse");
    let land = landing(lob);
    assert!(near(pos[0], land[0]) && near(pos[1], land[1]), "{pos:?}");
    // 15 of the lob's 15.41 frames of flight: 97 % of the way to the cursor.
    assert!((land[0] / 160. - 0.973).abs() < 1e-3, "{land:?}");
}

#[test]
fn the_base_use_fires_one_note_from_the_bard_five_frames_after_the_landing() {
    let made = made(&[]);
    let notes = notes(&made);
    assert_eq!(notes.len(), 1);
    let heading = point_direction([0., BELOW], landing(&made[0]));
    let note = notes[0];
    assert!(near(note.heading.expect("a heading"), heading));
    assert_eq!(note.layout[0].frame, LANDING + 5);
    assert!(near(out_of(note, [0., BELOW]), 8.));
    assert_eq!(
        (note.speed, note.life, note.ends_on_contact),
        (8.125, Some(48), true)
    );
}

#[test]
fn the_sweep_moves_on_a_note_at_a_time_from_one_use_to_the_next() {
    let heading = |n| {
        notes(&made_as(&[], n, false, 0.))[0]
            .heading
            .expect("a heading")
    };
    let base = heading(0);
    assert!(near(heading(1) - base, 10.) && near(heading(2) - base, -10.));
    let echoed = made_as(&[("echoing_sound_wall", 1)], 1, false, 0.);
    let headings: Vec<f32> = notes(&echoed).iter().filter_map(|n| n.heading).collect();
    // The second use's two notes take the sweep's second and third places, 4° apart.
    assert!(near(headings[0] - base, 10. - 2.) && near(headings[1] - base, -10. + 2.));
}

#[test]
fn multipickings_volleys_leave_the_amplifier_every_6_frames_until_the_next_lands() {
    let made = made(&[("multipicking", 8)]);
    let land = landing(&made[0]);
    let notes = notes(&made);
    let frames: Vec<u32> = notes.iter().map(|n| n.layout[0].frame).collect();
    assert_eq!(frames, (0..7).map(|k| 20 + 6 * k).collect::<Vec<_>>());
    assert!(near(out_of(notes[0], [0., BELOW]), 8.));
    assert!(notes[1..].iter().all(|n| near(out_of(n, land), 8.)));
}

#[test]
fn symphony_fans_its_volleys_and_sends_all_but_the_bards_first_note_from_the_amplifier() {
    let made = made(&[("symphony_of_destruction", 1)]);
    let land = landing(&made[0]);
    let notes = notes(&made);
    // 1 + 3 volleys of 1 + 3 notes.
    assert_eq!(notes.len(), 16);
    assert!(near(out_of(notes[0], [0., BELOW]), 8.));
    assert!(notes[1..].iter().all(|n| near(out_of(n, land), 8.)));
}

#[test]
fn echoing_and_symphony_add_their_notes_and_only_the_bards_own_stay_with_him() {
    let made = made(&[("echoing_sound_wall", 1), ("symphony_of_destruction", 1)]);
    let land = landing(&made[0]);
    let notes = notes(&made);
    // 1 + 3 volleys of 1 + 1 + 3 notes.
    assert_eq!(notes.len(), 20);
    assert!(notes[..2].iter().all(|n| near(out_of(n, [0., BELOW]), 8.)));
    assert!(notes[2..].iter().all(|n| near(out_of(n, land), 8.)));
}

#[test]
fn bursting_sound_fires_only_symphonys_volleys() {
    assert_eq!(made(&[("bursting_sound", 1)]).len(), 1);
    let made = made(&[("bursting_sound", 1), ("symphony_of_destruction", 1)]);
    let land = landing(&made[0]);
    let notes = notes(&made);
    // Symphony's 3 volleys of 1 + 3 notes, all from the amplifier.
    assert_eq!(notes.len(), 12);
    assert!(notes.iter().all(|n| near(out_of(n, land), 8.)));
}

#[test]
fn satanic_notes_leaves_a_note_on_the_enemy_from_each_hitting_object() {
    let made = made(&[("satanic_notes", 2)]);
    let lob = &made[0];
    assert!(lob.procs.is_empty() && lob.on_end[1].procs.is_empty());
    let (pulse, explosion) = (&lob.on_end[0], &lob.on_end[1].on_end[0]);
    for (spawn, share) in [(pulse, 0.5), (explosion, 0.5), (notes(&made)[0], 1.)] {
        let proc = spawn.procs.last().expect("satanic notes");
        assert!(proc.once && proc.chance == 1.);
        let note = &proc.spawn;
        assert_eq!((note.object.as_str(), note.life), (SATANIC_NOTE, Some(120)));
        assert!(note.at_enemy && note.ability);
        let blast = &note.on_end[0];
        assert_eq!((blast.share, blast.scale), (Some(share), Some([2., 2.])));
    }
}

#[test]
fn splitting_sound_rolls_on_the_notes_only() {
    let made = made(&[("splitting_sound", 3)]);
    assert!(made[0].on_end[0].procs.is_empty());
    let split = &notes(&made)[0].procs[0];
    assert!(near(split.chance, 0.12));
    assert_eq!(
        (split.spawn.object.as_str(), split.spawn.share),
        (NOTE, Some(2.))
    );
    assert!(split.spawn.at_enemy && split.spawn.procs.is_empty());
}
