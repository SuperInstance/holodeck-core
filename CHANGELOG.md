# Changelog

## 0.2.0

- Gauges where low is bad (`fleet_health`, `serial_rate`) alarm on low values; heading, commanded and agent count no longer show CRITICAL.
- New `GaugeStatus::Unknown` for a gauge with no reading. `update` refuses NaN and infinities and returns whether it stored.
- `tick` now raises gauge alerts and fires scripts.
- An exit to a missing room keeps the agent where it is; `min_permission` is enforced; gauge, sim, real and script need Crew.
- The map is built from the rooms. Commands are trimmed; ratings must be 1 to 5.
- Scripts, notes, mail and feedback have limits; mail already read makes room in a full mailbox.
