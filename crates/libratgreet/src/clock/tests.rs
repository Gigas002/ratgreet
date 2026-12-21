use super::*;

fn at(s: &str) -> ZonedDateTime {
    s.parse().expect("a zoned date and time")
}

#[test]
fn a_manual_clock_shows_what_it_is_set_to() {
    let clock = ManualClock::new(at("2026-12-05T10:30:00+00:00[UTC]"));
    assert_eq!(clock.now(), at("2026-12-05T10:30:00+00:00[UTC]"));
    clock.set(at("2027-01-01T00:00:00+00:00[UTC]"));
    assert_eq!(clock.now(), at("2027-01-01T00:00:00+00:00[UTC]"));
}

#[test]
fn the_system_clock_moves_forward() {
    let first = SystemClock.now();
    assert!(SystemClock.now() >= first);
}
