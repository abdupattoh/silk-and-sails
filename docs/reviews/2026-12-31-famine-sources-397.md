# Famine sources and an audit of v0.30.397, and what was found

Sent by the owner on 31 December. Davenport's page was opened later that night; the other
papers named were not, so their wording rests on the reviewer. Runs are 4 maps of R-078's bundle, not recorded, unless said.

| Point | Checked | Done |
| --- | --- | --- |
| About 10% of the English died in 1315 to 1322; the 1% is of 1597 | **True, word for word** [ref: davenport-2024] | 0.19 in the trial keeps its source |
| Two bad harvests in a row make a famine, not one | True of the page [ref: davenport-2024]. In our worlds one year 40% short already kills 2% | Noted; the packs' bad years last 180 days and come singly |
| **Squaring the town's mean hides a hungry minority** | **True, and it mattered.** Each trade now has its own memory of hunger | Fixed. People by 1500 and 1600: 1.17 and 1.27 times, not the 1.24 and 1.56 of v0.30.397 (0.95 and 1.18 without the curve; history 1.20 to 1.30 and 1.55 to 1.70) |
| Bad harvests may kill too few | **True, by a third.** `examples/famine.rs` plays 1315 to 1317 again (40, 60 and 10% short, all towns): 6.7% die with the curve and 6.5% without, against about 10 | Q-072. 0.19 is not moved to meet it (D-060). The measured curve found next gives 8.6% (D-067) |
| Stores ride out a short harvest | In part: meals missed are 26, 49 and 7% where harvests are 40, 60 and 10% short | |
| More in large towns by 1600, as town hunger no longer stands in for the graveyard effect | With the fix, 1.75 ± 1.53 points more, so not shown | `trials/deaths/f_great_towns.toml` after R-080 |
| Plague should go by load | True. The pooled draw proposed is not needed: chances of the form 1 - exp(-x) add up to it by themselves | Built, off: `event.spread_load`. The note's 20 to 25 for a mean load is 5.4 as measured. Drivers are left out, for want of a source |
| A carrier is counted as 100 people at work | True only once its living is small: at 2 meals a day it does feed 200. So it counts as those who live from it (living x share at work) and not as the 1, 3 or 12 hands proposed | Fixed in `measures.rs`; 0.9 for 1 in the packs, so services read a little lower than in results before v0.30.398 |
| The panel shows deaths without the curve | True | Fixed, and a slider added |
| Gardens gave 10 to 20% of a labourer's food (Muldrew 2011, Dyer 1989); gleaning 5 to 15% of grain (Humphries 1990) | Not read here [ref: muldrew-2011], [ref: dyer-1989], [ref: humphries-1990] | Q-071: a source at last. Next to build |
