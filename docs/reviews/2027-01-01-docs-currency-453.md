# Docs review at v0.30.453: what is current, codes with titles, and how much has to be read

Sent by the owner on 1 January 2027: "Please work through this docs review. Let's get docs file tightened
up - the goal is dev QoL - you!" Carried out in v0.30.456 (D-107 (Short live records, full histories)).

## What it says, and what was found

| Claim | Found | Done |
| --- | --- | --- |
| `units.md` says at its head that nothing was adopted, and at its foot that it was | True | Head rewritten; moved |
| `roadmap.md` buries the plan under old notes | True: 514 lines, 62 KB | 55 lines; the whole old page is in the [archive](../archive/roadmap_to_v455.md), unchanged |
| README's rough edges stop at v0.30.308 | True | Replaced by where it stands now |
| `historical_benchmarks.md` lists gaps that were filled | True for two: a British table, and figures a program can read | A note at its head. The text and the targets are untouched, as they need the owner's approval |
| The results index is out of order, its table from v0.30.294 | True | Newest first, held by a test; the packs as in R-067 and R-062, and the scores of R-086 to R-091 |
| Primers look like live pages | True | In `docs/primers/`, each with a line at its head |
| Neither table has a title, though titles are asked for | True | Every D- and Q- has one title, in its table and in its heading; a test compares them |
| Cells of 800 words, early errors first | True: the longest ran to 4,500 characters, some 750 words | Rows rewritten with what holds now; the story is kept, word for word, in the history |
| Statuses out of date, "under test" on about 25 rows | True | Four words allowed: `in force`, `trial, off`, `rejected`, `superseded by`. Of those the review names, D-041 and D-044 were rejected, D-063 was replaced, and D-076 is off and not to be used |
| Closed questions among the open | True: 40 were answered, 7 by its count | Moved to a table of their own with what closed each |
| Reading the three records costs 42,000 to 58,000 tokens | About right: 157 KB with `settings.md` | See below |
| The first bundle is some 620 KB, and could be 210 | **Too low:** it was 2,000 KB, and the engine with its tests, tools and packs is some 900 KB by itself | 1,120 KB without the app |
| 48 connector tools take 40,000 tokens of every turn | Plausible; not ours to change from here | For the owner: switch off connectors this work does not use |

## Done differently

- **Short rows for all decisions,** not full text for the newest 25: one rule is easier to keep, and a
  test can hold it.
- **The results index got the same split** ([readings](../results/readings.md)), as its cells had grown
  the same way.
- **No version in the status line.** "Updated through v0.30.453" would be wrong at the next commit.
- **A test for links** and for the roadmap's length, which the review did not ask for.
- The app went into a bundle of its own. The owner had said "Keep as is" of the bundle at v0.30.371;
  this review asks for the split and is the newer word. To undo it, put the line for the app back
  under "The engine" in `tools/bundle-source.sh`.

## Sizes, in KB

| Page | Before | Now | The rest is in |
| --- | --- | --- | --- |
| `open_questions.md` | 80 | 17 | `open_questions_history.md` |
| `decisions.md` | 54 | 15 | `decisions_history.md` |
| `roadmap.md` | 62 | 4 | `archive/roadmap_to_v455.md` |
| `results/README.md` | 43 | 32 | `results/readings.md` |
| **Read at the start of work** (roadmap, open questions) | 142 | 21 | |
| First bundle | 2,047 | 1,120 | the app (680), old results beyond two, histories |
