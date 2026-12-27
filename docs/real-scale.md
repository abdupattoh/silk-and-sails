# Real-scale populations: review of the owner's design note

Status: the town drawing, the engine guards and a food trial are done. Bulk transport does not yet work at real scale.

The note proposes real headcounts (about 95,000 people in 1400), one unit of goods
as a barrel of 100 meals, and towns drawn with up to 3,000 houses.

## Sound

- **Barrels** keep prices and vehicle counts readable.
- **Drawing big towns** (culling, a layout grid, hover on one house, a wall round
  the old core) is independent of the engine and can be built first.
- **Lots in proportion** when buying and loading, moving in larger groups, a cap on
  named households, and working cash that grows with a workshop.
- **Coin that grows with people** is already in (`[mint]`).

## To settle before converting the packs

1. **Too few country people.** Its 1400 map is three ports of 12,000 to 22,000,
   six market towns of 2,500 to 5,000 and 18 to 23 villages of 500 to 1,200: about
   four people in five live in towns. In 1400 it was nearer one in ten, and here
   village farms have little to spare. Such a map would starve. It needs many more
   villages, or a village that stands for a whole district.
2. **Farm output.** It says 0.085 barrels a farmer a day is 8.5 meals. Grain is 65
   meals a barrel in its own table, which makes 5.5. Today's figure is 4.8, so the
   change is still about 15% richer, which should be chosen on purpose.
3. **Not only pack numbers.** Some amounts are fixed in code (workshop cash,
   opening household coin) and others are tuned to today's scale (least stock,
   stalls, lords' wants, service rates). Test thresholds would move too.
4. **Results will change** with proportional lots, so they cannot be checked bit
   for bit.
5. **Tolls.** A toll in proportion to bulk does not help grain, which takes more
   room than cloth or furs. A toll by value was tried and made no clear difference.

## Suggested order

1. **Done.** The town drawing: up to 3,000 roofs, the wall round the oldest 450,
   suburbs outside it, only what is in view drawn. A town of 200,000 is laid out
   in about 13 ms. Still to do from the note: town dots and roofs on the map, and
   a family for every house pointed at.
2. **Done.** The engine guards: lots in proportion past about 200 units, parties
   of at least a five-hundredth of a town, opening coin and workshop cash as
   `[market]` settings, and at most 1,000 households of one town written down.
3. **Done: the trial.** `tools/real_scale.py` writes `trials/real_1400.toml`, one
   great port of 12,000, three market towns of 3,000 and 40 villages of 800.

## What the trial showed (40 years, one seed)

| Villages | People at start / end | Share in villages | Largest town at end | Grain price |
|---|---|---|---|---|
| 10 | 28,000 / 20,000 | about 30% | 8,700 | 37 to 83 (scarce) |
| 20 | 36,000 / 33,000 | about 45% | 8,100 | about 8 |
| 40 | 53,000 / 50,000 | about 60% | 10,200 | about 6 |
| 80 | 86,000 / 76,000 | about 75% | 10,200 | about 6 |

- **Food holds.** From 20 villages up, towns and villages are about 90 to 100% fed
  and grain keeps its price. No place is deserted.
- **It is still not the historical balance.** Villages hold 60 to 75% of people
  where 80 to 90% would be usual, and towns still grow much of their own grain.
- **Towns do not grow.** The port loses a sixth or more, as in today's packs.
- **No bulk transport.** After 20 years a cog carries 20 to 40 barrels of 1,500
  and a barge 13 to 31 of 250, though their owners have the coin. The likely
  reasons, not yet measured: markets hold little to sell, there is one great
  port, and the markets over the sea take only a few barrels a day.

## Next

1. Make big loads worth carrying: several ports, larger markets over the sea, and
   see what limits a load at each purchase.
2. Then convert the packs and regions, the tests, and how population is shown
   (map dots, walled towns, barrels in the labels).
