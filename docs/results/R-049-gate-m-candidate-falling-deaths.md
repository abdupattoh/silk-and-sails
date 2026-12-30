# R-049: Gate M: the 1400 candidate against the pack as it is, with deaths dated from sources and the salt works under both, 8 maps, 1400 to 1870

- Build: v0.30.361, commit 109ce5c plus uncommitted changes
- Command: `target/abl/scorecard.s18 trials/owners/candidate.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/deaths/c_dated_from_sources.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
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
work: farming and fishing                     44.14% ±  0.35   with change   -4.45 ±  1.13, up on 1, down on 7
work: industry, mining, forestry              26.36% ±  0.43   with change   +2.50 ±  1.03, up on 6, down on 2
work: services and carrying                   29.49% ±  0.68   with change   +1.95 ±  0.54, up on 8, down on 0
born a year per 1,000                         33.79  ±  0.07   with change   -0.08 ±  0.05, up on 3, down on 5  (noise)
died of hunger a year per 1,000                3.42  ±  0.20   with change   +0.31 ±  0.14, up on 5, down on 3
died of sickness and calamity per 1,000        0.67  ±  0.17   with change   +0.30 ±  0.30, up on 6, down on 2  (noise)
died otherwise a year per 1,000               25.50  ±  0.02   with change   -0.01 ±  0.04, up on 3, down on 5  (noise)
people in towns of 5,000 and more             51.95% ±  0.87   with change   +1.64 ±  1.95, up on 5, down on 3  (noise)
largest town, thousands                       74.64  ±  4.72   with change   +0.73 ±  5.25, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.29x ±  0.55   with change   -0.16 ±  0.89, up on 3, down on 5  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.78  ±  0.02   with change   -0.15 ±  0.03, up on 1, down on 7
food needs met                                96.40% ±  0.16   with change   -0.37 ±  0.22, up on 1, down on 7  (noise)
other needs met                               54.95% ±  0.88   with change   +8.00 ±  1.47, up on 8, down on 0
hungry towns a year                            0.73  ±  0.11   with change   -0.28 ±  0.09, up on 1, down on 7
first towns deserted                           6.48% ±  1.82   with change   -0.93 ±  0.93, up on 1, down on 3  (noise)
people in the country                         38.25% ±  0.58   with change   -1.18 ±  1.25, up on 4, down on 4  (noise)
largest town over the median                  10.18x ±  0.73   with change   +3.30 ±  1.19, up on 7, down on 1
grain price, dearest over cheapest month       2.04x ±  0.10   with change   -0.47 ±  0.08, up on 0, down on 8
coin inequality (Gini)                         0.81  ±  0.01   with change   -0.02 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  89.95% ±  0.38   with change   +0.41 ±  0.33, up on 5, down on 3  (noise)
cloth wanted that was had                     68.88% ±  2.14   with change   -9.06 ±  3.17, up on 1, down on 7
tools wanted that were had                    41.41% ±  1.06   with change  +32.27 ±  1.26, up on 8, down on 0
hold filled, loaded traders on the way        70.32% ±  0.68   with change   -3.80 ±  1.91, up on 2, down on 6  (noise)
other needs by value, food left out           63.25% ±  1.17   with change   -0.80 ±  2.03, up on 4, down on 4  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.04 ±  0.02, up on 7, down on 1
work: farming and fishing                     41.64% ±  0.60   with change   -3.52 ±  1.27, up on 1, down on 7
work: industry, mining, forestry              29.62% ±  0.55   with change   +1.69 ±  0.86, up on 6, down on 2  (noise)
work: services and carrying                   28.74% ±  0.56   with change   +1.83 ±  0.74, up on 6, down on 2
born a year per 1,000                         33.82  ±  0.06   with change   -0.19 ±  0.08, up on 2, down on 6
died of hunger a year per 1,000                3.41  ±  0.15   with change   +0.35 ±  0.22, up on 6, down on 2  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
died otherwise a year per 1,000               25.48  ±  0.02   with change   +0.02 ±  0.02, up on 5, down on 3  (noise)
people in towns of 5,000 and more             58.29% ±  0.82   with change   +1.79 ±  1.02, up on 6, down on 2  (noise)
largest town, thousands                      107.89  ±  6.39   with change   +5.33 ±  6.11, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        4.45x ±  0.44   with change   +1.29 ±  0.54, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.62  ±  0.08   with change   -0.43 ±  0.10, up on 0, down on 8
food needs met                                96.22% ±  0.24   with change   -0.80 ±  0.18, up on 0, down on 8
other needs met                               57.32% ±  1.29   with change   +9.78 ±  1.07, up on 8, down on 0
hungry towns a year                            1.56  ±  0.20   with change   -0.70 ±  0.18, up on 1, down on 7
first towns deserted                           9.26% ±  1.98   with change   -0.93 ±  1.36, up on 2, down on 3  (noise)
people in the country                         37.54% ±  0.65   with change   -5.32 ±  1.09, up on 0, down on 8
largest town over the median                   7.91x ±  0.38   with change   +6.40 ±  0.96, up on 8, down on 0
grain price, dearest over cheapest month       2.01x ±  0.04   with change   -0.52 ±  0.08, up on 0, down on 8
coin inequality (Gini)                         0.85  ±  0.01   with change   -0.11 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  89.09% ±  0.51   with change   +1.13 ±  0.55, up on 6, down on 2
cloth wanted that was had                     74.09% ±  1.31   with change  -12.91 ±  2.27, up on 0, down on 8
tools wanted that were had                    34.34% ±  1.47   with change  +33.19 ±  1.29, up on 8, down on 0
hold filled, loaded traders on the way        53.95% ±  1.08   with change   +4.20 ±  0.91, up on 8, down on 0
other needs by value, food left out           66.77% ±  1.06   with change   -3.25 ±  1.42, up on 2, down on 6
coin Gini among households                     0.71  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 8
work: farming and fishing                     40.17% ±  0.40   with change   -5.55 ±  0.94, up on 0, down on 8
work: industry, mining, forestry              34.64% ±  0.62   with change   +4.15 ±  0.88, up on 7, down on 1
work: services and carrying                   25.19% ±  0.52   with change   +1.40 ±  0.56, up on 6, down on 2
born a year per 1,000                         33.68  ±  0.08   with change   -0.24 ±  0.07, up on 1, down on 7
died of hunger a year per 1,000                3.76  ±  0.21   with change   +0.75 ±  0.18, up on 8, down on 0
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.48  ±  0.02   with change   +0.01 ±  0.02, up on 4, down on 4  (noise)
people in towns of 5,000 and more             61.35% ±  0.69   with change   +4.06 ±  1.24, up on 7, down on 1
largest town, thousands                      127.19  ±  5.40   with change  +32.68 ±  6.47, up on 8, down on 0
grain price between towns, p90 over p10        3.72x ±  0.26   with change   -0.35 ±  0.41, up on 3, down on 5  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.97  ±  0.15   with change   -0.67 ±  0.18, up on 1, down on 7
food needs met                                94.55% ±  0.29   with change   +0.83 ±  0.40, up on 6, down on 2
other needs met                               47.99% ±  1.43   with change  +15.32 ±  1.96, up on 8, down on 0
hungry towns a year                            5.80  ±  0.79   with change   -5.05 ±  0.81, up on 0, down on 8
first towns deserted                          10.65% ±  1.63   with change   -0.46 ±  1.30, up on 2, down on 2  (noise)
people in the country                         35.24% ±  0.55   with change   -7.63 ±  0.41, up on 0, down on 8
largest town over the median                   6.17x ±  0.76   with change  +13.25 ±  1.20, up on 8, down on 0
grain price, dearest over cheapest month       2.42x ±  0.11   with change   -0.95 ±  0.11, up on 0, down on 8
coin inequality (Gini)                         0.91  ±  0.00   with change   -0.15 ±  0.00, up on 0, down on 8
poorest tenth of towns, food                  81.95% ±  0.69   with change   +7.95 ±  0.60, up on 8, down on 0
cloth wanted that was had                     67.39% ±  0.87   with change  -10.49 ±  1.38, up on 0, down on 8
tools wanted that were had                    24.93% ±  0.92   with change  +38.43 ±  1.32, up on 8, down on 0
hold filled, loaded traders on the way        43.89% ±  1.44   with change  +16.32 ±  1.29, up on 8, down on 0
other needs by value, food left out           58.84% ±  0.87   with change   +0.32 ±  1.30, up on 4, down on 4  (noise)
coin Gini among households                     0.72  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 8
work: farming and fishing                     39.75% ±  0.47   with change   -7.00 ±  0.42, up on 0, down on 8
work: industry, mining, forestry              39.35% ±  0.65   with change   +6.16 ±  0.64, up on 8, down on 0
work: services and carrying                   20.90% ±  0.57   with change   +0.84 ±  0.65, up on 6, down on 2  (noise)
born a year per 1,000                         33.04  ±  0.10   with change   +0.44 ±  0.13, up on 7, down on 1
died of hunger a year per 1,000                5.55  ±  0.28   with change   -1.21 ±  0.37, up on 1, down on 7
died of sickness and calamity per 1,000        0.11  ±  0.01   with change   -0.05 ±  0.01, up on 1, down on 7
died otherwise a year per 1,000               22.52  ±  0.01   with change   -0.01 ±  0.01, up on 5, down on 3  (noise)
people in towns of 5,000 and more             64.28% ±  0.49   with change   +7.65 ±  0.40, up on 8, down on 0
largest town, thousands                      174.74  ± 13.28   with change +149.97 ± 15.03, up on 8, down on 0
grain price between towns, p90 over p10        2.81x ±  0.17   with change   +0.14 ±  0.15, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            4.35  ±  0.18   with change   -0.58 ±  0.22, up on 1, down on 7
food needs met                                92.91% ±  0.35   with change   +1.91 ±  0.30, up on 8, down on 0
other needs met                               44.41% ±  1.35   with change  +15.96 ±  1.22, up on 8, down on 0
hungry towns a year                            9.29  ±  1.16   with change   -8.51 ±  1.10, up on 0, down on 8
first towns deserted                          10.65% ±  1.63   with change   +0.00 ±  0.99, up on 2, down on 2  (noise)
people in the country                         34.35% ±  0.55   with change   -8.56 ±  0.57, up on 0, down on 8
largest town over the median                   5.57x ±  0.58   with change  +15.53 ±  1.58, up on 8, down on 0
grain price, dearest over cheapest month       2.40x ±  0.10   with change   -0.98 ±  0.10, up on 0, down on 8
coin inequality (Gini)                         0.91  ±  0.00   with change   -0.15 ±  0.00, up on 0, down on 8
poorest tenth of towns, food                  80.27% ±  0.65   with change   +9.35 ±  0.57, up on 8, down on 0
cloth wanted that was had                     64.08% ±  0.97   with change   -9.00 ±  1.17, up on 0, down on 8
tools wanted that were had                    23.43% ±  0.63   with change  +37.29 ±  0.51, up on 8, down on 0
hold filled, loaded traders on the way        42.42% ±  1.63   with change  +16.52 ±  2.01, up on 8, down on 0
other needs by value, food left out           55.45% ±  0.87   with change   +1.49 ±  0.98, up on 6, down on 2  (noise)
coin Gini among households                     0.69  ±  0.01   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     38.42% ±  0.51   with change   -8.02 ±  0.58, up on 0, down on 8
work: industry, mining, forestry              42.00% ±  0.68   with change   +6.04 ±  0.65, up on 8, down on 0
work: services and carrying                   19.58% ±  0.48   with change   +1.98 ±  0.41, up on 8, down on 0
born a year per 1,000                         32.49  ±  0.13   with change   +0.86 ±  0.11, up on 8, down on 0
died of hunger a year per 1,000                7.17  ±  0.36   with change   -2.41 ±  0.32, up on 0, down on 8
died of sickness and calamity per 1,000        0.09  ±  0.01   with change   +0.07 ±  0.10, up on 2, down on 6  (noise)
died otherwise a year per 1,000               20.92  ±  0.02   with change   +0.05 ±  0.04, up on 6, down on 2  (noise)
people in towns of 5,000 and more             65.30% ±  0.58   with change   +8.52 ±  0.70, up on 8, down on 0
largest town, thousands                      185.89  ± 12.80   with change +218.03 ± 25.68, up on 8, down on 0
grain price between towns, p90 over p10        2.77x ±  0.12   with change   +0.41 ±  0.20, up on 6, down on 2
```
