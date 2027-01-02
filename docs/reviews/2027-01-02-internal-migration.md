# Moving within Britain: the specification, checked

Status: LIVE. The owner sent "Computational Modeling Specification: UK Internal Migration, 1400 to 1915" at v0.30.536, a text written by an AI from some twenty-five
studies. Condensed here, each part set beside the code and, where we could, beside the study it names. None of the studies was opened for this; what was
searched for says so.

**Taken as a whole: a good map of causes, not a source of numbers.** It says pay alone does not explain who moved, which fits what we found (R-115). But most of what it
would have us code is about people our world does not have (age, sex, children, kin, a parish of settlement), and several of its numbers come with no study.

| Part | What our world does now | What we do |
| --- | --- | --- |
| Pay hoped for, times the chance of work | The same: `hope` in `people.rs` | Nothing |
| News fades with distance; people go to larger and nearer places | The same, within `hear_days` | Nothing |
| **Living costs more in town,** by 25 to 30% about 1830 | **Left out:** hope is in coin, whatever bread and rent cost there | The best of the proposals. Into Q-106 (Who moves, and why); built if London or the towns still miss once wool and mills are right |
| Towns are deadly and crowded, worth 7 to 15% of pay | Left out | With the one above, as one number |
| Settlement laws 1662 to 1865, certificates, removal | Left out | As one dated factor on `moving.answer`, a marked guess, and only if a miss asks for it |
| Relief holds labourers in the south, 1795 to 1834 | Relief is paid by parish; no allowance for children | Parked: it changes where the poor live, which we do not score |
| Half of all moves are for marriage, kin or a house | Left out | Not built: they go both ways and mostly under 5 km, inside one of our places, so they cancel out |
| People go back: 3 to 5 moves for each that lasts | Only what lasts is moved | Not built. To remember when our moves are set beside a count of all moves |
| Serfs, 1400 to 1500; vagrants, 1495 to 1662 | Left out | Parked with the years before 1700 |
| A share for each destination by multinomial logit | Flows by gap in pay, size and nearness | Not taken: with a term for every place, more places on a map mean more people moving, so each map would need its own numbers |

**Numbers checked.**

- **Holds:** the countryside lost over 4 million people from 1841 to 1901, 3 million of them to towns [ref: long-2005], by a search summary. A check for the years after 1850.
- **Agrees with ours:** towns of 5,000 had 21% in 1750 and 28% in 1800; ours has 27.8% for 1800, from another book of the same writer.
- **Does not fit:** "0.30 to 0.43 fewer movers for each Irish arrival", given to Williamson 1990 and Boyer 1994. A study of Britain in 1982 to 2000 has a third to two thirds
  [ref: hatton-tani-2003], and the wording, "UK regional displacement benchmarks", sounds like that kind of study. Not to be used for 1846.
- **Not comparable:** "20% lived in towns in 1400" must count every small town. Ours, 5 to 8%, is for places of 5,000 and more.
- **Wanted, as found in no summary:** pay 70% higher in town about 1830, and 33 to 50% after living costs [ref: williamson-1990]. The gap is real by his other papers; the size is unchecked.
- **With no study named, so guesses:** rejection at the town gate 0.35 to 0.65, removal 0.15 to 0.30, the 0.35 for young women, a search 2.5 times as wide in dearth, and every weight in the code.
- **One clash inside it:** a quarter of those lost to the countryside went overseas, and four fifths of emigrants left from towns. Both can be true only if many went to a town first.

**What it is most useful for now:** two checks that need no new rule. Is pay in our towns some 70% above the villages about 1830? And do 4 million, or 0.86 million for our land, leave the
country from 1841 to 1901?

**Why not more of it now.** Our largest miss of 1800 is that towns hold 40% for 28. Brakes on moving would slow the towns, but would keep the same people on the land, where there are
already enough. In England about 40% of all people were neither on the land nor in such a town: they spun, wove, mined and smithed in villages. So the fault is likelier where
our crafts sit than in who moves: Q-123 (Towns fill too fast after 1750).
