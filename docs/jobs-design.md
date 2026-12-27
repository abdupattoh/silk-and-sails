# Jobs and sectors: design sketch

Status: stages A and B are built. Over two sets of 12 maps, of the workforce:

| | 1400 | target | 1850 | target |
|---|---|---|---|---|
| Land work | 53 to 54% | 57% | 22 to 23% | 24% |
| Workshops and mines | 19% | 19% | 42 to 43% | 46% |
| Services | 20 to 21% | about 24% | 31 to 32% | about 31% |

Food needs met are 93% and 96 to 97%. Farm and workshop figures count workers with room to work, busy
or not; service figures count all who serve. Stages C to E are a proposal.

**Aim.** More kinds of work, so that who does what looks like its century: mostly farming early,
then industry, then services and office work.

## Today, against history

| Share of those with work | Sim, 1400 | Britain, 1381 | Sim, 1850 | Britain, 1851 |
|---|---|---|---|---|
| Agriculture (sim: all work on the land) | 50% | 57% | 38% | 24% |
| Industry (sim: all workshops) | 50% | 19% | 62% | 46% |
| Services | none | about 24% | none | about 31% |
| People with any work | 46% | | 13% | |

History is from Broadberry, Campbell and van Leeuwen; services are what is left after the other two.
The comparison is rough: the sim counts mines as land work and bakeries as industry.

46% of people with work may be about right for 1400, as children and others do not work. I have
assumed a workforce of about 45% and have not confirmed it from a source. 13% is clearly wrong.

## Proposal

**1. A workforce share.** `workforce = 0.45` of a town's people.

**2. Labour per trade.** Each recipe says what one worker makes (`per_worker`), in place of one
multiplier for every trade. A 1400 farm worker makes little, so farming needs many hands. An 1850
one makes far more.

**3. Services.** Local work that cannot be stored or carried: servants, inns, healers, teachers,
clergy, and later clerks and officials.
```toml
[[service]]
name = "inn"
workers = "innkeepers"
per_worker = 8.0                                  # households served a day
demand = { burgher = 0.2, commoner = 0.05 }       # per head, when there is coin to spare
```
Households buy services after food and goods, and more of them as they grow richer.

**4. Jobs from what already happens.**
- Building: houses, stores and roads need hands and materials to build and keep up.
- Carrying: porters and dockers, by how much is loaded and unloaded.
- Public posts: watch, clerks, firefighters, paid from taxes.

**5. The shift across centuries** should come out of the rules: better tools raise farm output, fewer
hands are needed, spare income goes to goods and then to services. Each era's file sets where it starts.

## Order of work

| Stage | What | Done when, over 12 maps |
|---|---|---|
| A | Workforce share and labour per trade | farm and industry work near the history above; food holds |
| B | Services | services near 25 to 30%; people with work near the workforce share |
| C | Building and carrying | idle building shows up as decay; busy ports employ more |
| D | Public posts | paid from tax; ties to the roadmap's fire, plague and piracy items |
| E | Shops | services and goods sold through them; needs its own design |

## Shared earnings

Today 75% of what a trade earns goes round the whole town. It stands for exactly the work this
design adds. As services arrive it should fall, so that pay follows the job. That would also make
rich and poor show clearly.

## Questions

1. Is a 45% workforce a reasonable start?
2. Should Britain's shares be the targets for both eras?
3. May the shared 75% be reduced as services replace it? I suggest yes, after stage B.

## Foods (suggested, not built)

A food earns its place if it differs in land, how well it travels, labour or risk.
- 1400: cheese for hill towns, as a compact export and a winter reserve.
- 1850: potatoes, cheap and heavy, with a blight event.
- Skip garden vegetables as traded goods.
Before adding foods, turn on demand that follows what is eaten (`novelty_share` below 1), or each
new food thins every market's stock of the others.

Keep the rules free of any one era: farm output, inputs (later fertiliser, fuel, machines) and
tools stay per-recipe settings, so that twentieth-century farming is only another pack.
