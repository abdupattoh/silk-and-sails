# People and families: design

Status: PRIMER. Background, as intended when written; some figures are old. What is on now: [settings.md](../settings.md).

Stages 1 and 2, named households and a family to follow, are built; the rest is a proposal.

**Aim.** Pick a family on day one and watch what becomes of it: who stays on the
land, who is apprenticed, who marries into the next town, who goes to sea and
does not come back, who takes orders, who grows rich.

## The one decision that shapes the rest

The economy counts people: a town has so many, so many in each trade, so many
born and died this year. Two ways to give them names:

| | Register (proposed) | Agents |
|---|---|---|
| Who decides how many are born, die, move, change trade | the economy, as now | each person |
| Who decides which ones | a family register | each person |
| Effect on the economy and its tuning | none | rewrite and retune |
| Cost | work at events only | every person, every day |
| A gifted child changes a town's output | no | yes |

**Proposed: the register.** The economy says "Ackerfeld lost one and two left the
farms for the bakery"; the register says it was old Grete, and that Hans and his
cousin took up the ovens. Its random numbers are its own, so a world runs the
same with families on or off, and a test can hold it to that. Its head counts
must always equal the economy's, which is a second test.

Later, single effects can be let back into the economy (a master's skill, a
merchant family's capital), each behind its own setting.

## What is kept

- **Person:** given name, byname, sex, born, died and of what, mother, father,
  spouse, home town, house, calling, standing (honour), events.
- **Household:** the people under one roof, its head, its purse share.
- **Family:** a line of descent with a name, however far it spreads.
- **Chronicle:** dated events. Everyone's recent ones are kept; a followed
  family's are kept for good. The other long dead are dropped to save memory.

A shipped 1400 world has some thousands of people, which is small for this.

## How the counts become people

| The economy says | The register picks |
|---|---|
| A birth | a married woman of childbearing age; twins at a set chance; rarely an unmarried mother |
| A death | by age: infants and the old most; in hunger the poor first; flood, fire and piracy by where people are |
| A group moves town | unmarried youths, or a whole household if it is hungry |
| Hands move between trades | the young first, as apprentices; children tend to follow parents |
| A trader is lost or starts | a named person takes the cart or the ship |

Marriage is the register's own business. A bride who moves to the next village is
matched by someone moving the other way, or counted among the economy's own
movers, so that head counts stay true.

Staying put is the common case: most children of farmers farm. That is what makes
the ones who leave worth following.

## Names, words and odds, from files

As with asset sets, a culture brings its own, and can change with the century:

```toml
# assets/people/central_europe.toml
[[period]]
from = 0
female = ["Adelheid", "Grete", "Kunigunde", "Mechthild"]
male = ["Konrad", "Hans", "Ulrich", "Dietmar"]
byname = ["patronym", "trade", "village"]   # how surnames arise

[period.says]
born = "{name} was born to {mother} and {father}."
lost_at_sea = "{name} sailed from {town} and did not return."

[period.odds]           # the knobs; pack values, not code
twins = 0.012
born_outside_marriage = 0.03
takes_orders = 0.02
```

Birth and death rates stay where they are, in the pack.

## Callings

| Calling | Needs | Stage |
|---|---|---|
| Any existing trade or service (baker, porter, watchman, physician) | nothing new | 1 |
| Apprentice, journeyman, master | guild training, already in the engine | 2 |
| Trader, sailor | the traders already on the map | 3 |
| Owner (newly rich) | the owners already in each town | 3 |
| Beggar | the poorhouse already there | 3 |
| Priest, monk, nun | a church living or monastery: new building | 3 |
| Scholar | a university in a large port: new building | 3 |
| Sheriff, fireman and the like | a new public post each | 4 |

A new value chain adds its trade to the first row by itself.

## Honour and shame

A number for each person, and one for the family that fades over generations.
Events move it by amounts set in the people file: a master's ticket, alms given,
a child out of wedlock, debt, begging, holding a post. It affects whom one can
marry and which posts are open. It does not touch prices or output.

## On screen

- A card on each house: who lives there, their ages and work.
- **Follow a family:** choose any household; its members are marked in town and
  on the map, and news of them appears as it happens.
- A family tree, living and dead, and a chronicle, lettered in the period's hand
  like the building cards.

A year passes in about three seconds at 120 days a second, if the machine keeps
up, so a lifetime takes a few minutes and a game can span several generations.

## Stages

Each ends with something to look at.

1. **Named households.** Names, ages, births, deaths, work; house cards list who
   lives there.
2. **A family to follow.** Marriage, inheritance, apprenticeship, moves; the tree
   and the chronicle.
3. **Callings.** Seafaring and trade on real vehicles, owners and beggars, then
   church and university buildings.
4. **Odds and honour.** The knobs, twins, births outside marriage, public posts,
   standing.

## Too big?

Not if it stays a register. Stages 1 and 2 are moderate and touch the engine in
only a few places (births, deaths, moves, trade changes). Stage 3 is the largest,
because it needs new buildings and posts. The agent route would be too big now.

The main risk is age: the economy has no ages today, so the register must invent
a believable spread at the start and can only choose *who* dies, not how many.
If children and the old should change how many can work, that is an economy
change, for later.

## Open questions

1. Watch only, or may the player decide things (who marries, who is apprenticed)?
   Proposed: watch only at first.
2. One family chosen at the start, or any family at any time? Proposed: any, with
   one pinned as yours.
3. How frank about the age? Medieval infant deaths were very high. Proposed: show
   them, plainly worded.
4. Should lords and the very rich have families too? Proposed: yes, from stage 3.
