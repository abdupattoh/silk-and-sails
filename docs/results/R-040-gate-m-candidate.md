# R-040: Gate M: the 1400 candidate against the pack as it is, 8 maps, 1400 to 1870

- Build: v0.30.351, commit bcef500
- Command: `target/abl/scorecard.s12 trials/owners/candidate.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2
food needs met                                96.49% ±  0.22   with change   -0.30 ±  0.19, up on 3, down on 5  (noise)
other needs met                               53.28% ±  1.34   with change   +8.79 ±  0.92, up on 8, down on 0
hungry towns a year                            0.52  ±  0.09   with change   -0.07 ±  0.07, up on 3, down on 3  (noise)
first towns deserted                           0.93% ±  0.61   with change   -0.46 ±  0.46, up on 0, down on 1  (noise)
people in the country                         43.30% ±  0.83   with change   -0.27 ±  1.18, up on 3, down on 5  (noise)
largest town over the median                  10.49x ±  0.61   with change   +2.61 ±  1.04, up on 6, down on 2
grain price, dearest over cheapest month       2.01x ±  0.09   with change   -0.26 ±  0.06, up on 0, down on 8
coin inequality (Gini)                         0.80  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6  (noise)
poorest tenth of towns, food                  90.59% ±  0.38   with change   +0.27 ±  0.50, up on 4, down on 4  (noise)
cloth wanted that was had                     66.83% ±  1.75   with change   -5.26 ±  2.16, up on 2, down on 6
tools wanted that were had                    42.51% ±  0.56   with change  +24.14 ±  3.52, up on 8, down on 0
hold filled, loaded traders on the way        70.19% ±  0.56   with change   -3.50 ±  1.03, up on 1, down on 7
other needs by value, food left out           61.10% ±  1.33   with change   +0.68 ±  1.24, up on 5, down on 3  (noise)
coin Gini among households                     0.68  ±  0.01   with change   +0.03 ±  0.02, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.79  ±  0.02   with change   -0.17 ±  0.03, up on 0, down on 8
food needs met                                96.39% ±  0.18   with change   -0.35 ±  0.31, up on 4, down on 4  (noise)
other needs met                               52.13% ±  1.88   with change  +10.22 ±  2.22, up on 8, down on 0
hungry towns a year                            0.76  ±  0.09   with change   -0.22 ±  0.12, up on 2, down on 6  (noise)
first towns deserted                           6.48% ±  1.82   with change   -0.93 ±  0.93, up on 1, down on 3  (noise)
people in the country                         38.36% ±  0.62   with change   -1.50 ±  0.66, up on 2, down on 6
largest town over the median                  10.66x ±  0.76   with change   +3.62 ±  1.13, up on 8, down on 0
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.46 ±  0.08, up on 0, down on 8
coin inequality (Gini)                         0.81  ±  0.01   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.61% ±  0.45   with change   +1.19 ±  0.63, up on 6, down on 2  (noise)
cloth wanted that was had                     66.48% ±  3.59   with change   -5.40 ±  4.01, up on 3, down on 5  (noise)
tools wanted that were had                    41.15% ±  1.44   with change  +31.01 ±  2.60, up on 8, down on 0
hold filled, loaded traders on the way        68.79% ±  1.44   with change   -1.36 ±  2.85, up on 4, down on 4  (noise)
other needs by value, food left out           60.64% ±  2.48   with change   +1.39 ±  3.16, up on 5, down on 3  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.05 ±  0.01, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.47  ±  0.11   with change   -0.35 ±  0.12, up on 1, down on 7
food needs met                                95.79% ±  0.22   with change   -0.43 ±  0.27, up on 2, down on 6  (noise)
other needs met                               54.64% ±  1.71   with change   +8.89 ±  1.77, up on 8, down on 0
hungry towns a year                            1.63  ±  0.31   with change   -0.88 ±  0.31, up on 0, down on 8
first towns deserted                           7.87% ±  2.15   with change   +0.93 ±  1.16, up on 4, down on 2  (noise)
people in the country                         37.06% ±  0.66   with change   -5.45 ±  1.14, up on 1, down on 7
largest town over the median                   8.63x ±  0.79   with change   +7.47 ±  1.52, up on 8, down on 0
grain price, dearest over cheapest month       1.90x ±  0.08   with change   -0.36 ±  0.08, up on 0, down on 8
coin inequality (Gini)                         0.86  ±  0.01   with change   -0.12 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  88.49% ±  0.44   with change   +2.29 ±  0.60, up on 8, down on 0
cloth wanted that was had                     76.86% ±  1.29   with change  -16.02 ±  1.21, up on 0, down on 8
tools wanted that were had                    34.76% ±  1.48   with change  +33.03 ±  2.19, up on 8, down on 0
hold filled, loaded traders on the way        53.90% ±  1.41   with change   +7.01 ±  1.47, up on 7, down on 1
other needs by value, food left out           66.67% ±  1.49   with change   -5.24 ±  1.27, up on 0, down on 8
coin Gini among households                     0.71  ±  0.01   with change   -0.05 ±  0.02, up on 2, down on 6

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            2.87  ±  0.15   with change   -0.49 ±  0.18, up on 1, down on 7
food needs met                                96.48% ±  0.32   with change   -0.37 ±  0.37, up on 3, down on 5  (noise)
other needs met                               54.63% ±  1.93   with change   +9.80 ±  1.56, up on 8, down on 0
hungry towns a year                            2.22  ±  0.49   with change   -1.67 ±  0.46, up on 0, down on 8
first towns deserted                           8.80% ±  2.52   with change   +1.85 ±  1.71, up on 5, down on 3  (noise)
people in the country                         34.27% ±  0.89   with change   -4.32 ±  1.29, up on 1, down on 7
largest town over the median                  10.15x ±  1.40   with change   +8.80 ±  1.43, up on 8, down on 0
grain price, dearest over cheapest month       2.26x ±  0.05   with change   -0.78 ±  0.05, up on 0, down on 8
coin inequality (Gini)                         0.89  ±  0.01   with change   -0.13 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  88.26% ±  1.01   with change   +2.88 ±  1.24, up on 5, down on 3
cloth wanted that was had                     75.78% ±  0.70   with change  -14.04 ±  2.01, up on 0, down on 8
tools wanted that were had                    29.83% ±  1.26   with change  +36.86 ±  1.30, up on 8, down on 0
hold filled, loaded traders on the way        52.85% ±  1.09   with change   +7.15 ±  1.32, up on 8, down on 0
other needs by value, food left out           65.67% ±  0.95   with change   -3.54 ±  1.44, up on 1, down on 7
coin Gini among households                     0.72  ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            3.06  ±  0.16   with change   -0.58 ±  0.20, up on 1, down on 7
food needs met                                95.97% ±  0.21   with change   -0.65 ±  0.31, up on 1, down on 7
other needs met                               52.59% ±  1.48   with change   +7.75 ±  1.71, up on 7, down on 1
hungry towns a year                            2.02  ±  0.34   with change   -1.30 ±  0.37, up on 0, down on 8
first towns deserted                           8.80% ±  2.52   with change   +1.85 ±  1.71, up on 5, down on 3  (noise)
people in the country                         32.91% ±  1.03   with change   -3.83 ±  1.35, up on 0, down on 8
largest town over the median                  11.36x ±  2.01   with change  +13.25 ±  2.65, up on 8, down on 0
grain price, dearest over cheapest month       2.18x ±  0.10   with change   -0.69 ±  0.12, up on 0, down on 8
coin inequality (Gini)                         0.89  ±  0.01   with change   -0.12 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  88.69% ±  0.77   with change   +2.56 ±  1.05, up on 6, down on 2
cloth wanted that was had                     73.62% ±  1.12   with change  -16.40 ±  2.21, up on 0, down on 8
tools wanted that were had                    28.58% ±  1.30   with change  +32.30 ±  1.40, up on 8, down on 0
hold filled, loaded traders on the way        52.08% ±  1.29   with change   +6.60 ±  1.09, up on 8, down on 0
other needs by value, food left out           63.74% ±  0.88   with change   -6.15 ±  1.76, up on 1, down on 7
coin Gini among households                     0.73  ±  0.01   with change   -0.05 ±  0.01, up on 1, down on 7
```
