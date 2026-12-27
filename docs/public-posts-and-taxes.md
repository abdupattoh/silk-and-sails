# Public posts and taxes

## Public posts (jobs stage D)

A post is a `[[service]]` with `post = { per_head, bandits, stores_lost, extra_deaths }`. Each town
pays its own posts from its own purse. A full set takes the stated share off robberies on roads to
and from the town, stores lost to fire, or deaths from disease; a part-filled one takes off in
proportion.

## Taxes at three levels

All on coin households hold above `free_per_head`, a share each day (`[tax]`).

| Level | Rate (1400, 1850) | Goes to | Pays for |
|---|---|---|---|
| Town | `town_rate`, at most 10%: only what the posts cost | the town's purse | watch, fire, health |
| Lord | `lord_rate` 0.2%, 0.1% | the town's lord | their household and luxuries, besides land rent |
| Realm | `realm_rate` 1%, 0.5% | the realm's treasury | relief to hungry towns (`relief_share`); the rest to the lords |

Measured over 48 maps a pack (two seeds of 24), against the single tax before it:

| | 1400 before | 1400 after | 1850 before | 1850 after |
|---|---|---|---|---|
| Posts filled | 37% | 61% | 61% | 49% |
| Robberies a map | 821 | 764 | 51 | 51 |
| Hungry towns | about 10% | about 10% | about 2% | about 1% |

The "after" figures are one seed of 24. Not built: lords' patrols and roads, market fees, duties.
