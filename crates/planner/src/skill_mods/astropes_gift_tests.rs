use super::parity::made;
use super::{BOLT, EYE, PULSE, STORM};

/// What the swing's hit makes, by object.
fn made_by(ranks: &[(&str, u32)]) -> Vec<&'static str> {
    let swing = made(ranks).remove(0);
    let objects = swing.procs.iter().map(|p| p.spawn.object.as_str());
    let known = [BOLT, STORM, PULSE, EYE];
    objects
        .map(|object| known.into_iter().find(|k| *k == object).expect(object))
        .collect()
}

#[test]
fn the_storm_takes_the_bolts_place_and_the_eye_takes_every_place() {
    assert_eq!(made_by(&[]), [BOLT]);
    assert_eq!(made_by(&[("astropes_revenge", 1)]), [BOLT, BOLT]);
    let storm = [("thundering_storm", 1), ("astropes_revenge", 5)];
    assert_eq!(made_by(&storm), [STORM]);
    let pulse = [("thundering_storm", 1), ("surging_stormbolt", 1)];
    assert_eq!(made_by(&pulse), [STORM, PULSE]);
    let all = [
        ("astropes_revenge", 5),
        ("surging_stormbolt", 3),
        ("thundering_storm", 3),
        ("eye_of_storm", 1),
    ];
    assert_eq!(made_by(&all), [EYE]);
}

#[test]
fn the_pulse_grows_from_32_px_to_its_widest_and_revenge_strikes_once_the_bolt_ends() {
    let swing = made(&[("surging_stormbolt", 2), ("astropes_revenge", 1)]).remove(0);
    let pulse = &swing.procs[2].spawn;
    let grow = pulse.grow.expect("the pulse grows");
    assert_eq!(pulse.scale, Some([1.; 2]));
    assert_eq!(grow.max, Some(222. / 32.));
    assert_eq!(pulse.life, Some(32));
    let [first, again] = [&swing.procs[0], &swing.procs[1]];
    assert_eq!([first.spawn.frame, again.spawn.frame], [15, 42]);
    assert!((again.chance - 0.04).abs() < 1e-6);
}
