# Working on this repository

**Never read or search `llm/`** (except `llm/VERSION.txt`). Its two text files are generated copies of
the other files, for the owner: reading them counts everything twice and may show an older build.
They are written by the commit hook; never edit them. `.ignore` keeps search tools out of them; with
plain `grep` or `find`, leave them out yourself. `silk-and-sails-source.txt` has the code and the
records in use, the most important first; `silk-and-sails-records.txt` has old results, the settings
guide, finished trials, reviews and art (D-050).

The owner reads the code through `llm/silk-and-sails-source.txt`, so it must be ready as soon as
the code is, before the slow steps.

1. Once per clone: `git config core.hooksPath tools/hooks`. Each commit then rewrites the one-file
   copy and `llm/VERSION.txt` and includes them.
2. As soon as a code change is written and passes `cargo check`: commit, push, and hand over
   `llm/silk-and-sails-source.txt`.
3. Then do the slow work: tests, measurements, `./build-web.sh`, screenshots. Commit fixes the
   same way.
4. State the version reached (`llm/VERSION.txt`) in the chat, as the first line of **every** reply,
   however short. Never leave it, or anything else the owner needs to know, to be found in the
   attached bundle or its caption.
5. Attach the latest `llm/silk-and-sails-source.txt` to **every** reply (the owner's standing request),
   after the last commit of the turn, so its version is the one you report. Attach
   `llm/silk-and-sails-records.txt` only when asked, or when the reply is about what is in it.

## Records: the repository is the only source of truth

Read [docs/README.md](docs/README.md) first. Keep every record here and nowhere
else: no Claude Docs, no private notes or memory files as a second copy. The two
former Claude Docs are frozen (copies in `docs/archive/claude-docs/`).

- **Before answering what is on, or why:** read `docs/settings.md`, `docs/decisions.md` and
  `docs/open_questions.md`. Do not answer from memory. If the reason is not written, say so and
  add a question.
- **Measuring:** run through `tools/record-run.sh`, then add the row to `docs/results/README.md`.
  Never edit an old result.
- **Judging:** `docs/tuning_rubric.md` says which gate applies. Do not change it or the benchmarks
  without the owner's approval. **Calibrate, do not fit** (D-060): an input is set by its own source,
  never by the outcome; before a pack changes, count guesses (`tools/guesses.py`), then run maps never
  seen, the regions and `trials/checks/`.
- **Every setting is explained, with its history,** in `docs/settings_guide.toml`: what it does, what
  it stands for (often many causes in one number), and how well founded it is. The app shows it. Why
  a pack, region or trial has its own value goes in that file's `[notes]`. Never call a guess sourced.
- **No conjured numbers or formulas** (D-064): look for a reference first. The shape of a rule goes in
  `docs/formulas.md` with its reference before it is committed. Where none is found, say "guess" there,
  in the trial file and in the chat, with what would settle it.
- **Every study is listed once** in `docs/references.toml` (D-066), with how far it was really read. Cite
  by id: `refs = ["id, Table 3"]` in the guide, `[ref: id, Table 3]` beside the value in a trial, a pack
  or the engine. A number fixed in the engine goes in `docs/formulas.md`. In chat, name the study.
- **Changing a pack or adding a switch:** add the decision to `docs/decisions.md`, set `since` and
  `why` in `docs/settings_register.toml`, then
  `UPDATE_RECORDS=1 cargo test -p sim-core --test suite records::`.
- **Reviews and design notes the owner sends** are condensed into `docs/reviews/`, with what was
  checked and what was found, in the same turn. A verdict given only in chat is not recorded.
- **Every decision of the owner's** goes into `docs/decisions.md` in the same step, in their words.
- **Always give the name with a code. Never a record's code alone, in the chat above all:** every
  time it is mentioned, in short notes while working, lists and tables too, not only the first time.
  Before sending, look for `D-`, `Q-` and `R-` without a name. In new text as well, follow each decision (D-),
  question (Q-), result (R-) or roadmap step with a short title in brackets, as in
  "Q-046 (Why step 5 slows population growth)". The owner should not have to look one up.
- **Anything unsure, unmeasured or half-remembered** goes into `docs/open_questions.md`.
- The repository is public: leave out names, addresses and other personal details.

## Roadmap

`docs/roadmap.md` holds plans only. Keep the active section at the top short: what is being done,
what is next, and what waits on the owner. Update it when work is done and before the next step.
Move finished and superseded entries to the archive section at the bottom, without rewording them.

## Code

In the engine, coin passes from one holder to another through `hand`, and goods bought at a
market through `buy` (`crates/core/src/books.rs`), not by changing two sums by hand.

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
