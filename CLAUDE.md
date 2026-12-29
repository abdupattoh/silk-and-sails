# Working on this repository

The owner reads the code through `llm/silk-and-sails-source.txt`, so it must be ready as soon as
the code is, before the slow steps.

1. Once per clone: `git config core.hooksPath tools/hooks`. Each commit then rewrites the one-file
   copy and `llm/VERSION.txt` and includes them.
2. As soon as a code change is written and passes `cargo check`: commit, push, and hand over
   `llm/silk-and-sails-source.txt`.
3. Then do the slow work: tests, measurements, `./build-web.sh`, screenshots. Commit fixes the
   same way.
4. Say in your replies, regularly, which version has been reached (`llm/VERSION.txt`).

## Roadmap

The roadmap is the Claude Doc at https://claude.ai/artifact/SYDrxC4csorN8vAqq7FY6N, with a copy
in `docs/roadmap.md`. Every change to the doc is made to the copy too, in the same step.

- Keep it up to date. Update it when work is done, and before starting on the next step.
- Keep the active section at the top short: what is being done, what is next, and what waits on
  the owner.
- Move finished and superseded entries to the archive section at the bottom, without rewording
  them.

## Research record

The research record is the Claude Doc at https://claude.ai/artifact/1J2NRR92GBXQPtMUmx2qKJ, with a
copy in `docs/research_record.md`. Every finding goes into both, in the same step, as with the
roadmap.

## Tests

A test that only needs a world, not how a shipped one turns out, sets `settle_days = 0`. A test
that builds several worlds one after another uses `spread` (tests/suite/main.rs).

- `cargo test --profile fast-test` is the quick set, for use while working.
- `cargo test --profile fast-test --features sim-core/slow-tests` is every test. Run it once before handing
  over a change to the engine or to a pack. The publish workflow runs it too.
- A test that takes more than a few seconds is marked
  `#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]`.
- The tests are one program, `crates/core/tests/suite`, so that they share the cores. Name a file
  to run only its tests: `cargo test --release region::`.
- A check of how worlds turn out takes several maps, never one.
- To measure a change, write what differs as a TOML file and run
  `cargo run --release -p sim-core --example scorecard -- change.toml`. It compares map by map
  and marks as noise any difference under twice its standard error. With ten figures, one may
  pass that by chance, so look for the effect you expected. `--lucks 3` tells the land apart from
  its misfortunes. Record a change as helping only if it clears the noise.
- In `suite/economy.rs`, `pack()` opens a world without rehearsal, which is most of the cost of a
  new world. Use `shipped()` only to judge how a shipped world turns out.

The publish workflow runs the tests first, so a push that fails them does not reach the web page.
Say which tests and measurements are still pending when handing over the file.

## Research record

Results and decisions are kept in the Claude Doc at
https://claude.ai/artifact/1J2NRR92GBXQPtMUmx2qKJ.

- After work that measures something, add its result by version.
- Record each decision of the owner's, and what became of each design argument.
