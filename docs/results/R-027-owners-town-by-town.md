# R-027: The owners of each town and its market, now and under step 5, 1530 to 1550

- Build: v0.30.332, commit 5a516a7 plus uncommitted changes
- Command: `tools/try-each.sh - trials/step5/abc_together.toml target/abl/owners.s7 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml --years 150 --seeds 2 --window 20`

```text
== -
days owners' food was under 95%: 4.2% of town-days
market short of its float: 80% of all town-days, 92% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf            775   95.9      94.8     1.11     1.7        4.9        91    -0.01
Steinhafen          668   95.5      92.9     0.92     1.6        4.9        69     0.50
Salzwedel           161   97.0      98.0     0.93     1.9        2.7        94    -0.51
Sandwik              63   94.9      96.6     1.28     3.8        6.3        89    -0.58
Aalborn              29   91.4      99.6     3.06     8.4       40.8        92    -2.48
Muehlrade           136   98.2      96.8     2.27     6.2        2.9        93    -0.53
Lindenau            103   98.0      97.3     1.86     3.7        4.1        95    -0.70
Haselund            206   99.2      98.9     1.92     3.8        4.8        99    -1.45

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf            844   97.0      94.6     1.06     2.5        2.5        70     0.45
Steinhafen          708   97.9      94.2     1.66     6.0        2.4        43     1.10
Brackwede           148   95.6      96.9     1.24     1.9        6.2        90    -0.11
Osterholm            88   94.3      98.0     1.54     3.2        8.0        91    -0.67
Jarsund             227   98.8      98.0     2.26     6.6        4.4        98    -1.25
Weidenthal          131   98.4      97.3     1.51     3.0        3.5        95    -0.63
Lindenau             40   95.9      95.5     2.89    11.3        4.6        94    -1.97
Ackerfeld           814   99.8      92.6     2.48     9.1        1.9         9     3.65
== trials/step5/abc_together.toml
days owners' food was under 95%: 16.3% of town-days
market short of its float: 89% of all town-days, 98% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Eichdorf           1027   85.5      94.1     0.66     1.0        4.0        92    -0.36
Steinhafen          803   89.0      93.2     0.70     1.3        3.9        74     0.41
Lohfeld              84   94.2     100.0     7.01    20.4       36.2        96    -2.26
Quellgrund           79   96.0      99.9     4.88    14.5       32.1        81     0.10
Ilsede               67   95.5     100.0     4.75    11.8       35.6        86    -0.58
Salzwedel            56   95.8      99.6     6.74    20.1       28.0        99    -5.27
Lindenau             91   97.5      98.8     2.13     4.8       10.0        84    -0.24
Falkenau             92   97.5      98.3     2.08     3.4        7.1        84    -0.56

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Bergheim            106   75.4      98.7     1.60     2.5       24.6        98    -0.42
Weidenthal           63   61.0      99.1     1.25     2.4       67.7       100    -0.49
Fischau             382   94.6      94.3     1.52     3.5        2.4        99    -2.18
Sandwik             384   97.2      97.3     1.07     1.8        2.3       100    -3.41
Marienau            111   92.1      98.8     2.21     5.1       17.9        87     0.24
Quellgrund           53   86.7     100.0     5.67    24.3       64.5        79     0.03
Birkenau            186   96.3      96.0     1.05     1.9        1.2        98    -1.46
Wollbach             37   81.7      99.4     2.17     3.3       24.6       100    -2.20
```
