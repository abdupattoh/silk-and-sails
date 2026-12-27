# Ownership and wealth

Money here is working capital: the total is fixed. Wealth that can grow is what people own.
The plan has three kinds of owner: lords own land and take rent, owners (burghers, the middle
class) own capital and take profit, and working households own their skill and take wages.

## Built

- **Owners** are one group of households in each town with a purse that lasts. The tier named by
  `[ownership] owners` lives as this group and does no trade's work; the other households do the
  town's work and live as the other tiers.
- **Their income:** dealers' profits at the market (they bear losses first), what traders spend
  from savings and pay for vehicles, and `capital_share` of what workshops and land earn.
- **Their outlay:** food and goods of their tier, services, house upkeep, tax, and stakes for new
  traders.
- **Rent:** `land_rent` of what the land earns goes to the nearest lord, who pays household wages
  across the towns on their lands.
- Both shares are pack settings and can be changed on the page.

## Settings, and why

| | 1400 | 1850 |
|---|---|---|
| Owners | burghers, 15% | middle class, 20% |
| capital_share | 0.05 | 0.25 |
| land_rent | 0.05 | 0.05 |

Higher shares leave more coin idle and more towns hungry: 1400 with rent at 0.2 had 16 to 30% of
towns hungry, and 1850 with a capital share of 0.6 had 43%. Owners and lords have too little to
spend on. To make room, lords now pay out 5% of their purse a day (was 2%), and 1850 taxes idle
coin at 1.2% a day (was 0.4%).

## Not built

- **Investment.** Owners do not yet pay for new workshops, upgrades, stores, berths or stalls.
  This is what should let the shares rise.
- Owners' share of a town does not change with its wealth.
- No ownership of particular workshops, mines, houses or ships, and no rents on houses.
