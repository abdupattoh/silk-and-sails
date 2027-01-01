# Records and design notes

Status: LIVE.

**This repository is the only record.** If something here disagrees with a chat,
a memory or an older document, this repository wins; if two files here
disagree, the one higher in this table wins, and the disagreement is noted in
[open_questions.md](open_questions.md).

| To know | Read | How it changes |
| --- | --- | --- |
| What the game really does now | `packs/*.toml` and the engine | by commits |
| What is switched on, since when, and why | [settings.md](settings.md) | generated; a test fails if out of step |
| What each setting means, the history it stands for, and how well founded it is | [settings_guide.toml](settings_guide.toml) | edit freely; the app shows it, and a test fails if a setting is missing |
| Why it is that way, and who decided | [decisions.md](decisions.md), one row each; in full in [decisions_history.md](decisions_history.md) | add only |
| What the shape of a rule, or a number fixed in the engine, rests on | [formulas.md](formulas.md) | with each new rule |
| Which studies there are, and what rests on each | [references.md](references.md) | generated from [references.toml](references.toml) |
| What was measured, and where we stand against history | [results/](results/README.md), newest first; in full in [readings.md](results/readings.md) | new file per experiment, never edited |
| What waits to be measured | [run_queue.txt](run_queue.txt) | worked through by `tools/run-queue.sh`; add lines, drop them once indexed |
| How a change is judged | [tuning_rubric.md](tuning_rubric.md) | only with the owner's approval |
| What history says the numbers should be | [historical_benchmarks.md](historical_benchmarks.md), and the part the app draws in [historical_benchmarks.toml](historical_benchmarks.toml) | only with the owner's approval; both together |
| What is unknown, unmeasured or unexplained | [open_questions.md](open_questions.md), only what is open; the story of each, and closed ones, in [open_questions_history.md](open_questions_history.md) | as found and as closed |
| What reviewers have claimed | [reviews/](reviews/) | claims to check, never decisions |
| What is planned | [roadmap.md](roadmap.md) | plans only, under 80 lines |
| How a part was meant to work | [primers/](primers/) | background; not what is on now |
| Old record, for history | [archive/](archive/) | frozen; never the current answer |

The histories are long: look one code up in them (`grep -A8 '^### D-060' docs/decisions_history.md`).

The copies in `llm/` hold everything here except `archive/`. Do not read them alongside this
repository (see CLAUDE.md).

## Archived build notes

In [archive/](archive/): finished design and build specs, old records and the
frozen Claude Docs. They say what was intended when written, not what is on now.

To see how the packs have changed: `git log --oneline -p -- packs/`.
