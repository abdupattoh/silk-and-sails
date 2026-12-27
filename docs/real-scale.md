# Real-scale populations: review of the owner's design note

Status: agreed; the town drawing and the engine guards are done, the trial pack is next.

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
3. One small real-scale pack beside the others, for one region, to find the rural
   share that feeds its towns. Convert the rest only when it holds.
