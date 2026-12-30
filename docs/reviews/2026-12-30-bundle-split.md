# Proposal: two bundles, the code first

Sent by the owner at v0.30.371, with a script to drop in. Built in v0.30.372 (D-050).

| Claim or proposal | Found | Done |
|---|---|---|
| Uploads are cut before the engine, as records came first | **Right.** `guide.rs` began 2,168 KB into a file of 3,285 KB, after every document, result and trial | Code first, in the order proposed |
| Two files, with a list in the first of what is in the second | Good | `llm/silk-and-sails-records.txt` |
| First file under 550 KB | **Cannot be met whole:** the engine alone is 479 KB, the app 633 KB, tests and tools 196 KB. The file is 1,873 KB, under the size at which it was cut; the engine ends at 612 KB | Order matters more than size. The five newest results (291 KB) come last, so they are lost first |
| The guide, register and settings page repeat about 65 settings | Partly: the guide explains 341 settings, the other two about 65 | Guide and register go to the second file |
| The script as sent | Would have broken four things: `tools/version.sh` does not exist, so versions would become commit hashes; `assets/*.toml` also takes in `assets/people/`; fonts and the picture table would be put in; the commit hook would not add the second file | Same design, over the present script |
| Trials named in the run queue | The queue keeps runs that are done | Only trials of runs with no result yet |
| Move finished trials to `trials/archive/` | Not done: the commands kept in old results name these paths, and results are never edited | The second file keeps them out of the way |
