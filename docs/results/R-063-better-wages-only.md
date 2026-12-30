# R-063: People move to a town only where work pays about as well or better, over deaths dated from sources, 1400 to 1870; compare R-060

- Build: v0.30.375, commit 13d54fc
- Command: `target/abl/diagnose --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,sea,river,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/e_better_wages_only.toml`

```text

=== 1700 (4 worlds, last 10 years): 8698 people, food 96.1%, other needs 67.2%
each world, people (food met): 7821 (96.8%), 8877 (96.0%), 8747 (95.4%), 9346 (96.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               38.6      18.0       9.0       7.0       5.0      12.5      11.6
deserted %                           5.1       9.7       0.0      13.9       0.0       0.0       1.9
people                            8697.7    2140.9    4816.1     311.4    3737.4    2677.4    1740.7
people, x day 0                     2.31      2.03      1.78      0.60      1.99      2.01         -
food met %                          96.1      96.7      95.8      97.8      95.6      95.9      97.1
other needs met %                   67.2      69.0      64.7      72.7      66.4      61.6      76.0
missed for coin, % of meals          3.9       3.3       4.2       2.2       4.4       4.1       2.9
born per 1,000                      33.7      33.9      33.6      34.5      33.5      33.7      34.0
died of hunger                       3.7       3.2       4.1       2.2       4.3       3.9       2.8
died otherwise                      32.2      29.7      31.8      29.2      31.6      30.9      36.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.8      17.8      24.6      14.9      35.7      11.8      17.0
food price x                         1.7       2.1       1.5       2.5       1.6       1.4       1.4
other prices x                       2.6       2.3       2.6       2.3       3.0       2.0       3.0
coin a head: who work               55.3      56.7      46.1      66.5      48.8      44.0      98.0
owners                              16.3      12.9      18.9      19.1      21.8       6.1      20.7
markets                             20.6      12.6      28.1      11.1      32.3      12.0      10.6
markets' debts                      -8.7     -10.6      -5.9     -36.1      -4.3      -9.2     -19.4
workshops                           27.0      37.9      21.8      80.4      20.0      30.2      33.3
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -4.0       0.3      -3.9       1.3      -4.5       4.1
without a roof %                     3.5       5.8       1.4      12.4       0.8       3.9       6.8
without a place at work %            4.5       1.3       7.0       0.7       8.7       1.5       0.9
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 6.7, otherwise 25.5
people living where it stands: wells 96%, chapel 96%, quay 93%, market hall 91%, inn 91%, warehouses 90%, flood banks 92%, harbour works 80%, paving 79%, monastery 74%, cathedral 88%, canal cut 91%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.1%, crafts 90.7%, services 97.1%, owners 99.0%
meals missed, points of all meals, of each one's share of people: bakery 0.87 of 8, smithy 0.49 of 5, weaver 0.43 of 5, bloomery 0.38 of 6, spinner 0.37 of 4, salter 0.33 of 3, domestic service 0.22 of 8, owners 0.15 of 15, grain farm 0.12 of 26
owners in towns under 100: 1.3% of all people, fed 99.9%, takings buy 6.2 days' food, purse 30 days'
owners in towns 100 to 300: 2.4% of all people, fed 99.7%, takings buy 2.6 days' food, purse 12 days'
owners in towns 300 to 1,000: 7.9% of all people, fed 98.3%, takings buy 1.6 days' food, purse 6 days'
owners in towns over 1,000: 3.4% of all people, fed 99.7%, takings buy 1.7 days' food, purse 10 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9357.7      -        0        0      0    1.32
bread               0.0   7602.4      -        0        0      0    1.07
fresh fish          0.0   2071.6      -        0        0      4    2.82
salt              935.0   1203.3     69       31        0      1    1.23
salted fish         0.0    869.8      -        0        0      0    1.72
wool                0.0    183.3      -        0        0     12    3.08
cloth             417.5    304.2     62       31        6      7    2.73
yarn                0.0    193.1      -        0        0     54    1.54
iron ore            0.0     85.3      -        0        0     33    3.66
iron                0.0     42.7      -        0        0     53    1.93
tools              55.7     42.8     70       26        4      5    2.75
furs                0.0     47.2      -        0        0     57    0.31
timber              0.0    219.3      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm         9324.0      25         0       0      0
bakery             7589.1      57        29       0      8
fishery            2071.3       6         0       0      0
salt pan           1088.8      28         0       0      2
salter              861.1      41        19       6     34
sheep pasture       175.7      54         0       0      0
weaver              130.9      36        16      14     31
spinner             191.5      34         6      13     46
iron mine            84.8      63         0       0      9
bloomery             42.4      21         0      29     47
smithy               41.3      30         1      13     54
trapper              47.1      81         0       0      5
woodcutter          206.3      84         0       0      0
rock-salt mine      106.3      33         0       0      1
basket met by value, food left out: 65.2%
work: farming and fishing 36%, industry mining and forestry 36%, services and carrying 28%
spending of those who work: food 72%, salt 4.6%, cloth 13.0%, tools 3.6%, services 6.6%
spending of owners: food 38%, salt 3.2%, cloth 28.4%, tools 8.6%, services 22.3%
coin a head held by: those who work 55.7, owners 16.2, markets 20.8, markets' debts -8.8, workshops 27.0, traders 61.7, town chests 0.0, lords and realm 8.2, abroad 59.8; all 240.7
coin a head spent by households a day: those who work 8.996, owners 3.200
made in a year at usual prices, x the first year: 2.25; coin struck so far, a head: 140.0
coin Gini: everyone 0.78, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           68   100    91     0      32261
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2436
salt pan             12    74     0     0       1297
    iron evaporation pans, from 1580: 74% of them
sheep pasture        15     0     0     0        468
    clover and winter roots, from 1705: 0% of them
weaver               21    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    52     0     0          -
    treadle spinning wheel, from 1535: 52% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        881
bloomery             41    50     0     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        333
woodcutter           30     0     0     0       1241
rock-salt mine        4     0     0     0        202
from over the sea: grain              20.2 a day, listed at most 240.0 a day
from over the sea: salt                6.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                7.4 a day, listed at most 90.0 a day
from over the sea: cloth             171.8 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber             12.7 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 10156 people, food 95.5%, other needs 63.9%
each world, people (food met): 9058 (95.3%), 10441 (95.6%), 9798 (95.6%), 11326 (95.3%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               39.8      18.0       9.0       7.0       5.0      12.5      12.8
deserted %                           5.0       9.7       0.0      13.9       0.0       0.0       1.9
people                           10155.8    2260.2    5762.8     272.3    4423.4    3078.6    2132.8
people, x day 0                     2.70      2.14      2.12      0.53      2.36      2.29         -
food met %                          95.5      96.7      95.1      98.9      95.2      95.7      95.6
other needs met %                   63.9      69.9      61.7      81.5      62.2      63.0      68.3
missed for coin, % of meals          4.5       3.3       4.9       1.1       4.8       4.3       4.4
born per 1,000                      33.5      33.8      33.4      34.5      33.4      33.6      33.5
died of hunger                       4.3       3.3       4.6       1.1       4.6       4.1       4.2
died otherwise                      25.6      25.6      25.6      24.9      25.6      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 26.0      22.6      34.1      16.0      44.9      18.4      21.4
food price x                         2.1       2.7       1.6       3.5       1.7       1.6       1.6
other prices x                       2.1       2.1       1.9       2.3       2.2       1.7       2.3
coin a head: who work               68.2      84.5      48.6     125.1      51.3      55.5     119.5
owners                              12.7      12.6      14.8      25.2      16.0       6.3      14.9
markets                             21.8      12.4      30.2      11.1      33.8      13.1      11.9
markets' debts                      -8.4     -13.9      -4.9     -44.1      -3.6      -9.4     -17.2
workshops                           23.9      36.7      18.9      89.2      17.9      27.2      28.2
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.1      -0.3      -5.8      -0.0      -1.8       2.8
without a roof %                     3.9       8.6       0.9      24.2       0.5       2.8       8.3
without a place at work %            6.9       2.4      10.0       0.3      11.9       2.7       3.1
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 97%, chapel 97%, quay 95%, market hall 93%, inn 94%, warehouses 92%, flood banks 95%, harbour works 86%, paving 86%, monastery 81%, cathedral 91%, canal cut 93%, station 0%, quarantine of ships and houses 96%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.1%, crafts 89.7%, services 97.2%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.94 of 9, weaver 0.68 of 6, smithy 0.63 of 6, spinner 0.54 of 5, salter 0.44 of 4, domestic service 0.21 of 8, bloomery 0.18 of 3, owners 0.17 of 15, coke furnace 0.15 of 2
owners in towns under 100: 1.1% of all people, fed 99.9%, takings buy 6.4 days' food, purse 29 days'
owners in towns 100 to 300: 1.3% of all people, fed 99.6%, takings buy 2.0 days' food, purse 8 days'
owners in towns 300 to 1,000: 8.1% of all people, fed 98.4%, takings buy 1.4 days' food, purse 6 days'
owners in towns over 1,000: 4.4% of all people, fed 99.2%, takings buy 1.1 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11144.0      -        0        0      0    1.45
bread               0.0   9036.5      -        0        0      0    1.16
fresh fish          0.0   2076.5      -        0        0      3    3.62
salt             1091.7   1237.1     63       36        0      1    1.59
salted fish         0.0    912.6      -        0        0      0    2.09
wool                0.0    271.3      -        0        0      3    2.61
cloth             487.5    365.5     63       37        0      1    2.00
yarn                0.0    293.4      -        0        0     47    1.19
iron ore            0.0    102.3      -        0        0     23    3.25
iron                0.0     51.0      -        0        0     47    1.40
tools              65.0     50.7     68       30        1      2    2.09
coal                0.0     40.9      -        0        0     49    0.38
furs                0.0     44.3      -        0        0     55    0.29
timber              0.0    227.0      -        0        0      0    1.07
workshop           made/d  hands% per head%  input%  idle%
grain farm        11065.5      20         0       0      0
bakery             9030.0      50        35       0      8
fishery            2076.1      10         0       0      0
salt pan           1109.1      25         0       0      3
salter              895.0      35        22       5     37
sheep pasture       265.1      53         0       0      0
weaver              196.7      35        24       2     37
spinner             293.4      33         8       3     55
iron mine           101.8      65         0       0      2
bloomery             10.6      12         0      17     71
smithy               49.0      27         1       5     65
coal pit             38.8      50         0       0     44
coke furnace         39.4      19         7      19     55
trapper              44.1      72         0       0     12
woodcutter          226.4      80         0       0      2
rock-salt mine      108.5      25         0       0      0
basket met by value, food left out: 63.6%
work: farming and fishing 34%, industry mining and forestry 42%, services and carrying 25%
spending of those who work: food 74%, salt 5.5%, cloth 10.8%, tools 2.9%, services 7.0%
spending of owners: food 45%, salt 3.6%, cloth 22.5%, tools 6.6%, services 22.6%
coin a head held by: those who work 68.8, owners 12.7, markets 21.6, markets' debts -8.5, workshops 23.8, traders 51.5, town chests 0.0, lords and realm 9.6, abroad 52.2; all 231.9
coin a head spent by households a day: those who work 8.919, owners 2.753
made in a year at usual prices, x the first year: 2.59; coin struck so far, a head: 149.6
coin Gini: everyone 0.78, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           71   100    92    72      33657
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 72% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2529
salt pan             13    75     0     0       1354
    iron evaporation pans, from 1580: 75% of them
sheep pasture        16    86     0     0        474
    clover and winter roots, from 1705: 86% of them
weaver               21    80    12     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 12% of them
    power looms, from 1805: 0% of them
spinner              40    53     0     0          -
    treadle spinning wheel, from 1535: 53% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        890
bloomery             41    53     4     0          -
    water-powered bellows, from 1560: 53% of them
    coke blast, from 1740: 4% of them
coal pit              6     0     0     0        653
trapper              30     0     0     0        340
woodcutter           30     0     0     0       1265
rock-salt mine        4     0     0     0        213
from over the sea: grain              39.6 a day, listed at most 240.0 a day
from over the sea: salt               18.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.7 a day, listed at most 120.0 a day
from over the sea: wool                5.8 a day, listed at most 90.0 a day
from over the sea: cloth             166.6 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 11369 people, food 94.9%, other needs 60.3%
each world, people (food met): 9973 (94.8%), 11983 (94.8%), 11093 (94.8%), 12429 (95.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.2      11.1       2.8      22.2       0.0       2.1       1.9
people                           11369.5    2659.1    6158.5     248.1    4753.0    3431.5    2551.9
people, x day 0                     3.02      2.52      2.27      0.49      2.54      2.56         -
food met %                          94.9      95.8      94.8      98.6      94.7      95.1      95.1
other needs met %                   60.3      64.6      58.2      79.8      58.8      57.9      65.2
missed for coin, % of meals          5.1       4.2       5.2       1.4       5.3       4.9       4.9
born per 1,000                      33.3      33.6      33.2      34.5      33.2      33.4      33.3
died of hunger                       4.9       4.1       5.1       1.2       5.3       4.7       4.8
died otherwise                      25.4      24.8      25.7      25.6      26.0      24.8      25.3
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 27.9      23.8      37.5      15.8      48.2      19.7      22.4
food price x                         2.0       2.6       1.6       3.1       1.7       1.5       1.6
other prices x                       2.2       2.1       2.0       2.2       2.4       1.7       2.5
coin a head: who work               66.9      78.0      50.1     139.3      52.1      51.0     110.3
owners                              13.4      11.8      16.8      29.9      18.2       5.3      14.9
markets                             21.0      12.9      28.6       9.8      31.7      13.1      13.1
markets' debts                      -7.8     -10.7      -5.8     -38.0      -4.4      -7.9     -14.1
workshops                           21.9      31.9      17.9      80.9      16.8      23.8      26.0
town chests                          0.0       0.1       0.0       0.1       0.0       0.0       0.1
moved in, net, per 1,000             0.0       0.4      -0.3       7.1      -0.2      -0.6      -0.5
without a roof %                     3.4       7.3       0.8      24.1       0.4       2.3       6.9
without a place at work %            7.4       3.6      10.1       0.6      12.1       3.9       4.1
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 0.9, otherwise 24.5
people living where it stands: wells 98%, chapel 97%, quay 96%, market hall 93%, inn 94%, warehouses 93%, flood banks 95%, harbour works 86%, paving 88%, monastery 84%, cathedral 92%, canal cut 93%, station 0%, quarantine of ships and houses 97%, general inoculation 98%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 98.8%, crafts 89.2%, services 96.7%, owners 98.8%
meals missed, points of all meals, of each one's share of people: bakery 1.06 of 9, smithy 0.75 of 7, weaver 0.73 of 6, spinner 0.57 of 5, salter 0.45 of 4, domestic service 0.23 of 7, bloomery 0.21 of 4, owners 0.18 of 15, woodcutter 0.15 of 2
owners in towns under 100: 1.0% of all people, fed 99.9%, takings buy 7.1 days' food, purse 34 days'
owners in towns 100 to 300: 1.1% of all people, fed 99.8%, takings buy 2.3 days' food, purse 11 days'
owners in towns 300 to 1,000: 8.4% of all people, fed 98.2%, takings buy 1.5 days' food, purse 6 days'
owners in towns over 1,000: 4.6% of all people, fed 99.3%, takings buy 1.3 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12711.3      -        0        0      0    1.34
bread               0.0   9885.4      -        0        0      0    1.08
fresh fish          0.0   2102.6      -        0        0      3    3.55
salt             1222.2   1305.7     59       41        0      1    1.46
salted fish         0.0    962.9      -        0        0      0    2.02
wool                0.0    258.9      -        0        0      4    2.84
cloth             545.7    393.9     60       40        0      1    1.93
yarn                0.0    291.4      -        0        0     46    1.27
iron ore            0.0    108.0      -        0        0     28    3.83
iron                0.0     53.9      -        0        0     46    1.63
tools              72.8     53.8     65       34        1      2    2.21
coal                0.0     41.9      -        0        0     46    0.37
furs                0.0     55.4      -        0        0     52    0.29
timber              0.0    279.9      -        0        0      0    1.00
workshop           made/d  hands% per head%  input%  idle%
grain farm        12595.8      18         0       0      0
bakery             9890.8      44        37       0     12
fishery            2101.9       9         0       0      0
salt pan           1169.6      20         0       0      1
salter              938.5      31        23       5     40
sheep pasture       244.4      49         0       0      0
weaver              189.4      26        22       2     47
spinner             290.4      26         8       4     61
iron mine           106.8      60         0       0      2
bloomery             10.8       9         0      25     64
smithy               52.1      20         1       5     72
coal pit             38.5      46         0       0     48
coke furnace         41.8      16         7      30     46
trapper              55.0      69         0       0     10
woodcutter          275.1      74         0       0      2
rock-salt mine      105.7      26         0       0      1
basket met by value, food left out: 60.2%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 25%
spending of those who work: food 75%, salt 5.2%, cloth 10.4%, tools 3.1%, services 6.5%
spending of owners: food 45%, salt 3.4%, cloth 22.0%, tools 7.1%, services 23.0%
coin a head held by: those who work 67.2, owners 13.5, markets 20.9, markets' debts -7.9, workshops 21.8, traders 54.9, town chests 0.0, lords and realm 9.3, abroad 53.0; all 232.7
coin a head spent by households a day: those who work 8.700, owners 2.779
made in a year at usual prices, x the first year: 2.86; coin struck so far, a head: 158.6
coin Gini: everyone 0.79, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    94    84      34389
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 80% of them
    seed drills, from 1780: 78% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2528
salt pan             13    78     0     0       1354
    iron evaporation pans, from 1580: 78% of them
sheep pasture        15    84     0     0        453
    clover and winter roots, from 1705: 84% of them
weaver               22    82    20     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 22% of them
    power looms, from 1805: 0% of them
spinner              40    55    13     0          -
    treadle spinning wheel, from 1535: 55% of them
    spinning jenny and water frame, from 1770: 13% of them
iron mine            15     0     0     0        859
bloomery             44    54    16     0          -
    water-powered bellows, from 1560: 54% of them
    coke blast, from 1740: 16% of them
coal pit              6     0     0     0        660
trapper              29     0     0     0        333
woodcutter           30     0     0     0       1242
rock-salt mine        4     0     0     0        222
from over the sea: grain              67.7 a day, listed at most 240.0 a day
from over the sea: salt               29.5 a day, listed at most 250.0 a day
from over the sea: salted fish         1.9 a day, listed at most 120.0 a day
from over the sea: wool               13.8 a day, listed at most 90.0 a day
from over the sea: cloth             202.6 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              4.4 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 14420 people, food 96.0%, other needs 65.6%
each world, people (food met): 12826 (96.2%), 15559 (95.5%), 13228 (96.3%), 16069 (95.8%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.9      12.5       2.8      25.0       0.0       4.0       1.9
people                           14420.4    3629.7    7074.2     391.5    5494.6    4095.5    3716.6
people, x day 0                     3.83      3.44      2.60      0.81      2.94      3.05         -
food met %                          96.0      95.7      96.2      97.5      96.5      94.8      96.3
other needs met %                   65.6      65.5      65.1      77.5      65.3      59.8      71.7
missed for coin, % of meals          4.0       4.3       3.8       2.5       3.5       5.2       3.7
born per 1,000                      33.6      33.5      33.7      34.1      33.8      33.2      33.8
died of hunger                       3.9       4.2       3.6       2.4       3.3       5.1       3.6
died otherwise                      23.6      23.3      23.6      23.5      23.6      23.1      24.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 32.3      25.4      44.2      15.1      54.7      24.7      29.1
food price x                         1.9       2.4       1.5       2.8       1.5       1.5       1.6
other prices x                       1.6       1.5       1.5       1.7       1.6       1.4       1.7
coin a head: who work               74.0      80.0      52.9     104.9      52.8      56.8     119.6
owners                               8.1       6.4       8.5      13.5       8.6       4.5      11.6
markets                             15.3      13.8      18.1      12.6      19.4      13.1      11.3
markets' debts                      -7.3      -9.0      -4.7     -35.7      -3.4      -7.7     -12.6
workshops                           20.0      26.2      16.1      58.9      15.3      20.8      23.8
town chests                          0.0       0.1       0.0       0.1       0.0       0.0       0.0
moved in, net, per 1,000             0.0      -0.2      -1.0      -7.3      -0.7      -2.6       3.4
without a roof %                     2.9       6.5       0.9       9.3       0.8       1.7       3.8
without a place at work %            7.2       5.1       9.7       1.5      11.2       5.5       4.0
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.0, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 96%, inn 96%, warehouses 94%, flood banks 97%, harbour works 84%, paving 85%, monastery 83%, cathedral 92%, canal cut 95%, station 97%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 98.9%, crafts 91.2%, services 97.8%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.84 of 9, weaver 0.54 of 6, smithy 0.51 of 7, spinner 0.47 of 5, salter 0.40 of 4, owners 0.23 of 15, domestic service 0.17 of 8, coke furnace 0.16 of 2, bloomery 0.15 of 3
owners in towns under 100: 0.5% of all people, fed 99.7%, takings buy 4.6 days' food, purse 16 days'
owners in towns 100 to 300: 1.7% of all people, fed 99.8%, takings buy 4.6 days' food, purse 22 days'
owners in towns 300 to 1,000: 8.4% of all people, fed 97.9%, takings buy 1.5 days' food, purse 6 days'
owners in towns over 1,000: 4.4% of all people, fed 98.9%, takings buy 1.0 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16954.6      -        0        0      0    1.14
bread               0.0  12645.5      -        0        0      0    0.88
fresh fish          0.0   2222.3      -        0        0      4    3.73
salt             1550.1   1678.1     65       35        0      1    1.05
salted fish         0.0   1160.9      -        0        0      0    1.95
wool                0.0    315.6      -        0        0      2    2.44
cloth             692.1    567.6     64       36        0      1    1.45
yarn                0.0    360.4      -        0        0     26    1.36
iron ore            0.0    155.8      -        0        0      7    2.53
iron                0.0     77.7      -        0        0     24    1.25
tools              92.3     77.6     73       27        0      1    1.27
coal                0.0     69.9      -        0        0     25    0.45
furs                0.0     80.3      -        0        0     48    0.27
timber              0.0    413.9      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm        16863.0      12         0       0      0
bakery            12658.3      33        42       0     15
fishery            2221.0       2         0       0      0
salt pan           1399.8       7         0       0      1
salter             1078.7      26        18       5     48
sheep pasture       301.4      40         0       0      2
weaver              230.0      27        17       0     54
spinner             354.7      29         7       2     62
iron mine           154.4      47         0       0      3
bloomery              9.0       9         0       8     82
smithy               75.5      27         1       1     69
coal pit             66.2      49         0       0     43
coke furnace         67.1      21         7       8     64
trapper              79.2      62         0       0      9
woodcutter          370.1      66         0       0      1
rock-salt mine      165.7      35         0       0      1
basket met by value, food left out: 65.6%
work: farming and fishing 32%, industry mining and forestry 43%, services and carrying 25%
spending of those who work: food 73%, salt 5.6%, cloth 10.8%, tools 2.3%, services 7.8%
spending of owners: food 48%, salt 3.3%, cloth 21.7%, tools 5.1%, services 21.9%
coin a head held by: those who work 73.6, owners 8.0, markets 15.4, markets' debts -7.1, workshops 19.9, traders 67.9, town chests 0.0, lords and realm 10.1, abroad 43.7; all 231.5
coin a head spent by households a day: those who work 7.887, owners 2.295
made in a year at usual prices, x the first year: 3.68; coin struck so far, a head: 177.6
coin Gini: everyone 0.80, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    96    89      42546
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 85% of them
    seed drills, from 1780: 90% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2517
salt pan             13    92     0     0       1354
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    86     0     0        439
    clover and winter roots, from 1705: 86% of them
weaver               29    69    25     7          -
    fulling stock, from 1480: 64% of them
    flying shuttle, from 1735: 26% of them
    power looms, from 1805: 10% of them
spinner              41    60    25     0          -
    treadle spinning wheel, from 1535: 58% of them
    spinning jenny and water frame, from 1770: 27% of them
iron mine            15     0     0     0        820
bloomery             49    56    25     0          -
    water-powered bellows, from 1560: 56% of them
    coke blast, from 1740: 25% of them
coal pit             10     0     0     0       1230
trapper              29     0     0     0        330
woodcutter           30     0     0     0       1233
rock-salt mine        6     0     0     0        393
from over the sea: grain              42.4 a day, listed at most 240.0 a day
from over the sea: salt              111.9 a day, listed at most 250.0 a day
from over the sea: salted fish         3.9 a day, listed at most 120.0 a day
from over the sea: wool               12.5 a day, listed at most 90.0 a day
from over the sea: cloth             336.4 a day, listed at most 180.0 a day
from over the sea: furs                2.9 a day, listed at most 45.0 a day
from over the sea: timber             43.5 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 16658 people, food 95.5%, other needs 61.9%
each world, people (food met): 14975 (95.9%), 17933 (95.0%), 15321 (95.6%), 18402 (95.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           6.9      12.5       2.8      25.0       0.0       4.0       1.9
people                           16657.7    3966.1    8151.6     395.9    6448.0    4409.4    4540.0
people, x day 0                     4.42      3.75      3.00      0.83      3.44      3.28         -
food met %                          95.5      95.4      95.9      97.9      96.2      94.3      95.4
other needs met %                   61.9      64.2      60.0      82.0      59.9      58.3      67.4
missed for coin, % of meals          4.5       4.6       4.2       2.1       3.8       5.7       4.6
born per 1,000                      33.5      33.3      33.6      34.5      33.7      33.0      33.5
died of hunger                       4.4       4.7       4.0       1.9       3.7       5.7       4.4
died otherwise                      21.2      21.4      21.1      22.8      21.1      21.2      21.3
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 34.1      26.1      45.5      14.5      55.9      25.1      33.0
food price x                         2.1       2.6       1.6       3.0       1.7       1.7       1.8
other prices x                       1.6       1.6       1.5       1.8       1.6       1.4       1.8
coin a head: who work               77.9      95.8      48.4     138.5      47.9      66.0     124.6
owners                               7.5       6.8       7.2      17.4       7.4       4.8      10.2
markets                             14.1      12.0      17.8      10.2      18.7      11.3      10.5
markets' debts                      -7.7     -12.5      -4.3     -49.4      -3.0     -10.0     -11.8
workshops                           18.2      25.0      14.3      62.5      13.3      20.2      20.6
town chests                          0.0       0.1       0.0       0.1       0.0       0.0       0.0
moved in, net, per 1,000             0.0      -0.2      -1.0      -1.2      -0.5      -3.6       2.3
without a roof %                     2.7       6.3       1.2       7.9       1.1       2.2       3.2
without a place at work %            8.5       6.1      11.6       1.6      12.8       6.3       5.2
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.3, otherwise 20.9
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 96%, inn 97%, warehouses 96%, flood banks 98%, harbour works 86%, paving 89%, monastery 88%, cathedral 95%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 92%
food met by living: land 98.9%, crafts 90.8%, services 97.5%, owners 98.3%
meals missed, points of all meals, of each one's share of people: bakery 0.95 of 9, smithy 0.63 of 8, weaver 0.58 of 6, spinner 0.53 of 5, salter 0.43 of 4, owners 0.25 of 15, domestic service 0.19 of 8, coke furnace 0.18 of 3, bloomery 0.18 of 3
owners in towns under 100: 0.5% of all people, fed 99.7%, takings buy 4.9 days' food, purse 17 days'
owners in towns 100 to 300: 1.2% of all people, fed 99.8%, takings buy 4.0 days' food, purse 16 days'
owners in towns 300 to 1,000: 8.7% of all people, fed 97.7%, takings buy 1.5 days' food, purse 6 days'
owners in towns over 1,000: 4.6% of all people, fed 98.9%, takings buy 0.8 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19591.8      -        0        0      0    1.24
bread               0.0  14198.6      -        0        0      0    0.96
fresh fish          0.0   2223.4      -        0        0      4    4.06
salt             1790.5   1756.4     60       40        0      1    1.13
salted fish         0.0   1247.5      -        0        0      0    2.12
wool                0.0    333.2      -        0        0      3    2.58
cloth             799.5    635.6     61       39        0      1    1.47
yarn                0.0    386.9      -        0        0     26    1.44
iron ore            0.0    175.7      -        0        0      8    2.71
iron                0.0     87.4      -        0        0     23    1.32
tools             106.6     86.3     70       30        0      1    1.27
coal                0.0     82.8      -        0        0     22    0.44
furs                0.0     93.1      -        0        0     48    0.28
timber              0.0    509.5      -        0        0      0    1.05
workshop           made/d  hands% per head%  input%  idle%
grain farm        19492.9       8         0       0      0
bakery            14238.1      29        46       0     16
fishery            2221.7       2         0       0      0
salt pan           1429.9       5         0       0      0
salter             1128.5      24        17       5     52
sheep pasture       313.8      36         0       0      1
weaver              243.9      22        15       0     61
spinner             383.2      24         6       5     64
iron mine           174.3      43         0       0      1
bloomery              8.3       7         0       9     83
smithy               83.8      22         1       1     74
coal pit             79.0      48         0       0     43
coke furnace         77.6      18         8       8     66
trapper              90.2      59         0       0      6
woodcutter          436.4      60         0       0      0
rock-salt mine      184.9      40         0       0      1
basket met by value, food left out: 62.0%
work: farming and fishing 30%, industry mining and forestry 47%, services and carrying 23%
spending of those who work: food 74%, salt 5.8%, cloth 10.4%, tools 2.2%, services 7.3%
spending of owners: food 50%, salt 3.4%, cloth 21.0%, tools 5.0%, services 20.7%
coin a head held by: those who work 77.3, owners 7.5, markets 14.1, markets' debts -7.6, workshops 18.1, traders 64.8, town chests 0.0, lords and realm 10.7, abroad 45.5; all 230.4
coin a head spent by households a day: those who work 7.944, owners 2.287
made in a year at usual prices, x the first year: 4.20; coin struck so far, a head: 186.6
coin Gini: everyone 0.82, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           87   100    97    90      44225
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 91% of them
    reapers, from 1855: 60% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2517
salt pan             13    94     0     0       1354
    iron evaporation pans, from 1580: 94% of them
sheep pasture        15    86     0     0        439
    clover and winter roots, from 1705: 86% of them
weaver               31    68    25     7          -
    fulling stock, from 1480: 63% of them
    flying shuttle, from 1735: 26% of them
    power looms, from 1805: 11% of them
spinner              42    62    27     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 29% of them
iron mine            15     0     0     0        820
bloomery             51    57    26     0          -
    water-powered bellows, from 1560: 57% of them
    coke blast, from 1740: 26% of them
coal pit             10     0     0     0       1362
trapper              29     0     0     0        330
woodcutter           30     0     0     0       1233
rock-salt mine        7     0     0     0        426
from over the sea: grain              53.8 a day, listed at most 240.0 a day
from over the sea: salt              140.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.3 a day, listed at most 120.0 a day
from over the sea: wool               16.9 a day, listed at most 90.0 a day
from over the sea: cloth             391.2 a day, listed at most 180.0 a day
from over the sea: furs                6.3 a day, listed at most 45.0 a day
from over the sea: timber             73.8 a day, listed at most 270.0 a day
```
