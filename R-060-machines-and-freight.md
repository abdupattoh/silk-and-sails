# R-060: Spinning and weaving machines as strong as the benchmarks say, alone and with their freight costs, against none, 1400 to 1870

- Build: v0.30.377, commit b77c67c
- Command: `tools/try-each.sh - trials/benchmarks/d_machines.toml trials/benchmarks/e_machines_and_freight.toml target/abl/diagnose --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,sea,river,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml`

```text
== -

=== 1700 (4 worlds, last 10 years): 7187 people, food 96.2%, other needs 69.2%
each world, people (food met): 6580 (95.2%), 6936 (96.7%), 7200 (96.4%), 8032 (96.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           4.4       9.7       0.0      19.0       0.0       3.8       0.0
people                            7186.9    1727.2    3866.5     261.2    3469.7    1116.2    1593.2
people, x day 0                     1.91      1.64      1.43      0.51      1.85      0.84         -
food met %                          96.2      98.2      94.1      98.9      93.6      99.2      99.4
other needs met %                   69.2      75.3      61.2      77.8      58.3      82.9      87.6
missed for coin, % of meals          3.8       1.8       5.9       1.1       6.4       0.8       0.6
born per 1,000                      33.7      34.4      33.0      34.7      32.8      34.8      34.9
died of hunger                       3.8       1.7       5.9       1.0       6.4       0.7       0.5
died otherwise                      31.7      30.9      30.9      29.1      30.8      31.3      34.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 14.1      13.4      19.5      13.1      29.8       6.6      10.6
food price x                         1.5       1.9       1.5       2.5       1.4       1.4       1.1
other prices x                       2.2       2.0       2.2       2.0       2.3       2.1       2.5
coin a head: who work               62.6      57.8      57.1      56.2      51.6      87.5      90.1
owners                              16.8      10.1      23.4      10.0      19.2      33.8      11.7
markets                             13.9       9.6      19.2       7.3      20.2       8.5      10.9
markets' debts                     -15.1     -15.4     -15.4     -30.6     -13.1     -24.8     -14.8
workshops                           37.5      54.7      25.5      79.4      19.9      72.8      53.1
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -8.8       4.3     -13.6       5.3     -10.8      -0.7
without a roof %                     8.1      18.2       2.7      24.5       2.8       4.3       6.0
without a place at work %            4.7       1.0       8.3       0.0       9.2       0.0       0.0
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 6.2, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 94%, market hall 89%, inn 91%, warehouses 85%, flood banks 94%, harbour works 47%, paving 48%, monastery 48%, cathedral 71%, canal cut 84%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.0%, services 97.3%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 7, smithy 0.57 of 5, bloomery 0.53 of 5, weaver 0.43 of 5, salter 0.37 of 3, spinner 0.32 of 4, owners 0.24 of 15, domestic service 0.18 of 8, grain farm 0.11 of 27
owners in towns under 100: 2.1% of all people, fed 99.8%, takings buy 3.8 days' food, purse 24 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.9%, takings buy 3.1 days' food, purse 13 days'
owners in towns 300 to 1,000: 2.5% of all people, fed 98.0%, takings buy 1.9 days' food, purse 11 days'
owners in towns over 1,000: 4.8% of all people, fed 96.1%, takings buy 0.9 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7874.4      -        0        0      0    1.16
bread               0.0   5786.0      -        0        0      0    0.94
fresh fish          0.0   2105.3      -        0        0      6    2.47
salt              772.6    982.8     71       28        0      1    1.04
salted fish         0.0    789.2      -        0        0      0    1.57
wool                0.0    215.9      -        0        0     11    2.96
cloth             345.0    259.4     63       30        7      5    2.71
yarn                0.0    193.4      -        0        0     37    1.84
iron ore            0.0     73.4      -        0        0      8    2.46
iron                0.0     36.7      -        0        0     27    1.75
tools              46.0     36.7     72       24        4      3    2.09
furs                0.0     35.4      -        0        0     75    0.37
timber              0.0    144.0      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm         7854.3      61         0       0      0
bakery             5784.1      71        16       0      8
fishery            2105.7       6         0       0      0
salt pan            881.8      50         0       0      4
salter              782.7      57        10       7     24
sheep pasture       211.5      50         0       0      0
weaver              147.8      58        13      11     14
spinner             193.2      49         5      13     31
iron mine            73.1      78         0       0      4
bloomery             36.5      48         0      11     39
smithy               35.8      59         0       4     35
trapper              35.4      91         0       0      2
woodcutter          143.7      91         0       0      0
rock-salt mine       97.7      85         0       0      3
basket met by value, food left out: 66.9%
work: farming and fishing 37%, industry mining and forestry 34%, services and carrying 29%
spending of those who work: food 72%, salt 4.4%, cloth 14.2%, tools 3.0%, services 6.8%
spending of owners: food 39%, salt 3.0%, cloth 28.4%, tools 6.9%, services 23.0%
coin a head held by: those who work 62.9, owners 16.6, markets 13.9, markets' debts -15.2, workshops 37.5, traders 60.4, town chests 0.1, lords and realm 7.8, abroad 54.1; all 238.1
coin a head spent by households a day: those who work 8.883, owners 2.995
made in a year at usual prices, x the first year: 1.84; coin struck so far, a head: 116.8
coin Gini: everyone 0.75, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    93     0      35112
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2451
salt pan             13    80     0     0       1295
    iron evaporation pans, from 1580: 80% of them
sheep pasture        16     0     0     0        485
    clover and winter roots, from 1705: 0% of them
weaver               26    74     0     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        819
bloomery             44    45     0     0          -
    water-powered bellows, from 1560: 45% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        387
woodcutter           32     0     0     0       1444
rock-salt mine        5     0     0     0        390
from over the sea: grain              20.0 a day, listed at most 240.0 a day
from over the sea: salt                1.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                4.3 a day, listed at most 90.0 a day
from over the sea: cloth             110.8 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8305 people, food 95.6%, other needs 66.6%
each world, people (food met): 7639 (95.3%), 7891 (95.3%), 8369 (95.9%), 9321 (95.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           5.0      11.1       0.0      21.8       0.0       3.8       0.0
people                            8304.9    1712.9    4818.6     248.0    4381.1    1134.6    1773.4
people, x day 0                     2.21      1.62      1.78      0.49      2.34      0.85         -
food met %                          95.6      98.4      93.3      99.3      92.7      99.5      99.5
other needs met %                   66.6      81.7      53.3      84.7      49.5      88.4      92.5
missed for coin, % of meals          4.4       1.6       6.8       0.7       7.3       0.5       0.5
born per 1,000                      33.5      34.4      32.7      34.8      32.4      34.9      34.9
died of hunger                       4.4       1.5       6.7       0.6       7.3       0.5       0.4
died otherwise                      25.6      25.8      25.6      25.9      25.6      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.6      14.0      30.5      14.2      43.3       8.0      13.1
food price x                         1.7       2.1       1.5       2.3       1.3       1.6       1.3
other prices x                       1.7       1.7       1.7       1.6       1.6       1.8       1.8
coin a head: who work               79.3      99.8      51.4     106.6      41.0     137.8     145.0
owners                              11.3      12.0      11.2      11.8       9.7      16.2      12.3
markets                             15.1       9.2      20.4       8.3      21.3       7.6       9.7
markets' debts                     -18.4     -21.8     -15.9     -37.9     -12.4     -37.1     -23.3
workshops                           35.0      56.2      22.1      83.0      17.4      72.6      53.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.8       0.5     -13.6       1.1      -2.1      -1.3
without a roof %                     9.2      17.7       4.5      13.2       4.6       5.1      11.5
without a place at work %            8.5       0.8      14.4       0.0      15.7       0.0       0.0
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 93%, inn 94%, warehouses 90%, flood banks 95%, harbour works 54%, paving 53%, monastery 52%, cathedral 79%, canal cut 91%, station 0%, quarantine of ships and houses 97%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 89.7%, services 98.1%, owners 96.5%
meals missed, points of all meals, of each one's share of people: bakery 0.78 of 8, smithy 0.68 of 6, weaver 0.64 of 6, owners 0.52 of 15, spinner 0.51 of 5, salter 0.33 of 4, bloomery 0.33 of 4, coke furnace 0.16 of 2, domestic service 0.09 of 7
owners in towns under 100: 1.5% of all people, fed 99.8%, takings buy 3.6 days' food, purse 12 days'
owners in towns 100 to 300: 5.5% of all people, fed 99.9%, takings buy 3.4 days' food, purse 15 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 97.7%, takings buy 1.7 days' food, purse 9 days'
owners in towns over 1,000: 6.2% of all people, fed 92.4%, takings buy 0.6 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9867.5      -        0        0      0    1.16
bread               0.0   6622.6      -        0        0      0    0.94
fresh fish          0.0   2053.4      -        0        0      4    2.88
salt              892.7   1109.1     67       33        0      1    1.04
salted fish         0.0    800.9      -        0        0      0    1.80
wool                0.0    301.5      -        0        0      1    2.19
cloth             398.6    319.1     64       36        0      1    1.93
yarn                0.0    285.4      -        0        0     29    1.49
iron ore            0.0     86.4      -        0        0      3    2.10
iron                0.0     43.0      -        0        0     25    1.30
tools              53.1     42.9     69       31        1      1    1.67
coal                0.0     38.1      -        0        0     36    0.79
furs                0.0     28.8      -        0        0     80    0.37
timber              0.0     98.7      -        0        0      0    1.43
workshop           made/d  hands% per head%  input%  idle%
grain farm         9856.8      50         0       0      0
bakery             6610.3      62        21       0     11
fishery            2052.8       9         0       0      0
salt pan            972.5      43         0       0      2
salter              791.3      50        15       5     30
sheep pasture       297.5      45         0       0      0
weaver              209.7      62        10       1     20
spinner             284.7      62         3       2     30
iron mine            85.7      74         0       0      1
bloomery              5.4      26         0       5     68
smithy               42.1      63         0       2     34
coal pit             36.8      82         0       0     18
coke furnace         36.4      57         4       3     36
trapper              28.1      92         0       0      1
woodcutter           98.5      92         0       0      0
rock-salt mine      127.5      65         0       0      1
basket met by value, food left out: 65.4%
work: farming and fishing 36%, industry mining and forestry 39%, services and carrying 25%
spending of those who work: food 73%, salt 5.1%, cloth 12.3%, tools 2.6%, services 6.8%
spending of owners: food 45%, salt 3.3%, cloth 24.5%, tools 5.6%, services 21.9%
coin a head held by: those who work 79.4, owners 11.2, markets 15.0, markets' debts -18.5, workshops 35.0, traders 55.4, town chests 0.1, lords and realm 9.3, abroad 45.2; all 232.0
coin a head spent by households a day: those who work 8.673, owners 2.568
made in a year at usual prices, x the first year: 2.13; coin struck so far, a head: 130.4
coin Gini: everyone 0.73, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    94    69      36832
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 69% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2451
salt pan             13    82     0     0       1295
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16    79     0     0        473
    clover and winter roots, from 1705: 79% of them
weaver               29    75    37     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 37% of them
    power looms, from 1805: 0% of them
spinner              41    64     0     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        783
bloomery             45    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
coal pit              8     0     0     0       1127
trapper              31     0     0     0        391
woodcutter           31     0     0     0       1433
rock-salt mine        7     0     0     0        550
from over the sea: grain              10.1 a day, listed at most 240.0 a day
from over the sea: salt                7.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                3.5 a day, listed at most 90.0 a day
from over the sea: cloth             108.0 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9559 people, food 95.2%, other needs 62.1%
each world, people (food met): 8587 (94.6%), 8740 (95.2%), 9938 (95.4%), 10970 (95.5%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           5.6      11.1       2.8      26.0       0.0       6.1       0.0
people                            9558.7    1707.8    5891.8     229.1    5451.7    1141.2    1959.1
people, x day 0                     2.54      1.62      2.18      0.46      2.91      0.86         -
food met %                          95.2      98.7      92.8      99.4      92.2      99.6      99.6
other needs met %                   62.1      87.2      45.1      89.9      41.2      93.1      93.4
missed for coin, % of meals          4.8       1.3       7.2       0.6       7.8       0.4       0.4
born per 1,000                      33.3      34.5      32.5      34.5      32.3      34.8      34.9
died of hunger                       4.8       1.2       7.2       0.5       7.8       0.4       0.4
died otherwise                      25.2      25.5      24.7      25.0      24.7      26.1      26.3
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.6      14.4      29.6      14.5      40.6       8.3      13.5
food price x                         2.0       2.7       1.7       3.1       1.4       2.0       1.5
other prices x                       2.1       2.1       1.9       2.2       1.8       2.2       2.1
coin a head: who work               92.5     158.4      48.0     169.2      36.1     198.6     181.3
owners                              11.2      18.7       7.4      19.0       5.4      24.2      17.3
markets                              8.0       8.3       7.8       8.3       8.1       7.1       8.1
markets' debts                     -25.7     -38.4     -17.9     -60.0     -14.4     -50.1     -42.1
workshops                           31.5      57.2      17.9      88.4      13.9      71.9      52.9
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.7       1.0      -6.5       1.5      -1.9      -2.7
without a roof %                    14.0      20.1      13.3      16.5      13.6       6.9      11.6
without a place at work %            7.6       0.6      12.1       0.0      13.0       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.7, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 94%, inn 94%, warehouses 91%, flood banks 96%, harbour works 61%, paving 58%, monastery 56%, cathedral 84%, canal cut 93%, station 0%, quarantine of ships and houses 99%, general inoculation 99%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 91.0%, services 97.7%, owners 94.5%
meals missed, points of all meals, of each one's share of people: smithy 0.84 of 8, owners 0.83 of 15, bakery 0.63 of 8, salter 0.50 of 5, weaver 0.50 of 5, bloomery 0.49 of 7, spinner 0.42 of 5, coke furnace 0.15 of 2, domestic service 0.10 of 5
owners in towns under 100: 1.2% of all people, fed 99.8%, takings buy 4.4 days' food, purse 16 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 4.5 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 98.7%, takings buy 1.7 days' food, purse 8 days'
owners in towns over 1,000: 7.1% of all people, fed 88.7%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11761.4      -        0        0      0    1.31
bread               0.0   7266.8      -        0        0      0    1.05
fresh fish          0.0   2015.9      -        0        0      3    3.55
salt             1027.5   1163.2     63       37        0      0    1.22
salted fish         0.0    817.5      -        0        0      0    2.22
wool                0.0    316.0      -        0        0      3    2.64
cloth             458.8    336.3     58       42        0      1    2.16
yarn                0.0    349.3      -        0        0     31    1.68
iron ore            0.0     90.4      -        0        0      6    2.54
iron                0.0     44.9      -        0        0     25    1.59
tools              61.2     44.6     61       37        2      1    1.98
coal                0.0     39.6      -        0        0     32    0.94
furs                0.0     21.0      -        0        0     81    0.35
timber              0.0    100.1      -        0        0      0    1.89
workshop           made/d  hands% per head%  input%  idle%
grain farm        11751.1      46         0       0      0
bakery             7272.1      59        23       0     12
fishery            2014.5      12         0       0      0
salt pan           1005.0      42         0       0      1
salter              802.9      46        13       4     34
sheep pasture       312.6      39         0       0      0
weaver              228.1      56        10       2     25
spinner             343.9      49         5       6     37
iron mine            89.2      75         0       0      1
bloomery              5.7      25         0      13     62
smithy               43.9      65         0       5     28
coal pit             38.1      90         0       0      9
coke furnace         38.2      61         4       9     26
trapper              20.9      91         0       0      2
woodcutter           99.7      92         0       0      0
rock-salt mine      143.8      64         0       0      1
basket met by value, food left out: 59.7%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 23%
spending of those who work: food 72%, salt 5.7%, cloth 13.4%, tools 3.0%, services 6.2%
spending of owners: food 47%, salt 3.6%, cloth 25.3%, tools 6.0%, services 17.9%
coin a head held by: those who work 92.2, owners 11.2, markets 8.1, markets' debts -25.5, workshops 31.4, traders 54.8, town chests 0.1, lords and realm 11.1, abroad 49.5; all 232.8
coin a head spent by households a day: those who work 8.824, owners 2.338
made in a year at usual prices, x the first year: 2.42; coin struck so far, a head: 144.4
coin Gini: everyone 0.73, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    96    88      37534
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 82% of them
    seed drills, from 1780: 84% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2435
salt pan             13    84     0     0       1295
    iron evaporation pans, from 1580: 84% of them
sheep pasture        16    86     0     0        463
    clover and winter roots, from 1705: 86% of them
weaver               31    77    56     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 59% of them
    power looms, from 1805: 0% of them
spinner              42    70    29     0          -
    treadle spinning wheel, from 1535: 69% of them
    spinning jenny and water frame, from 1770: 30% of them
iron mine            16     0     0     0        735
bloomery             45    48     3     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 3% of them
coal pit             10     0     0     0       1357
trapper              30     0     0     0        389
woodcutter           31     0     0     0       1429
rock-salt mine        7     0     0     0        563
from over the sea: grain               4.6 a day, listed at most 240.0 a day
from over the sea: salt               11.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                1.6 a day, listed at most 90.0 a day
from over the sea: cloth             104.8 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12259 people, food 95.2%, other needs 61.6%
each world, people (food met): 11112 (95.3%), 11277 (95.1%), 12655 (95.0%), 13993 (95.3%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.8      16.7       5.6      42.7       0.0      14.7       0.0
people                           12259.3    2286.6    7338.3     340.6    6773.7    1573.4    2634.4
people, x day 0                     3.26      2.17      2.71      0.71      3.61      1.17         -
food met %                          95.2      98.7      92.6      99.0      92.0      99.6      99.3
other needs met %                   61.6      88.9      42.2      90.9      37.9      94.7      92.8
missed for coin, % of meals          4.8       1.3       7.4       1.0       8.0       0.4       0.7
born per 1,000                      33.4      34.6      32.6      34.7      32.4      34.8      34.8
died of hunger                       4.5       1.2       6.9       0.9       7.5       0.4       0.6
died otherwise                      23.3      23.4      23.2      23.1      23.2      23.3      23.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.4      15.9      38.5      13.1      51.6      11.1      18.5
food price x                         2.1       2.7       1.6       2.6       1.4       1.8       1.6
other prices x                       1.5       1.5       1.5       1.3       1.4       1.5       1.6
coin a head: who work               95.4     164.1      44.4     160.9      31.9     206.1     182.6
owners                              11.1      20.2       5.4      15.2       3.7      21.2      18.8
markets                              5.8       8.6       4.4      10.9       4.4       5.6       7.3
markets' debts                     -32.2     -47.1     -19.5     -51.7     -15.2     -58.1     -54.6
workshops                           26.4      46.0      15.2      60.4      12.4      53.2      41.4
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.8       1.5      -6.3       1.6      -2.0       0.2
without a roof %                     7.2      10.6       6.6      12.5       6.8       6.6       5.7
without a place at work %            7.6       0.6      12.6       0.1      13.5       0.0       0.2
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.8, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 97%, warehouses 94%, flood banks 98%, harbour works 68%, paving 61%, monastery 56%, cathedral 89%, canal cut 96%, station 97%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.6%, services 98.0%, owners 95.0%
meals missed, points of all meals, of each one's share of people: smithy 0.85 of 7, owners 0.75 of 15, bloomery 0.68 of 7, bakery 0.58 of 8, salter 0.47 of 5, weaver 0.45 of 5, spinner 0.43 of 5, coke furnace 0.21 of 2, domestic service 0.09 of 6
owners in towns under 100: 0.5% of all people, fed 99.6%, takings buy 3.3 days' food, purse 13 days'
owners in towns 100 to 300: 5.6% of all people, fed 99.9%, takings buy 4.3 days' food, purse 23 days'
owners in towns 300 to 1,000: 1.6% of all people, fed 99.1%, takings buy 1.7 days' food, purse 8 days'
owners in towns over 1,000: 7.2% of all people, fed 90.0%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15741.6      -        0        0      0    1.13
bread               0.0   9457.4      -        0        0      0    0.90
fresh fish          0.0   2067.0      -        0        0      3    4.02
salt             1317.8   1459.8     62       38        0      0    0.89
salted fish         0.0    944.3      -        0        0      1    2.15
wool                0.0    350.0      -        0        0      2    2.33
cloth             588.4    458.0     59       41        0      0    1.42
yarn                0.0    393.2      -        0        0     19    1.52
iron ore            0.0    124.9      -        0        0      2    1.87
iron                0.0     62.3      -        0        0     13    1.22
tools              78.5     62.2     64       36        0      0    1.30
coal                0.0     58.7      -        0        0     17    0.87
furs                0.0     28.0      -        0        0     75    0.35
timber              0.0    129.4      -        0        0      0    1.59
workshop           made/d  hands% per head%  input%  idle%
grain farm        15717.4      27         0       0      0
bakery             9461.2      49        30       0     14
fishery            2065.2       4         0       0      0
salt pan           1188.8      24         0       0      1
salter              918.7      37        13       3     43
sheep pasture       346.3      30         0       0      0
weaver              247.0      50         6       0     39
spinner             383.9      47         4       3     43
iron mine           123.8      61         0       0      2
bloomery              4.4      14         0       3     84
smithy               61.0      67         0       0     31
coal pit             57.3      83         0       0     15
coke furnace         56.8      58         4       3     35
trapper              27.7      92         0       0      1
woodcutter          129.0      92         0       0      0
rock-salt mine      189.9      65         0       0      1
basket met by value, food left out: 60.3%
work: farming and fishing 32%, industry mining and forestry 46%, services and carrying 22%
spending of those who work: food 74%, salt 5.7%, cloth 11.4%, tools 2.3%, services 6.7%
spending of owners: food 52%, salt 3.4%, cloth 21.4%, tools 4.9%, services 18.6%
coin a head held by: those who work 95.1, owners 11.1, markets 5.9, markets' debts -31.9, workshops 26.3, traders 70.0, town chests 0.1, lords and realm 13.4, abroad 42.3; all 232.2
coin a head spent by households a day: those who work 8.405, owners 2.143
made in a year at usual prices, x the first year: 3.12; coin struck so far, a head: 166.6
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    97    92      42028
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 85% of them
    seed drills, from 1780: 93% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2391
salt pan             13    89     0     0       1295
    iron evaporation pans, from 1580: 89% of them
sheep pasture        14    90     0     0        393
    clover and winter roots, from 1705: 90% of them
weaver               33    76    62    47          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 50% of them
spinner              42    76    49     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 51% of them
iron mine            14     0     0     0        607
bloomery             44    49     4     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 4% of them
coal pit             11     0     0     0       1640
trapper              29     0     0     0        377
woodcutter           30     0     0     0       1386
rock-salt mine        8     0     0     0        554
from over the sea: grain              11.3 a day, listed at most 240.0 a day
from over the sea: salt               79.5 a day, listed at most 250.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth             202.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 13992 people, food 94.8%, other needs 58.5%
each world, people (food met): 12610 (94.5%), 12795 (94.8%), 14533 (95.0%), 16028 (95.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.8      16.7       5.6      42.7       0.0      14.7       0.0
people                           13991.9    2427.6    8627.4     341.0    7960.6    1792.1    2936.9
people, x day 0                     3.72      2.30      3.19      0.72      4.25      1.33         -
food met %                          94.8      98.9      92.2      99.3      91.6      99.5      99.3
other needs met %                   58.5      90.5      38.1      91.9      33.5      94.6      92.8
missed for coin, % of meals          5.2       1.1       7.8       0.7       8.4       0.5       0.7
born per 1,000                      33.3      34.6      32.4      34.9      32.2      34.8      34.8
died of hunger                       4.9       1.0       7.4       0.7       7.9       0.5       0.6
died otherwise                      21.5      22.2      21.3      22.8      21.2      22.3      21.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 24.6      16.3      39.7      12.3      52.8      12.1      20.4
food price x                         2.1       2.8       1.6       2.6       1.5       1.8       1.7
other prices x                       1.7       1.6       1.6       1.5       1.6       1.6       1.7
coin a head: who work               97.9     184.4      42.7     185.0      29.4     214.9     193.7
owners                              11.1      21.7       5.0      16.4       3.3      22.0      20.0
markets                              5.3       7.1       4.1       8.8       4.1       5.0       7.0
markets' debts                     -34.2     -55.6     -20.1     -60.5     -15.9     -66.1     -58.8
workshops                           24.4      45.5      14.0      64.7      11.5      48.3      38.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.8       1.9      -3.4       2.1       0.1      -2.1
without a roof %                    10.5      11.3      12.7      10.1      13.3       5.1       3.6
without a place at work %            8.9       0.4      14.3       0.0      15.4       0.0       0.3
meals missed: 0.0% for lack of food on sale, 5.2% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 0.6, otherwise 21.0
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 98%, inn 98%, warehouses 96%, flood banks 98%, harbour works 75%, paving 67%, monastery 61%, cathedral 92%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 86%
food met by living: land 99.7%, crafts 90.5%, services 97.8%, owners 94.4%
meals missed, points of all meals, of each one's share of people: smithy 0.89 of 8, owners 0.83 of 15, bloomery 0.75 of 7, bakery 0.58 of 8, salter 0.52 of 5, weaver 0.50 of 5, spinner 0.45 of 5, coke furnace 0.23 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.5% of all people, fed 99.5%, takings buy 3.6 days' food, purse 13 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.8%, takings buy 5.5 days' food, purse 31 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 99.5%, takings buy 4.2 days' food, purse 28 days'
owners in towns over 1,000: 7.8% of all people, fed 89.6%, takings buy 0.4 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18842.7      -        0        0      0    1.04
bread               0.0  10632.6      -        0        0      0    0.82
fresh fish          0.0   2067.4      -        0        0      4    4.46
salt             1504.0   1541.5     59       41        0      0    0.92
salted fish         0.0    954.6      -        0        0      1    2.26
wool                0.0    351.6      -        0        0      2    2.53
cloth             671.5    505.8     56       44        0      0    1.45
yarn                0.0    396.1      -        0        0     16    1.67
iron ore            0.0    139.2      -        0        0      3    2.29
iron                0.0     68.2      -        0        0     13    1.44
tools              89.5     67.0     60       40        0      0    1.44
coal                0.0     66.1      -        0        0     16    0.90
furs                0.0     27.3      -        0        0     72    0.34
timber              0.0    142.0      -        0        0      0    1.66
workshop           made/d  hands% per head%  input%  idle%
grain farm        18823.4      23         0       0      0
bakery            10658.0      42        35       0     16
fishery            2063.1       2         0       0      0
salt pan           1224.2      17         0       0      0
salter              912.8      33        14       4     46
sheep pasture       346.7      25         0       0      1
weaver              247.6      45         6       0     45
spinner             387.8      46         3       6     42
iron mine           137.3      61         0       0      1
bloomery              3.3      12         0       3     85
smithy               65.3      66         0       2     31
coal pit             64.6      85         0       0     13
coke furnace         63.4      53         4       4     39
trapper              27.1      91         0       0      1
woodcutter          141.4      92         0       0      0
rock-salt mine      194.7      61         0       0      1
basket met by value, food left out: 57.2%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 73%, salt 6.1%, cloth 11.7%, tools 2.7%, services 6.2%
spending of owners: food 51%, salt 3.6%, cloth 22.2%, tools 5.4%, services 17.4%
coin a head held by: those who work 97.4, owners 11.1, markets 5.4, markets' debts -33.9, workshops 24.3, traders 70.6, town chests 0.1, lords and realm 12.6, abroad 43.3; all 230.8
coin a head spent by households a day: those who work 7.997, owners 2.041
made in a year at usual prices, x the first year: 3.50; coin struck so far, a head: 176.1
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           87   100    97    93      43246
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 94% of them
    reapers, from 1855: 71% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2391
salt pan             13    89     0     0       1295
    iron evaporation pans, from 1580: 89% of them
sheep pasture        14    91     0     0        393
    clover and winter roots, from 1705: 91% of them
weaver               35    75    60    50          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 53% of them
spinner              42    77    51     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 52% of them
iron mine            14     0     0     0        606
bloomery             45    49     4     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1715
trapper              29     0     0     0        377
woodcutter           30     0     0     0       1386
rock-salt mine        8     0     0     0        564
from over the sea: grain              18.2 a day, listed at most 240.0 a day
from over the sea: salt              121.1 a day, listed at most 250.0 a day
from over the sea: salted fish         4.3 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth             250.1 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/benchmarks/d_machines.toml

=== 1700 (4 worlds, last 10 years): 7187 people, food 96.2%, other needs 69.2%
each world, people (food met): 6580 (95.2%), 6936 (96.7%), 7200 (96.4%), 8032 (96.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           4.4       9.7       0.0      19.0       0.0       3.8       0.0
people                            7186.9    1727.2    3866.5     261.2    3469.7    1116.2    1593.2
people, x day 0                     1.91      1.64      1.43      0.51      1.85      0.84         -
food met %                          96.2      98.2      94.1      98.9      93.6      99.2      99.4
other needs met %                   69.2      75.3      61.2      77.8      58.3      82.9      87.6
missed for coin, % of meals          3.8       1.8       5.9       1.1       6.4       0.8       0.6
born per 1,000                      33.7      34.4      33.0      34.7      32.8      34.8      34.9
died of hunger                       3.8       1.7       5.9       1.0       6.4       0.7       0.5
died otherwise                      31.7      30.9      30.9      29.1      30.8      31.3      34.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 14.1      13.4      19.5      13.1      29.8       6.6      10.6
food price x                         1.5       1.9       1.5       2.5       1.4       1.4       1.1
other prices x                       2.2       2.0       2.2       2.0       2.3       2.1       2.5
coin a head: who work               62.6      57.8      57.1      56.2      51.6      87.5      90.1
owners                              16.8      10.1      23.4      10.0      19.2      33.8      11.7
markets                             13.9       9.6      19.2       7.3      20.2       8.5      10.9
markets' debts                     -15.1     -15.4     -15.4     -30.6     -13.1     -24.8     -14.8
workshops                           37.5      54.7      25.5      79.4      19.9      72.8      53.1
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -8.8       4.3     -13.6       5.3     -10.8      -0.7
without a roof %                     8.1      18.2       2.7      24.5       2.8       4.3       6.0
without a place at work %            4.7       1.0       8.3       0.0       9.2       0.0       0.0
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 6.2, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 94%, market hall 89%, inn 91%, warehouses 85%, flood banks 94%, harbour works 47%, paving 48%, monastery 48%, cathedral 71%, canal cut 84%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.0%, services 97.3%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 7, smithy 0.57 of 5, bloomery 0.53 of 5, weaver 0.43 of 5, salter 0.37 of 3, spinner 0.32 of 4, owners 0.24 of 15, domestic service 0.18 of 8, grain farm 0.11 of 27
owners in towns under 100: 2.1% of all people, fed 99.8%, takings buy 3.8 days' food, purse 24 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.9%, takings buy 3.1 days' food, purse 13 days'
owners in towns 300 to 1,000: 2.5% of all people, fed 98.0%, takings buy 1.9 days' food, purse 11 days'
owners in towns over 1,000: 4.8% of all people, fed 96.1%, takings buy 0.9 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7874.4      -        0        0      0    1.16
bread               0.0   5786.0      -        0        0      0    0.94
fresh fish          0.0   2105.3      -        0        0      6    2.47
salt              772.6    982.8     71       28        0      1    1.04
salted fish         0.0    789.2      -        0        0      0    1.57
wool                0.0    215.9      -        0        0     11    2.96
cloth             345.0    259.4     63       30        7      5    2.71
yarn                0.0    193.4      -        0        0     37    1.84
iron ore            0.0     73.4      -        0        0      8    2.46
iron                0.0     36.7      -        0        0     27    1.75
tools              46.0     36.7     72       24        4      3    2.09
furs                0.0     35.4      -        0        0     75    0.37
timber              0.0    144.0      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm         7854.3      61         0       0      0
bakery             5784.1      71        16       0      8
fishery            2105.7       6         0       0      0
salt pan            881.8      50         0       0      4
salter              782.7      57        10       7     24
sheep pasture       211.5      50         0       0      0
weaver              147.8      58        13      11     14
spinner             193.2      49         5      13     31
iron mine            73.1      78         0       0      4
bloomery             36.5      48         0      11     39
smithy               35.8      59         0       4     35
trapper              35.4      91         0       0      2
woodcutter          143.7      91         0       0      0
rock-salt mine       97.7      85         0       0      3
basket met by value, food left out: 66.9%
work: farming and fishing 37%, industry mining and forestry 34%, services and carrying 29%
spending of those who work: food 72%, salt 4.4%, cloth 14.2%, tools 3.0%, services 6.8%
spending of owners: food 39%, salt 3.0%, cloth 28.4%, tools 6.9%, services 23.0%
coin a head held by: those who work 62.9, owners 16.6, markets 13.9, markets' debts -15.2, workshops 37.5, traders 60.4, town chests 0.1, lords and realm 7.8, abroad 54.1; all 238.1
coin a head spent by households a day: those who work 8.883, owners 2.995
made in a year at usual prices, x the first year: 1.84; coin struck so far, a head: 116.8
coin Gini: everyone 0.75, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    93     0      35112
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2451
salt pan             13    80     0     0       1295
    iron evaporation pans, from 1580: 80% of them
sheep pasture        16     0     0     0        485
    clover and winter roots, from 1705: 0% of them
weaver               26    74     0     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        819
bloomery             44    45     0     0          -
    water-powered bellows, from 1560: 45% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        387
woodcutter           32     0     0     0       1444
rock-salt mine        5     0     0     0        390
from over the sea: grain              20.0 a day, listed at most 240.0 a day
from over the sea: salt                1.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                4.3 a day, listed at most 90.0 a day
from over the sea: cloth             110.8 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8305 people, food 95.6%, other needs 66.6%
each world, people (food met): 7639 (95.3%), 7891 (95.3%), 8369 (95.9%), 9321 (95.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           5.0      11.1       0.0      21.8       0.0       3.8       0.0
people                            8304.9    1712.9    4818.6     248.0    4381.1    1134.6    1773.4
people, x day 0                     2.21      1.62      1.78      0.49      2.34      0.85         -
food met %                          95.6      98.4      93.3      99.3      92.7      99.5      99.5
other needs met %                   66.6      81.7      53.3      84.7      49.5      88.4      92.5
missed for coin, % of meals          4.4       1.6       6.8       0.7       7.3       0.5       0.5
born per 1,000                      33.5      34.4      32.7      34.8      32.4      34.9      34.9
died of hunger                       4.4       1.5       6.7       0.6       7.3       0.5       0.4
died otherwise                      25.6      25.8      25.6      25.9      25.6      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.6      14.0      30.5      14.2      43.3       8.0      13.1
food price x                         1.7       2.1       1.5       2.3       1.3       1.6       1.3
other prices x                       1.7       1.7       1.7       1.6       1.6       1.8       1.8
coin a head: who work               79.3      99.8      51.4     106.6      41.0     137.8     145.0
owners                              11.3      12.0      11.2      11.8       9.7      16.2      12.3
markets                             15.1       9.2      20.4       8.3      21.3       7.6       9.7
markets' debts                     -18.4     -21.8     -15.9     -37.9     -12.4     -37.1     -23.3
workshops                           35.0      56.2      22.1      83.0      17.4      72.6      53.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.8       0.5     -13.6       1.1      -2.1      -1.3
without a roof %                     9.2      17.7       4.5      13.2       4.6       5.1      11.5
without a place at work %            8.5       0.8      14.4       0.0      15.7       0.0       0.0
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 93%, inn 94%, warehouses 90%, flood banks 95%, harbour works 54%, paving 53%, monastery 52%, cathedral 79%, canal cut 91%, station 0%, quarantine of ships and houses 97%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 89.7%, services 98.1%, owners 96.5%
meals missed, points of all meals, of each one's share of people: bakery 0.78 of 8, smithy 0.68 of 6, weaver 0.64 of 6, owners 0.52 of 15, spinner 0.51 of 5, salter 0.33 of 4, bloomery 0.33 of 4, coke furnace 0.16 of 2, domestic service 0.09 of 7
owners in towns under 100: 1.5% of all people, fed 99.8%, takings buy 3.6 days' food, purse 12 days'
owners in towns 100 to 300: 5.5% of all people, fed 99.9%, takings buy 3.4 days' food, purse 15 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 97.7%, takings buy 1.7 days' food, purse 9 days'
owners in towns over 1,000: 6.2% of all people, fed 92.4%, takings buy 0.6 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9867.5      -        0        0      0    1.16
bread               0.0   6622.6      -        0        0      0    0.94
fresh fish          0.0   2053.4      -        0        0      4    2.88
salt              892.7   1109.1     67       33        0      1    1.04
salted fish         0.0    800.9      -        0        0      0    1.80
wool                0.0    301.5      -        0        0      1    2.19
cloth             398.6    319.1     64       36        0      1    1.93
yarn                0.0    285.4      -        0        0     29    1.49
iron ore            0.0     86.4      -        0        0      3    2.10
iron                0.0     43.0      -        0        0     25    1.30
tools              53.1     42.9     69       31        1      1    1.67
coal                0.0     38.1      -        0        0     36    0.79
furs                0.0     28.8      -        0        0     80    0.37
timber              0.0     98.7      -        0        0      0    1.43
workshop           made/d  hands% per head%  input%  idle%
grain farm         9856.8      50         0       0      0
bakery             6610.3      62        21       0     11
fishery            2052.8       9         0       0      0
salt pan            972.5      43         0       0      2
salter              791.3      50        15       5     30
sheep pasture       297.5      45         0       0      0
weaver              209.7      62        10       1     20
spinner             284.7      62         3       2     30
iron mine            85.7      74         0       0      1
bloomery              5.4      26         0       5     68
smithy               42.1      63         0       2     34
coal pit             36.8      82         0       0     18
coke furnace         36.4      57         4       3     36
trapper              28.1      92         0       0      1
woodcutter           98.5      92         0       0      0
rock-salt mine      127.5      65         0       0      1
basket met by value, food left out: 65.4%
work: farming and fishing 36%, industry mining and forestry 39%, services and carrying 25%
spending of those who work: food 73%, salt 5.1%, cloth 12.3%, tools 2.6%, services 6.8%
spending of owners: food 45%, salt 3.3%, cloth 24.5%, tools 5.6%, services 21.9%
coin a head held by: those who work 79.4, owners 11.2, markets 15.0, markets' debts -18.5, workshops 35.0, traders 55.4, town chests 0.1, lords and realm 9.3, abroad 45.2; all 232.0
coin a head spent by households a day: those who work 8.673, owners 2.568
made in a year at usual prices, x the first year: 2.13; coin struck so far, a head: 130.4
coin Gini: everyone 0.73, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    94    69      36832
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 69% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2451
salt pan             13    82     0     0       1295
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16    79     0     0        473
    clover and winter roots, from 1705: 79% of them
weaver               29    75    37     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 37% of them
    power looms, from 1805: 0% of them
spinner              41    64     0     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        783
bloomery             45    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
coal pit              8     0     0     0       1127
trapper              31     0     0     0        391
woodcutter           31     0     0     0       1433
rock-salt mine        7     0     0     0        550
from over the sea: grain              10.1 a day, listed at most 240.0 a day
from over the sea: salt                7.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                3.5 a day, listed at most 90.0 a day
from over the sea: cloth             108.0 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9528 people, food 95.4%, other needs 62.6%
each world, people (food met): 8452 (95.3%), 8739 (95.3%), 10243 (95.4%), 10677 (95.3%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           5.1      11.1       0.5      22.5       0.0       4.2       0.0
people                            9527.9    1732.0    5895.7     224.4    5464.7    1154.1    1900.2
people, x day 0                     2.54      1.64      2.18      0.46      2.91      0.87         -
food met %                          95.4      98.8      93.0      99.3      92.5      99.6      99.7
other needs met %                   62.6      87.2      45.9      89.7      42.1      93.1      94.0
missed for coin, % of meals          4.6       1.2       7.0       0.7       7.5       0.4       0.3
born per 1,000                      33.4      34.6      32.6      34.9      32.4      34.9      34.9
died of hunger                       4.6       1.2       7.0       0.6       7.5       0.4       0.3
died otherwise                      25.0      25.0      24.7      25.2      24.6      25.3      26.1
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.0      15.4      28.7      14.3      39.2       9.4      14.1
food price x                         2.1       2.7       1.8       3.3       1.4       2.1       1.5
other prices x                       2.1       2.1       2.1       2.2       1.8       2.3       2.2
coin a head: who work               91.2     156.3      46.7     169.4      35.2     194.5     179.2
owners                              11.6      18.8       7.7      24.6       5.5      24.7      18.0
markets                              8.2       8.3       8.3       7.9       8.6       7.5       7.5
markets' debts                     -26.4     -38.3     -18.4     -58.7     -14.7     -49.7     -43.8
workshops                           31.8      56.8      17.9      92.2      13.8      71.7      54.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.3       2.7      -2.2       3.3      -3.3      -6.2
without a roof %                    14.7      19.7      15.0      18.9      15.3       7.9      10.5
without a place at work %            8.2       0.5      13.1       0.1      14.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.5, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 93%, inn 95%, warehouses 92%, flood banks 97%, harbour works 61%, paving 58%, monastery 56%, cathedral 84%, canal cut 94%, station 0%, quarantine of ships and houses 99%, general inoculation 99%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 91.3%, services 97.8%, owners 94.7%
meals missed, points of all meals, of each one's share of people: owners 0.80 of 15, smithy 0.78 of 8, bakery 0.65 of 8, weaver 0.51 of 5, salter 0.49 of 5, bloomery 0.45 of 7, spinner 0.40 of 5, coke furnace 0.14 of 2, domestic service 0.11 of 6
owners in towns under 100: 1.2% of all people, fed 99.8%, takings buy 4.7 days' food, purse 17 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.9%, takings buy 4.4 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.4% of all people, fed 98.9%, takings buy 1.8 days' food, purse 10 days'
owners in towns over 1,000: 7.1% of all people, fed 89.1%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11762.9      -        0        0      0    1.36
bread               0.0   7313.9      -        0        0      0    1.10
fresh fish          0.0   2013.7      -        0        0      3    3.54
salt             1024.2   1171.5     64       36        0      1    1.27
salted fish         0.0    819.1      -        0        0      0    2.23
wool                0.0    310.9      -        0        0      3    2.85
cloth             457.3    333.3     58       42        0      1    2.26
yarn                0.0    344.9      -        0        0     30    1.75
iron ore            0.0     91.1      -        0        0      6    2.59
iron                0.0     45.1      -        0        0     25    1.65
tools              61.0     44.3     60       35        4      1    2.07
coal                0.0     41.0      -        0        0     33    0.98
furs                0.0     20.6      -        0        0     83    0.36
timber              0.0     91.4      -        0        0      0    1.84
workshop           made/d  hands% per head%  input%  idle%
grain farm        11753.8      47         0       0      0
bakery             7322.8      59        23       0     12
fishery            2011.5      15         0       0      0
salt pan           1018.2      42         0       0      1
salter              807.5      46        14       4     34
sheep pasture       306.7      42         0       0      0
weaver              220.5      55        11       3     25
spinner             336.2      36         4       7     50
iron mine            89.6      73         0       0      1
bloomery              5.1      29         0      13     58
smithy               43.1      65         0       7     26
coal pit             39.2      88         0       0     10
coke furnace         38.8      62         4       9     25
trapper              20.5      92         0       0      1
woodcutter           91.1      93         0       0      0
rock-salt mine      145.5      64         0       0      1
basket met by value, food left out: 60.0%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 23%
spending of those who work: food 71%, salt 5.5%, cloth 14.1%, tools 3.1%, services 6.2%
spending of owners: food 46%, salt 3.5%, cloth 26.2%, tools 6.1%, services 17.8%
coin a head held by: those who work 91.1, owners 11.7, markets 8.2, markets' debts -26.5, workshops 31.7, traders 56.8, town chests 0.1, lords and realm 11.0, abroad 49.6; all 233.5
coin a head spent by households a day: those who work 8.784, owners 2.357
made in a year at usual prices, x the first year: 2.42; coin struck so far, a head: 144.5
coin Gini: everyone 0.73, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    96    88      37086
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 83% of them
    seed drills, from 1780: 85% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2449
salt pan             13    84     0     0       1295
    iron evaporation pans, from 1580: 84% of them
sheep pasture        16    86     0     0        470
    clover and winter roots, from 1705: 86% of them
weaver               31    76    56     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 0% of them
spinner              43    68    29     0          -
    treadle spinning wheel, from 1535: 67% of them
    spinning jenny and water frame, from 1770: 30% of them
iron mine            16     0     0     0        778
bloomery             45    47     3     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 3% of them
coal pit              9     0     0     0       1308
trapper              31     0     0     0        390
woodcutter           31     0     0     0       1432
rock-salt mine        7     0     0     0        563
from over the sea: grain               4.4 a day, listed at most 240.0 a day
from over the sea: salt                4.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth             109.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12126 people, food 95.2%, other needs 61.5%
each world, people (food met): 10788 (95.3%), 11304 (95.4%), 12864 (94.9%), 13550 (95.1%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.1      15.3       5.6      38.5       0.0      12.6       0.0
people                           12126.4    2192.5    7391.7     315.0    6794.4    1610.9    2542.3
people, x day 0                     3.23      2.08      2.73      0.65      3.62      1.21         -
food met %                          95.2      98.9      92.7      98.5      92.1      99.4      99.3
other needs met %                   61.5      89.7      42.6      89.0      38.0      93.9      92.8
missed for coin, % of meals          4.8       1.1       7.3       1.5       7.9       0.6       0.7
born per 1,000                      33.4      34.6      32.6      34.5      32.4      34.8      34.8
died of hunger                       4.6       1.0       6.9       1.3       7.5       0.5       0.6
died otherwise                      23.6      23.7      23.2      23.0      23.2      23.8      24.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 24.6      18.1      38.3      13.6      49.8      13.5      19.7
food price x                         2.1       2.8       1.5       2.6       1.4       1.9       1.6
other prices x                       1.7       1.7       1.6       1.6       1.6       1.7       1.7
coin a head: who work               94.4     164.6      45.5     158.0      32.0     194.2     181.4
owners                              11.5      21.9       5.7      19.0       3.7      23.9      18.6
markets                              5.9       8.8       4.6      11.5       4.7       5.9       7.0
markets' debts                     -33.0     -52.1     -19.6     -49.0     -15.4     -62.1     -54.2
workshops                           26.6      46.9      15.6      62.7      12.6      51.7      41.7
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.8       1.9     -10.5       2.2      -3.0      -1.2
without a roof %                     8.2      12.7       7.3      13.3       7.7       4.2       6.7
without a place at work %            8.9       0.3      14.5       0.1      15.7       0.0       0.2
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 1.0, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 96%, inn 96%, warehouses 94%, flood banks 98%, harbour works 68%, paving 61%, monastery 55%, cathedral 88%, canal cut 95%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.6%, services 98.0%, owners 95.0%
meals missed, points of all meals, of each one's share of people: smithy 0.87 of 7, owners 0.75 of 15, bakery 0.61 of 8, bloomery 0.59 of 6, salter 0.51 of 5, weaver 0.50 of 5, spinner 0.39 of 5, coke furnace 0.20 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.6% of all people, fed 99.4%, takings buy 3.6 days' food, purse 15 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.8%, takings buy 4.4 days' food, purse 23 days'
owners in towns 300 to 1,000: 1.2% of all people, fed 99.1%, takings buy 2.4 days' food, purse 12 days'
owners in towns over 1,000: 7.5% of all people, fed 90.3%, takings buy 0.4 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15644.8      -        0        0      0    1.16
bread               0.0   9048.8      -        0        0      0    0.94
fresh fish          0.0   2094.6      -        0        0      3    4.01
salt             1303.5   1459.3     62       38        0      0    0.97
salted fish         0.0    950.5      -        0        0      0    2.20
wool                0.0    349.2      -        0        0      3    2.60
cloth             582.0    446.9     58       42        0      0    1.50
yarn                0.0    387.6      -        0        0     18    1.63
iron ore            0.0    119.9      -        0        0      3    2.14
iron                0.0     60.3      -        0        0     16    1.39
tools              77.6     60.1     63       37        0      1    1.53
coal                0.0     57.3      -        0        0     19    0.90
furs                0.0     25.4      -        0        0     77    0.35
timber              0.0    122.6      -        0        0      0    1.63
workshop           made/d  hands% per head%  input%  idle%
grain farm        15632.0      28         0       0      0
bakery             9053.0      50        28       0     15
fishery            2091.7       2         0       0      0
salt pan           1198.9      23         0       0      0
salter              930.1      40        12       4     41
sheep pasture       335.6      29         0       0      1
weaver              234.7      42         6       0     48
spinner             369.6      28         4       7     59
iron mine           118.5      66         0       0      1
bloomery              4.2      17         0       6     76
smithy               58.4      66         0       0     32
coal pit             55.7      81         0       0     18
coke furnace         54.8      58         4       6     32
trapper              25.1      93         0       0      0
woodcutter          121.9      93         0       0      0
rock-salt mine      186.3      62         0       0      1
basket met by value, food left out: 59.9%
work: farming and fishing 33%, industry mining and forestry 46%, services and carrying 22%
spending of those who work: food 74%, salt 5.8%, cloth 11.4%, tools 2.6%, services 6.6%
spending of owners: food 51%, salt 3.5%, cloth 21.6%, tools 5.4%, services 18.8%
coin a head held by: those who work 94.2, owners 11.5, markets 5.9, markets' debts -33.0, workshops 26.5, traders 69.4, town chests 0.1, lords and realm 12.9, abroad 44.5; all 232.0
coin a head spent by households a day: those who work 8.612, owners 2.219
made in a year at usual prices, x the first year: 3.08; coin struck so far, a head: 165.5
coin Gini: everyone 0.75, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    98    94      41333
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2401
salt pan             13    87     0     0       1295
    iron evaporation pans, from 1580: 87% of them
sheep pasture        15    88     0     0        412
    clover and winter roots, from 1705: 88% of them
weaver               34    74    58    42          -
    fulling stock, from 1480: 67% of them
    flying shuttle, from 1735: 56% of them
    power looms, from 1805: 51% of them
spinner              42    76    42     0          -
    treadle spinning wheel, from 1535: 69% of them
    spinning jenny and water frame, from 1770: 49% of them
iron mine            15     0     0     0        636
bloomery             44    49     4     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 4% of them
coal pit             11     0     0     0       1627
trapper              30     0     0     0        379
woodcutter           30     0     0     0       1396
rock-salt mine        8     0     0     0        564
from over the sea: grain               7.3 a day, listed at most 240.0 a day
from over the sea: salt               73.5 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool               10.1 a day, listed at most 90.0 a day
from over the sea: cloth             200.8 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 13831 people, food 95.1%, other needs 59.0%
each world, people (food met): 12277 (94.6%), 12968 (95.3%), 14707 (95.1%), 15373 (95.2%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.1      15.3       5.6      38.5       0.0      12.6       0.0
people                           13831.0    2352.0    8637.2     335.6    7919.0    1872.2    2841.8
people, x day 0                     3.68      2.23      3.19      0.70      4.22      1.40         -
food met %                          95.1      98.9      92.7      98.6      92.0      99.3      99.3
other needs met %                   59.0      90.1      39.8      89.7      34.8      93.6      92.6
missed for coin, % of meals          4.9       1.1       7.3       1.4       8.0       0.7       0.7
born per 1,000                      33.4      34.7      32.5      34.8      32.3      34.8      34.8
died of hunger                       4.7       1.0       7.0       1.3       7.6       0.6       0.7
died otherwise                      21.5      22.2      21.2      23.4      21.2      21.9      21.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 26.3      18.8      40.2      12.4      51.7      15.1      22.0
food price x                         2.1       2.8       1.6       2.5       1.5       1.8       1.6
other prices x                       1.7       1.7       1.6       1.5       1.6       1.7       1.7
coin a head: who work               97.2     171.3      47.3     166.1      32.7     202.5     192.5
owners                              11.4      22.3       5.6      16.3       3.9      21.5      19.5
markets                              5.3       7.1       4.1      10.5       4.2       5.0       7.2
markets' debts                     -34.9     -57.4     -19.9     -51.9     -15.9     -62.4     -60.9
workshops                           24.3      44.3      14.8      62.1      12.3      45.8      37.7
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -6.0       3.2      -2.7       3.7      -4.4      -5.0
without a roof %                     7.9      10.1       7.9       7.0       8.5       3.0       5.5
without a place at work %            9.6       0.2      15.2       0.1      16.6       0.0       0.3
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.7, of sickness and calamity 0.5, otherwise 21.0
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 97%, warehouses 96%, flood banks 99%, harbour works 76%, paving 66%, monastery 60%, cathedral 91%, canal cut 96%, station 99%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 84%
food met by living: land 99.7%, crafts 91.0%, services 98.0%, owners 94.4%
meals missed, points of all meals, of each one's share of people: smithy 0.91 of 8, owners 0.84 of 15, bloomery 0.62 of 7, bakery 0.60 of 8, salter 0.52 of 5, weaver 0.50 of 5, spinner 0.38 of 5, coke furnace 0.17 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.4% of all people, fed 99.4%, takings buy 3.8 days' food, purse 14 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.8%, takings buy 5.9 days' food, purse 38 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.4%, takings buy 3.7 days' food, purse 20 days'
owners in towns over 1,000: 7.9% of all people, fed 89.6%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18672.2      -        0        0      0    1.04
bread               0.0  10518.6      -        0        0      0    0.82
fresh fish          0.0   2087.2      -        0        0      4    4.24
salt             1486.7   1539.9     59       41        0      0    0.96
salted fish         0.0    951.7      -        0        0      0    2.27
wool                0.0    354.0      -        0        0      3    2.66
cloth             663.8    501.4     56       44        0      0    1.47
yarn                0.0    396.9      -        0        0     17    1.68
iron ore            0.0    135.8      -        0        0      3    2.23
iron                0.0     67.4      -        0        0     14    1.41
tools              88.5     66.5     61       39        0      1    1.46
coal                0.0     64.6      -        0        0     17    0.85
furs                0.0     26.8      -        0        0     75    0.35
timber              0.0    149.5      -        0        0      0    1.62
workshop           made/d  hands% per head%  input%  idle%
grain farm        18644.4      23         0       0      0
bakery            10540.9      45        33       0     15
fishery            2084.3       2         0       0      0
salt pan           1245.6      17         0       0      0
salter              924.4      35        12       4     45
sheep pasture       337.3      25         0       0      1
weaver              235.6      33         7       0     56
spinner             380.9      25         5       9     60
iron mine           133.3      60         0       0      1
bloomery              4.0      14         0       6     80
smithy               64.8      65         0       0     33
coal pit             62.6      84         0       0     14
coke furnace         61.0      53         4       7     35
trapper              26.5      92         0       0      1
woodcutter          148.7      92         0       0      0
rock-salt mine      175.8      60         0       0      1
basket met by value, food left out: 57.8%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 22%
spending of those who work: food 73%, salt 6.2%, cloth 11.8%, tools 2.7%, services 6.4%
spending of owners: food 50%, salt 3.7%, cloth 22.2%, tools 5.4%, services 18.3%
coin a head held by: those who work 96.9, owners 11.4, markets 5.3, markets' debts -34.8, workshops 24.2, traders 71.7, town chests 0.1, lords and realm 12.2, abroad 43.8; all 230.8
coin a head spent by households a day: those who work 7.986, owners 2.046
made in a year at usual prices, x the first year: 3.48; coin struck so far, a head: 175.6
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    98    94      42809
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 88% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 69% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2401
salt pan             13    88     0     0       1295
    iron evaporation pans, from 1580: 88% of them
sheep pasture        15    92     0     0        412
    clover and winter roots, from 1705: 92% of them
weaver               35    73    58    48          -
    fulling stock, from 1480: 66% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 58% of them
spinner              42    76    45     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 52% of them
iron mine            15     0     0     0        636
bloomery             44    48     4     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1715
trapper              30     0     0     0        379
woodcutter           30     0     0     0       1396
rock-salt mine        8     0     0     0        564
from over the sea: grain              18.3 a day, listed at most 240.0 a day
from over the sea: salt              115.3 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool               11.1 a day, listed at most 90.0 a day
from over the sea: cloth             253.7 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/benchmarks/e_machines_and_freight.toml

=== 1700 (4 worlds, last 10 years): 6868 people, food 95.9%, other needs 67.9%
each world, people (food met): 5911 (94.7%), 6885 (96.1%), 7312 (96.7%), 7362 (96.3%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           4.4       9.7       0.0      18.8       0.0       5.9       0.0
people                            6867.6    1780.4    3709.0     297.4    3314.4    1157.1    1378.2
people, x day 0                     1.83      1.69      1.37      0.58      1.77      0.87         -
food met %                          95.9      97.9      93.8      99.1      93.2      98.7      99.5
other needs met %                   67.9      71.4      60.9      76.1      58.6      77.4      85.4
missed for coin, % of meals          4.1       2.1       6.2       0.9       6.8       1.3       0.5
born per 1,000                      33.6      34.3      32.8      34.9      32.6      34.6      34.8
died of hunger                       4.0       2.0       6.1       0.8       6.7       1.3       0.5
died otherwise                      31.9      29.2      31.8      27.8      31.7      29.6      36.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 14.2      12.4      20.4      11.0      30.6       6.7      11.4
food price x                         1.3       1.5       1.4       1.9       1.5       1.1       1.0
other prices x                       2.0       1.6       2.1       1.5       2.2       1.8       2.4
coin a head: who work               62.3      44.8      58.6      49.0      54.5      71.0     100.6
owners                              20.1       8.3      29.5       9.7      30.0      12.3      12.1
markets                             17.8       9.7      25.3      10.8      27.3       7.0       9.6
markets' debts                     -16.2     -14.6     -16.8     -23.6     -14.6     -22.0     -19.0
workshops                           36.7      49.7      25.4      73.8      20.5      62.1      54.0
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.0       3.5      -8.7       3.9      -3.2      -2.6
without a roof %                     9.4      21.9       2.3      25.8       2.2       4.4       9.7
without a place at work %            4.6       1.0       8.2       0.0       9.1       0.3       0.0
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 6.4, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 95%, market hall 89%, inn 92%, warehouses 83%, flood banks 95%, harbour works 49%, paving 49%, monastery 49%, cathedral 69%, canal cut 80%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 89.5%, services 97.2%, owners 98.1%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 7, smithy 0.64 of 5, weaver 0.49 of 5, bloomery 0.44 of 5, salter 0.37 of 3, spinner 0.37 of 4, owners 0.28 of 15, domestic service 0.18 of 8, grain farm 0.11 of 27
owners in towns under 100: 2.7% of all people, fed 99.8%, takings buy 3.9 days' food, purse 16 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.9%, takings buy 3.9 days' food, purse 29 days'
owners in towns 300 to 1,000: 3.1% of all people, fed 96.8%, takings buy 1.4 days' food, purse 7 days'
owners in towns over 1,000: 4.6% of all people, fed 96.2%, takings buy 1.2 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7432.7      -        0        0      0    1.01
bread               0.0   5607.5      -        0        0      0    0.81
fresh fish          0.0   2137.0      -        0        0      6    2.11
salt              738.3    924.0     71       29        0      1    0.90
salted fish         0.0    747.7      -        0        0      0    1.42
wool                0.0    189.8      -        0        0     11    2.56
cloth             329.7    247.6     62       31        7      8    2.33
yarn                0.0    171.5      -        0        0     34    1.59
iron ore            0.0     67.9      -        0        0     13    2.51
iron                0.0     33.9      -        0        0     26    1.79
tools              44.0     34.0     69       25        6      9    2.12
furs                0.0     41.0      -        0        0     69    0.33
timber              0.0    140.4      -        0        0      0    1.31
workshop           made/d  hands% per head%  input%  idle%
grain farm         7402.7      60         0       0      0
bakery             5594.2      71        15       0      7
fishery            2136.5       5         0       0      0
salt pan            824.1      52         0       0      6
salter              739.1      49        16       8     25
sheep pasture       185.8      54         0       0      0
weaver              130.7      56        13      10     17
spinner             170.7      54         2      13     28
iron mine            67.4      73         0       0      9
bloomery             33.7      48         0      16     35
smithy               33.1      58         0       7     33
trapper              40.9      91         0       0      1
woodcutter          140.0      91         0       0      0
rock-salt mine       93.6      85         0       0      2
basket met by value, food left out: 65.1%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 29%
spending of those who work: food 73%, salt 4.0%, cloth 12.8%, tools 2.9%, services 7.0%
spending of owners: food 39%, salt 2.9%, cloth 26.4%, tools 6.6%, services 25.4%
coin a head held by: those who work 62.5, owners 19.8, markets 17.5, markets' debts -16.3, workshops 36.7, traders 59.2, town chests 0.0, lords and realm 7.0, abroad 57.0; all 243.4
coin a head spent by households a day: those who work 8.970, owners 3.148
made in a year at usual prices, x the first year: 1.75; coin struck so far, a head: 115.5
coin Gini: everyone 0.77, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    94     0      33713
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2542
salt pan             14    82     0     0       1382
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16     0     0     0        478
    clover and winter roots, from 1705: 0% of them
weaver               25    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    63     0     0          -
    treadle spinning wheel, from 1535: 63% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        834
bloomery             44    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        391
woodcutter           31     0     0     0       1435
rock-salt mine        6     0     0     0        411
from over the sea: grain              27.7 a day, listed at most 240.0 a day
from over the sea: salt                3.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                3.9 a day, listed at most 90.0 a day
from over the sea: cloth             116.5 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7542 people, food 95.7%, other needs 67.2%
each world, people (food met): 6397 (94.4%), 7716 (95.7%), 7701 (96.3%), 8353 (96.2%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           4.4       9.7       0.0      18.8       0.0       5.9       0.0
people                            7541.8    1781.0    4152.1     308.0    3746.4    1171.6    1608.7
people, x day 0                     2.00      1.69      1.53      0.62      2.00      0.87         -
food met %                          95.7      97.9      93.3      98.8      92.7      98.7      99.5
other needs met %                   67.2      70.0      58.8      73.2      55.9      77.7      87.9
missed for coin, % of meals          4.3       2.1       6.7       1.2       7.3       1.3       0.5
born per 1,000                      33.5      34.3      32.6      34.4      32.4      34.6      34.8
died of hunger                       4.3       2.0       6.7       1.1       7.3       1.2       0.5
died otherwise                      25.6      25.8      25.6      25.9      25.6      25.5      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.7      14.5      30.5      13.4      43.2       9.2      16.2
food price x                         1.4       1.6       1.5       2.3       1.3       1.2       1.0
other prices x                       1.7       1.5       1.8       1.6       1.9       1.5       1.9
coin a head: who work               66.1      48.2      55.0      42.1      50.2      76.3     121.5
owners                              15.1       6.6      21.4      10.3      21.5      10.0       9.9
markets                             21.9       8.9      32.4      10.6      35.1       6.6       9.7
markets' debts                     -15.0     -15.2     -14.3     -24.0     -11.5     -24.7     -19.0
workshops                           35.1      48.8      24.3      74.3      20.0      62.0      49.5
town chests                          0.0       0.0       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.3       2.8      -5.1       4.4      -9.9      -2.3
without a roof %                     8.6      20.6       2.2      27.9       2.2       4.2      11.1
without a place at work %            5.6       1.4       9.8       0.2      10.8       0.6       0.1
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 95%, market hall 90%, inn 93%, warehouses 85%, flood banks 95%, harbour works 51%, paving 52%, monastery 50%, cathedral 72%, canal cut 84%, station 0%, quarantine of ships and houses 94%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 88.5%, services 97.9%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 8, smithy 0.68 of 5, weaver 0.65 of 5, spinner 0.51 of 4, bloomery 0.45 of 4, salter 0.35 of 3, owners 0.23 of 15, coke furnace 0.14 of 1, domestic service 0.11 of 7
owners in towns under 100: 2.0% of all people, fed 99.8%, takings buy 3.6 days' food, purse 12 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.8%, takings buy 3.4 days' food, purse 14 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 97.9%, takings buy 1.6 days' food, purse 9 days'
owners in towns over 1,000: 5.6% of all people, fed 96.9%, takings buy 1.2 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8939.0      -        0        0      0    0.91
bread               0.0   6424.3      -        0        0      0    0.72
fresh fish          0.0   2111.9      -        0        0      7    2.30
salt              810.7    987.3     67       32        1      2    0.94
salted fish         0.0    754.3      -        0        0      1    1.53
wool                0.0    250.5      -        0        0      2    1.78
cloth             362.0    301.6     66       32        1      3    1.70
yarn                0.0    229.9      -        0        0     24    1.14
iron ore            0.0     78.3      -        0        0      8    2.56
iron                0.0     39.2      -        0        0     20    1.58
tools              48.3     39.2     70       28        2      5    1.85
coal                0.0     23.3      -        0        0     43    0.94
furs                0.0     42.6      -        0        0     64    0.32
timber              0.0    125.6      -        0        0      0    1.18
workshop           made/d  hands% per head%  input%  idle%
grain farm         8910.8      53         0       0      0
bakery             6420.2      60        23       0     10
fishery            2111.9       8         0       0      0
salt pan            888.5      48         0       0      6
salter              746.5      46        18       8     28
sheep pasture       246.8      54         0       0      2
weaver              170.9      64        10       0     19
spinner             228.4      58         2       2     34
iron mine            77.4      69         0       0      6
bloomery             15.9      35         0       9     56
smithy               38.3      58         0       1     39
coal pit             22.3      64         0       0     36
coke furnace         22.3      31         5      12     52
trapper              42.5      89         0       0      3
woodcutter          122.4      92         0       0      0
rock-salt mine       90.2      73         0       0      2
basket met by value, food left out: 66.9%
work: farming and fishing 36%, industry mining and forestry 36%, services and carrying 28%
spending of those who work: food 75%, salt 4.3%, cloth 10.8%, tools 3.0%, services 7.0%
spending of owners: food 42%, salt 3.0%, cloth 22.6%, tools 6.7%, services 25.8%
coin a head held by: those who work 66.3, owners 14.9, markets 21.8, markets' debts -15.0, workshops 35.0, traders 55.5, town chests 0.0, lords and realm 7.1, abroad 47.0; all 232.7
coin a head spent by households a day: those who work 8.136, owners 2.782
made in a year at usual prices, x the first year: 1.92; coin struck so far, a head: 119.7
coin Gini: everyone 0.74, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           71   100    95    63      32165
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 63% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2543
salt pan             14    86     0     0       1382
    iron evaporation pans, from 1580: 86% of them
sheep pasture        16    69     0     0        477
    clover and winter roots, from 1705: 69% of them
weaver               26    79    27     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 27% of them
    power looms, from 1805: 0% of them
spinner              42    67     0     0          -
    treadle spinning wheel, from 1535: 67% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        834
bloomery             45    47     2     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 2% of them
coal pit              8     0     0     0       1151
trapper              31     0     0     0        399
woodcutter           31     0     0     0       1434
rock-salt mine        7     0     0     0        546
from over the sea: grain              26.9 a day, listed at most 240.0 a day
from over the sea: salt                5.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth             128.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              2.7 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8579 people, food 95.4%, other needs 64.8%
each world, people (food met): 6973 (94.5%), 8685 (94.9%), 8629 (96.1%), 10028 (96.2%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.2      12.5       2.8      30.8       0.0      10.5       0.0
people                            8578.7    1899.9    4843.5     290.8    4441.9    1166.4    1835.3
people, x day 0                     2.28      1.80      1.78      0.59      2.38      0.87         -
food met %                          95.4      97.4      93.3      98.7      92.8      98.5      99.5
other needs met %                   64.8      71.5      54.8      77.6      52.0      81.2      90.2
missed for coin, % of meals          4.6       2.6       6.7       1.3       7.2       1.5       0.5
born per 1,000                      33.4      34.2      32.6      34.7      32.5      34.5      34.8
died of hunger                       4.6       2.5       6.8       1.2       7.3       1.4       0.5
died otherwise                      25.7      25.2      25.6      25.0      25.6      25.3      26.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 21.2      15.1      33.1      12.7      44.0      10.2      18.1
food price x                         1.5       1.9       1.5       2.2       1.3       1.4       1.2
other prices x                       2.0       1.7       2.1       1.5       2.1       1.8       2.2
coin a head: who work               78.4      87.7      56.4      94.7      44.9     143.1     148.6
owners                              11.3       9.2      13.2      14.0      11.5      16.0      12.3
markets                             18.5       8.3      26.4      10.0      27.8       7.3      10.0
markets' debts                     -17.6     -18.7     -15.1     -36.0     -12.0     -31.3     -29.7
workshops                           31.5      47.3      20.2      71.7      16.5      61.8      50.0
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0       3.1      -0.9      -8.1      -0.8      -2.9       1.0
without a roof %                     9.7      23.0       3.8      24.3       3.8       4.4      11.6
without a place at work %            5.5       1.4       8.8       0.1       9.6       1.1       0.1
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 1.2, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 92%, inn 94%, warehouses 88%, flood banks 96%, harbour works 57%, paving 57%, monastery 54%, cathedral 78%, canal cut 87%, station 0%, quarantine of ships and houses 96%, general inoculation 97%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 89.6%, services 97.7%, owners 97.3%
meals missed, points of all meals, of each one's share of people: smithy 0.77 of 7, bakery 0.66 of 7, weaver 0.57 of 5, bloomery 0.48 of 5, spinner 0.48 of 4, salter 0.46 of 4, owners 0.39 of 15, coke furnace 0.15 of 2, domestic service 0.12 of 7
owners in towns under 100: 1.8% of all people, fed 99.7%, takings buy 3.9 days' food, purse 15 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.9%, takings buy 5.1 days' food, purse 28 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 97.6%, takings buy 2.2 days' food, purse 12 days'
owners in towns over 1,000: 6.5% of all people, fed 94.9%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10545.0      -        0        0      0    0.98
bread               0.0   7182.6      -        0        0      0    0.78
fresh fish          0.0   2059.6      -        0        0      7    2.74
salt              922.2   1101.2     65       34        0      0    0.84
salted fish         0.0    809.1      -        0        0      0    1.69
wool                0.0    256.0      -        0        0      2    2.43
cloth             411.8    318.1     62       37        1      1    1.96
yarn                0.0    273.8      -        0        0     28    1.44
iron ore            0.0     86.5      -        0        0      6    2.76
iron                0.0     42.9      -        0        0     18    1.85
tools              54.9     42.5     66       32        2      3    2.02
coal                0.0     29.5      -        0        0     34    1.35
furs                0.0     37.2      -        0        0     73    0.36
timber              0.0    122.2      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm        10536.9      49         0       0      0
bakery             7173.7      56        26       0     11
fishery            2057.0      12         0       0      0
salt pan            988.8      45         0       0      4
salter              796.3      44        17       7     31
sheep pasture       235.6      48         0       0      4
weaver              178.3      52        11       1     29
spinner             266.1      37         3       3     52
iron mine            85.4      68         0       0      2
bloomery             13.5      35         0      11     54
smithy               41.4      57         0       5     36
coal pit             28.1      71         0       0     28
coke furnace         28.1      38         6      11     45
trapper              36.9      90         0       0      2
woodcutter          119.9      92         0       0      0
rock-salt mine      103.6      73         0       0      1
basket met by value, food left out: 63.5%
work: farming and fishing 34%, industry mining and forestry 40%, services and carrying 27%
spending of those who work: food 73%, salt 4.7%, cloth 13.0%, tools 3.4%, services 6.5%
spending of owners: food 43%, salt 3.1%, cloth 25.5%, tools 6.9%, services 21.5%
coin a head held by: those who work 78.2, owners 11.4, markets 18.2, markets' debts -17.7, workshops 31.2, traders 54.8, town chests 0.0, lords and realm 7.9, abroad 49.7; all 233.7
coin a head spent by households a day: those who work 8.103, owners 2.554
made in a year at usual prices, x the first year: 2.19; coin struck so far, a head: 134.0
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    96    84      33741
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 82% of them
    seed drills, from 1780: 73% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2517
salt pan             14    92     0     0       1382
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    81     0     0        432
    clover and winter roots, from 1705: 81% of them
weaver               29    78    48     0          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 49% of them
    power looms, from 1805: 0% of them
spinner              42    70    25     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 25% of them
iron mine            15     0     0     0        729
bloomery             45    48     7     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 7% of them
coal pit             10     0     0     0       1526
trapper              30     0     0     0        392
woodcutter           30     0     0     0       1411
rock-salt mine        8     0     0     0        621
from over the sea: grain               6.7 a day, listed at most 240.0 a day
from over the sea: salt                6.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool               18.4 a day, listed at most 90.0 a day
from over the sea: cloth             137.0 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              1.8 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11061 people, food 95.4%, other needs 61.7%
each world, people (food met): 8908 (95.2%), 11001 (95.6%), 10899 (95.9%), 13437 (95.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.9      12.5       5.6      34.9       0.0      12.7       0.0
people                           11061.4    2310.7    6569.8     339.5    6026.6    1560.7    2181.0
people, x day 0                     2.94      2.19      2.42      0.70      3.23      1.17         -
food met %                          95.4      98.0      93.3      98.4      92.8      98.8      99.4
other needs met %                   61.7      82.3      44.9      85.2      40.5      87.6      92.6
missed for coin, % of meals          4.6       2.0       6.7       1.6       7.2       1.2       0.6
born per 1,000                      33.4      34.3      32.7      34.3      32.5      34.7      34.7
died of hunger                       4.4       1.9       6.5       1.4       7.0       1.1       0.6
died otherwise                      23.0      23.4      22.9      23.1      22.9      23.1      23.2
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.5      17.2      36.9      12.5      47.8      13.0      19.0
food price x                         2.0       2.6       1.7       2.8       1.5       1.7       1.5
other prices x                       1.8       1.7       1.8       1.6       1.7       1.8       2.0
coin a head: who work               94.4     137.9      52.9     151.1      38.7     176.4     190.9
owners                              10.5      15.7       7.1      17.1       4.9      20.1      16.8
markets                              7.5      10.6       6.2      13.5       6.5       7.4       7.2
markets' debts                     -28.9     -33.6     -22.0     -36.9     -17.4     -48.7     -50.6
workshops                           26.9      44.8      15.2      63.1      12.0      50.2      46.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.2       2.4      -0.7       2.9       0.3      -1.6
without a roof %                     9.4       8.7      10.1       9.9      10.4       4.3      11.7
without a place at work %            7.9       1.7      12.6       0.1      13.6       0.9       0.1
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.4, of sickness and calamity 0.5, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 96%, inn 97%, warehouses 93%, flood banks 98%, harbour works 65%, paving 62%, monastery 58%, cathedral 85%, canal cut 95%, station 96%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.6%, crafts 91.1%, services 97.8%, owners 95.4%
meals missed, points of all meals, of each one's share of people: smithy 0.83 of 7, owners 0.69 of 15, bakery 0.61 of 8, bloomery 0.59 of 6, salter 0.47 of 5, weaver 0.46 of 5, spinner 0.29 of 5, coke furnace 0.19 of 2, domestic service 0.10 of 6
owners in towns under 100: 0.7% of all people, fed 99.6%, takings buy 4.0 days' food, purse 16 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.8%, takings buy 4.1 days' food, purse 20 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 97.6%, takings buy 6.9 days' food, purse 68 days'
owners in towns over 1,000: 7.4% of all people, fed 91.3%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14112.5      -        0        0      0    1.17
bread               0.0   8338.5      -        0        0      0    0.95
fresh fish          0.0   2116.2      -        0        0      5    3.71
salt             1189.0   1324.5     62       37        0      0    0.97
salted fish         0.0    922.7      -        0        0      0    2.13
wool                0.0    321.3      -        0        0      4    2.75
cloth             530.9    398.3     57       42        0      1    1.80
yarn                0.0    358.6      -        0        0     21    1.71
iron ore            0.0    110.0      -        0        0      3    2.37
iron                0.0     54.5      -        0        0     13    1.52
tools              70.8     54.1     63       37        0      1    1.64
coal                0.0     47.9      -        0        0     21    0.99
furs                0.0     24.1      -        0        0     79    0.35
timber              0.0    133.2      -        0        0      0    1.69
workshop           made/d  hands% per head%  input%  idle%
grain farm        14091.5      35         0       0      0
bakery             8342.0      52        27       0     14
fishery            2113.4       6         0       0      0
salt pan           1149.6      35         0       0      2
salter              906.9      41        14       5     37
sheep pasture       302.2      35         0       0      0
weaver              219.5      43         9       2     42
spinner             346.6      29         6      10     53
iron mine           108.2      66         0       0      1
bloomery              6.5      22         0       6     72
smithy               52.8      64         1       1     33
coal pit             45.9      82         0       0     17
coke furnace         45.6      52         5       5     38
trapper              23.9      91         0       0      1
woodcutter          128.6      92         0       0      0
rock-salt mine      148.5      68         0       0      1
basket met by value, food left out: 59.6%
work: farming and fishing 33%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 72%, salt 5.7%, cloth 12.9%, tools 2.8%, services 6.7%
spending of owners: food 49%, salt 3.4%, cloth 23.5%, tools 5.6%, services 18.1%
coin a head held by: those who work 94.3, owners 10.6, markets 7.3, markets' debts -29.1, workshops 26.8, traders 58.9, town chests 0.1, lords and realm 12.4, abroad 50.0; all 231.3
coin a head spent by households a day: those who work 8.520, owners 2.212
made in a year at usual prices, x the first year: 2.79; coin struck so far, a head: 158.9
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    99    92      37656
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 88% of them
    seed drills, from 1780: 94% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2501
salt pan             14    94     0     0       1382
    iron evaporation pans, from 1580: 94% of them
sheep pasture        15    86     0     0        421
    clover and winter roots, from 1705: 86% of them
weaver               33    73    50    37          -
    fulling stock, from 1480: 69% of them
    flying shuttle, from 1735: 48% of them
    power looms, from 1805: 43% of them
spinner              42    73    39     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 42% of them
iron mine            15     0     0     0        680
bloomery             45    50     9     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 9% of them
coal pit             11     0     0     0       1726
trapper              30     0     0     0        390
woodcutter           30     0     0     0       1406
rock-salt mine        8     0     0     0        621
from over the sea: grain               7.0 a day, listed at most 240.0 a day
from over the sea: salt               22.3 a day, listed at most 250.0 a day
from over the sea: salted fish         1.5 a day, listed at most 120.0 a day
from over the sea: wool               15.8 a day, listed at most 90.0 a day
from over the sea: cloth             172.0 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              4.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 12618 people, food 94.9%, other needs 58.3%
each world, people (food met): 10072 (94.4%), 12602 (95.2%), 12527 (95.2%), 15272 (94.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.9      12.5       5.6      34.9       0.0      12.7       0.0
people                           12618.3    2466.2    7761.0     346.0    7174.5    1729.4    2391.1
people, x day 0                     3.35      2.34      2.87      0.71      3.84      1.30         -
food met %                          94.9      98.1      92.6      98.7      92.0      98.7      99.4
other needs met %                   58.3      83.9      39.9      89.5      35.6      87.4      93.1
missed for coin, % of meals          5.1       1.9       7.4       1.3       8.0       1.3       0.6
born per 1,000                      33.3      34.4      32.5      34.6      32.3      34.5      34.8
died of hunger                       4.9       1.8       7.2       1.1       7.7       1.2       0.5
died otherwise                      21.6      21.9      21.5      22.4      21.5      21.8      21.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 24.6      18.0      37.1      13.6      48.1      13.9      20.5
food price x                         2.1       2.8       1.7       3.1       1.5       1.9       1.6
other prices x                       1.9       1.8       1.9       1.7       1.8       1.9       2.1
coin a head: who work               99.0     157.8      50.7     177.6      36.4     194.8     210.3
owners                              10.5      16.6       6.7      20.2       4.6      20.4      17.8
markets                              6.1       9.1       4.6      12.6       4.8       7.1       6.9
markets' debts                     -31.3     -37.1     -22.8     -45.3     -18.5     -50.0     -58.5
workshops                           25.0      44.1      13.9      64.7      11.2      46.9      43.1
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.6       2.6      -5.4       2.8      -3.5      -2.4
without a roof %                    14.0      11.3      18.3      11.3      18.8       4.5       8.0
without a place at work %            9.7       1.3      15.4       0.1      16.5       0.9       0.1
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 0.3, otherwise 21.3
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 97%, inn 98%, warehouses 95%, flood banks 98%, harbour works 70%, paving 65%, monastery 62%, cathedral 88%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 68%
food met by living: land 99.6%, crafts 90.9%, services 97.8%, owners 94.4%
meals missed, points of all meals, of each one's share of people: smithy 0.88 of 8, owners 0.83 of 15, bloomery 0.67 of 7, bakery 0.64 of 8, salter 0.54 of 5, weaver 0.53 of 5, spinner 0.32 of 5, coke furnace 0.21 of 3, domestic service 0.10 of 5
owners in towns under 100: 0.6% of all people, fed 99.6%, takings buy 4.4 days' food, purse 17 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.9%, takings buy 5.7 days' food, purse 32 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 98.0%, takings buy 4.1 days' food, purse 19 days'
owners in towns over 1,000: 7.8% of all people, fed 89.9%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16770.0      -        0        0      0    1.10
bread               0.0   9492.3      -        0        0      0    0.90
fresh fish          0.0   2110.8      -        0        0      5    4.18
salt             1356.3   1402.7     59       41        0      0    0.99
salted fish         0.0    923.6      -        0        0      0    2.33
wool                0.0    340.7      -        0        0      4    2.95
cloth             605.6    434.7     54       45        0      1    1.82
yarn                0.0    381.7      -        0        0     19    1.88
iron ore            0.0    118.8      -        0        0      4    2.64
iron                0.0     59.0      -        0        0     14    1.63
tools              80.7     58.2     59       40        1      1    1.69
coal                0.0     55.7      -        0        0     17    0.99
furs                0.0     23.6      -        0        0     77    0.34
timber              0.0    140.0      -        0        0      0    1.77
workshop           made/d  hands% per head%  input%  idle%
grain farm        16755.1      30         0       0      0
bakery             9503.4      46        33       0     15
fishery            2107.5       7         0       0      0
salt pan           1186.0      32         0       0      2
salter              907.2      39        14       5     40
sheep pasture       321.4      32         0       0      0
weaver              232.4      36        11       2     47
spinner             371.8      26         8      10     54
iron mine           117.4      61         0       0      1
bloomery              4.7      17         0       8     75
smithy               56.9      63         0       3     33
coal pit             53.8      80         0       0     19
coke furnace         52.4      50         5       7     38
trapper              23.4      91         0       0      1
woodcutter          135.2      91         0       0      0
rock-salt mine      162.9      64         0       0      0
basket met by value, food left out: 56.3%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 21%
spending of those who work: food 72%, salt 6.1%, cloth 13.2%, tools 2.9%, services 6.1%
spending of owners: food 50%, salt 3.6%, cloth 24.2%, tools 5.8%, services 16.7%
coin a head held by: those who work 98.3, owners 10.6, markets 6.0, markets' debts -31.5, workshops 24.8, traders 59.2, town chests 0.1, lords and realm 11.8, abroad 51.5; all 230.8
coin a head spent by households a day: those who work 8.080, owners 2.075
made in a year at usual prices, x the first year: 3.13; coin struck so far, a head: 169.1
coin Gini: everyone 0.76, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           83   100    99    94      39479
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 90% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 74% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2502
salt pan             14    94     0     0       1382
    iron evaporation pans, from 1580: 94% of them
sheep pasture        15    92     0     0        421
    clover and winter roots, from 1705: 92% of them
weaver               34    73    52    38          -
    fulling stock, from 1480: 67% of them
    flying shuttle, from 1735: 47% of them
    power looms, from 1805: 49% of them
spinner              42    74    40     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 44% of them
iron mine            15     0     0     0        680
bloomery             45    50    10     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 10% of them
coal pit             11     0     0     0       1822
trapper              30     0     0     0        390
woodcutter           30     0     0     0       1407
rock-salt mine        8     0     0     0        646
from over the sea: grain               8.8 a day, listed at most 240.0 a day
from over the sea: salt               51.6 a day, listed at most 250.0 a day
from over the sea: salted fish         1.8 a day, listed at most 120.0 a day
from over the sea: wool               16.0 a day, listed at most 90.0 a day
from over the sea: cloth             194.0 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              4.3 a day, listed at most 270.0 a day
```
