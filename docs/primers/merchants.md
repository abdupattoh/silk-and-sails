# Merchants and the grain price

Status: PRIMER. Background, as intended when written; some figures are old. What is on now: [settings.md](../settings.md).

## Why grain swung over the year
The largest town's grain price went from about 30 in summer to about 100 in late
winter. Farms make less in winter, and nobody bought at harvest to sell later:
traders carry one load at a time and hold nothing. Without winter the swing all
but went (0.66 to 0.23, as a spread of the price). Troubles, news and the toll
were not the cause.

## What merchants do (crates/core/src/merchants.rs, `[merchants]` in a pack)
Towns of `from_people` or more have them, staked by the households. For each good
that keeps, they reckon the usual price over `memory_days`, buy under
`buy_below` of it, sell over `sell_above`, hold up to `hold_days` of use (more
with warehouses), and, when short and dear, send for a cargo from another town's
warehouse.

## Measured
1400 pack, largest town, eight maps, years 16 to 27:

| | without | with |
| --- | --- | --- |
| Grain by month, low to high | 32 to 106 | 17 to 21 |
| Traders waiting there | 79 | 26 |
| People in the world | 3533 | 3398 |
| Food needs met | 96.1% | 96.2% |

Forty years, ten maps: 3295 people with, 3223 without. The effect on numbers is
within the spread between maps.

Real-scale trial, one map, 40 years: 108,000 people fall to 97,100 with merchants
and 95,600 without; largest town 18,700 against 12,100; grain 2 to 4 against 7
to 26; cog loads average 71 against 51 barrels of 1,500, largest warehouse cargo
about 3,100.

## Also changed
- A trader whose home village has emptied takes the town they stand in as home.
- The tools test now adds up six maps. Without new tools grain output falls only
  about 3%, and on some maps not at all.

## Open
- Ships still mostly sail nearly empty.
- "Upkeep met 2%" seen in one large town: not looked into.
