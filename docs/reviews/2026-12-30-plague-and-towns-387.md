# Review at v0.30.387: plague, deadly towns and the urban share, and what was found

Sent by the owner. Checked at v0.30.387 against the code. "Tried" means 4 maps with one
history each, not recorded: a hint, not a result.

| Point | Checked | Done |
| --- | --- | --- |
| Dated misfortunes are sound; plague set by crisis deaths, not by the people it leaves, is the right way | Agreed | - |
| `trials/town_air.toml` also kills those without a roof, who are villagers | **True.** Half of all villagers in 1450 against 2% in the great towns (Q-058) | A file of its own without it, `trials/deaths/f_great_towns.toml` |
| Count crowding from 180 heads at 0.006, or the great towns collapse | **Likely.** Tried from 100 heads before this came: people fell to 0.63 times by 1600, 28% of the first towns deserted, as in R-004 (Textile machines and sewers) | **Set to 180, and it holds** once people are tied to the land: 0.94 against 1.03 times by 1500, the greatest town 32,000 (history 15,000 to 35,000) |
| Even with sewers, 81% of the deaths of crowding stay in 1870 | **True** (0.96 x 0.92 x 0.92) | New: `work.crowding_deaths`, off; sewers spare 0.75 in the trial |
| Plague halves in great towns only: wells from 80 heads, monasteries from 350, physicians for towns that can pay | **True:** 0.8 x 0.85 x 0.7 = 0.48 against 1 in a village, for deaths and for catching it | New: `event.past_care`, off; `trials/deaths/g_plague_past_care.toml` |
| `founding.max_towns` 40 stops every founding in a world that opens with 58 | **True,** and ruins count, so that none is settled again. The other worlds reach 40 by 1700 too (R-060, Machines and freight) | `trials/settlement/g_room_for_villages.toml`, 90 |
| Villages that grow past 5,000 are counted as towns | True of the count in `measures.rs`; how much of the 54% it makes was not measured | `trials/settlement/h_many_small_villages.toml`: 65 villages of 25 to 45 heads, crafts from 75 |

## Found besides

- **One farming household feeds too many:** 40% of the work is on the land about 1400 and 37%
  about 1700, against 57 to 75% and 46 to 64%. Tried at 5 a day for 7.4: farming +7 points,
  services -10, growth slower, all toward history; but hunger doubles and 9 points more live
  in towns, as poorer villagers leave.
- **Ties to the land are the strongest lever on towns.** `bonds/b_strict.toml` over the same:
  towns of 5,000 and more 46% to 31%, deaths of hunger 4.1 to 1.8 in 1,000, farming +4, cloth
  +14 and tools +19 points, the grain swing 2.38 to 1.70. R-057 (Bonds on moving) comes next.

## The review's cures together, to 1500 on 4 maps (tried, not recorded)

| Laid over villages, crafts and plague | People, times 1400 (history 1.20-1.30) | In towns of 5,000 and more | Greatest town | First towns deserted |
| --- | --- | --- | --- | --- |
| nothing more | 1.41 | 50% | 92,000 | 3.4% |
| room for villages | 1.31 | 51% | 94,000 | 3.9% |
| and plague past care, small villages | 0.93 | 48% | 74,000 | 13.5% |
| and ties to the land | 1.03 | 35% | 46,000 | 0.3% |
| and crowding from 180 heads at 0.006 | 0.94 | 30% | 32,000 | 1.0% |

Towns fill by people moving in, not by how villages are counted. Plague past care at 0.5 a year
took too many, so `g_plague_past_care.toml` has 0.3. R-076 (Gate M: ties, plague and villages)
judges it, without the small villages.
