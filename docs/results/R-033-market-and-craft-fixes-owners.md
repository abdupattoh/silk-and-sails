# R-033: Do markets stay short of coin? Fresh shelf, free places, true margins, apart and together, 1420 to 1430

- Build: v0.30.341, commit affd649
- Command: `tools/try-each.sh - trials/bread/a_fresh_shelf.toml trials/bread/b_free_places.toml trials/bread/c_true_margin.toml trials/bread/abc_together.toml target/abl/owners.s9 packs/northern_1400.toml --years 30 --seeds 2 --window 10`

```text
== -
days owners' food was under 95%: 3.5% of town-days
market short of its float: 81% of all town-days, 90% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          654   96.0      93.0     1.00     1.6        4.4        69     0.38
Eichdorf            702   97.2      95.1     1.24     2.0        3.8        80     0.20
Hohenried           131   96.7      97.8     1.36     2.6        4.4        92    -0.41
Sandwik              60   95.7      96.2     1.85     5.9        5.3        89    -0.52
Salzwedel           163   98.8      97.5     1.86     3.8        2.8        99    -1.57
Aalborn             104   98.9      98.1     1.56     2.9        4.5        88    -0.29
Kornmarkt            38   97.2      96.7     1.88     6.2        3.6        90    -0.53
Lindenau            113   99.4      97.9     2.31     4.5        3.7        86    -0.14

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          535   97.9      94.4     1.26     3.9        3.4        40     1.09
Osterholm           124   97.0      97.5     1.83     2.7        3.9        96    -1.62
Eichdorf            695   99.5      94.8     1.82     7.0        2.1        31     2.08
Bergheim            236   98.8      97.9     2.07     6.1        3.7       100    -1.40
Brackwede           119   98.1      96.3     1.77     2.7        2.3        91    -2.01
Wollbach            168   99.2      97.9     0.85     1.4        4.6        93    -0.35
Falkenau             56   98.1      96.7     2.66     3.7        3.6        79    -0.86
Weidenthal           87   99.1      97.8     2.18     3.7        2.3        97    -1.39
== trials/bread/a_fresh_shelf.toml
days owners' food was under 95%: 2.6% of town-days
market short of its float: 52% of all town-days, 80% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          669   99.0      91.2     1.27     3.9        2.3        12     2.61
Ackerfeld           730   99.6      91.3     1.69     7.4        2.3        12     2.95
Salzwedel           177   98.4      97.4     1.52     4.7        3.6        74    -0.03
Eichdorf            654   99.6      94.0     1.49     6.1        3.3        17     2.34
Grauwerder           58   98.6      94.5     2.48     3.5        2.2        52     1.08
Kornmarkt            40   98.7      93.2     2.54     9.3        1.6        43     1.23
Aalborn             108   99.6      97.5     2.30     5.5        2.1        50     0.86
Bergheim            212   99.8      98.2     2.55     8.9        2.1        67     0.28

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Bergheim            258   97.5      96.3     1.29     2.3        2.5        98    -2.80
Osterholm           115   98.3      93.8     1.99     2.9        1.2        75     0.32
Brackwede           121   98.4      93.0     2.31     3.7        1.3        79    -0.42
Wollbach            180   99.1      98.0     0.86     2.0        3.2        92     0.27
Ackerfeld           413   99.6      95.0     1.46     7.3        4.0        14     3.00
Hohenried            33   96.1      95.5     3.77    12.2        1.4       100    -1.50
Steinhafen          475   99.8      91.2     1.60     8.3        2.4         6     3.86
Birkfeld            121   99.0      92.6     2.56     4.0        1.1        39     1.15
== trials/bread/b_free_places.toml
days owners' food was under 95%: 4.8% of town-days
market short of its float: 80% of all town-days, 88% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          649   97.5      94.9     1.10     1.9        4.9        65     0.62
Eichdorf            706   98.2      96.7     1.37     2.2        4.3        83     0.11
Hohenried           137   96.8      97.9     1.69     3.4        4.3        94    -0.58
Sandwik              67   95.0      95.9     1.58     3.7        5.9        89    -0.49
Aalborn             110   97.2      97.8     1.55     2.9        5.4        88    -0.21
Salzwedel           165   98.4      97.6     1.74     3.9        2.9        99    -1.82
Kornmarkt            41   97.2      95.6     2.41     7.0        2.9        87    -0.31
Weidenthal           86   99.2      97.0     2.94     6.1        3.7        87    -0.01

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          505   95.7      93.2     1.16     2.7        3.7        71     0.31
Eichdorf            762   98.3      95.6     1.08     2.7        2.3        64     0.55
Osterholm           121   94.6      95.3     1.10     1.8        5.0        90    -0.11
Bergheim            210   98.5      97.2     2.11     6.2        4.4        86    -1.03
Hohenried            36   92.7      94.5     1.47     6.6        3.3        96    -1.03
Brackwede           115   97.8      96.5     1.76     2.8        4.5        90    -0.14
Kornmarkt            41   95.5      95.3     1.81     6.8        4.3        83    -0.15
Wollbach            178   99.1      97.8     1.12     2.1        4.2       100    -0.91
== trials/bread/c_true_margin.toml
days owners' food was under 95%: 5.0% of town-days
market short of its float: 80% of all town-days, 91% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          650   95.6      92.9     0.83     1.3        4.3        71     0.44
Eichdorf            712   97.7      95.7     1.12     1.8        4.2        82     0.17
Hohenried           118   90.5      97.7     1.45     2.6        8.0        87    -0.19
Aalborn              98   92.4      97.7     1.43     2.4        9.3        85    -0.33
Sandwik              51   96.5      98.1     1.32     2.8        5.6        93    -0.71
Salzwedel           153   98.8      98.4     1.80     3.7        3.8        99    -1.86
Lindenau            132   99.0      97.6     1.98     3.3        3.6        91    -0.13
Kornmarkt            35   97.3      97.7     1.85     5.2        5.0        92    -0.69

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          535   97.5      92.8     1.05     3.1        3.2        47     0.97
Osterholm           149   92.2      95.0     1.34     2.1        6.3        94    -0.33
Wollbach            240   96.7      94.5     0.61     1.1        2.3        99    -0.71
Bergheim            196   98.4      97.7     2.32     7.4        4.0        97    -1.71
Hohenried            35   92.4      93.3     2.08     8.2        3.8        93    -1.20
Brackwede           100   97.5      97.1     2.39     4.1        5.9        93    -0.54
Kornmarkt            40   96.1      94.6     1.90     6.3        4.3        78    -0.09
Eichdorf            681   99.8      96.9     1.70     5.8        2.5        41     1.23
== trials/bread/abc_together.toml
days owners' food was under 95%: 2.4% of town-days
market short of its float: 52% of all town-days, 79% of those hungry ones

world 1: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Steinhafen          628   97.4      91.5     1.10     2.6        2.3        18     2.12
Eichdorf            720   99.9      93.2     1.42     5.4        2.4        12     2.25
Gruenau             176   99.6      98.8     1.98     5.9        4.8        65     0.64
Lindenau            120   99.5      97.9     2.20     8.0        3.8        42     1.29
Grauwerder           22   97.4      96.5     3.78     6.9        3.8        83    -1.75
Salzwedel           147   99.7      98.7     2.43     5.7        8.0        65     0.66
Aalborn              86   99.5      97.3     2.15     5.3        2.5        61     0.54
Sandwik              44   99.6      98.5     2.95     8.5        3.5        69     0.41

world 2: towns by meals their owners missed. Takings and purses are a head, in days of food
town             people   fed%  others'%  takings   purse    others'  in debt%  balance
Bergheim            267   97.6      96.5     1.60     2.7        2.7        92    -1.63
Osterholm           148   97.5      94.7     1.47     2.8        1.7        82    -0.66
Steinhafen          472   99.4      90.9     1.60     7.2        2.2         7     3.74
Ackerfeld           420   99.5      95.8     1.32     5.4        4.2        20     2.45
Hohenried            36   94.0      92.9     2.40     7.1        1.1        97    -1.09
Brackwede           116   98.8      93.7     2.34     3.8        1.1        65     0.54
Falkenau             78   98.4      94.6     1.38     1.8        1.0        71     0.42
Wollbach            188   99.4      98.2     1.06     2.4        3.3        79     0.62
```
