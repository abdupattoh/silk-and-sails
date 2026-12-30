# R-028: Owners keep a week's food when the market calls in its losses, 1530 to 1550

- Build: v0.30.333, commit 4481871
- Command: `tools/try-each.sh trials/owners/a_week_kept.toml trials/owners/with_step5.toml target/abl/owners.s8 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml --years 150 --seeds 2 --window 20`

```text
== trials/owners/a_week_kept.toml
days owners' food was under 95%: 1.2% of town-days
market short of its float: 81% of all town-days, 77% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf            812   97.6      93.8     1.17     2.4        4.2        87     0.11
Steinhafen          720   97.6      92.5     0.78     1.8        4.8        59     0.69
Aalborn             198   99.7      97.2     1.18     2.7        3.9        92    -0.45
Sandwik              68   99.2      95.0     0.87     3.0        4.2        88    -0.22
Lindenau            116   99.6      96.6     2.32     4.7        4.6        86     0.03
Falkenau            105   99.7      96.0     2.78     6.2        5.7        71     0.49
Weidenthal          146   99.8      96.4     2.81     6.6        3.4        87     0.38
Lohfeld             148   99.8      97.6     2.26     5.4        4.0        71     0.48

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf            765   98.4      94.4     1.13     3.1        2.4        61     0.93
Steinhafen          622   98.8      95.9     1.60     5.8        3.2        58     0.70
Osterholm           139   99.4      96.5     1.37     3.0        4.2        96    -0.46
Weidenthal          151   99.6      95.9     1.27     3.2        2.7        95    -0.39
Brackwede            73   99.6      97.2     1.64     4.0        4.0        98    -1.08
Roggenburg           57   99.5      96.9     3.01     6.7        2.7        81    -0.21
Lindenau             39   99.4      95.2     2.58     9.3        3.1        94    -1.59
Hohenried            30   99.4      97.0     2.65    10.8        6.8        98    -1.56
== trials/owners/with_step5.toml
days owners' food was under 95%: 2.8% of town-days
market short of its float: 91% of all town-days, 98% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf           1044   93.4      91.0     0.73     1.5        3.2       100    -0.73
Steinhafen          825   92.1      91.2     0.76     1.6        3.8        99    -0.74
Lindenau             66   99.7      98.7     2.16     7.9       11.4        90    -0.58
Altmark             111   99.9      97.6     2.85     8.1        2.6        72     0.38
Lohfeld             139   99.9      99.6     3.87    21.1       22.2        81     0.14
Salzwedel            96   99.9      98.5     4.73    12.9       19.0        99    -2.30
Haselund             81  100.0     100.0     6.99    23.7       43.1        88    -0.88
Falkenau             92  100.0      98.5     2.66     7.5        4.4        97    -0.92

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Bergheim            322   98.8      94.9     0.96     2.3        3.4       100    -3.60
Weidenthal          102   98.4      97.6     1.67     5.7       12.1       100    -0.91
Roggenburg          121   98.7      94.6     1.68     3.6        1.3        99    -1.78
Hafsted              79   98.0      94.5     1.50     3.3        1.3       100    -2.89
Birkfeld            131   99.3      95.2     1.78     4.5        1.2        98    -1.35
Tannroda             84   99.0      94.3     2.11     4.8        1.3       100    -2.36
Osterholm           198   99.7      98.6     1.71     5.9        4.7       100    -1.33
Muehlrade            89   99.4      95.2     2.28     6.2        1.2        78     0.34
```
