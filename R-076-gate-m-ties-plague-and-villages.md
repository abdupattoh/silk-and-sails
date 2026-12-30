# R-076: Gate M: villagers tied to the land and towns that turn people away, over plague past care, more villages with room to found more, crafts in their market towns, prices from half to twice by wealth, the candidate and dated deaths, 8 maps, 1400 to 1870; compare R-075

- Build: v0.30.389, commit 0f65b5d
- Command: `target/abl/scorecard trials/bonds/b_strict.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
laid under both sides: trials/settlement/d_small_towns.toml
laid under both sides: trials/settlement/f_crafts_in_market_towns.toml
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
laid under both sides: trials/deaths/e_plague_as_in_history.toml
laid under both sides: trials/deaths/g_plague_past_care.toml
laid under both sides: trials/settlement/g_room_for_villages.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.14  ±  0.02   with change   -0.02 ±  0.01, up on 4, down on 4  (noise)
food needs met                                98.16% ±  0.23   with change   +0.46 ±  0.25, up on 6, down on 2  (noise)
other needs met                               63.50% ±  1.32   with change   +1.53 ±  0.81, up on 6, down on 2  (noise)
hungry towns a year                            0.02  ±  0.01   with change   +0.03 ±  0.05, up on 2, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         64.95% ±  0.99   with change   +7.66 ±  0.78, up on 8, down on 0
largest town over the median                  16.62x ±  0.93   with change   -9.51 ±  1.07, up on 0, down on 8
grain price, dearest over cheapest month       1.33x ±  0.01   with change   +0.03 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.77  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
poorest tenth of towns, food                  93.31% ±  0.58   with change   -1.81 ±  0.73, up on 2, down on 6
cloth wanted that was had                     74.76% ±  1.66   with change   +0.31 ±  1.15, up on 4, down on 4  (noise)
tools wanted that were had                    78.74% ±  1.77   with change   +3.47 ±  1.51, up on 6, down on 2
hold filled, loaded traders on the way        66.63% ±  1.08   with change   +4.71 ±  0.98, up on 8, down on 0
other needs by value, food left out           69.63% ±  1.41   with change   +1.65 ±  1.01, up on 7, down on 1  (noise)
coin Gini among households                     0.73  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
work: farming and fishing                     41.36% ±  0.78   with change   +6.22 ±  0.58, up on 8, down on 0
work: industry, mining, forestry              21.81% ±  0.49   with change   -6.25 ±  0.53, up on 0, down on 8
work: services and carrying                   36.83% ±  0.49   with change   +0.03 ±  0.35, up on 5, down on 3  (noise)
born a year per 1,000                         34.38  ±  0.09   with change   +0.16 ±  0.12, up on 5, down on 3  (noise)
died of hunger a year per 1,000                1.85  ±  0.22   with change   -0.52 ±  0.23, up on 1, down on 7
died of sickness and calamity per 1,000        0.44  ±  0.27   with change   -0.15 ±  0.26, up on 7, down on 1  (noise)
died otherwise a year per 1,000               25.62  ±  0.06   with change   -0.22 ±  0.07, up on 0, down on 8
people in towns of 5,000 and more             34.14% ±  1.12   with change   -9.95 ±  1.27, up on 0, down on 8
largest town, thousands                       60.15  ±  2.91   with change  -30.69 ±  4.05, up on 0, down on 8
grain price between towns, p90 over p10        3.46x ±  0.08   with change   +0.12 ±  0.15, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.33  ±  0.08   with change   +0.34 ±  0.09, up on 8, down on 0
food needs met                                96.30% ±  0.18   with change   +0.65 ±  0.28, up on 6, down on 2
other needs met                               64.80% ±  1.40   with change   -2.24 ±  0.98, up on 1, down on 7
hungry towns a year                            0.46  ±  0.06   with change   -0.25 ±  0.08, up on 2, down on 6
first towns deserted                           7.33% ±  1.59   with change   -6.90 ±  1.46, up on 0, down on 8
people in the country                         47.10% ±  1.12   with change   +0.86 ±  1.96, up on 5, down on 3  (noise)
largest town over the median                  40.82x ±  2.46   with change  -17.55 ±  2.28, up on 0, down on 8
grain price, dearest over cheapest month       1.76x ±  0.06   with change   -0.41 ±  0.09, up on 0, down on 8
coin inequality (Gini)                         0.73  ±  0.01   with change   +0.04 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  94.55% ±  0.44   with change   -3.35 ±  0.56, up on 0, down on 8
cloth wanted that was had                     64.06% ±  1.57   with change  +10.96 ±  1.01, up on 8, down on 0
tools wanted that were had                    64.53% ±  2.11   with change  +13.64 ±  2.38, up on 8, down on 0
hold filled, loaded traders on the way        63.03% ±  1.35   with change  +10.71 ±  1.20, up on 8, down on 0
other needs by value, food left out           63.26% ±  1.36   with change   +5.84 ±  0.51, up on 8, down on 0
coin Gini among households                     0.69  ±  0.01   with change   +0.06 ±  0.02, up on 7, down on 1
work: farming and fishing                     34.33% ±  0.54   with change   +5.04 ±  0.72, up on 8, down on 0
work: industry, mining, forestry              31.59% ±  0.92   with change   -4.37 ±  1.29, up on 1, down on 7
work: services and carrying                   34.08% ±  1.10   with change   -0.68 ±  0.76, up on 3, down on 5  (noise)
born a year per 1,000                         33.62  ±  0.08   with change   +0.39 ±  0.11, up on 7, down on 1
died of hunger a year per 1,000                3.79  ±  0.20   with change   -0.85 ±  0.18, up on 1, down on 7
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.01 ±  0.02, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.44  ±  0.03   with change   +0.03 ±  0.04, up on 4, down on 4  (noise)
people in towns of 5,000 and more             50.74% ±  1.05   with change   -9.07 ±  1.68, up on 0, down on 8
largest town, thousands                      127.00  ±  6.07   with change   -0.36 ± 10.28, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        2.69x ±  0.13   with change   +0.72 ±  0.24, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.38  ±  0.08   with change   +0.63 ±  0.11, up on 8, down on 0
food needs met                                95.53% ±  0.45   with change   +0.32 ±  0.36, up on 6, down on 2  (noise)
other needs met                               65.30% ±  1.91   with change   -1.28 ±  2.22, up on 3, down on 5  (noise)
hungry towns a year                            0.59  ±  0.19   with change   -0.06 ±  0.17, up on 4, down on 4  (noise)
first towns deserted                          12.50% ±  2.20   with change  -12.07 ±  2.30, up on 0, down on 8
people in the country                         45.29% ±  1.53   with change   -1.01 ±  1.72, up on 3, down on 5  (noise)
largest town over the median                  43.01x ±  4.99   with change  -22.24 ±  4.72, up on 0, down on 8
grain price, dearest over cheapest month       1.46x ±  0.05   with change   -0.24 ±  0.06, up on 1, down on 7
coin inequality (Gini)                         0.74  ±  0.01   with change   +0.08 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  93.60% ±  0.57   with change   -4.89 ±  0.76, up on 0, down on 8
cloth wanted that was had                     63.80% ±  3.02   with change   +4.91 ±  2.76, up on 5, down on 3  (noise)
tools wanted that were had                    62.63% ±  3.20   with change  +10.99 ±  2.79, up on 8, down on 0
hold filled, loaded traders on the way        65.68% ±  1.77   with change   +6.62 ±  1.79, up on 7, down on 1
other needs by value, food left out           63.55% ±  2.84   with change   +3.58 ±  2.64, up on 4, down on 4  (noise)
coin Gini among households                     0.70  ±  0.01   with change   +0.10 ±  0.01, up on 8, down on 0
work: farming and fishing                     33.46% ±  0.88   with change   +5.93 ±  1.40, up on 7, down on 1
work: industry, mining, forestry              34.58% ±  1.64   with change   -3.66 ±  1.30, up on 2, down on 6
work: services and carrying                   31.96% ±  1.21   with change   -2.26 ±  0.74, up on 0, down on 8
born a year per 1,000                         33.49  ±  0.19   with change   +0.16 ±  0.16, up on 5, down on 3  (noise)
died of hunger a year per 1,000                4.33  ±  0.44   with change   -0.40 ±  0.35, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.04 ±  0.01, up on 6, down on 2
died otherwise a year per 1,000               25.55  ±  0.03   with change   -0.09 ±  0.03, up on 2, down on 6
people in towns of 5,000 and more             52.72% ±  1.63   with change   -7.11 ±  2.04, up on 2, down on 6
largest town, thousands                      134.39  ± 10.68   with change  +22.48 ± 18.56, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        2.77x ±  0.11   with change   +0.29 ±  0.27, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            2.32  ±  0.14   with change   +1.14 ±  0.21, up on 8, down on 0
food needs met                                95.44% ±  0.20   with change   -0.31 ±  0.17, up on 2, down on 6  (noise)
other needs met                               64.55% ±  1.97   with change   -1.81 ±  2.02, up on 2, down on 6  (noise)
hungry towns a year                            0.83  ±  0.08   with change   +0.70 ±  0.17, up on 8, down on 0
first towns deserted                          13.36% ±  2.16   with change  -13.36 ±  2.16, up on 0, down on 8
people in the country                         36.90% ±  0.91   with change   -2.70 ±  0.85, up on 1, down on 7
largest town over the median                  37.90x ±  3.47   with change   -4.14 ±  2.15, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.34x ±  0.05   with change   -0.04 ±  0.06, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.73  ±  0.01   with change   +0.04 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  91.89% ±  0.24   with change   -3.68 ±  0.55, up on 0, down on 8
cloth wanted that was had                     60.75% ±  2.37   with change   -0.03 ±  2.26, up on 3, down on 5  (noise)
tools wanted that were had                    62.87% ±  2.83   with change   +2.87 ±  2.65, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        65.45% ±  1.95   with change   +1.35 ±  1.99, up on 6, down on 2  (noise)
other needs by value, food left out           61.25% ±  2.28   with change   +0.01 ±  2.17, up on 3, down on 5  (noise)
coin Gini among households                     0.65  ±  0.01   with change   +0.06 ±  0.02, up on 7, down on 1
work: farming and fishing                     33.08% ±  0.78   with change   +2.23 ±  0.81, up on 8, down on 0
work: industry, mining, forestry              38.45% ±  0.98   with change   +1.47 ±  1.09, up on 5, down on 3  (noise)
work: services and carrying                   28.47% ±  1.08   with change   -3.69 ±  0.68, up on 0, down on 8
born a year per 1,000                         33.45  ±  0.06   with change   -0.14 ±  0.07, up on 2, down on 6  (noise)
died of hunger a year per 1,000                4.55  ±  0.22   with change   +0.22 ±  0.22, up on 6, down on 2  (noise)
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
died otherwise a year per 1,000               22.58  ±  0.03   with change   -0.03 ±  0.03, up on 3, down on 5  (noise)
people in towns of 5,000 and more             58.59% ±  0.77   with change   +2.08 ±  1.08, up on 5, down on 3  (noise)
largest town, thousands                      224.96  ± 20.19   with change  +87.60 ± 22.04, up on 7, down on 1
grain price between towns, p90 over p10        2.60x ±  0.12   with change   -0.06 ±  0.10, up on 2, down on 6  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            2.65  ±  0.17   with change   +1.29 ±  0.25, up on 8, down on 0
food needs met                                95.36% ±  0.24   with change   -0.40 ±  0.28, up on 1, down on 7  (noise)
other needs met                               64.86% ±  1.48   with change   -3.06 ±  1.84, up on 1, down on 7  (noise)
hungry towns a year                            0.80  ±  0.12   with change   +0.41 ±  0.23, up on 6, down on 2  (noise)
first towns deserted                          13.15% ±  2.26   with change  -13.15 ±  2.26, up on 0, down on 8
people in the country                         34.26% ±  0.70   with change   -1.97 ±  0.60, up on 1, down on 7
largest town over the median                  40.54x ±  4.30   with change   -1.01 ±  3.77, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.27x ±  0.03   with change   -0.04 ±  0.03, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.74  ±  0.00   with change   +0.03 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  91.71% ±  0.31   with change   -3.68 ±  0.49, up on 0, down on 8
cloth wanted that was had                     60.64% ±  1.83   with change   -1.28 ±  2.08, up on 3, down on 5  (noise)
tools wanted that were had                    63.00% ±  2.19   with change   +1.36 ±  2.38, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        64.81% ±  1.56   with change   +0.26 ±  1.46, up on 2, down on 6  (noise)
other needs by value, food left out           61.09% ±  1.78   with change   -1.18 ±  2.01, up on 3, down on 5  (noise)
coin Gini among households                     0.66  ±  0.01   with change   +0.04 ±  0.02, up on 7, down on 1
work: farming and fishing                     32.10% ±  0.64   with change   +1.33 ±  0.77, up on 6, down on 2  (noise)
work: industry, mining, forestry              39.85% ±  0.93   with change   +1.61 ±  1.09, up on 5, down on 3  (noise)
work: services and carrying                   28.06% ±  1.05   with change   -2.94 ±  0.66, up on 0, down on 8
born a year per 1,000                         33.41  ±  0.10   with change   -0.13 ±  0.10, up on 2, down on 6  (noise)
died of hunger a year per 1,000                4.65  ±  0.28   with change   +0.24 ±  0.31, up on 6, down on 2  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
died otherwise a year per 1,000               21.41  ±  0.04   with change   -0.07 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             61.84% ±  0.67   with change   +2.09 ±  0.66, up on 8, down on 0
largest town, thousands                      260.88  ± 22.30   with change +109.77 ± 23.26, up on 8, down on 0
grain price between towns, p90 over p10        2.63x ±  0.11   with change   +0.06 ±  0.12, up on 5, down on 3  (noise)
```
