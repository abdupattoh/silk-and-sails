# Records and design notes

**This repository is the only record.** If something here disagrees with a chat,
a memory or an older document, this repository wins; if two files here
disagree, the one higher in this table wins, and the disagreement is noted in
[open_questions.md](open_questions.md).

| To know | Read | How it changes |
| --- | --- | --- |
| What the game really does now | `packs/*.toml` and the engine | by commits |
| What is switched on, since when, and why | [settings.md](settings.md) | generated; a test fails if out of step |
| What each setting means, the history it stands for, and how well founded it is | [settings_guide.toml](settings_guide.toml) | edit freely; the app shows it, and a test fails if a setting is missing |
| Why it is that way, and who decided | [decisions.md](decisions.md) | add only |
| What the shape of a rule, or a number fixed in the engine, rests on | [formulas.md](formulas.md) | with each new rule |
| Which studies there are, and what rests on each | [references.md](references.md) | generated from [references.toml](references.toml) |
| What was measured | [results/](results/README.md) | new file per experiment, never edited |
| What waits to be measured | [run_queue.txt](run_queue.txt) | worked through by `tools/run-queue.sh`; add lines, drop them once indexed |
| How a change is judged | [tuning_rubric.md](tuning_rubric.md) | only with the owner's approval |
| What history says the numbers should be | [historical_benchmarks.md](historical_benchmarks.md), and the part the app draws in [historical_benchmarks.toml](historical_benchmarks.toml) | only with the owner's approval; both together |
| What is unknown, unmeasured or unexplained | [open_questions.md](open_questions.md) | as found and as closed |
| What reviewers have claimed | [reviews/](reviews/) | claims to check, never decisions |
| What is planned | [roadmap.md](roadmap.md) | plans only |
| Old record, for history | [archive/](archive/) | frozen; never the current answer |

The other files in this folder are design notes. They say what was intended
when written, **not** what is built or switched on. Measurements inside them are
older than the results folder and may be out of date.

The one-file copy in `llm/` holds everything here except `archive/`. Do not read
that copy alongside this repository (see CLAUDE.md).

## Archived build notes

In [archive/](archive/): finished design and build specs, old records and the
frozen Claude Docs. They say what was intended when written, not what is on now.

To see how the packs have changed: `git log --oneline -p -- packs/`.
