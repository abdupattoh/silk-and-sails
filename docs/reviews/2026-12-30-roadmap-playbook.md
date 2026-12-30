# Roadmap playbook, sent by the owner, audited by its writer at v0.30.336

Condensed by the agent, with what was checked at v0.30.340. What it proposes is
**not decided** until it has a row in [decisions](../decisions.md).

## Promoting steps 4 and 5

It would switch on in the 1400 pack `full_gain`, `any_order`, `diet`, `spend`, the
smaller services, `losses_spare_days = 7` and `deaths_per_year = 0.025`, if R-030
(Steps 4 and 5, 470 years) follows history to 1750 with other needs at 65–68%; and
the engine switches in 1850 after a 30-year check there.

- **Population: met** (1.29, 1.54, 1.84 and 2.13 times by 1500, 1600, 1700, 1750).
  Other needs were 58–70%.
- **Held back all the same:** it was written before R-031 (Steps 4 and 5, 30
  years), where the 1400 grain swing fell to 1.31, under its band of 1.55–2.25,
  which can veto. See Q-050 (Why the grain price swing shrinks).
- With promotion, drop the unused `coke blast`, Q-045.

## Causes it names, against the code

| Claim | Verdict |
| --- | --- |
| Q-048 (Why town markets are short of coin): markets hold 4 days of bread and 5 of fish; about 27% of the food they buy rots after it is paid for | Stock days and rot are as said (17.5% and 14% a day). The sum fits R-029: about 5,330 meals bought a day against 3,900 eaten. That this is why markets fall short is **being measured** |
| Ordering food for cities takes `carriage` from the market with no way to earn it back | The market does pay it (`provision.rs`); how much it matters is not measured |
| Q-047 (Why crafts are the worst fed), A: people let go by services spread over all workshop places, full or not | True (`fill_services`) |
| B: workshops weigh middle prices, not what they are paid and pay | True (`worth_making`, `prospect`) |
| C: `reserve_output = 1000` makes a 1400 shop hoard coin for inputs at full size before it pays wages | True (`kept_back`); R-014 found little effect over 30 years |
| D: crafts idle for want of inputs earn nothing that day | Likely; `wage_sweep` 0.25 is proposed for it, not yet tried |
| Q-041 (Why salt and fish imports lag): a market abroad that holds twice its opening coin sells nothing | True (`abroad_wants`, `for_sale`), and R-016 saw London and Bruges at 2.00 |
| Q-049 (Falling death rate): no public work in the 1400 pack or the continuous trial lowers normal deaths | True: `base_deaths` is set only in the 1850 pack and `trials/textile_sanitary.toml` |

Its line numbers are not those of the files.

## What it asks to be built, in order

1. **Market and craft fixes, one change a trial.** `shelf_lives = 0.25`; free
   places for those let go; true margins; `reserve_output = 1.25`. It expects
   markets short on under 25% of town-days, bakers near 4% of people, crafts fed
   94% or more. Built as `trials/bread/` (D-041).
2. **Step 6 (Supply that answers price).** `elastic_supply` on markets abroad: the
   daily amount grows with how far stock is from its aim, at most 4 times. Dated
   trials: (a) fishery: herring buss 1520, cod fleet 1650, trawlers 1815;
   (b) iron salt pans 1580, rock-salt mine 1670; (c) better sheep 1785, and raw
   cotton from 1760, or flax or foreign wool, by sea.
   *Agent's note:* `elastic_supply` alone would not lift the coin limit found for
   Q-041, so that needs its own remedy.
3. **Falling deaths by public works, never by the calendar.** `quarantine and
   dispensary` from 1735 (normal deaths −8%, epidemics −25%); `piped water and
   sewers` from 1825 (−14%, −40%). That gives 25, 23 and 19.8 per 1,000 against
   24–27 and 20–23 in the benchmarks for the two later periods.
4. **Gate M in the scorecard** (Q-035): base overlays, checkpoints within one run,
   paired errors at each.
