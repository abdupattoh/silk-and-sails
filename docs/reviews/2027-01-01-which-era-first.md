# Which era should we tune first?

Status: ANSWER to the owner's question of 1 January 2027, at v0.30.467. Advice; the order of work changes only if the owner says so.

The owner: "Evaluate too if we are working hard on an era with less data - would we do better if we
actaully focused on later eras and did our best to fix older eras with a model we felt good about that
worked from 1600-2000 for example?"

## Answer

**Yes, turn it round, with two changes to the dates.** Tune from **1700 to 1870** first, not from 1600,
and leave 1870 to 2000 until that stands, as it asks for things the world does not have. Then open in
1600 and in 1400 without tuning, and see how far off each is. Keep 1400 as a place to start playing.

## What we can check, by century

Figures we hold for England on each row of its charts, runs by the year left out.

| Row | 1400s | 1500s | 1600s | 1700s | 1800 to 1870 |
| --- | --- | --- | --- | --- | --- |
| People | 3 | filled in, then registers from 1541 | registers | registers | census |
| Births and deaths | **none** | from 1541 | yes | yes | yes |
| Share in towns, and London | **none** | 2 | 3 | 4 | 5 |
| Work on the land, crafts, services | **none** | 1 date | **none** | 2 dates | 3 dates |
| Pay, price of grain | yes | yes | yes | yes | yes |
| Cloth and metals made | yes, reckoned | yes, reckoned | yes | yes | yes |
| Wool and cloth abroad | 14 | 5 | none yet | none yet | none yet |

Our ranges for births, deaths and towns in 1400 to 1450 are our own notes with no study behind them, and
those for work are carried back from 1522. So at 1430 we have been judged mostly by numbers nobody measured.
The one sound row, people, is the one that will not come right, and its cause is in dispute among
historians too (Q-098 (Plague and trade)).

## Why 1700 and not 1600

- **Work is measured about 1700 and not about 1600,** and farm to factory is our largest error: 57% on
  the land by 1870 for 17 in England.
- **170 years for 270,** so a run costs about two thirds as much, and about a third of one from 1400.
- Plague is over. It muddied every trial of trade before then.
- 1600 is then the better **test**: near enough that the same rules should hold, and not tuned on.

## Why not to 2000 yet

After 1870 England lives on bought grain, then on electricity, oil, cars, schools, offices, pensions and small
families. Births fall from 35 in 1,000 in 1870 to 14 in 1933, and deaths from 23 to 12 [ref: wrigley-schofield-1981],
which nothing here can do; most work becomes services; money no longer follows silver. Each is work on the engine, not tuning. The data are the best of all, so
it is the right third step: to 1914 first, then on.

## What could go wrong

- **A right opening can hide a wrong world.** Opened at 40% on the land, ours may drift back to 60. That
  is the thing to look for, and the stop rule of step 5 stands: 39% or less by 1870.
- **Rules fitted to an age of markets may not hold in 1400,** with lords, bound tenants and little coin.
  Then 1400 needs its own rules with their own sources, or stays a rough sketch, and we say so on screen.
- **Stocks, tools, houses and coin in 1700** are the 1400 pack's in the first draft. Wanted: the
  inventories of the dead (Overton and others 2004), and Gregory King's reckoning of 1688.
- **Nothing is thrown away.** The dated rules, the plague work and the 1400 pack stay, and 1400 stays playable.

## Built with this answer

- `map.opens_with`: workshops open with the improvements long known by then (D-116 (A world can open later)).
- `trials/britain/u_opening_1700.toml`: England in small in 1700, from figures we hold. All 107 places find
  land, and `before_run` finds no store too small and no carrier too poor.

**The first look bears the answer out** (R-103, 4 maps, ten years, two minutes). Our largest error is there at once: 70%
on the land for 38 in England, the same 70 as in a world of 1400. Crafts have 18% for 35. London falls from a tenth of
all people to a twentieth in five years. Runs of three hours from 1400 showed the same faults mixed with all
that went before. Opened in 1700 they stand alone, can be tried in minutes, and have measured figures beside them.

## New order, if agreed

1. 1700 opening: why London shrinks and what holds 70% on the land (Q-104 (What England was in 1700)).
2. 1700 to 1750, 8 maps: does it hold still where England did?
3. 1750 to 1870: wheat, cotton, larger workshops, moving for wages; the stop rule.
4. 1600 to 1700, untuned, as a test. Then 1400 to 1600, untuned. Say how far off each is.
5. On to 1914, then 2000.
