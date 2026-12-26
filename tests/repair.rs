use fleet_midi_pulse::tempo::TempoPoint;
use fleet_midi_pulse::{Clock, Pulse, SwingConfig, TempoMap};
use std::time::Duration;

#[test]
fn swing_delays_the_off_beat_and_keeps_the_beat_length() {
    let base = Duration::from_micros(10_000);
    for tpb in 2..50u32 {
        for ratio in [0.5, 0.58, 2.0 / 3.0, 0.75] {
            let mut p = Pulse::new(120.0, tpb);
            p.swing_mut().set_config(SwingConfig::new(ratio));
            p.start().unwrap();
            let mut at = Vec::new();
            let mut now = 0.0;
            for _ in 0..tpb {
                at.push(now);
                now += p.swung_interval(base).as_secs_f64();
                p.advance();
            }
            let beat = base.as_secs_f64() * tpb as f64;
            assert!((now - beat).abs() < 1e-4, "{tpb} {ratio} {now} {beat}");
            let off = at[tpb as usize / 2];
            assert!((off - ratio * beat).abs() < 1e-4, "{tpb} {ratio} {off}");
        }
    }
}

#[test]
fn a_late_tick_shortens_the_next_one() {
    let mut c = Clock::new(Duration::from_millis(20));
    c.start();
    std::thread::sleep(Duration::from_millis(24));
    c.tick();
    assert!(c.next_tick_duration() <= Duration::from_micros(16_000));
}

#[test]
fn new_resolution_changes_the_interval() {
    let mut p = Pulse::new(120.0, 24);
    p.set_ticks_per_beat(48).unwrap();
    assert_eq!(p.next_tick_duration(), TempoMap::tick_duration(120.0, 48));
}

#[test]
fn bad_tempo_and_resolution_do_not_panic_or_spin() {
    for (bpm, tpb) in [(120.0, 0), (f64::NAN, 24), (-1.0, 24), (f64::INFINITY, 0)] {
        let mut p = Pulse::new(bpm, tpb);
        p.start().unwrap();
        p.advance();
        assert!(p.next_tick_duration() > Duration::ZERO);
    }
    assert!(TempoMap::tick_duration(f64::NAN, 24) > Duration::ZERO);
}

#[test]
fn a_point_at_the_same_tick_replaces_the_old_one() {
    let mut m = TempoMap::constant(120.0);
    m.accelerando(0, 100.0, 960, 140.0);
    assert_eq!(m.bpm_at(0), 100.0);
    m.add_point(TempoPoint::new(5, f64::NAN));
    assert_eq!(m.points().len(), 2);
}

#[test]
fn drift_correction_does_not_undo_swing() {
    let mut p = Pulse::new(120.0, 20); // 25 ms per tick
    p.swing_mut().set_config(SwingConfig::new(2.0 / 3.0));
    p.start().unwrap();
    p.advance();
    let base = p.next_tick_duration();
    let swung = p.swung_interval(base);
    assert!(swung > base);
    std::thread::sleep(swung);
    p.advance();
    // Sleeping as told is not drift, so nothing is taken off the next tick.
    assert!(p.next_tick_duration() >= Duration::from_micros(21_000));
}
