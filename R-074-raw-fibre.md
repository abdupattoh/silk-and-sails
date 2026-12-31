# R-074: Raw fibre from over the sea from 1770, alone, in place of foreign cloth, and with households that want more, 1400 to 1870; compare R-060

- Build: v0.30.395, commit e265375
- Command: `tools/try-each.sh trials/living/h_raw_fibre.toml trials/living/i_raw_fibre_for_cloth.toml trials/living/j_raw_fibre_and_comforts.toml target/abl/diagnose --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,sea,river,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml`

```text
== trials/living/h_raw_fibre.toml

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

=== 1800 (4 worlds, last 10 years): 9648 people, food 95.6%, other needs 65.9%
each world, people (food met): 8767 (95.2%), 9020 (95.4%), 9870 (95.8%), 10937 (95.7%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           5.8      11.1       3.6      27.2       0.0       6.8       0.0
people                            9648.3    1788.3    5786.5     227.5    5342.9    1171.2    2073.6
people, x day 0                     2.57      1.70      2.13      0.47      2.85      0.88         -
food met %                          95.6      98.8      93.2      98.9      92.7      99.3      99.6
other needs met %                   65.9      86.2      50.9      85.1      47.3      90.8      93.4
missed for coin, % of meals          4.5       1.2       6.8       1.1       7.3       0.7       0.4
born per 1,000                      33.4      34.6      32.6      34.3      32.4      34.7      34.8
died of hunger                       4.5       1.2       6.9       1.0       7.5       0.6       0.4
died otherwise                      25.0      25.2      24.7      25.8      24.7      25.3      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.4      14.8      29.5      15.4      40.5       8.5      12.3
food price x                         2.0       2.6       1.7       3.1       1.4       1.9       1.4
other prices x                       1.7       1.8       1.7       1.9       1.5       1.9       1.7
coin a head: who work               91.7     142.8      52.9     142.5      41.8     176.4     172.7
owners                              11.3      16.7       8.8      16.7       7.0      21.5      15.6
markets                              9.2       8.9       9.8       8.2      10.1       6.8       8.4
markets' debts                     -24.9     -35.9     -18.4     -58.0     -14.4     -50.4     -38.0
workshops                           32.7      55.7      19.9      86.3      16.1      68.2      52.1
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0       0.2      -3.7      -3.3      -3.7       2.2       5.1
without a roof %                    11.2      19.4       8.2      14.2       8.2       6.9      12.4
without a place at work %            8.0       0.5      13.3       0.2      14.2       0.0       0.2
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.5, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 94%, inn 95%, warehouses 92%, flood banks 96%, harbour works 60%, paving 58%, monastery 55%, cathedral 84%, canal cut 93%, station 0%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.9%, services 98.0%, owners 95.6%
meals missed, points of all meals, of each one's share of people: smithy 0.70 of 7, owners 0.66 of 15, bakery 0.62 of 8, weaver 0.54 of 5, spinner 0.52 of 5, salter 0.43 of 4, bloomery 0.40 of 5, coke furnace 0.14 of 2, domestic service 0.09 of 6
owners in towns under 100: 1.2% of all people, fed 99.7%, takings buy 4.0 days' food, purse 15 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 4.1 days' food, purse 20 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 99.5%, takings buy 2.2 days' food, purse 11 days'
owners in towns over 1,000: 6.9% of all people, fed 90.7%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12027.3      -        0        0      0    1.22
bread               0.0   7676.6      -        0        0      0    0.99
fresh fish          0.0   2004.8      -        0        0      3    3.51
salt             1037.1   1198.9     65       35        0      1    1.31
salted fish         0.0    823.1      -        0        0      0    2.15
wool                0.0    595.1      -        0        0      0    1.58
cloth             463.1    393.7     64       36        0      1    1.51
yarn                0.0    569.0      -        0        0     28    1.07
iron ore            0.0     97.1      -        0        0      5    2.42
iron                0.0     48.6      -        0        0     23    1.54
tools              61.7     48.6     64       34        2      1    1.89
coal                0.0     43.0      -        0        0     31    0.94
furs                0.0     31.2      -        0        0     78    0.36
timber              0.0    108.7      -        0        0      0    1.76
workshop           made/d  hands% per head%  input%  idle%
grain farm        12022.1      46         0       0      0
bakery             7671.1      56        26       0     12
fishery            2001.2      11         0       0      0
salt pan           1015.1      39         0       0      1
salter              771.5      43        14       4     36
sheep pasture       248.3      53         0       0      3
weaver              376.1      67         9       0     14
spinner             568.1      55         4       0     35
iron mine            96.2      71         0       0      1
bloomery              6.0      26         0      11     63
smithy               47.7      64         0       4     30
coal pit             41.1      87         0       0     12
coke furnace         41.0      58         4       8     30
trapper              27.9      91         0       0      2
woodcutter          107.9      93         0       0      0
rock-salt mine      158.5      52         0       0      0
basket met by value, food left out: 64.2%
work: farming and fishing 33%, industry mining and forestry 43%, services and carrying 24%
spending of those who work: food 73%, salt 6.7%, cloth 10.1%, tools 3.3%, services 6.8%
spending of owners: food 49%, salt 4.2%, cloth 20.4%, tools 6.6%, services 20.0%
coin a head held by: those who work 91.2, owners 11.3, markets 9.3, markets' debts -24.8, workshops 32.5, traders 59.5, town chests 0.1, lords and realm 10.8, abroad 42.9; all 232.7
coin a head spent by households a day: those who work 8.343, owners 2.226
made in a year at usual prices, x the first year: 2.51; coin struck so far, a head: 145.6
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           79   100    96    87      38036
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 82% of them
    seed drills, from 1780: 85% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2433
salt pan             13    85     0     0       1295
    iron evaporation pans, from 1580: 85% of them
sheep pasture        16    85     0     0        455
    clover and winter roots, from 1705: 85% of them
weaver               30    76    66     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 68% of them
    power looms, from 1805: 0% of them
spinner              42    68    34     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 34% of them
iron mine            16     0     0     0        735
bloomery             45    48     2     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 2% of them
coal pit              9     0     0     0       1337
trapper              30     0     0     0        388
woodcutter           31     0     0     0       1424
rock-salt mine        8     0     0     0        577
from over the sea: grain               4.4 a day, listed at most 240.0 a day
from over the sea: salt               21.9 a day, listed at most 250.0 a day
from over the sea: salted fish        11.6 a day, listed at most 120.0 a day
from over the sea: wool              351.8 a day, listed at most 330.0 a day
from over the sea: cloth              12.6 a day, listed at most 180.0 a day
from over the sea: furs                3.5 a day, listed at most 45.0 a day
from over the sea: timber              0.7 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12610 people, food 95.4%, other needs 64.1%
each world, people (food met): 11322 (95.0%), 11843 (95.5%), 12701 (95.4%), 14573 (95.5%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.6      16.4       5.6      37.7       0.0      14.4       0.0
people                           12609.9    2249.4    7527.0     309.8    6854.4    1619.7    2833.5
people, x day 0                     3.35      2.13      2.78      0.65      3.66      1.20         -
food met %                          95.4      98.8      93.0      98.6      92.4      99.5      99.1
other needs met %                   64.1      89.7      46.3      88.1      41.8      93.9      92.2
missed for coin, % of meals          4.6       1.2       7.0       1.4       7.6       0.5       0.9
born per 1,000                      33.5      34.6      32.7      35.0      32.5      34.9      34.7
died of hunger                       4.4       1.1       6.7       1.2       7.3       0.4       0.9
died otherwise                      22.7      23.1      22.5      23.1      22.5      23.0      22.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 21.8      15.7      36.1      13.8      48.6      10.4      15.3
food price x                         2.0       2.7       1.5       2.7       1.4       1.7       1.6
other prices x                       1.4       1.4       1.3       1.3       1.3       1.4       1.4
coin a head: who work               91.7     149.5      46.8     147.8      33.7     186.6     172.1
owners                              11.9      21.8       6.4      12.5       4.6      21.5      18.3
markets                              6.0       8.2       4.8      12.0       4.9       5.7       7.4
markets' debts                     -33.3     -52.2     -19.9     -46.7     -15.7     -60.8     -53.3
workshops                           27.3      45.7      16.9      69.0      14.2      53.4      41.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.2       0.6       1.1       0.6       3.1      -0.0
without a roof %                     6.6      11.4       5.8      11.1       5.7       7.0       5.2
without a place at work %            8.9       0.3      14.9       0.2      16.2       0.0       0.5
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.2, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 97%, warehouses 95%, flood banks 99%, harbour works 72%, paving 65%, monastery 59%, cathedral 91%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.6%, services 98.2%, owners 95.6%
meals missed, points of all meals, of each one's share of people: smithy 0.71 of 7, bakery 0.67 of 8, owners 0.66 of 15, weaver 0.54 of 6, bloomery 0.54 of 6, spinner 0.52 of 5, salter 0.41 of 4, coke furnace 0.19 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.5% of all people, fed 99.5%, takings buy 3.4 days' food, purse 17 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.8%, takings buy 4.1 days' food, purse 24 days'
owners in towns 300 to 1,000: 2.2% of all people, fed 99.6%, takings buy 2.8 days' food, purse 15 days'
owners in towns over 1,000: 7.3% of all people, fed 91.3%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16306.9      -        0        0      0    1.12
bread               0.0   9595.1      -        0        0      0    0.90
fresh fish          0.0   2083.4      -        0        0      3    3.89
salt             1355.4   1520.0     64       36        0      0    1.04
salted fish         0.0   1001.1      -        0        0      0    2.15
wool                0.0    927.2      -        0        0      0    1.42
cloth             605.2    531.9     63       37        0      0    1.04
yarn                0.0    808.3      -        0        0     16    1.02
iron ore            0.0    132.7      -        0        0      2    2.08
iron                0.0     66.2      -        0        0     13    1.33
tools              80.7     65.5     64       35        0      1    1.41
coal                0.0     63.6      -        0        0     17    0.85
furs                0.0     38.2      -        0        0     71    0.35
timber              0.0    142.5      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm        16294.6      23         0       0      0
bakery             9630.6      49        28       0     16
fishery            2080.7       3         0       0      0
salt pan           1201.2      17         0       0      0
salter              873.1      39        10       4     45
sheep pasture       245.6      48         0       0      6
weaver              510.4      62         7       0     23
spinner             802.7      59         4       0     29
iron mine           130.8      60         0       0      3
bloomery              4.4      16         0       3     81
smithy               64.0      66         0       0     32
coal pit             61.8      84         0       0     15
coke furnace         60.4      55         4       4     37
trapper              29.4      92         0       0      1
woodcutter          138.8      92         0       0      0
rock-salt mine      193.7      56         0       0      1
basket met by value, food left out: 63.1%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 75%, salt 6.9%, cloth 8.2%, tools 2.6%, services 7.3%
spending of owners: food 53%, salt 4.3%, cloth 17.0%, tools 5.5%, services 20.2%
coin a head held by: those who work 91.2, owners 11.8, markets 6.1, markets' debts -32.8, workshops 27.2, traders 71.8, town chests 0.1, lords and realm 12.9, abroad 42.7; all 231.1
coin a head spent by households a day: those who work 8.218, owners 2.093
made in a year at usual prices, x the first year: 3.26; coin struck so far, a head: 168.8
coin Gini: everyone 0.75, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    98    93      41174
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2392
salt pan             13    91     0     0       1295
    iron evaporation pans, from 1580: 91% of them
sheep pasture        15    92     0     0        413
    clover and winter roots, from 1705: 92% of them
weaver               34    78    71    59          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 72% of them
    power looms, from 1805: 62% of them
spinner              42    76    52     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 52% of them
iron mine            15     0     0     0        638
bloomery             45    53     7     0          -
    water-powered bellows, from 1560: 53% of them
    coke blast, from 1740: 7% of them
coal pit             11     0     0     0       1658
trapper              29     0     0     0        377
woodcutter           30     0     0     0       1385
rock-salt mine        8     0     0     0        567
from over the sea: grain               5.2 a day, listed at most 240.0 a day
from over the sea: salt              119.7 a day, listed at most 250.0 a day
from over the sea: salted fish        26.8 a day, listed at most 120.0 a day
from over the sea: wool              693.5 a day, listed at most 330.0 a day
from over the sea: cloth               5.9 a day, listed at most 180.0 a day
from over the sea: furs                9.9 a day, listed at most 45.0 a day
from over the sea: timber              3.3 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 14375 people, food 94.9%, other needs 60.3%
each world, people (food met): 12537 (94.3%), 13560 (95.0%), 14666 (94.7%), 16738 (95.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.8      16.7       5.6      38.5       0.0      14.4       0.0
people                           14375.1    2323.7    8861.4     304.7    8116.9    1858.1    3190.1
people, x day 0                     3.82      2.20      3.27      0.63      4.33      1.38         -
food met %                          94.9      99.2      92.3      98.7      91.7      99.4      99.0
other needs met %                   60.3      92.8      40.9      87.8      36.3      93.4      91.0
missed for coin, % of meals          5.1       0.8       7.7       1.3       8.3       0.6       1.0
born per 1,000                      33.3      34.7      32.4      34.4      32.2      34.7      34.6
died of hunger                       4.9       0.7       7.3       1.2       7.9       0.5       1.1
died otherwise                      21.7      22.1      21.5      22.7      21.4      22.3      22.1
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.5      14.8      38.2      12.3      50.8      10.8      16.4
food price x                         2.1       2.9       1.6       2.6       1.4       1.8       1.6
other prices x                       1.4       1.4       1.4       1.3       1.3       1.4       1.4
coin a head: who work               93.1     172.0      44.6     163.5      31.3     201.9     175.3
owners                              12.3      25.0       6.4      13.6       4.8      22.6      19.2
markets                              5.6       6.7       4.6      11.6       4.9       5.3       7.1
markets' debts                     -37.4     -61.8     -23.0     -54.5     -18.6     -67.4     -60.3
workshops                           25.3      47.3      15.2      67.1      12.9      47.9      38.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.8       1.8      -7.5       2.4      -0.2      -2.1
without a roof %                     6.3      12.0       5.8      13.7       5.9       7.1       3.5
without a place at work %            9.1       0.1      14.5       0.1      15.7       0.0       0.9
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 0.7, otherwise 21.0
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 96%, flood banks 99%, harbour works 77%, paving 70%, monastery 64%, cathedral 93%, canal cut 97%, station 99%, quarantine of ships and houses 100%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 87%
food met by living: land 99.7%, crafts 90.4%, services 97.8%, owners 94.7%
meals missed, points of all meals, of each one's share of people: smithy 0.89 of 8, owners 0.78 of 15, bloomery 0.66 of 7, bakery 0.58 of 8, spinner 0.52 of 5, salter 0.51 of 5, weaver 0.51 of 5, coke furnace 0.22 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.4% of all people, fed 99.4%, takings buy 3.7 days' food, purse 17 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.8%, takings buy 7.2 days' food, purse 62 days'
owners in towns 300 to 1,000: 2.2% of all people, fed 99.6%, takings buy 3.9 days' food, purse 21 days'
owners in towns over 1,000: 7.8% of all people, fed 90.2%, takings buy 0.5 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19411.3      -        0        0      0    1.02
bread               0.0  10955.7      -        0        0      0    0.81
fresh fish          0.0   2071.4      -        0        0      3    4.39
salt             1545.2   1564.9     59       41        0      0    1.11
salted fish         0.0    991.3      -        0        0      0    2.29
wool                0.0   1021.0      -        0        0      0    1.50
cloth             689.9    570.5     59       41        0      0    1.06
yarn                0.0    858.7      -        0        0     15    1.09
iron ore            0.0    144.7      -        0        0      2    1.99
iron                0.0     71.9      -        0        0     12    1.31
tools              92.0     70.6     61       39        0      1    1.38
coal                0.0     70.6      -        0        0     15    0.92
furs                0.0     34.8      -        0        0     72    0.35
timber              0.0    153.1      -        0        0      0    1.66
workshop           made/d  hands% per head%  input%  idle%
grain farm        19386.7      20         0       0      0
bakery            10988.6      42        34       0     17
fishery            2066.4       4         0       0      0
salt pan           1202.5      11         0       0      0
salter              832.3      34        10       3     50
sheep pasture       255.7      40         0       0      6
weaver              543.8      59         7       0     25
spinner             849.0      58         5       0     30
iron mine           141.7      56         0       0      2
bloomery              3.4      13         0       3     83
smithy               68.8      66         0       0     33
coal pit             68.0      86         0       0     13
coke furnace         66.8      57         3       3     35
trapper              25.7      92         0       0      1
woodcutter          152.2      92         0       0      0
rock-salt mine      208.4      48         0       0      1
basket met by value, food left out: 59.1%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 22%
spending of those who work: food 75%, salt 7.6%, cloth 8.5%, tools 2.6%, services 6.7%
spending of owners: food 53%, salt 4.8%, cloth 17.8%, tools 5.5%, services 18.7%
coin a head held by: those who work 92.2, owners 12.3, markets 5.9, markets' debts -36.7, workshops 25.2, traders 75.5, town chests 0.1, lords and realm 11.7, abroad 44.8; all 230.9
coin a head spent by households a day: those who work 7.666, owners 1.942
made in a year at usual prices, x the first year: 3.64; coin struck so far, a head: 177.6
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           87   100    99    95      43790
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 74% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2392
salt pan             13    91     0     0       1295
    iron evaporation pans, from 1580: 91% of them
sheep pasture        14    94     0     0        410
    clover and winter roots, from 1705: 94% of them
weaver               35    78    73    62          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 74% of them
    power looms, from 1805: 65% of them
spinner              43    76    54     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 54% of them
iron mine            14     0     0     0        633
bloomery             45    52     7     0          -
    water-powered bellows, from 1560: 52% of them
    coke blast, from 1740: 7% of them
coal pit             12     0     0     0       1715
trapper              29     0     0     0        376
woodcutter           30     0     0     0       1383
rock-salt mine        8     0     0     0        564
from over the sea: grain               4.3 a day, listed at most 240.0 a day
from over the sea: salt              149.2 a day, listed at most 250.0 a day
from over the sea: salted fish        37.0 a day, listed at most 120.0 a day
from over the sea: wool              788.5 a day, listed at most 330.0 a day
from over the sea: cloth               7.4 a day, listed at most 180.0 a day
from over the sea: furs                9.7 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day
== trials/living/i_raw_fibre_for_cloth.toml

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

=== 1800 (4 worlds, last 10 years): 9626 people, food 95.2%, other needs 63.9%
each world, people (food met): 8780 (95.1%), 8708 (95.0%), 9956 (95.2%), 11061 (95.5%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.9      13.9       2.8      30.2       0.0      10.1       0.0
people                            9626.1    1715.8    5960.5     210.8    5513.4    1160.6    1949.8
people, x day 0                     2.56      1.63      2.20      0.44      2.94      0.87         -
food met %                          95.2      98.8      92.8      99.3      92.3      99.6      99.6
other needs met %                   63.9      87.8      47.6      89.2      43.9      93.1      94.4
missed for coin, % of meals          4.8       1.2       7.2       0.7       7.7       0.4       0.4
born per 1,000                      33.3      34.6      32.5      35.2      32.3      34.9      34.9
died of hunger                       4.7       1.1       7.1       0.6       7.6       0.4       0.4
died otherwise                      25.2      25.1      25.1      25.0      25.0      25.7      25.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 17.2      14.0      27.3      15.2      38.0       7.3      11.4
food price x                         2.0       2.7       1.6       3.0       1.4       1.9       1.5
other prices x                       1.8       1.9       1.7       1.8       1.6       1.9       1.9
coin a head: who work               94.5     151.9      50.6     148.5      39.9     185.2     188.8
owners                              11.5      18.3       7.8      14.4       6.0      22.5      17.4
markets                              7.4       8.3       6.9       8.9       7.3       6.6       7.6
markets' debts                     -27.5     -38.6     -20.4     -56.2     -16.6     -53.2     -42.8
workshops                           33.3      56.9      19.8      94.0      15.9      71.2      56.2
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0       0.5       0.2      -6.3       0.6      -2.1       0.0
without a roof %                    11.1      21.2       7.7      11.0       7.9       7.6      12.4
without a place at work %            8.1       0.6      12.9       0.0      13.9       0.0       0.0
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 0.8, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 94%, inn 95%, warehouses 92%, flood banks 97%, harbour works 63%, paving 58%, monastery 56%, cathedral 84%, canal cut 93%, station 0%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.9%, services 97.8%, owners 94.6%
meals missed, points of all meals, of each one's share of people: owners 0.82 of 15, smithy 0.75 of 7, bakery 0.65 of 8, weaver 0.55 of 5, spinner 0.52 of 5, salter 0.48 of 5, bloomery 0.44 of 6, coke furnace 0.14 of 2, domestic service 0.10 of 6
owners in towns under 100: 1.2% of all people, fed 99.7%, takings buy 4.2 days' food, purse 18 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 4.4 days' food, purse 25 days'
owners in towns 300 to 1,000: 1.4% of all people, fed 99.1%, takings buy 2.1 days' food, purse 12 days'
owners in towns over 1,000: 7.1% of all people, fed 88.9%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11949.6      -        0        0      0    1.24
bread               0.0   7462.4      -        0        0      0    1.00
fresh fish          0.0   2001.0      -        0        0      3    3.60
salt             1034.8   1183.6     64       36        0      0    1.22
salted fish         0.0    803.0      -        0        0      0    2.20
wool                0.0    563.4      -        0        0      0    1.70
cloth             462.0    368.7     61       39        0      0    1.60
yarn                0.0    544.4      -        0        0     29    1.16
iron ore            0.0     92.0      -        0        0      6    2.60
iron                0.0     45.9      -        0        0     24    1.69
tools              61.6     46.1     61       35        4      1    2.07
coal                0.0     40.3      -        0        0     33    1.03
furs                0.0     24.2      -        0        0     84    0.36
timber              0.0     97.2      -        0        0      0    1.80
workshop           made/d  hands% per head%  input%  idle%
grain farm        11941.3      44         0       0      0
bakery             7463.9      59        23       0     12
fishery            1998.6      11         0       0      0
salt pan            996.9      40         0       0      1
salter              770.7      46        13       3     36
sheep pasture       234.1      53         0       0      2
weaver              364.7      67         8       0     16
spinner             545.1      57         3       1     34
iron mine            91.0      73         0       0      1
bloomery              5.6      28         0      12     59
smithy               45.2      65         0       7     26
coal pit             39.0      93         0       0      7
coke furnace         39.5      62         3       9     26
trapper              20.7      92         0       0      1
woodcutter           96.8      92         0       0      0
rock-salt mine      158.5      54         0       0      0
basket met by value, food left out: 61.8%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 23%
spending of those who work: food 72%, salt 6.7%, cloth 10.6%, tools 3.4%, services 6.8%
spending of owners: food 49%, salt 4.2%, cloth 21.2%, tools 6.6%, services 18.8%
coin a head held by: those who work 94.0, owners 11.5, markets 7.5, markets' debts -27.6, workshops 33.2, traders 58.0, town chests 0.1, lords and realm 11.0, abroad 45.1; all 232.7
coin a head spent by households a day: those who work 8.517, owners 2.197
made in a year at usual prices, x the first year: 2.47; coin struck so far, a head: 145.1
coin Gini: everyone 0.73, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           79   100    96    88      38115
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 82% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2417
salt pan             13    85     0     0       1295
    iron evaporation pans, from 1580: 85% of them
sheep pasture        15    87     0     0        441
    clover and winter roots, from 1705: 87% of them
weaver               30    77    66     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 67% of them
    power looms, from 1805: 0% of them
spinner              42    69    35     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 36% of them
iron mine            15     0     0     0        702
bloomery             44    49     3     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 3% of them
coal pit             10     0     0     0       1402
trapper              30     0     0     0        384
woodcutter           30     0     0     0       1410
rock-salt mine        7     0     0     0        563
from over the sea: grain               4.2 a day, listed at most 240.0 a day
from over the sea: salt               22.5 a day, listed at most 250.0 a day
from over the sea: salted fish         6.1 a day, listed at most 120.0 a day
from over the sea: wool              329.2 a day, listed at most 330.0 a day
from over the sea: cloth               0.0 a day, listed at most 45.0 a day
from over the sea: furs                3.7 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12446 people, food 95.2%, other needs 64.0%
each world, people (food met): 11392 (94.5%), 11382 (95.7%), 12392 (95.1%), 14620 (95.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           7.8      14.6       5.3      36.1       0.0      13.4       0.0
people                           12446.5    2289.7    7551.0     302.7    6884.9    1727.6    2605.8
people, x day 0                     3.31      2.17      2.79      0.63      3.67      1.29         -
food met %                          95.2      98.9      92.7      98.4      92.1      99.5      99.3
other needs met %                   64.0      90.1      46.1      86.6      41.6      93.6      93.5
missed for coin, % of meals          4.8       1.1       7.3       1.6       7.9       0.5       0.7
born per 1,000                      33.4      34.7      32.6      34.6      32.3      34.9      34.7
died of hunger                       4.6       1.0       7.0       1.5       7.6       0.4       0.6
died otherwise                      22.7      23.0      22.5      23.0      22.5      22.8      22.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 20.8      15.3      34.9      15.3      46.8      10.1      14.0
food price x                         2.1       2.8       1.5       3.0       1.4       1.8       1.6
other prices x                       1.4       1.4       1.3       1.4       1.2       1.4       1.3
coin a head: who work               90.8     145.1      45.4     136.9      33.0     173.3     178.9
owners                              12.4      23.0       6.3      12.3       4.5      21.8      20.0
markets                              5.9       7.6       5.0      12.9       5.3       5.1       6.8
markets' debts                     -35.9     -57.8     -21.6     -45.6     -17.2     -65.2     -57.1
workshops                           28.2      46.8      17.1      67.1      14.3      52.2      44.7
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.8       1.1       1.9       1.0      -1.5       1.5
without a roof %                     6.1       8.5       5.1       9.3       4.9       6.3       6.8
without a place at work %            8.7       0.2      14.2       0.2      15.5       0.0       0.2
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.1, otherwise 22.6
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 96%, inn 97%, warehouses 95%, flood banks 98%, harbour works 70%, paving 65%, monastery 58%, cathedral 92%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.4%, services 98.0%, owners 95.2%
meals missed, points of all meals, of each one's share of people: smithy 0.80 of 7, owners 0.71 of 15, bakery 0.63 of 8, bloomery 0.55 of 6, spinner 0.52 of 5, weaver 0.51 of 5, salter 0.47 of 5, coke furnace 0.18 of 2, domestic service 0.09 of 6
owners in towns under 100: 0.5% of all people, fed 99.4%, takings buy 3.2 days' food, purse 12 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.8%, takings buy 5.2 days' food, purse 41 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 99.6%, takings buy 3.2 days' food, purse 18 days'
owners in towns over 1,000: 7.4% of all people, fed 90.7%, takings buy 0.4 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16160.6      -        0        0      0    1.14
bread               0.0   9538.7      -        0        0      0    0.91
fresh fish          0.0   2060.6      -        0        0      3    4.04
salt             1337.9   1474.9     63       37        0      0    1.09
salted fish         0.0    966.9      -        0        0      0    2.21
wool                0.0    923.8      -        0        0      0    1.39
cloth             597.4    519.2     62       37        0      0    1.05
yarn                0.0    791.6      -        0        0     17    1.00
iron ore            0.0    131.7      -        0        0      3    1.92
iron                0.0     65.5      -        0        0     16    1.24
tools              79.6     64.8     64       36        0      0    1.37
coal                0.0     63.0      -        0        0     17    0.85
furs                0.0     36.7      -        0        0     75    0.35
timber              0.0    184.2      -        0        0      0    1.55
workshop           made/d  hands% per head%  input%  idle%
grain farm        16147.8      28         0       0      0
bakery             9542.7      51        28       0     15
fishery            2056.9       5         0       0      0
salt pan           1149.3      24         0       0      0
salter              834.8      38        11       4     44
sheep pasture       245.6      51         0       0      6
weaver              504.2      64         6       0     21
spinner             786.2      60         3       0     29
iron mine           129.9      62         0       0      2
bloomery              4.8      16         0       4     79
smithy               63.6      68         0       0     30
coal pit             61.4      82         0       0     16
coke furnace         60.0      60         3       4     32
trapper              28.8      93         0       0      0
woodcutter          129.5      93         0       0      0
rock-salt mine      201.7      55         0       0      1
basket met by value, food left out: 63.0%
work: farming and fishing 33%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 75%, salt 7.0%, cloth 8.2%, tools 2.6%, services 7.4%
spending of owners: food 53%, salt 4.4%, cloth 17.0%, tools 5.5%, services 20.3%
coin a head held by: those who work 90.3, owners 12.3, markets 6.1, markets' debts -35.4, workshops 28.1, traders 74.6, town chests 0.1, lords and realm 12.5, abroad 43.3; all 231.8
coin a head spent by households a day: those who work 8.146, owners 2.070
made in a year at usual prices, x the first year: 3.20; coin struck so far, a head: 167.9
coin Gini: everyone 0.76, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    98    94      42610
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2398
salt pan             13    86     0     0       1295
    iron evaporation pans, from 1580: 86% of them
sheep pasture        15    90     0     0        420
    clover and winter roots, from 1705: 90% of them
weaver               34    76    70    60          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 70% of them
    power looms, from 1805: 62% of them
spinner              42    77    52     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            15     0     0     0        653
bloomery             45    51     5     0          -
    water-powered bellows, from 1560: 51% of them
    coke blast, from 1740: 5% of them
coal pit             11     0     0     0       1622
trapper              30     0     0     0        381
woodcutter           30     0     0     0       1399
rock-salt mine        8     0     0     0        592
from over the sea: grain               5.5 a day, listed at most 240.0 a day
from over the sea: salt              115.2 a day, listed at most 250.0 a day
from over the sea: salted fish        28.2 a day, listed at most 120.0 a day
from over the sea: wool              687.9 a day, listed at most 330.0 a day
from over the sea: cloth               0.0 a day, listed at most 45.0 a day
from over the sea: furs                8.8 a day, listed at most 45.0 a day
from over the sea: timber             54.2 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 14231 people, food 95.1%, other needs 60.9%
each world, people (food met): 12860 (94.5%), 13090 (95.1%), 14310 (95.1%), 16664 (95.6%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           8.1      15.3       5.6      38.5       0.0      14.7       0.0
people                           14231.0    2454.8    8819.4     314.2    8046.1    1976.5    2956.9
people, x day 0                     3.78      2.33      3.26      0.65      4.29      1.47         -
food met %                          95.1      99.1      92.6      98.5      91.9      99.4      99.3
other needs met %                   60.9      90.9      41.8      86.8      37.0      92.8      93.5
missed for coin, % of meals          4.9       0.9       7.5       1.5       8.1       0.6       0.7
born per 1,000                      33.4      34.7      32.5      34.3      32.3      34.8      34.8
died of hunger                       4.7       0.9       7.1       1.3       7.7       0.6       0.6
died otherwise                      21.4      21.8      21.2      22.7      21.2      21.9      21.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 21.9      15.4      36.8      13.2      49.1      10.8      15.3
food price x                         2.1       2.8       1.5       2.8       1.4       1.8       1.6
other prices x                       1.4       1.4       1.4       1.3       1.3       1.4       1.4
coin a head: who work               90.7     153.4      43.7     136.8      32.5     174.8     183.3
owners                              12.2      22.9       6.4      10.7       4.9      20.3      20.5
markets                              5.8       6.5       5.1      11.8       5.4       4.8       6.9
markets' debts                     -36.7     -58.2     -23.1     -44.4     -18.5     -65.1     -60.0
workshops                           26.0      45.1      15.8      64.5      13.4      46.5      41.1
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -5.0       3.1      -1.1       3.5      -1.8      -4.9
without a roof %                     5.5       9.0       5.2       8.4       5.3       5.0       4.0
without a place at work %            9.5       0.1      15.1       0.2      16.6       0.0       0.3
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.7, of sickness and calamity 0.5, otherwise 21.0
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 99%, harbour works 76%, paving 70%, monastery 64%, cathedral 94%, canal cut 97%, station 99%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 86%
food met by living: land 99.8%, crafts 90.8%, services 97.9%, owners 94.8%
meals missed, points of all meals, of each one's share of people: smithy 0.82 of 8, owners 0.77 of 15, bakery 0.60 of 8, bloomery 0.59 of 6, spinner 0.52 of 6, weaver 0.52 of 6, salter 0.49 of 5, coke furnace 0.19 of 2, domestic service 0.09 of 6
owners in towns under 100: 0.4% of all people, fed 99.5%, takings buy 3.9 days' food, purse 15 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.8%, takings buy 5.4 days' food, purse 34 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 99.7%, takings buy 5.4 days' food, purse 32 days'
owners in towns over 1,000: 7.9% of all people, fed 90.6%, takings buy 0.6 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19437.3      -        0        0      0    0.96
bread               0.0  11018.6      -        0        0      0    0.77
fresh fish          0.0   2042.2      -        0        0      5    4.30
salt             1529.7   1540.5     60       40        0      0    1.11
salted fish         0.0    961.1      -        0        0      0    2.29
wool                0.0   1008.7      -        0        0      0    1.48
cloth             683.0    564.3     60       40        0      0    1.06
yarn                0.0    864.0      -        0        0     15    1.07
iron ore            0.0    143.5      -        0        0      3    2.17
iron                0.0     71.4      -        0        0     14    1.38
tools              91.1     70.3     61       38        0      1    1.42
coal                0.0     69.7      -        0        0     16    0.84
furs                0.0     32.8      -        0        0     75    0.36
timber              0.0    206.1      -        0        0      0    1.55
workshop           made/d  hands% per head%  input%  idle%
grain farm        19409.2      24         0       0      0
bakery            11034.4      43        34       0     16
fishery            2039.0       3         0       0      0
salt pan           1177.5      16         0       0      0
salter              790.9      32        12       5     49
sheep pasture       242.9      44         0       0      6
weaver              544.9      60         7       0     24
spinner             853.5      59         4       0     29
iron mine           140.7      55         0       0      2
bloomery              3.9      15         0       4     81
smithy               68.4      67         0       1     30
coal pit             67.2      83         0       0     15
coke furnace         65.4      55         4       4     37
trapper              26.8      92         0       0      1
woodcutter          149.9      93         0       0      0
rock-salt mine      201.1      50         0       0      1
basket met by value, food left out: 59.9%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 22%
spending of those who work: food 74%, salt 7.8%, cloth 8.6%, tools 2.8%, services 6.7%
spending of owners: food 52%, salt 4.9%, cloth 17.9%, tools 5.8%, services 19.1%
coin a head held by: those who work 90.0, owners 12.1, markets 6.0, markets' debts -36.1, workshops 25.9, traders 76.5, town chests 0.0, lords and realm 11.4, abroad 44.9; all 230.7
coin a head spent by households a day: those who work 7.481, owners 1.928
made in a year at usual prices, x the first year: 3.61; coin struck so far, a head: 177.4
coin Gini: everyone 0.77, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           89   100    98    95      44543
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 88% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 72% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2391
salt pan             13    91     0     0       1295
    iron evaporation pans, from 1580: 91% of them
sheep pasture        15    90     0     0        411
    clover and winter roots, from 1705: 90% of them
weaver               35    76    70    63          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 69% of them
    power looms, from 1805: 66% of them
spinner              43    77    54     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 55% of them
iron mine            15     0     0     0        634
bloomery             44    51     6     0          -
    water-powered bellows, from 1560: 51% of them
    coke blast, from 1740: 6% of them
coal pit             11     0     0     0       1649
trapper              30     0     0     0        379
woodcutter           30     0     0     0       1395
rock-salt mine        8     0     0     0        596
from over the sea: grain               6.9 a day, listed at most 240.0 a day
from over the sea: salt              157.4 a day, listed at most 250.0 a day
from over the sea: salted fish        44.2 a day, listed at most 120.0 a day
from over the sea: wool              784.7 a day, listed at most 330.0 a day
from over the sea: cloth               0.0 a day, listed at most 45.0 a day
from over the sea: furs                6.8 a day, listed at most 45.0 a day
from over the sea: timber             55.3 a day, listed at most 270.0 a day
== trials/living/j_raw_fibre_and_comforts.toml

=== 1700 (4 worlds, last 10 years): 8581 people, food 96.4%, other needs 60.3%
each world, people (food met): 9212 (96.2%), 8621 (96.7%), 7043 (96.7%), 9449 (96.1%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               34.1      18.0       9.0       7.0       5.0      12.5       7.1
deserted %                           3.0       5.6       0.0      11.9       0.0       0.0       0.0
people                            8581.1    2763.2    4654.8     477.5    3729.9    2472.4    1163.1
people, x day 0                     2.28      2.61      1.72      0.96      1.99      1.82         -
food met %                          96.4      97.8      95.1      98.0      94.6      97.8      98.7
other needs met %                   60.3      63.5      58.5      69.8      58.7      63.2      67.8
missed for coin, % of meals          3.6       2.2       4.9       2.0       5.4       2.2       1.3
born per 1,000                      33.8      34.2      33.3      34.3      33.1      34.2      34.5
died of hunger                       3.5       2.1       4.8       1.9       5.3       2.1       1.3
died otherwise                      31.9      30.9      31.6      27.7      31.2      30.9      36.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 12.6       8.8      20.3       9.0      30.4       5.4      10.5
food price x                         1.6       1.8       1.6       2.1       1.6       1.4       1.2
other prices x                       2.2       2.0       2.4       1.8       2.7       2.0       2.5
coin a head: who work               19.3      20.2      18.2      27.4      18.7      18.5      27.0
owners                              13.8       8.4      14.3      11.8      15.8       9.0      31.8
markets                             19.7       9.0      31.2      12.8      38.5       4.9       6.9
markets' debts                     -16.9     -19.3     -11.9     -21.4      -9.5     -23.1     -24.5
workshops                           33.1      44.7      26.2      61.7      23.5      45.5      41.7
town chests                          0.1       0.1       0.1       0.1       0.1       0.1       0.1
moved in, net, per 1,000             0.0       0.6      -2.3       3.0      -2.0      -0.5       9.4
without a roof %                    51.3      53.2      50.6      53.8      46.2      57.5      46.6
without a place at work %            3.3       0.6       5.7       0.2       6.9       0.5       0.1
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.5, of sickness and calamity 6.4, otherwise 25.5
people living where it stands: wells 99%, chapel 98%, quay 97%, market hall 95%, inn 95%, warehouses 94%, flood banks 96%, harbour works 67%, paving 63%, monastery 55%, cathedral 89%, canal cut 89%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.0%, crafts 91.3%, services 96.8%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 7, bloomery 0.44 of 4, smithy 0.43 of 5, weaver 0.39 of 5, domestic service 0.31 of 10, spinner 0.31 of 5, salter 0.23 of 3, grain farm 0.23 of 27, inns 0.12 of 5
owners in towns under 100: 1.1% of all people, fed 99.7%, takings buy 5.2 days' food, purse 33 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.7%, takings buy 3.2 days' food, purse 10 days'
owners in towns 300 to 1,000: 4.8% of all people, fed 99.3%, takings buy 2.8 days' food, purse 9 days'
owners in towns over 1,000: 4.2% of all people, fed 98.8%, takings buy 1.9 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9570.4      -        0        0      0    1.13
bread               0.0   6663.0      -        0        0      0    0.97
fresh fish          0.0   1696.7      -        0        0     12    2.53
salt              922.5   1209.5     63       34        3      5    1.67
salted fish         0.0    733.0      -        0        0      1    1.89
wool                0.0    291.8      -        0        0     41    3.50
cloth             411.9    346.1     49       25       25     23    3.29
yarn                0.0    262.4      -        0        0     43    2.88
iron ore            0.0    132.7      -        0        0      5    1.65
iron                0.0     65.9      -        0        0     14    1.45
tools              54.9     65.6     81       18        1      4    1.58
furs                0.0     46.8      -        0        0     53    0.33
timber              0.0    268.8      -        0        0      1    1.37
workshop           made/d  hands% per head%  input%  idle%
grain farm         9562.2      48         0       0      0
bakery             6647.5      63        20       0     10
fishery            1696.2       4         0       0      0
salt pan            923.7       8         0       0      0
salter              724.6      50         8      14     27
sheep pasture       284.2      35         0       0      0
weaver              202.2      25        26      36      7
spinner             263.1      35        11      40     10
iron mine           132.3      65         0       0      6
bloomery             65.0      55         0       5     37
smithy               63.4      57         1       2     37
trapper              46.5      81         0       0      7
woodcutter          202.0      87         0       0      0
rock-salt mine      268.2      23         0       0      1
basket met by value, food left out: 58.0%
work: farming and fishing 36%, industry mining and forestry 34%, services and carrying 30%
spending of those who work: food 64%, salt 9.2%, cloth 17.0%, tools 2.8%, services 6.5%
spending of owners: food 28%, salt 6.3%, cloth 40.6%, tools 5.9%, services 19.6%
coin a head held by: those who work 19.0, owners 13.6, markets 20.0, markets' debts -16.5, workshops 32.6, traders 83.0, town chests 0.1, lords and realm 6.0, abroad 79.3; all 237.1
coin a head spent by households a day: those who work 9.852, owners 4.360
made in a year at usual prices, x the first year: 2.27; coin struck so far, a head: 137.0
coin Gini: everyone 0.84, households only 0.58
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    95     0      39221
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    98     0     0          -
    water mill: 98% of them
fishery              25     0     0     0       1962
salt pan              9    82     0     0        942
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16     0     0     0        486
    clover and winter roots, from 1705: 0% of them
weaver               29    92     0     0          -
    fulling stock, from 1480: 92% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36    86     0     0          -
    treadle spinning wheel, from 1535: 86% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        891
bloomery             39    61     0     0          -
    water-powered bellows, from 1560: 61% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        339
woodcutter           28     0     0     0       1261
rock-salt mine        7     0     0     0        553
from over the sea: grain               1.0 a day, listed at most 240.0 a day
from over the sea: salt               16.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                7.6 a day, listed at most 90.0 a day
from over the sea: cloth             144.8 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber             66.3 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 9726 people, food 96.3%, other needs 58.6%
each world, people (food met): 11117 (96.3%), 9192 (95.6%), 7279 (97.5%), 11315 (96.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               35.6      18.0       9.0       7.0       5.0      12.5       8.6
deserted %                           2.3       4.2       0.0       9.1       0.0       0.0       0.0
people                            9725.5    3106.4    5333.8     513.4    4395.9    2648.3    1285.3
people, x day 0                     2.58      2.93      1.97      1.05      2.34      1.94         -
food met %                          96.3      97.7      95.1      98.6      94.6      97.8      99.3
other needs met %                   58.6      63.4      55.1      74.0      54.8      61.1      74.7
missed for coin, % of meals          3.7       2.3       4.9       1.4       5.4       2.2       0.7
born per 1,000                      33.8      34.2      33.3      34.8      33.1      34.3      34.7
died of hunger                       3.6       2.2       4.9       1.3       5.4       2.1       0.7
died otherwise                      25.6      25.7      25.6      25.5      25.6      25.5      25.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.2      13.3      28.6      11.4      40.1      10.1      13.4
food price x                         1.6       1.8       1.6       2.2       1.6       1.5       1.2
other prices x                       2.0       1.8       2.2       1.7       2.4       1.8       2.2
coin a head: who work               21.0      27.2      18.2      44.9      17.3      24.0      28.1
owners                              13.0       7.6      16.2      14.6      16.7       9.6      21.8
markets                             23.3       9.6      38.2      13.6      44.3       5.6       8.3
markets' debts                     -17.2     -20.8     -11.4     -29.8      -7.7     -30.5     -26.2
workshops                           32.0      43.1      24.7      66.4      21.3      45.2      45.1
town chests                          0.1       0.1       0.1       0.1       0.1       0.1       0.1
moved in, net, per 1,000             0.0       3.8      -2.6       0.2      -2.3      -0.0       6.3
without a roof %                    49.8      47.4      50.8      40.8      49.3      48.1      50.7
without a place at work %            4.4       1.4       7.3       0.1       8.4       1.0       0.1
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.6, of sickness and calamity 0.2, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 95%, inn 95%, warehouses 94%, flood banks 97%, harbour works 72%, paving 69%, monastery 61%, cathedral 92%, canal cut 94%, station 0%, quarantine of ships and houses 96%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.1%, crafts 91.3%, services 97.3%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.65 of 7, smithy 0.53 of 5, weaver 0.44 of 6, bloomery 0.34 of 3, spinner 0.32 of 5, salter 0.30 of 3, domestic service 0.26 of 10, coke furnace 0.15 of 2, owners 0.13 of 15
owners in towns under 100: 0.9% of all people, fed 99.7%, takings buy 6.0 days' food, purse 26 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.8%, takings buy 4.6 days' food, purse 17 days'
owners in towns 300 to 1,000: 4.8% of all people, fed 98.9%, takings buy 2.4 days' food, purse 7 days'
owners in towns over 1,000: 4.8% of all people, fed 98.7%, takings buy 1.9 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11391.4      -        0        0      0    1.00
bread               0.0   7580.0      -        0        0      0    0.86
fresh fish          0.0   1723.8      -        0        0     11    2.53
salt             1045.4   1275.7     57       37        6      6    2.03
salted fish         0.0    736.5      -        0        0      1    2.01
wool                0.0    386.5      -        0        0     32    3.43
cloth             466.8    437.4     54       26       20     16    3.16
yarn                0.0    348.1      -        0        0     37    2.73
iron ore            0.0    151.8      -        0        0      4    1.57
iron                0.0     75.4      -        0        0     17    0.95
tools              62.2     75.3     80       20        0      2    1.15
coal                0.0     60.0      -        0        0     25    0.62
furs                0.0     47.9      -        0        0     55    0.40
timber              0.0    195.1      -        0        0      0    0.99
workshop           made/d  hands% per head%  input%  idle%
grain farm        11385.8      46         0       0      0
bakery             7568.6      58        22       0     12
fishery            1723.1       8         0       0      0
salt pan            960.5      10         0       0      0
salter              726.6      43        10      16     29
sheep pasture       377.8      34         0       0      0
weaver              267.0      28        30      27      9
spinner             350.4      35        16      33     12
iron mine           151.3      60         0       0      4
bloomery             15.4      29         0       1     70
smithy               73.4      58         1       0     38
coal pit             58.4      66         0       0     33
coke furnace         58.3      52         5       2     40
trapper              47.3      79         0       0      7
woodcutter          134.5      88         0       0      1
rock-salt mine      276.4      23         0       0      1
basket met by value, food left out: 59.4%
work: farming and fishing 33%, industry mining and forestry 36%, services and carrying 31%
spending of those who work: food 62%, salt 10.7%, cloth 18.8%, tools 2.3%, services 6.4%
spending of owners: food 27%, salt 7.2%, cloth 41.9%, tools 5.0%, services 19.0%
coin a head held by: those who work 21.8, owners 12.6, markets 23.0, markets' debts -16.4, workshops 31.3, traders 79.2, town chests 0.1, lords and realm 6.6, abroad 74.1; all 232.1
coin a head spent by households a day: those who work 10.002, owners 4.354
made in a year at usual prices, x the first year: 2.57; coin struck so far, a head: 146.5
coin Gini: everyone 0.85, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    96    65      40430
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 66% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    98     0     0          -
    water mill: 98% of them
fishery              26     0     0     0       2058
salt pan             10    78     0     0       1007
    iron evaporation pans, from 1580: 78% of them
sheep pasture        17    71     0     0        513
    clover and winter roots, from 1705: 71% of them
weaver               30    96    49     0          -
    fulling stock, from 1480: 96% of them
    flying shuttle, from 1735: 49% of them
    power looms, from 1805: 0% of them
spinner              39    85     0     0          -
    treadle spinning wheel, from 1535: 85% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        929
bloomery             42    61     0     0          -
    water-powered bellows, from 1560: 61% of them
    coke blast, from 1740: 0% of them
coal pit             11     0     0     0       1614
trapper              29     0     0     0        367
woodcutter           29     0     0     0       1336
rock-salt mine        8     0     0     0        609
from over the sea: grain               0.7 a day, listed at most 240.0 a day
from over the sea: salt               36.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                8.1 a day, listed at most 90.0 a day
from over the sea: cloth             171.2 a day, listed at most 180.0 a day
from over the sea: furs                1.4 a day, listed at most 45.0 a day
from over the sea: timber             60.8 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 11003 people, food 96.0%, other needs 59.1%
each world, people (food met): 13191 (96.3%), 9515 (95.1%), 7896 (96.9%), 13408 (95.6%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               37.7      18.0       9.0       7.0       5.0      12.5      10.7
deserted %                           2.0       4.2       0.0       9.1       0.0       0.0       0.0
people                           11002.7    3434.2    5825.4     564.7    4717.9    3049.4    1743.1
people, x day 0                     2.92      3.24      2.15      1.16      2.52      2.22         -
food met %                          96.0      96.9      94.7      98.1      94.4      96.9      98.8
other needs met %                   59.1      56.7      56.8      64.4      58.3      58.7      74.0
missed for coin, % of meals          4.0       3.1       5.3       1.9       5.6       3.1       1.2
born per 1,000                      33.6      33.9      33.2      34.3      33.1      33.9      34.6
died of hunger                       3.9       3.1       5.1       1.8       5.5       3.1       1.1
died otherwise                      28.2      26.5      28.7      25.1      28.8      27.3      30.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.0      13.8      28.5      11.3      38.5      11.3      11.3
food price x                         1.5       1.7       1.6       1.9       1.8       1.4       1.3
other prices x                       1.8       1.6       2.1       1.6       2.2       1.8       2.1
coin a head: who work               24.1      18.8      21.3      32.3      22.0      23.1      51.6
owners                              16.7       8.8      19.5      11.3      21.8      12.6      23.9
markets                             22.4       8.7      35.1       9.1      41.5       6.9       7.9
markets' debts                     -23.6     -26.0     -18.1     -31.4     -13.3     -35.2     -36.9
workshops                           31.6      35.6      26.2      59.4      24.8      40.3      44.4
town chests                          0.1       0.0       0.1       0.1       0.1       0.0       0.1
moved in, net, per 1,000             0.0      -3.6       0.3      -3.5      -0.9      -2.0       9.0
without a roof %                    61.5      59.6      61.2      46.2      57.4      63.7      61.4
without a place at work %            6.3       2.3      10.4       0.3      11.8       2.4       0.8
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 3.7, otherwise 24.5
people living where it stands: wells 99%, chapel 98%, quay 97%, market hall 95%, inn 96%, warehouses 94%, flood banks 97%, harbour works 74%, paving 73%, monastery 65%, cathedral 93%, canal cut 95%, station 0%, quarantine of ships and houses 98%, general inoculation 96%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 98.9%, crafts 91.0%, services 97.1%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 8, smithy 0.59 of 6, weaver 0.57 of 6, spinner 0.50 of 6, salter 0.27 of 3, domestic service 0.26 of 9, bloomery 0.24 of 2, grain farm 0.16 of 24, coke furnace 0.13 of 2
owners in towns under 100: 0.8% of all people, fed 99.8%, takings buy 6.8 days' food, purse 32 days'
owners in towns 100 to 300: 3.7% of all people, fed 99.6%, takings buy 6.8 days' food, purse 32 days'
owners in towns 300 to 1,000: 5.6% of all people, fed 98.5%, takings buy 2.0 days' food, purse 8 days'
owners in towns over 1,000: 4.9% of all people, fed 99.5%, takings buy 1.9 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13360.7      -        0        0      0    0.93
bread               0.0   8922.1      -        0        0      0    0.80
fresh fish          0.0   1763.7      -        0        0     15    2.39
salt             1182.7   1461.0     53       43        4      7    2.09
salted fish         0.0    761.7      -        0        0      3    2.08
wool                0.0    902.1      -        0        0     11    2.16
cloth             528.1    659.4     65       33        1      3    1.84
yarn                0.0    854.8      -        0        0     18    1.49
iron ore            0.0    174.7      -        0        0     19    2.57
iron                0.0     87.1      -        0        0     21    1.56
tools              70.4     87.1     71       26        3      6    1.85
coal                0.0     71.3      -        0        0     23    0.65
furs                0.0     53.9      -        0        0     47    0.29
timber              0.0    292.9      -        0        0      0    1.06
workshop           made/d  hands% per head%  input%  idle%
grain farm        13357.1      40         0       0      0
bakery             8919.3      54        25       0     14
fishery            1761.4      14         0       0      0
salt pan           1025.8       5         0       0      0
salter              702.5      39        12      17     30
sheep pasture       338.7      39         0       0      0
weaver              587.6      43        29       3     11
spinner             863.1      49        11      10     21
iron mine           173.6      54         0       0      2
bloomery             15.5      29         0      18     53
smithy               84.1      50         3       4     39
coal pit             69.0      61         0       0     36
coke furnace         69.9      41         9      19     31
trapper              51.8      73         0       0     13
woodcutter          210.9      84         0       0      1
rock-salt mine      246.4      18         0       0      1
basket met by value, food left out: 63.0%
work: farming and fishing 32%, industry mining and forestry 39%, services and carrying 29%
spending of those who work: food 62%, salt 12.7%, cloth 14.7%, tools 3.9%, services 6.5%
spending of owners: food 29%, salt 9.0%, cloth 32.6%, tools 9.1%, services 20.4%
coin a head held by: those who work 23.4, owners 16.4, markets 23.7, markets' debts -23.4, workshops 30.3, traders 91.6, town chests 0.1, lords and realm 7.3, abroad 67.5; all 236.9
coin a head spent by households a day: those who work 9.520, owners 4.070
made in a year at usual prices, x the first year: 2.99; coin struck so far, a head: 159.0
coin Gini: everyone 0.87, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    98    74      42273
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 73% of them
    seed drills, from 1780: 60% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              28     0     0     0       2215
salt pan             11    77     0     0       1092
    iron evaporation pans, from 1580: 77% of them
sheep pasture        17    74     0     0        526
    clover and winter roots, from 1705: 74% of them
weaver               32    93    66     0          -
    fulling stock, from 1480: 91% of them
    flying shuttle, from 1735: 67% of them
    power looms, from 1805: 0% of them
spinner              42    82    39     0          -
    treadle spinning wheel, from 1535: 82% of them
    spinning jenny and water frame, from 1770: 39% of them
iron mine            17     0     0     0        949
bloomery             45    61     3     0          -
    water-powered bellows, from 1560: 61% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1809
trapper              31     0     0     0        384
woodcutter           31     0     0     0       1400
rock-salt mine        9     0     0     0        637
from over the sea: grain               2.0 a day, listed at most 240.0 a day
from over the sea: salt              183.9 a day, listed at most 250.0 a day
from over the sea: salted fish         5.1 a day, listed at most 120.0 a day
from over the sea: wool              582.2 a day, listed at most 330.0 a day
from over the sea: cloth              69.1 a day, listed at most 180.0 a day
from over the sea: furs                3.7 a day, listed at most 45.0 a day
from over the sea: timber             81.8 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 13565 people, food 95.4%, other needs 60.3%
each world, people (food met): 15351 (96.2%), 11676 (95.4%), 9790 (95.7%), 17443 (94.5%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               38.8      18.0       9.0       7.0       5.0      12.5      11.8
deserted %                           2.6       5.6       0.0      13.3       0.0       2.3       0.0
people                           13565.1    4040.3    6629.5     749.5    5518.4    3502.7    2895.2
people, x day 0                     3.60      3.81      2.45      1.59      2.94      2.54         -
food met %                          95.4      95.4      94.7      96.2      94.6      95.8      97.7
other needs met %                   60.3      59.7      56.2      70.3      55.9      64.4      74.6
missed for coin, % of meals          4.6       4.6       5.3       3.8       5.4       4.2       2.3
born per 1,000                      33.5      33.5      33.3      33.8      33.2      33.5      34.2
died of hunger                       4.3       4.3       5.0       3.4       5.2       4.0       2.2
died otherwise                      24.2      24.0      23.7      23.6      23.7      23.9      25.2
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.9      15.3      30.1      11.7      40.1      13.1      12.4
food price x                         1.6       1.8       1.5       2.0       1.5       1.5       1.3
other prices x                       1.7       1.5       1.7       1.4       1.7       1.6       1.9
coin a head: who work               23.3      21.6      21.2      33.0      20.2      27.6      34.5
owners                              13.5      16.4      11.3      24.2       9.6      22.5      17.2
markets                             12.8       9.0      18.0      11.0      19.4       8.0       8.3
markets' debts                     -20.5     -27.9     -13.0     -30.8     -10.0     -34.6     -29.6
workshops                           27.5      33.1      21.1      51.2      18.9      39.0      38.5
town chests                          0.1       0.1       0.1       0.1       0.1       0.1       0.1
moved in, net, per 1,000             0.0      -2.4      -0.8      -6.7      -0.7      -2.0       6.0
without a roof %                    56.3      55.0      52.5      52.5      46.6      55.5      61.7
without a place at work %            6.9       2.9      11.5       1.0      13.0       3.0       1.4
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 1.6, otherwise 22.6
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 97%, warehouses 96%, flood banks 98%, harbour works 76%, paving 76%, monastery 69%, cathedral 90%, canal cut 95%, station 82%, quarantine of ships and houses 97%, general inoculation 99%, vaccination and dispensary 96%, piped water and sewers 0%
food met by living: land 98.2%, crafts 90.7%, services 97.0%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.86 of 8, weaver 0.57 of 6, smithy 0.54 of 6, spinner 0.53 of 6, salter 0.33 of 3, domestic service 0.31 of 9, grain farm 0.24 of 23, owners 0.23 of 15, bloomery 0.20 of 3
owners in towns under 100: 0.5% of all people, fed 99.4%, takings buy 4.5 days' food, purse 21 days'
owners in towns 100 to 300: 3.5% of all people, fed 99.6%, takings buy 13.2 days' food, purse 93 days'
owners in towns 300 to 1,000: 6.2% of all people, fed 98.0%, takings buy 1.9 days' food, purse 7 days'
owners in towns over 1,000: 4.8% of all people, fed 98.2%, takings buy 1.4 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16369.0      -        0        0      0    0.97
bread               0.0   9791.6      -        0        0      0    0.85
fresh fish          0.0   1905.2      -        0        0     16    2.52
salt             1458.1   1878.5     55       40        4      6    1.95
salted fish         0.0    953.7      -        0        0      3    2.01
wool                0.0   1193.4      -        0        0     11    2.21
cloth             651.1    861.6     66       33        1      2    1.64
yarn                0.0   1110.6      -        0        0     11    1.65
iron ore            0.0    221.8      -        0        0     14    2.21
iron                0.0    110.3      -        0        0     10    1.51
tools              86.8    109.7     72       25        2      4    1.60
coal                0.0     99.2      -        0        0     10    0.72
furs                0.0     59.7      -        0        0     42    0.27
timber              0.0    489.0      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm        16358.8      29         0       0      0
bakery             9772.9      48        31       0     14
fishery            1901.4       4         0       0      0
salt pan           1144.3       3         0       0      0
salter              875.3      38         9      17     34
sheep pasture       403.7      35         0       0      0
weaver              748.5      44        27       3     19
spinner            1114.8      48        16      10     18
iron mine           220.2      44         0       0      4
bloomery             13.3      27         0      18     55
smithy              107.6      51         2       3     40
coal pit             96.6      58         0       0     36
coke furnace         94.8      45         8      17     29
trapper              49.7      72         0       0     11
woodcutter          315.7      78         0       0      0
rock-salt mine      323.9      14         0       0      0
basket met by value, food left out: 63.3%
work: farming and fishing 31%, industry mining and forestry 41%, services and carrying 28%
spending of those who work: food 60%, salt 14.5%, cloth 15.1%, tools 3.5%, services 6.5%
spending of owners: food 31%, salt 10.4%, cloth 33.1%, tools 8.1%, services 17.6%
coin a head held by: those who work 22.3, owners 12.7, markets 13.3, markets' debts -18.2, workshops 26.1, traders 102.7, town chests 0.1, lords and realm 8.1, abroad 65.2; all 232.4
coin a head spent by households a day: those who work 9.017, owners 3.394
made in a year at usual prices, x the first year: 3.69; coin struck so far, a head: 173.1
coin Gini: everyone 0.89, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    97    78      47358
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 75% of them
    seed drills, from 1780: 72% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2227
salt pan             11    94     0     0       1093
    iron evaporation pans, from 1580: 94% of them
sheep pasture        17    78     0     0        511
    clover and winter roots, from 1705: 78% of them
weaver               36    89    68    49          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 68% of them
    power looms, from 1805: 50% of them
spinner              43    85    53     0          -
    treadle spinning wheel, from 1535: 85% of them
    spinning jenny and water frame, from 1770: 54% of them
iron mine            17     0     0     0        917
bloomery             49    61     8     0          -
    water-powered bellows, from 1560: 61% of them
    coke blast, from 1740: 8% of them
coal pit             14     0     0     0       2272
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1405
rock-salt mine       10     0     0     0        805
from over the sea: grain              13.3 a day, listed at most 240.0 a day
from over the sea: salt              406.9 a day, listed at most 250.0 a day
from over the sea: salted fish         5.3 a day, listed at most 120.0 a day
from over the sea: wool              819.5 a day, listed at most 330.0 a day
from over the sea: cloth             109.2 a day, listed at most 180.0 a day
from over the sea: furs               12.5 a day, listed at most 45.0 a day
from over the sea: timber            179.2 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 15124 people, food 95.4%, other needs 55.5%
each world, people (food met): 17292 (95.8%), 13089 (95.9%), 10705 (95.9%), 19409 (94.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               38.8      18.0       9.0       7.0       5.0      12.5      11.8
deserted %                           2.6       5.6       0.0      13.3       0.0       2.3       0.0
people                           15123.6    4101.7    7690.7     720.7    6493.7    3725.8    3331.1
people, x day 0                     4.01      3.87      2.84      1.53      3.46      2.71         -
food met %                          95.4      96.2      94.3      97.5      94.0      96.5      97.6
other needs met %                   55.5      61.5      48.3      76.3      46.7      65.8      69.3
missed for coin, % of meals          4.6       3.8       5.7       2.5       6.0       3.5       2.4
born per 1,000                      33.4      33.7      33.1      34.2      33.0      33.9      34.2
died of hunger                       4.5       3.7       5.5       2.3       5.8       3.4       2.4
died otherwise                      22.1      22.3      21.9      22.2      21.8      22.4      22.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.1      15.3      30.8      10.8      41.0      13.2      12.3
food price x                         1.6       1.8       1.5       2.0       1.5       1.4       1.3
other prices x                       1.8       1.6       1.8       1.5       1.8       1.7       2.0
coin a head: who work               24.3      22.2      22.6      38.7      21.5      28.1      32.8
owners                              13.3      13.5      11.9      25.9      10.7      17.6      17.3
markets                             10.9       8.0      15.0      10.6      16.2       7.0       6.4
markets' debts                     -21.4     -28.5     -13.8     -33.8     -11.2     -32.6     -32.4
workshops                           25.8      34.3      18.6      56.5      16.5      38.4      35.7
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.3       1.5      -4.8       1.8      -1.7      -1.6
without a roof %                    56.5      53.4      56.6      41.7      51.6      55.8      54.9
without a place at work %            8.2       2.7      13.7       0.8      15.3       2.9       1.7
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.4, otherwise 21.7
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 97%, flood banks 99%, harbour works 78%, paving 81%, monastery 73%, cathedral 93%, canal cut 95%, station 93%, quarantine of ships and houses 97%, general inoculation 99%, vaccination and dispensary 97%, piped water and sewers 53%
food met by living: land 98.6%, crafts 90.8%, services 97.0%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.87 of 8, smithy 0.63 of 7, weaver 0.58 of 7, spinner 0.54 of 6, salter 0.38 of 4, domestic service 0.31 of 9, bloomery 0.25 of 3, owners 0.22 of 15, coke furnace 0.17 of 2
owners in towns under 100: 0.4% of all people, fed 99.7%, takings buy 6.2 days' food, purse 39 days'
owners in towns 100 to 300: 3.0% of all people, fed 99.8%, takings buy 12.8 days' food, purse 92 days'
owners in towns 300 to 1,000: 6.4% of all people, fed 98.5%, takings buy 3.7 days' food, purse 28 days'
owners in towns over 1,000: 5.2% of all people, fed 97.8%, takings buy 1.3 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18667.6      -        0        0      0    0.90
bread               0.0  10697.1      -        0        0      0    0.78
fresh fish          0.0   1908.0      -        0        0     16    2.58
salt             1625.6   1922.6     50       44        6      7    2.08
salted fish         0.0    974.3      -        0        0      2    2.07
wool                0.0   1244.9      -        0        0     16    2.29
cloth             725.9    898.0     61       37        2      3    1.74
yarn                0.0   1157.9      -        0        0     11    1.81
iron ore            0.0    239.3      -        0        0     15    2.25
iron                0.0    118.7      -        0        0     10    1.52
tools              96.8    117.2     70       28        2      4    1.60
coal                0.0    105.8      -        0        0     10    0.72
furs                0.0     59.9      -        0        0     42    0.27
timber              0.0    529.8      -        0        0      0    1.27
workshop           made/d  hands% per head%  input%  idle%
grain farm        18659.1      26         0       0      0
bakery            10695.6      47        30       0     15
fishery            1905.8       5         0       0      0
salt pan           1137.6       2         0       0      0
salter              891.8      38         7      18     34
sheep pasture       389.9      35         0       0      0
weaver              777.8      41        27       5     19
spinner            1161.4      46        16      15     14
iron mine           238.2      42         0       0      3
bloomery             13.1      26         0      18     55
smithy              114.9      50         2       3     42
coal pit            103.0      57         0       0     37
coke furnace        103.4      45         8      18     27
trapper              51.2      72         0       0     11
woodcutter          337.0      76         0       0      0
rock-salt mine      336.7      17         0       0      0
basket met by value, food left out: 58.9%
work: farming and fishing 29%, industry mining and forestry 44%, services and carrying 27%
spending of those who work: food 60%, salt 15.0%, cloth 15.7%, tools 3.6%, services 6.1%
spending of owners: food 31%, salt 10.9%, cloth 33.8%, tools 8.1%, services 16.1%
coin a head held by: those who work 23.3, owners 12.5, markets 11.7, markets' debts -18.9, workshops 24.3, traders 101.8, town chests 0.0, lords and realm 8.3, abroad 68.1; all 231.2
coin a head spent by households a day: those who work 8.636, owners 3.249
made in a year at usual prices, x the first year: 4.04; coin struck so far, a head: 180.7
coin Gini: everyone 0.89, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           93   100    99    81      48128
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 77% of them
    seed drills, from 1780: 77% of them
    reapers, from 1855: 50% of them
bakery               45    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2227
salt pan             11    94     0     0       1093
    iron evaporation pans, from 1580: 94% of them
sheep pasture        17    79     0     0        511
    clover and winter roots, from 1705: 79% of them
weaver               38    89    69    51          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 69% of them
    power looms, from 1805: 54% of them
spinner              44    88    59     0          -
    treadle spinning wheel, from 1535: 87% of them
    spinning jenny and water frame, from 1770: 60% of them
iron mine            17     0     0     0        917
bloomery             50    62     8     0          -
    water-powered bellows, from 1560: 62% of them
    coke blast, from 1740: 8% of them
coal pit             14     0     0     0       2271
trapper              32     0     0     0        392
woodcutter           31     0     0     0       1405
rock-salt mine       10     0     0     0        805
from over the sea: grain               8.2 a day, listed at most 240.0 a day
from over the sea: salt              443.4 a day, listed at most 250.0 a day
from over the sea: salted fish         4.3 a day, listed at most 120.0 a day
from over the sea: wool              891.3 a day, listed at most 330.0 a day
from over the sea: cloth             117.6 a day, listed at most 180.0 a day
from over the sea: furs               11.3 a day, listed at most 45.0 a day
from over the sea: timber            197.9 a day, listed at most 270.0 a day
```
