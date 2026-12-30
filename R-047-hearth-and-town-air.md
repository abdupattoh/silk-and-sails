# R-047: Country people building their own houses, then with fuel on the hearth, and with crowding and homeless deaths, over deaths dated from sources, 1400 to 1870; compare R-042

- Build: v0.30.368, commit b1929b6
- Command: `tools/try-each.sh - trials/hearth_fuel.toml trials/town_air.toml target/abl/diagnose.s21 --years 470 --window 10 --at 1450,1700,1800,1870 --seeds 4 --towns all,small,large,upland,port,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/bonds/own_hands.toml`

```text
== -

thread 'main' (6763) panicked at crates/core/examples/diagnose.rs:406:59:
the pack and what is laid over it: "unknown field `notes`, expected one of `policies`, `name`, `seed`, `luck_seed`, `style`, `scenery`, `scale`, `map`, `good`, `recipe`, `tier`, `transport`, `traders`, `work`, `market`, `roads`, `people`, `founding`, `tax`, `elite`, `seasons`, `bandits`, `labour`, `ownership`, `mint`, `haulage`, `merchants`, `provision`, `investment`, `service`, `store`, `event`, `outside`\n"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
== trials/hearth_fuel.toml

thread 'main' (6764) panicked at crates/core/examples/diagnose.rs:406:59:
the pack and what is laid over it: "unknown field `notes`, expected one of `policies`, `name`, `seed`, `luck_seed`, `style`, `scenery`, `scale`, `map`, `good`, `recipe`, `tier`, `transport`, `traders`, `work`, `market`, `roads`, `people`, `founding`, `tax`, `elite`, `seasons`, `bandits`, `labour`, `ownership`, `mint`, `haulage`, `merchants`, `provision`, `investment`, `service`, `store`, `event`, `outside`\n"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
== trials/town_air.toml

thread 'main' (6765) panicked at crates/core/examples/diagnose.rs:406:59:
the pack and what is laid over it: "unknown field `notes`, expected one of `policies`, `name`, `seed`, `luck_seed`, `style`, `scenery`, `scale`, `map`, `good`, `recipe`, `tier`, `transport`, `traders`, `work`, `market`, `roads`, `people`, `founding`, `tax`, `elite`, `seasons`, `bandits`, `labour`, `ownership`, `mint`, `haulage`, `merchants`, `provision`, `investment`, `service`, `store`, `event`, `outside`\n"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
