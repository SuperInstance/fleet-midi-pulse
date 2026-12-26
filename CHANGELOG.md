# Changelog
## [0.2.0]

- Swing delays the off-beat and the beat keeps its length.
- Drift correction now works against the drift instead of adding to it.
- Sleeping the `swung_interval` of `next_tick_duration` is not counted as drift.
- `set_ticks_per_beat` updates the clock interval.
- `add_point` replaces a point at the same tick and returns `false` for an unusable tempo.
- `Pulse::new` no longer lets 0 ticks or a bad tempo cause a panic; `try_new` reports them.

## [0.1.0] - 2026-06-08
### Added
- Initial release
