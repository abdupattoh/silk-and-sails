# Should we calibrate on Britain? Feedback on the split proposal

The proposal, sent by the owner on 31 December and written at v0.30.409, is to tune the engine on Britain, make Central Europe a region of its own, and leave a British island map and new art for later. The owner asked for a review and for nothing to be built. This was written at v0.30.418 and is meant to go back to the reviewer.

## Verdict

**Yes to Britain as the one country we calibrate on. Not as the "next small data commit", and not by rewriting the base pack.**

Three things come first:

1. A table of British targets. **We do not have one: the people and town bands we judge by are not Britain's.**
2. A decision on what the map stands for, and where London is.
3. Mending the faults that fail for any country, which are the larger part of what is wrong today.

## The main point: our bands are not British

The proposal says to "keep our tight British benchmark bands". The farming shares are given separately for Britain. The people and town bands are for north-west and central Europe together. England's path is very different:

| People, against 1400 | Our band | England, then Britain | R-083, with diminishing returns |
| --- | --- | --- | --- |
| 1500 | 1.20–1.30 | about 1.1 | not reported |
| 1600 | 1.55–1.70 | about 2.0 | 1.35 |
| 1700 | 1.65–1.85 | about 2.5 | not reported |
| 1750 | 1.90–2.15 | about 3.0 | 2.04 |
| 1800 | 2.50–2.90 | about 4.3 | not reported |
| 1850 | 3.80–4.60 | about 8.4 | 3.91 |
| 1870 | 4.40–5.40 | about 10.6 | 4.43 |

*How the British column was made:* growth rates from Table 10 of [ref: broadberry-2012], chained from the 1400s, with the 1700s rate used for the gap between the 1690s and 1700s and the last rate carried on to 1870. The paper covers England to the 1690s and Great Britain after. It is our sum, not a printed series. A check: it gives 3.2 times from 1740 to 1860, and [ref: bouscasse-2025, page 881] has England going from 6 million to almost 20, or 3.3 times.

So the switch is not a change of label:

- **A candidate that now meets its people bands from 1750 on would have less than half of Britain's people by 1850.**
- England grew more from 1450 to 1600, about 2.2 times, than our band allows from 1400 to 1700.
- Large towns: our bands are 10–14%, 15–24% and 32–52%. The same table gives England about 8% early on, 28% by 1800, and Britain 50% in 1851. R-083 has 25% by 1850.

## Point by point

| Claim | Checked | Finding |
| --- | --- | --- |
| "90% of our math is already Britain" | Partly true | Land, diminishing returns, town deaths and the hunger check rest on English studies. But 240 of our 361 settings are guesses that belong to no country (Q-073) |
| Our 1400 density is close to England's | True | Ours is about 13 people to a square km. England had some 16 to 17 by our sum from the same paper, or a little less with Wales |
| A farming band of 22–50% in 1850 would hide a failed industrial revolution | True, and a good reason not to widen | But R-083 has **69%** on the land in 1850. That fails for Britain (22–24%) and for Germany (48–54%), so today's fault shows whichever country we pick |
| London cannot be home and abroad | True | In the pack it is a port abroad that buys our wool |
| Cheap foreign cloth idles our weavers | Direction supported | In R-063 cloth from abroad ran at up to 172 of the 180 a day it may, and weavers were up to 54% idle. That run did not test the one as cause of the other |
| Bonds should be off for Britain and on for Central Europe | Sensible, but no change for Britain | `policies.bonds` is off in every pack already, and is still under test (D-046, Q-057) |
| Germany lost 25–40% of its people in 1618–48; British dates lead the Continent by 40–70 years | Not checked | We hold no opened source for either. Both would need one before use (D-064) |
| Almost no cost in art | Plausible | Names and trade are data. Whether the Central European buildings pass for British is a matter of taste for the owner |
| Scores of 5, 9 and 3 out of 10 | Judgement | No measure behind them, so we set them aside |

## What the proposal leaves out

**1. Where is London?** Taking it out of the list of ports abroad does not put it anywhere. The map is some 28,500 square km of dry land, about a fifth of England. There are two honest choices:

- **England in small (recommended).** The map holds a fair sample of the whole country, its capital included. National averages for people, work and towns can then be used as they stand.
- **One province, London off the map.** More true to geography, but national averages no longer apply. We would need county figures, and the province would have to lose people to London.

**2. Which England is it from 1700?** The sources change from England to Great Britain about then. The table must say which it uses in each century.

**3. Britain fed itself from abroad later on.** Our ports abroad only buy grain. With a farmland ceiling taken from England's medieval peak, some 37 people to a square km, and eight times the people by 1850, both better yields and grain from overseas have to be there. R-083 shows the strain: 6.6 deaths from hunger in 1,000 a year in 1850, against 0.6 without diminishing returns.

**4. Changing the target must not become a way to fit (D-060).** Before the two newest brakes the candidate had 8.5 times the people by 1870, which looks nearer Britain. That is no reason to choose Britain, nor to drop the brakes: both rest on English sources. The reason to choose Britain is that our best sources are British, and it was true before any result was seen.

## How to do it: an overlay, not a new base pack

The proposal makes Britain the base pack and Central Europe the overlay. We advise the reverse for now:

- `packs/northern_1400.toml` stays as it is, and Britain is added as `regions/britain.toml`, as Finland and Spain are. Old results stay comparable, and the tests that load the pack do not move.
- It needs little or no engine work. Region files can rename a port abroad, and each good traded there can start and stop in a given year. One limit: a partner's price for a good is a single figure for all centuries.
- When the 1400 pack is next changed, which needs the owner's approval anyway, Britain can become the base.

## Proposed order

| Step | Work | Done when |
| --- | --- | --- |
| 0 | Owner decides: Britain or not, and England in small or a province | Recorded as a decision |
| 1 | Finish what is under way: R-084 and R-085, and mend how crowding on the land is measured (Q-079) | Rules judged against the old bands, as they were begun |
| 2 | British targets for people, towns, work, births, deaths, wages and grain prices, each from an opened source | Table approved by the owner **before any British run** |
| 3 | `regions/britain.toml`: names, trading partners, trade dates | One run beside the present candidate, same maps |
| 4 | Judge the candidate against the British table, and list the misses. Move no setting to close them | Result filed |
| 5 | Central Europe as a held-out test: bands and dates written down from sources first, then run once | Result filed |

**Why not switch at once?** Two rules are half tested, and one was found faulty today. If the target moved now, we could not tell whether a miss came from the rule or from the new country. **Why not wait long?** The farmland rules already pull towards England while the people bands pull towards the Continent, so every further month of tuning is judged against a mixed country.

## What fails for either country

These come before any fine tuning, and the split does not touch them. Figures are from R-083, with diminishing returns:

- **Grain price between towns:** 3.0 to 6.2 times, for 1.6 to 2.4 in 1400 and less later.
- **Work on the land in 1850:** 69%, for 22–24% in Britain and 48–54% in Germany.
- **Cloth met:** 44% by 1850, for at least 60%.
- **Hunger:** 6.6 deaths in 1,000 a year in 1850.

## Questions for the reviewer

1. Do you agree that the people and town bands are not British, and that a new table must come before the split?
2. England in small, or one province with London off the map? If a province, which, and what sources give its people by century?
3. Which printed series would you use for England's people from 1400 to 1870, and can you give the page?
4. What sources stand behind the 40 to 70 year lag on the Continent, and the German losses of 1618 to 1648?
5. When did Britain begin to live partly on grain from abroad, and how large was the share in 1800, 1850 and 1870?

## Sources and how far each was read

- [ref: broadberry-2012]: Tables 1 to 5 and 10, and the passages on farm output and on population. The rest was not gone through.
- [ref: bouscasse-2025]: the passages cited here.
- [ref: benchmarks-2] and [ref: benchmarks-3]: our own benchmark tables, sent by the owner. Most of the studies behind them have not been opened here.
- [R-083](../results/R-083-gate-m-diminishing-returns.md) and [R-063](../results/R-063-better-wages-only.md): our own runs.
