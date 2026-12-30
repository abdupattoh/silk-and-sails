# R-057: Villagers tied to the land and towns that turn people away, loosely and strictly, over deaths dated from sources, 1400 to 1870; compare R-060

- Build: v0.30.388, commit 2bcc8a7
- Command: `tools/try-each.sh trials/bonds/a_loose.toml trials/bonds/b_strict.toml target/abl/diagnose --years 470 --window 10 --at 1450,1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,sea,river,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml`

```text
== trials/bonds/a_loose.toml

=== 1450 (4 worlds, last 10 years): 4442 people, food 95.8%, other needs 57.6%
each world, people (food met): 4524 (95.5%), 4321 (96.3%), 4212 (95.5%), 4711 (95.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               31.0      18.0       9.0       7.0       5.0      12.5       4.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                            4441.9    1294.8    2974.9     335.2    2482.0    1208.6     229.6
people, x day 0                     1.18      1.23      1.10      0.67      1.32      0.90         -
food met %                          95.8      98.2      94.5      97.4      93.8      98.3      99.7
other needs met %                   57.6      42.2      62.6      39.0      61.3      55.7      87.0
missed for coin, % of meals          4.2       1.9       5.5       2.6       6.2       1.7       0.3
born per 1,000                      33.6      34.5      33.1      34.4      32.9      34.5      34.7
died of hunger                       4.1       1.8       5.4       2.6       6.1       1.6       0.2
died otherwise                      25.8      25.6      25.8      25.7      25.9      25.7      25.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 17.1      18.4      14.8      16.2      21.6      11.7      19.9
food price x                         1.5       1.6       1.6       2.1       1.6       1.2       1.2
other prices x                       2.0       1.8       2.1       1.9       2.2       1.8       2.1
coin a head: who work               47.0      17.7      53.2      24.9      56.6      29.5     168.8
owners                              22.3       8.8      28.4      14.0      30.3      12.6      31.4
markets                             21.7       8.9      28.6       8.9      33.7       6.0       8.5
markets' debts                     -15.2     -19.0     -12.7     -29.3      -9.2     -22.7     -29.1
workshops                           38.6      50.1      32.5      70.1      27.1      54.4      60.7
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.8      -2.3      -4.6      -1.5      -2.0      49.4
without a roof %                    18.9      50.5       2.6      45.7       2.3      26.9      47.4
without a place at work %            3.5       0.1       5.3       0.2       6.3       0.1       0.1
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 0.2, otherwise 25.5
people living where it stands: wells 87%, chapel 86%, quay 78%, market hall 68%, inn 71%, warehouses 65%, flood banks 77%, harbour works 50%, paving 49%, monastery 49%, cathedral 63%, canal cut 0%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 98.9%, crafts 87.9%, services 96.8%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, weaver 0.52 of 4, spinner 0.48 of 4, bloomery 0.48 of 4, smithy 0.48 of 4, salter 0.31 of 3, grain farm 0.27 of 30, domestic service 0.24 of 8, owners 0.14 of 15
owners in towns under 100: 3.8% of all people, fed 99.7%, takings buy 3.8 days' food, purse 13 days'
owners in towns 100 to 300: 3.8% of all people, fed 99.7%, takings buy 3.0 days' food, purse 12 days'
owners in towns 300 to 1,000: 7.0% of all people, fed 98.7%, takings buy 1.4 days' food, purse 11 days'
owners in towns over 1,000: 0.4% of all people, fed 94.1%, takings buy 0.6 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4434.7      -        0        0      0    1.19
bread               0.0   3621.7      -        0        0      0    0.94
fresh fish          0.0   1465.0      -        0        0     14    2.19
salt              477.5    450.1     55       40        5     10    2.12
salted fish         0.0    465.2      -        0        0      1    1.81
wool                0.0    148.0      -        0        0      5    1.77
cloth             213.2    154.8     60       34        6     10    2.56
yarn                0.0    130.7      -        0        0     40    0.94
iron ore            0.0     41.6      -        0        0     16    1.62
iron                0.0     20.7      -        0        0     53    0.96
tools              28.4     20.8     66       26        8     17    2.39
furs                0.0     37.4      -        0        0     38    0.29
timber              0.0     97.6      -        0        0      0    1.04
workshop           made/d  hands% per head%  input%  idle%
grain farm         4397.8      53         0       0      0
bakery             3616.9      72        17       0      6
fishery            1465.0       6         0       0      0
salt pan            445.2      41         0       0      3
salter              457.6      46        11      23     20
sheep pasture       145.3      85         0       0      1
weaver              102.2      48        36       6     10
spinner             133.7      51         5       5     38
iron mine            41.3      74         0       0     17
bloomery             20.4      41         0       9     48
smithy               20.3      48         0       5     45
trapper              37.3      73         0       0     20
woodcutter           97.4      94         0       0      0
basket met by value, food left out: 59.4%
work: farming and fishing 42%, industry mining and forestry 29%, services and carrying 29%
spending of those who work: food 76%, salt 5.3%, cloth 10.5%, tools 2.4%, services 6.2%
spending of owners: food 37%, salt 4.7%, cloth 25.9%, tools 6.1%, services 26.0%
coin a head held by: those who work 47.0, owners 22.1, markets 21.6, markets' debts -15.1, workshops 38.6, traders 60.2, town chests 0.0, lords and realm 5.9, abroad 51.9; all 232.2
coin a head spent by households a day: those who work 9.439, owners 3.538
made in a year at usual prices, x the first year: 1.12; coin struck so far, a head: 38.4
coin Gini: everyone 0.79, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    99     0     0      22260
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    93     0     0          -
    water mill: 93% of them
fishery              22     0     0     0       1779
salt pan              8     0     0     0        866
    iron evaporation pans, from 1580: 0% of them
sheep pasture        16     0     0     0        532
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        982
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        336
woodcutter           27     0     0     0       1243
from over the sea: grain              31.9 a day, listed at most 240.0 a day
from over the sea: salt                4.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                2.5 a day, listed at most 90.0 a day
from over the sea: cloth              53.5 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 7775 people, food 95.9%, other needs 67.4%
each world, people (food met): 7503 (95.2%), 8280 (95.9%), 6857 (96.7%), 8460 (96.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.6       1.4       0.0       2.8       0.0       0.0       0.0
people                            7775.1    2189.8    4148.4     403.4    3709.3    1472.2    1436.9
people, x day 0                     2.06      2.07      1.53      0.81      1.98      1.09         -
food met %                          95.9      97.5      94.0      98.0      93.5      98.1      99.4
other needs met %                   67.4      70.1      59.8      72.0      57.0      75.9      88.4
missed for coin, % of meals          4.1       2.5       6.0       2.0       6.5       1.9       0.6
born per 1,000                      33.6      34.2      32.9      34.5      32.7      34.4      34.9
died of hunger                       4.0       2.4       6.0       2.0       6.6       1.9       0.6
died otherwise                      31.4      31.0      30.1      28.8      29.7      31.7      36.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 15.0      11.5      22.3      12.1      33.6       6.5      13.3
food price x                         1.6       1.9       1.5       2.3       1.5       1.4       1.3
other prices x                       1.9       1.7       2.0       1.6       2.1       1.7       2.2
coin a head: who work               65.8      59.2      54.0      60.0      49.1      74.7     118.6
owners                              17.6       9.6      23.9      10.5      23.5      13.0      14.2
markets                             19.1      11.9      27.2      10.6      29.7       8.5       9.9
markets' debts                     -14.3     -13.1     -14.1     -25.9     -11.0     -21.8     -18.7
workshops                           36.4      48.4      25.7      68.6      20.9      60.1      51.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.0       1.1       3.0       1.2      -1.7       1.4
without a roof %                     8.4      17.2       2.1      18.7       2.1       3.6      10.2
without a place at work %            5.6       1.1      10.0       0.2      11.2       0.7       0.1
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 5.9, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 95%, market hall 88%, inn 91%, warehouses 79%, flood banks 95%, harbour works 49%, paving 51%, monastery 49%, cathedral 64%, canal cut 82%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.2%, crafts 89.6%, services 97.4%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 7, smithy 0.59 of 5, bloomery 0.58 of 5, weaver 0.49 of 5, spinner 0.37 of 4, salter 0.33 of 3, owners 0.27 of 15, domestic service 0.17 of 8, grain farm 0.13 of 27
owners in towns under 100: 2.0% of all people, fed 99.7%, takings buy 2.9 days' food, purse 10 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.8%, takings buy 3.1 days' food, purse 13 days'
owners in towns 300 to 1,000: 2.6% of all people, fed 96.6%, takings buy 1.3 days' food, purse 6 days'
owners in towns over 1,000: 5.1% of all people, fed 96.6%, takings buy 1.1 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8546.2      -        0        0      0    1.18
bread               0.0   6179.8      -        0        0      0    0.95
fresh fish          0.0   2164.7      -        0        0      9    2.59
salt              835.8   1026.0     68       31        1      3    1.18
salted fish         0.0    804.1      -        0        0      0    1.75
wool                0.0    245.0      -        0        0      8    2.70
cloth             373.2    283.9     64       30        6      4    2.41
yarn                0.0    230.4      -        0        0     35    1.50
iron ore            0.0     82.8      -        0        0      4    1.99
iron                0.0     41.2      -        0        0     20    1.53
tools              49.8     41.1     74       26        1      3    1.75
furs                0.0     39.0      -        0        0     66    0.30
timber              0.0    166.4      -        0        0      0    1.34
workshop           made/d  hands% per head%  input%  idle%
grain farm         8515.9      60         0       0      0
bakery             6170.8      66        18       0     10
fishery            2165.7       1         0       0      0
salt pan            858.1      53         0       0      4
salter              795.5      51        14      11     23
sheep pasture       241.0      50         0       0      0
weaver              169.8      59        14       7     15
spinner             230.9      50         4      10     33
iron mine            82.2      69         0       0      9
bloomery             40.7      56         0       5     38
smithy               40.1      63         0       1     35
trapper              38.9      87         0       0      5
woodcutter          166.0      91         0       0      0
rock-salt mine      164.7      70         0       0      2
basket met by value, food left out: 66.5%
work: farming and fishing 38%, industry mining and forestry 34%, services and carrying 28%
spending of those who work: food 73%, salt 4.7%, cloth 12.7%, tools 2.5%, services 6.7%
spending of owners: food 40%, salt 3.3%, cloth 26.8%, tools 5.8%, services 24.6%
coin a head held by: those who work 65.8, owners 17.5, markets 19.0, markets' debts -14.1, workshops 36.4, traders 54.5, town chests 0.1, lords and realm 9.3, abroad 52.0; all 240.4
coin a head spent by households a day: those who work 9.834, owners 3.330
made in a year at usual prices, x the first year: 1.99; coin struck so far, a head: 127.4
coin Gini: everyone 0.75, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    92     0      36191
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2486
salt pan             12    83     0     0       1298
    iron evaporation pans, from 1580: 83% of them
sheep pasture        18     0     0     0        553
    clover and winter roots, from 1705: 0% of them
weaver               24    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    57     0     0          -
    treadle spinning wheel, from 1535: 57% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1005
bloomery             44    38     0     0          -
    water-powered bellows, from 1560: 38% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        396
woodcutter           32     0     0     0       1472
rock-salt mine        7     0     0     0        535
from over the sea: grain              28.5 a day, listed at most 240.0 a day
from over the sea: salt                0.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                3.8 a day, listed at most 90.0 a day
from over the sea: cloth             112.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8835 people, food 95.6%, other needs 65.0%
each world, people (food met): 8969 (95.5%), 9644 (95.7%), 7378 (95.7%), 9348 (95.5%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.6       1.4       0.0       2.8       0.0       0.0       0.0
people                            8834.6    2220.7    5076.7     397.4    4649.9    1435.1    1537.2
people, x day 0                     2.34      2.10      1.87      0.80      2.49      1.07         -
food met %                          95.6      97.7      93.5      99.0      93.0      98.8      99.7
other needs met %                   65.0      76.2      53.4      83.3      49.4      85.3      93.1
missed for coin, % of meals          4.4       2.3       6.5       1.0       7.0       1.2       0.3
born per 1,000                      33.5      34.2      32.7      34.6      32.5      34.6      34.9
died of hunger                       4.4       2.2       6.5       1.0       7.1       1.1       0.3
died otherwise                      25.6      25.7      25.6      25.7      25.6      25.6      25.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.8      14.1      29.9      12.7      44.3       7.7      14.6
food price x                         2.0       2.4       1.6       2.8       1.5       1.7       1.5
other prices x                       1.8       1.8       1.7       1.8       1.6       1.7       2.0
coin a head: who work               88.1     114.2      56.2     114.1      42.1     148.4     176.9
owners                              11.0      12.7      10.7      13.2       8.5      17.1      14.2
markets                             14.0      11.3      18.3      10.1      19.1       8.1       8.8
markets' debts                     -19.9     -22.8     -16.7     -33.5     -12.2     -36.5     -30.6
workshops                           34.2      49.3      22.1      73.2      17.4      64.8      55.8
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.2       0.4      -4.0       0.7      -3.5       1.3
without a roof %                    11.9      20.7       5.0      15.4       4.6       6.6      17.7
without a place at work %            9.8       1.4      16.5       0.1      17.9       0.5       0.0
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 90%, inn 93%, warehouses 84%, flood banks 96%, harbour works 54%, paving 58%, monastery 55%, cathedral 71%, canal cut 88%, station 0%, quarantine of ships and houses 97%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.3%, crafts 90.0%, services 98.2%, owners 96.7%
meals missed, points of all meals, of each one's share of people: bakery 0.79 of 9, weaver 0.68 of 6, smithy 0.63 of 6, owners 0.51 of 15, spinner 0.48 of 5, bloomery 0.34 of 4, salter 0.31 of 4, coke furnace 0.15 of 2, domestic service 0.09 of 6
owners in towns under 100: 1.7% of all people, fed 99.7%, takings buy 3.0 days' food, purse 10 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.9%, takings buy 3.8 days' food, purse 16 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 96.7%, takings buy 1.9 days' food, purse 9 days'
owners in towns over 1,000: 7.0% of all people, fed 93.5%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10343.7      -        0        0      0    1.30
bread               0.0   6700.9      -        0        0      0    1.03
fresh fish          0.0   2148.9      -        0        0      8    3.32
salt              949.7   1115.6     65       34        1      2    1.38
salted fish         0.0    853.2      -        0        0      0    2.16
wool                0.0    358.9      -        0        0      1    2.10
cloth             424.0    330.0     62       38        0      1    2.12
yarn                0.0    324.0      -        0        0     32    1.41
iron ore            0.0     89.5      -        0        0      4    2.19
iron                0.0     44.6      -        0        0     20    1.46
tools              56.5     44.5     67       33        0      2    1.76
coal                0.0     31.8      -        0        0     38    0.74
furs                0.0     29.1      -        0        0     69    0.28
timber              0.0    132.6      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm        10301.1      50         0       0      0
bakery             6701.3      59        22       0     13
fishery            2148.7       3         0       0      0
salt pan            920.3      51         0       0      4
salter              841.5      48        15       8     27
sheep pasture       356.2      47         0       0      0
weaver              245.8      58        13       1     19
spinner             321.8      55         4       2     36
iron mine            88.8      73         0       0      2
bloomery             12.0      34         0       4     62
smithy               43.7      66         0       1     32
coal pit             30.8      75         0       0     24
coke furnace         31.0      59         4       3     34
trapper              29.0      85         0       0      6
woodcutter          132.1      91         0       0      0
rock-salt mine      188.9      58         0       0      1
basket met by value, food left out: 64.1%
work: farming and fishing 36%, industry mining and forestry 40%, services and carrying 24%
spending of those who work: food 73%, salt 5.8%, cloth 11.9%, tools 2.7%, services 6.5%
spending of owners: food 46%, salt 3.8%, cloth 24.0%, tools 5.8%, services 19.9%
coin a head held by: those who work 89.2, owners 10.8, markets 13.6, markets' debts -19.9, workshops 34.1, traders 46.6, town chests 0.1, lords and realm 12.6, abroad 44.8; all 232.0
coin a head spent by households a day: those who work 9.810, owners 2.708
made in a year at usual prices, x the first year: 2.25; coin struck so far, a head: 136.5
coin Gini: everyone 0.73, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    93    69      36685
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 69% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2486
salt pan             12    91     0     0       1298
    iron evaporation pans, from 1580: 91% of them
sheep pasture        18    81     0     0        553
    clover and winter roots, from 1705: 81% of them
weaver               28    76    40     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 40% of them
    power looms, from 1805: 0% of them
spinner              43    58     0     0          -
    treadle spinning wheel, from 1535: 58% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1006
bloomery             46    39     2     0          -
    water-powered bellows, from 1560: 39% of them
    coke blast, from 1740: 2% of them
coal pit             12     0     0     0       1618
trapper              32     0     0     0        396
woodcutter           32     0     0     0       1472
rock-salt mine        8     0     0     0        571
from over the sea: grain              33.5 a day, listed at most 240.0 a day
from over the sea: salt                2.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.7 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              82.0 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 10041 people, food 95.4%, other needs 63.3%
each world, people (food met): 10487 (95.0%), 11078 (95.4%), 8250 (96.0%), 10349 (95.4%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.6       1.4       0.0       2.8       0.0       0.0       0.0
people                           10040.9    2460.9    5745.6     410.9    5282.6    1605.9    1834.4
people, x day 0                     2.66      2.33      2.11      0.82      2.82      1.19         -
food met %                          95.4      97.5      93.3      98.6      92.8      98.6      99.6
other needs met %                   63.3      75.3      50.4      80.9      46.6      84.6      92.9
missed for coin, % of meals          4.6       2.5       6.7       1.4       7.2       1.4       0.4
born per 1,000                      33.4      34.1      32.7      34.5      32.5      34.5      34.8
died of hunger                       4.5       2.5       6.7       1.2       7.2       1.4       0.4
died otherwise                      26.5      25.5      26.5      25.5      26.4      26.1      28.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 20.5      14.3      34.0      12.2      48.6       8.9      15.7
food price x                         2.0       2.5       1.7       2.9       1.5       1.7       1.5
other prices x                       1.7       1.6       1.7       1.7       1.6       1.6       1.8
coin a head: who work               89.7     114.3      54.9     119.2      42.5     148.7     182.8
owners                              10.8      10.2      11.4      13.9       9.5      15.0      13.9
markets                             13.0      11.0      16.8      11.8      17.5       7.8       8.0
markets' debts                     -21.0     -21.4     -17.2     -38.1     -12.6     -36.9     -35.3
workshops                           31.8      45.5      20.0      68.6      15.9      58.9      52.0
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.3       1.7      -7.7       1.8      -2.0      -0.9
without a roof %                    10.2      20.4       5.1      19.7       5.0       5.2       9.2
without a place at work %           10.1       1.9      16.5       0.2      18.0       1.1       0.1
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 2.0, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 94%, inn 96%, warehouses 87%, flood banks 97%, harbour works 56%, paving 58%, monastery 56%, cathedral 78%, canal cut 92%, station 0%, quarantine of ships and houses 97%, general inoculation 98%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.3%, services 98.0%, owners 96.0%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 9, smithy 0.69 of 7, weaver 0.64 of 6, owners 0.62 of 15, spinner 0.51 of 5, salter 0.39 of 4, bloomery 0.32 of 4, coke furnace 0.15 of 2, domestic service 0.09 of 6
owners in towns under 100: 1.1% of all people, fed 99.6%, takings buy 3.3 days' food, purse 12 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.8%, takings buy 4.5 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 97.3%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 6.7% of all people, fed 91.7%, takings buy 0.5 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12406.8      -        0        0      0    1.17
bread               0.0   7822.9      -        0        0      0    0.93
fresh fish          0.0   2121.6      -        0        0      8    3.62
salt             1079.4   1217.1     63       37        1      1    1.21
salted fish         0.0    854.9      -        0        0      0    2.25
wool                0.0    362.4      -        0        0      1    1.99
cloth             481.9    373.5     61       39        0      1    1.74
yarn                0.0    384.4      -        0        0     29    1.26
iron ore            0.0    101.5      -        0        0      5    2.29
iron                0.0     50.4      -        0        0     15    1.48
tools              64.3     50.0     65       35        0      1    1.62
coal                0.0     40.6      -        0        0     25    0.80
furs                0.0     33.5      -        0        0     76    0.30
timber              0.0    128.4      -        0        0      0    1.53
workshop           made/d  hands% per head%  input%  idle%
grain farm        12397.1      46         0       0      0
bakery             7825.7      53        28       0     13
fishery            2116.3       3         0       0      0
salt pan           1002.5      41         0       0      3
salter              836.3      44        15       8     31
sheep pasture       357.8      47         0       0      1
weaver              255.2      57        12       0     25
spinner             379.2      51         5       2     40
iron mine           100.7      70         0       0      1
bloomery              9.7      25         0       5     69
smithy               48.8      65         0       0     33
coal pit             39.5      76         0       0     23
coke furnace         39.3      56         4       4     35
trapper              33.4      89         0       0      2
woodcutter          127.7      91         0       0      0
rock-salt mine      182.9      55         0       0      0
basket met by value, food left out: 62.5%
work: farming and fishing 34%, industry mining and forestry 42%, services and carrying 24%
spending of those who work: food 74%, salt 5.8%, cloth 11.2%, tools 2.7%, services 6.4%
spending of owners: food 48%, salt 3.7%, cloth 22.6%, tools 5.8%, services 19.9%
coin a head held by: those who work 91.2, owners 10.5, markets 12.7, markets' debts -21.1, workshops 31.7, traders 50.8, town chests 0.1, lords and realm 11.6, abroad 45.8; all 233.2
coin a head spent by households a day: those who work 9.011, owners 2.478
made in a year at usual prices, x the first year: 2.55; coin struck so far, a head: 148.4
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    94    84      40216
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 81% of them
    seed drills, from 1780: 76% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2486
salt pan             12    91     0     0       1298
    iron evaporation pans, from 1580: 91% of them
sheep pasture        18    85     0     0        553
    clover and winter roots, from 1705: 85% of them
weaver               31    77    57     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 0% of them
spinner              45    62    28     0          -
    treadle spinning wheel, from 1535: 62% of them
    spinning jenny and water frame, from 1770: 29% of them
iron mine            18     0     0     0       1006
bloomery             47    40     3     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1818
trapper              32     0     0     0        403
woodcutter           32     0     0     0       1472
rock-salt mine        8     0     0     0        594
from over the sea: grain               9.6 a day, listed at most 240.0 a day
from over the sea: salt               27.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth             113.2 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12839 people, food 95.2%, other needs 62.2%
each world, people (food met): 13327 (94.7%), 14508 (95.6%), 10320 (95.3%), 13204 (95.2%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           1.2       2.8       0.0       6.9       0.0       2.1       0.0
people                           12839.5    2863.8    7406.7     416.2    6754.3    2117.2    2569.0
people, x day 0                     3.40      2.71      2.72      0.85      3.61      1.55         -
food met %                          95.2      97.4      93.1      98.8      92.5      98.2      99.1
other needs met %                   62.2      80.6      45.2      89.7      40.8      85.9      92.0
missed for coin, % of meals          4.8       2.6       6.9       1.2       7.5       1.8       0.9
born per 1,000                      33.4      34.1      32.7      34.6      32.5      34.4      34.7
died of hunger                       4.6       2.6       6.7       1.1       7.2       1.7       0.9
died otherwise                      23.3      23.5      22.9      23.3      22.9      23.7      24.1
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.6      15.9      36.8      12.8      51.5      10.9      18.0
food price x                         2.2       2.9       1.7       3.5       1.5       1.8       1.7
other prices x                       1.6       1.6       1.5       1.7       1.5       1.5       1.6
coin a head: who work               97.4     142.2      51.2     163.2      37.8     174.7     184.0
owners                              10.3      13.2       6.6      17.7       4.8      16.8      18.0
markets                              6.4      11.2       4.7      11.3       4.8       7.1       5.8
markets' debts                     -29.0     -29.6     -20.2     -54.0     -15.7     -44.1     -54.5
workshops                           27.2      42.1      16.4      72.8      13.4      49.9      42.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -2.6       1.3      -0.6       1.1       1.5      -1.5
without a roof %                     9.9      12.3      10.5      10.3      11.0       6.0       5.9
without a place at work %           11.0       2.0      18.0       0.1      19.7       1.6       0.5
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.8, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 97%, warehouses 94%, flood banks 99%, harbour works 66%, paving 63%, monastery 57%, cathedral 89%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.6%, services 98.0%, owners 95.3%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 9, smithy 0.70 of 7, owners 0.69 of 15, weaver 0.62 of 6, spinner 0.50 of 5, salter 0.47 of 5, bloomery 0.34 of 4, coke furnace 0.19 of 2, domestic service 0.09 of 6
owners in towns under 100: 0.6% of all people, fed 99.4%, takings buy 3.3 days' food, purse 12 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.8%, takings buy 3.9 days' food, purse 20 days'
owners in towns 300 to 1,000: 2.5% of all people, fed 97.7%, takings buy 1.7 days' food, purse 7 days'
owners in towns over 1,000: 6.7% of all people, fed 90.8%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16253.3      -        0        0      0    1.23
bread               0.0   9999.2      -        0        0      0    0.97
fresh fish          0.0   2156.0      -        0        0      6    4.35
salt             1380.1   1503.4     62       37        0      1    1.11
salted fish         0.0    984.6      -        0        0      0    2.35
wool                0.0    381.9      -        0        0      1    2.05
cloth             616.2    494.6     60       40        0      0    1.40
yarn                0.0    419.2      -        0        0     18    1.39
iron ore            0.0    133.0      -        0        0      4    2.07
iron                0.0     66.1      -        0        0     14    1.38
tools              82.2     65.3     64       35        0      1    1.48
coal                0.0     62.1      -        0        0     18    0.89
furs                0.0     45.3      -        0        0     73    0.32
timber              0.0    175.3      -        0        0      0    1.50
workshop           made/d  hands% per head%  input%  idle%
grain farm        16226.4      29         0       0      0
bakery             9998.0      47        32       0     14
fishery            2152.8       3         0       0      0
salt pan           1209.8      23         0       0      1
salter              949.2      38        12       6     42
sheep pasture       376.9      33         0       0      2
weaver              266.3      54         6       0     36
spinner             412.0      52         3       2     40
iron mine           131.9      62         0       0      3
bloomery              4.8      19         0       3     78
smithy               63.7      63         0       1     33
coal pit             60.5      83         0       0     15
coke furnace         60.1      57         3       2     37
trapper              45.2      89         0       0      0
woodcutter          174.8      90         0       0      0
rock-salt mine      203.7      67         0       0      1
basket met by value, food left out: 61.4%
work: farming and fishing 33%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 74%, salt 5.9%, cloth 10.3%, tools 2.6%, services 6.9%
spending of owners: food 52%, salt 3.5%, cloth 20.1%, tools 5.3%, services 19.3%
coin a head held by: those who work 97.4, owners 10.2, markets 6.4, markets' debts -28.7, workshops 27.0, traders 64.8, town chests 0.1, lords and realm 13.6, abroad 40.6; all 231.3
coin a head spent by households a day: those who work 8.720, owners 2.237
made in a year at usual prices, x the first year: 3.24; coin struck so far, a head: 169.4
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           91   100    97    91      45654
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 90% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2477
salt pan             12    96     0     0       1298
    iron evaporation pans, from 1580: 96% of them
sheep pasture        18    92     0     0        535
    clover and winter roots, from 1705: 92% of them
weaver               36    78    57    42          -
    fulling stock, from 1480: 71% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 48% of them
spinner              45    72    43     0          -
    treadle spinning wheel, from 1535: 69% of them
    spinning jenny and water frame, from 1770: 46% of them
iron mine            18     0     0     0        977
bloomery             47    40     4     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 4% of them
coal pit             13     0     0     0       2016
trapper              32     0     0     0        400
woodcutter           32     0     0     0       1463
rock-salt mine        9     0     0     0        667
from over the sea: grain              19.1 a day, listed at most 240.0 a day
from over the sea: salt               85.1 a day, listed at most 250.0 a day
from over the sea: salted fish         5.9 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth             220.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 14660 people, food 95.0%, other needs 58.9%
each world, people (food met): 15123 (94.7%), 16841 (95.4%), 11709 (94.8%), 14967 (95.1%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           1.7       3.8       0.0       9.5       0.0       2.1       0.0
people                           14660.0    3105.5    8756.4     445.3    8019.5    2371.3    2798.1
people, x day 0                     3.88      2.94      3.22      0.91      4.28      1.74         -
food met %                          95.0      97.6      92.8      98.7      92.2      98.3      99.1
other needs met %                   58.9      80.5      40.6      88.8      36.2      85.4      92.7
missed for coin, % of meals          5.0       2.4       7.2       1.3       7.8       1.7       0.9
born per 1,000                      33.3      34.2      32.6      34.7      32.4      34.4      34.7
died of hunger                       4.8       2.4       7.0       1.1       7.5       1.7       0.8
died otherwise                      21.4      21.7      21.3      22.8      21.3      21.7      21.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.9      16.6      38.6      12.9      53.0      12.8      19.7
food price x                         2.3       2.9       1.7       3.3       1.6       1.9       1.8
other prices x                       1.6       1.6       1.5       1.8       1.5       1.5       1.6
coin a head: who work               97.7     146.1      48.9     156.8      35.7     178.8     198.9
owners                              10.7      15.3       5.8      17.2       4.2      16.8      21.0
markets                              6.0       9.1       5.3       9.5       5.4       6.0       4.8
markets' debts                     -32.1     -37.5     -19.6     -59.1     -15.6     -47.9     -65.1
workshops                           24.9      39.9      15.3      68.5      12.8      44.3      39.0
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.0       2.3      -9.2       2.5      -0.2      -4.1
without a roof %                     9.0       9.8      10.3       6.1      11.3       4.5       3.6
without a place at work %           10.4       1.9      16.6       0.2      18.0       1.6       0.5
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.4, otherwise 21.0
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 99%, harbour works 73%, paving 69%, monastery 63%, cathedral 93%, canal cut 97%, station 99%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 84%
food met by living: land 99.6%, crafts 90.8%, services 98.0%, owners 94.6%
meals missed, points of all meals, of each one's share of people: smithy 0.86 of 8, owners 0.80 of 15, bakery 0.68 of 9, weaver 0.52 of 5, bloomery 0.52 of 6, salter 0.49 of 5, spinner 0.46 of 5, coke furnace 0.22 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.4% of all people, fed 99.4%, takings buy 4.2 days' food, purse 15 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.8%, takings buy 5.3 days' food, purse 32 days'
owners in towns 300 to 1,000: 2.6% of all people, fed 98.1%, takings buy 2.5 days' food, purse 11 days'
owners in towns over 1,000: 7.4% of all people, fed 90.0%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19379.8      -        0        0      0    1.11
bread               0.0  11588.2      -        0        0      0    0.86
fresh fish          0.0   2142.0      -        0        0      6    4.55
salt             1575.8   1563.9     59       41        0      1    1.19
salted fish         0.0    974.2      -        0        0      0    2.51
wool                0.0    382.9      -        0        0      2    2.29
cloth             703.6    536.1     57       43        0      0    1.50
yarn                0.0    434.8      -        0        0     17    1.53
iron ore            0.0    149.6      -        0        0      4    1.85
iron                0.0     73.7      -        0        0     13    1.22
tools              93.8     72.2     62       38        0      0    1.30
coal                0.0     72.2      -        0        0     16    0.80
furs                0.0     45.6      -        0        0     72    0.32
timber              0.0    186.7      -        0        0      0    1.54
workshop           made/d  hands% per head%  input%  idle%
grain farm        19356.1      24         0       0      0
bakery            11602.7      41        38       0     14
fishery            2138.1       3         0       0      0
salt pan           1197.2      18         0       0      1
salter              924.7      33        14       6     46
sheep pasture       376.2      32         0       0      1
weaver              269.4      46         7       0     43
spinner             423.4      48         5       5     40
iron mine           147.9      59         0       0      2
bloomery              3.2      13         0       3     84
smithy               70.6      64         0       0     34
coal pit             70.3      83         0       0     14
coke furnace         68.8      55         4       3     37
trapper              45.3      87         0       0      0
woodcutter          186.1      87         0       0      0
rock-salt mine      217.5      52         0       0      1
basket met by value, food left out: 58.2%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 22%
spending of those who work: food 73%, salt 6.7%, cloth 11.1%, tools 2.3%, services 6.4%
spending of owners: food 51%, salt 4.0%, cloth 21.7%, tools 4.9%, services 18.3%
coin a head held by: those who work 97.6, owners 10.7, markets 6.0, markets' debts -31.9, workshops 24.7, traders 68.0, town chests 0.0, lords and realm 12.8, abroad 42.6; all 230.6
coin a head spent by households a day: those who work 8.040, owners 2.068
made in a year at usual prices, x the first year: 3.65; coin struck so far, a head: 178.9
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           93   100    97    92      46880
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 93% of them
    reapers, from 1855: 75% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2477
salt pan             12    96     0     0       1298
    iron evaporation pans, from 1580: 96% of them
sheep pasture        18    94     0     0        524
    clover and winter roots, from 1705: 94% of them
weaver               37    81    63    50          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 62% of them
    power looms, from 1805: 56% of them
spinner              45    75    47     0          -
    treadle spinning wheel, from 1535: 72% of them
    spinning jenny and water frame, from 1770: 50% of them
iron mine            18     0     0     0        945
bloomery             47    40     4     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 4% of them
coal pit             13     0     0     0       2016
trapper              32     0     0     0        399
woodcutter           32     0     0     0       1458
rock-salt mine        9     0     0     0        667
from over the sea: grain              12.9 a day, listed at most 240.0 a day
from over the sea: salt              141.3 a day, listed at most 250.0 a day
from over the sea: salted fish         8.6 a day, listed at most 120.0 a day
from over the sea: wool                2.5 a day, listed at most 90.0 a day
from over the sea: cloth             256.6 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/bonds/b_strict.toml

=== 1450 (4 worlds, last 10 years): 4583 people, food 96.3%, other needs 59.2%
each world, people (food met): 4837 (96.6%), 4393 (95.5%), 4358 (96.0%), 4744 (97.1%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               30.2      18.0       9.0       7.0       5.0      12.5       3.2
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                            4583.0    1422.3    3016.4     405.5    2485.1    1200.7     144.3
people, x day 0                     1.22      1.35      1.11      0.81      1.32      0.90         -
food met %                          96.3      98.4      95.1      97.3      94.6      98.2      99.5
other needs met %                   59.2      43.3      65.7      37.7      65.1      56.5      80.8
missed for coin, % of meals          3.7       1.6       4.9       2.7       5.4       1.8       0.5
born per 1,000                      33.7      34.4      33.3      34.2      33.1      34.5      34.4
died of hunger                       3.6       1.6       4.8       2.6       5.4       1.7       0.5
died otherwise                      25.7      25.7      25.8      25.4      25.8      25.6      25.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 17.0      19.4      13.6      19.6      19.5      11.6      15.4
food price x                         1.4       1.4       1.5       1.9       1.6       1.1       1.1
other prices x                       1.7       1.5       1.9       1.6       2.1       1.6       1.9
coin a head: who work               45.6      13.3      56.7      16.7      60.8      26.0     120.7
owners                              22.8       6.4      29.6       9.5      31.9      11.0      42.0
markets                             22.0       9.6      28.7      11.4      34.2       4.5       9.8
markets' debts                     -15.5     -19.8     -13.2     -29.6      -9.8     -23.8     -19.2
workshops                           39.1      47.9      34.1      59.4      29.2      53.7      60.2
town chests                          0.0       0.0       0.0       0.0       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -0.8      -1.7      -2.9      -0.5      -4.5      38.0
without a roof %                    22.2      62.0       2.6      60.3       1.1      32.4      27.7
without a place at work %            3.2       0.0       4.8       0.2       5.8       0.1       0.1
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 0.3, otherwise 25.5
people living where it stands: wells 89%, chapel 88%, quay 75%, market hall 66%, inn 68%, warehouses 66%, flood banks 72%, harbour works 47%, paving 47%, monastery 47%, cathedral 61%, canal cut 0%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.0%, crafts 88.8%, services 97.4%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, weaver 0.46 of 4, spinner 0.43 of 4, smithy 0.38 of 4, salter 0.32 of 3, bloomery 0.31 of 3, grain farm 0.23 of 31, domestic service 0.21 of 8, owners 0.12 of 15
owners in towns under 100: 4.0% of all people, fed 99.7%, takings buy 3.4 days' food, purse 13 days'
owners in towns 100 to 300: 3.9% of all people, fed 99.7%, takings buy 3.0 days' food, purse 12 days'
owners in towns 300 to 1,000: 7.1% of all people, fed 98.7%, takings buy 1.7 days' food, purse 14 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4741.6      -        0        0      0    1.07
bread               0.0   4056.5      -        0        0      0    0.80
fresh fish          0.0   1379.1      -        0        0     15    2.05
salt              492.6    465.3     57       39        5      9    1.92
salted fish         0.0    458.1      -        0        0      1    1.69
wool                0.0    175.9      -        0        0      4    1.47
cloth             220.0    172.8     64       30        6      8    2.11
yarn                0.0    164.2      -        0        0     34    0.81
iron ore            0.0     43.6      -        0        0     14    1.41
iron                0.0     21.8      -        0        0     49    0.91
tools              29.3     21.8     67       22       11     20    2.13
furs                0.0     42.3      -        0        0     25    0.27
timber              0.0    106.6      -        0        0      0    0.86
workshop           made/d  hands% per head%  input%  idle%
grain farm         4679.7      54         0       0      0
bakery             4068.5      70        23       0      5
fishery            1378.7       2         0       0      0
salt pan            458.0      23         0       0      1
salter              450.8      48         9      22     20
sheep pasture       170.3      83         0       0      0
weaver              122.8      50        39       5      6
spinner             165.4      52         7       4     37
iron mine            43.0      75         0       0     19
bloomery             21.4      45         0       8     46
smithy               21.5      49         0       6     43
trapper              42.1      67         0       0     26
woodcutter          106.3      93         0       0      0
basket met by value, food left out: 62.0%
work: farming and fishing 42%, industry mining and forestry 28%, services and carrying 30%
spending of those who work: food 74%, salt 5.9%, cloth 10.6%, tools 2.6%, services 6.7%
spending of owners: food 36%, salt 5.2%, cloth 26.3%, tools 6.6%, services 25.9%
coin a head held by: those who work 45.8, owners 22.7, markets 21.8, markets' debts -15.3, workshops 39.1, traders 61.6, town chests 0.0, lords and realm 6.2, abroad 50.0; all 231.9
coin a head spent by households a day: those who work 8.409, owners 3.216
made in a year at usual prices, x the first year: 1.18; coin struck so far, a head: 45.0
coin Gini: everyone 0.79, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    98     0     0      22553
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    90     0     0          -
    water mill: 90% of them
fishery              21     0     0     0       1597
salt pan              7     0     0     0        720
    iron evaporation pans, from 1580: 0% of them
sheep pasture        16     0     0     0        525
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              30     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        972
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        335
woodcutter           27     0     0     0       1239
from over the sea: grain              59.8 a day, listed at most 240.0 a day
from over the sea: salt                7.3 a day, listed at most 250.0 a day
from over the sea: salted fish         3.7 a day, listed at most 120.0 a day
from over the sea: wool                5.4 a day, listed at most 90.0 a day
from over the sea: cloth              50.6 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 8198 people, food 95.9%, other needs 66.9%
each world, people (food met): 8029 (95.4%), 9469 (95.7%), 6479 (96.3%), 8815 (96.3%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                            8198.0    2510.4    4296.0     513.6    3813.3    1661.0    1391.5
people, x day 0                     2.17      2.38      1.58      1.04      2.04      1.23         -
food met %                          95.9      97.2      94.1      96.5      93.6      97.9      99.5
other needs met %                   66.9      69.7      59.7      66.4      56.1      76.9      89.9
missed for coin, % of meals          4.1       2.8       5.9       3.5       6.4       2.1       0.5
born per 1,000                      33.6      34.0      32.9      34.1      32.7      34.3      34.8
died of hunger                       4.0       2.7       5.9       3.3       6.5       1.9       0.4
died otherwise                      32.4      29.8      31.5      28.9      30.9      31.7      40.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 15.9      12.6      23.5      11.9      35.7       7.0      13.2
food price x                         1.8       2.1       1.7       2.4       1.6       1.5       1.4
other prices x                       1.9       1.6       1.9       1.4       1.8       1.7       2.2
coin a head: who work               73.0      65.3      62.5      54.4      53.9      86.2     134.0
owners                              14.3      10.9      18.1      10.1      16.3      13.9      14.5
markets                             18.2      13.9      23.5      17.5      25.1       9.7      12.3
markets' debts                     -13.8     -10.5     -16.4     -21.1     -12.8     -21.5     -15.5
workshops                           35.4      43.6      26.5      55.9      21.4      55.3      51.5
town chests                          0.1       0.1       0.1       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.5       1.8      -3.7       1.6      -2.0       2.7
without a roof %                     9.5      14.0       3.0      20.2       2.9       3.7      16.7
without a place at work %            6.0       1.4      10.6       0.6      11.8       0.7       0.0
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 6.9, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 87%, inn 89%, warehouses 79%, flood banks 96%, harbour works 46%, paving 48%, monastery 48%, cathedral 68%, canal cut 81%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.1%, crafts 89.9%, services 97.7%, owners 97.8%
meals missed, points of all meals, of each one's share of people: bakery 0.71 of 7, smithy 0.57 of 5, bloomery 0.57 of 5, weaver 0.48 of 5, spinner 0.39 of 4, owners 0.35 of 15, salter 0.33 of 4, domestic service 0.15 of 7, grain farm 0.11 of 27
owners in towns under 100: 1.8% of all people, fed 99.6%, takings buy 2.8 days' food, purse 10 days'
owners in towns 100 to 300: 5.8% of all people, fed 99.9%, takings buy 3.2 days' food, purse 13 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 95.8%, takings buy 1.4 days' food, purse 6 days'
owners in towns over 1,000: 5.8% of all people, fed 95.4%, takings buy 0.7 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9099.3      -        0        0      0    1.26
bread               0.0   6311.5      -        0        0      0    1.00
fresh fish          0.0   2128.0      -        0        0     11    2.87
salt              881.3   1065.3     68       31        1      1    1.05
salted fish         0.0    816.8      -        0        0      1    1.92
wool                0.0    287.4      -        0        0     10    3.00
cloth             393.5    297.7     62       34        4      5    2.62
yarn                0.0    268.5      -        0        0     35    1.71
iron ore            0.0     86.2      -        0        0      3    1.43
iron                0.0     42.9      -        0        0     20    1.23
tools              52.5     42.9     73       27        1      2    1.53
furs                0.0     37.1      -        0        0     59    0.29
timber              0.0    175.8      -        0        0      0    1.24
workshop           made/d  hands% per head%  input%  idle%
grain farm         9049.0      56         0       0      0
bakery             6296.4      60        23       0     11
fishery            2127.1       3         0       0      0
salt pan            872.2      51         0       0      4
salter              805.4      47        17      12     23
sheep pasture       285.4      48         0       0      1
weaver              198.7      54        17       7     14
spinner             268.8      46         5      11     34
iron mine            85.7      70         0       0     13
bloomery             42.2      54         0       2     41
smithy               41.8      64         0       0     34
trapper              36.9      85         0       0      9
woodcutter          175.3      92         0       0      0
rock-salt mine      183.8      63         0       0      3
basket met by value, food left out: 65.6%
work: farming and fishing 38%, industry mining and forestry 36%, services and carrying 27%
spending of those who work: food 74%, salt 4.5%, cloth 12.9%, tools 2.0%, services 6.9%
spending of owners: food 42%, salt 3.2%, cloth 26.8%, tools 4.6%, services 23.6%
coin a head held by: those who work 73.5, owners 14.0, markets 17.8, markets' debts -13.4, workshops 35.4, traders 52.8, town chests 0.1, lords and realm 10.7, abroad 49.7; all 240.6
coin a head spent by households a day: those who work 10.336, owners 3.259
made in a year at usual prices, x the first year: 2.09; coin struck so far, a head: 133.6
coin Gini: everyone 0.74, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    91     0      36114
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2470
salt pan             13    81     0     0       1289
    iron evaporation pans, from 1580: 81% of them
sheep pasture        18     0     0     0        572
    clover and winter roots, from 1705: 0% of them
weaver               24    82     0     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              43    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1041
bloomery             45    39     0     0          -
    water-powered bellows, from 1560: 39% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        407
woodcutter           33     0     0     0       1513
rock-salt mine        8     0     0     0        694
from over the sea: grain              47.0 a day, listed at most 240.0 a day
from over the sea: salt                7.9 a day, listed at most 250.0 a day
from over the sea: salted fish         1.6 a day, listed at most 120.0 a day
from over the sea: wool                1.6 a day, listed at most 90.0 a day
from over the sea: cloth              97.7 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 9019 people, food 95.9%, other needs 65.6%
each world, people (food met): 9131 (95.1%), 10700 (95.6%), 6848 (96.8%), 9396 (95.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                            9018.5    2547.1    4937.5     528.0    4438.0    1728.7    1534.0
people, x day 0                     2.39      2.41      1.81      1.07      2.38      1.28         -
food met %                          95.9      97.6      94.1      97.0      93.5      98.2      99.5
other needs met %                   65.6      73.8      56.1      68.9      52.1      80.4      91.8
missed for coin, % of meals          4.1       2.4       5.9       3.0       6.5       1.8       0.5
born per 1,000                      33.6      34.3      32.9      34.2      32.7      34.4      34.9
died of hunger                       4.1       2.3       6.0       2.8       6.5       1.7       0.5
died otherwise                      25.6      25.7      25.6      25.7      25.6      25.6      25.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.5      14.8      30.2      12.6      44.5      10.0      15.5
food price x                         1.8       2.2       1.6       2.3       1.5       1.5       1.3
other prices x                       1.4       1.3       1.4       1.2       1.3       1.2       1.5
coin a head: who work               83.9      84.0      64.2      60.3      55.5     102.2     173.8
owners                              11.8       9.1      15.8      10.9      14.2      12.9      11.3
markets                             14.2      11.9      17.2      15.8      18.3       8.4      11.6
markets' debts                     -18.6     -15.4     -22.8     -22.0     -18.0     -29.8     -20.1
workshops                           33.5      44.7      23.6      55.6      18.8      54.1      50.9
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.3       2.2      -4.5       3.0      -4.9      -0.8
without a roof %                    11.6      17.3       5.1      15.8       5.4       3.4      17.9
without a place at work %            7.6       1.6      12.9       0.5      14.3       0.8       0.1
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 89%, inn 91%, warehouses 83%, flood banks 96%, harbour works 51%, paving 54%, monastery 53%, cathedral 71%, canal cut 87%, station 0%, quarantine of ships and houses 96%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.2%, crafts 90.7%, services 98.2%, owners 96.3%
meals missed, points of all meals, of each one's share of people: bakery 0.67 of 8, owners 0.58 of 15, smithy 0.55 of 6, weaver 0.48 of 5, spinner 0.45 of 5, bloomery 0.41 of 4, salter 0.33 of 4, coke furnace 0.17 of 2, domestic service 0.09 of 6
owners in towns under 100: 1.1% of all people, fed 99.4%, takings buy 2.2 days' food, purse 8 days'
owners in towns 100 to 300: 5.8% of all people, fed 99.8%, takings buy 3.5 days' food, purse 15 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 96.7%, takings buy 4.8 days' food, purse 40 days'
owners in towns over 1,000: 6.4% of all people, fed 91.9%, takings buy 0.5 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10790.2      -        0        0      0    1.10
bread               0.0   7127.1      -        0        0      0    0.86
fresh fish          0.0   2090.8      -        0        0     10    3.17
salt              969.4   1120.7     65       34        0      1    1.03
salted fish         0.0    805.4      -        0        0      2    1.93
wool                0.0    362.8      -        0        0      1    1.86
cloth             432.9    346.5     63       37        1      1    1.67
yarn                0.0    311.9      -        0        0     27    1.23
iron ore            0.0     95.6      -        0        0      1    1.27
iron                0.0     47.6      -        0        0     16    0.94
tools              57.7     47.3     69       31        0      2    1.22
coal                0.0     36.8      -        0        0     31    0.71
furs                0.0     35.3      -        0        0     63    0.29
timber              0.0    143.1      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm        10747.8      49         0       0      0
bakery             7108.3      54        29       0     11
fishery            2090.5       2         0       0      0
salt pan            921.9      45         0       0      3
salter              787.4      44        17      10     27
sheep pasture       359.9      46         0       0      3
weaver              242.1      59        13       0     19
spinner             310.6      56         4       1     34
iron mine            94.6      71         0       0      7
bloomery             10.7      32         0       0     67
smithy               46.4      68         1       0     31
coal pit             35.0      63         0       0     36
coke furnace         35.5      61         4       1     35
trapper              35.2      86         0       0      8
woodcutter          142.5      93         0       0      0
rock-salt mine      176.5      47         0       0      1
basket met by value, food left out: 64.9%
work: farming and fishing 36%, industry mining and forestry 39%, services and carrying 24%
spending of those who work: food 74%, salt 5.6%, cloth 11.1%, tools 1.9%, services 7.2%
spending of owners: food 46%, salt 3.6%, cloth 22.3%, tools 4.3%, services 23.3%
coin a head held by: those who work 85.2, owners 11.5, markets 13.8, markets' debts -18.5, workshops 33.4, traders 52.7, town chests 0.1, lords and realm 10.9, abroad 43.5; all 232.5
coin a head spent by households a day: those who work 8.982, owners 2.537
made in a year at usual prices, x the first year: 2.30; coin struck so far, a head: 138.7
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    93    63      36436
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 63% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2470
salt pan             13    83     0     0       1289
    iron evaporation pans, from 1580: 83% of them
sheep pasture        18    71     0     0        572
    clover and winter roots, from 1705: 71% of them
weaver               27    79    40     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 40% of them
    power looms, from 1805: 0% of them
spinner              44    66     0     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1041
bloomery             46    41     1     0          -
    water-powered bellows, from 1560: 41% of them
    coke blast, from 1740: 1% of them
coal pit             13     0     0     0       2114
trapper              32     0     0     0        415
woodcutter           33     0     0     0       1513
rock-salt mine        9     0     0     0        709
from over the sea: grain              37.5 a day, listed at most 240.0 a day
from over the sea: salt               17.0 a day, listed at most 250.0 a day
from over the sea: salted fish         4.0 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth             101.1 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 10526 people, food 95.5%, other needs 63.8%
each world, people (food met): 10646 (95.4%), 12599 (95.3%), 8204 (95.4%), 10656 (95.9%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                           10526.3    2876.4    5724.1     563.5    5162.3    1973.9    1925.8
people, x day 0                     2.79      2.72      2.10      1.15      2.76      1.45         -
food met %                          95.5      96.9      93.5      96.3      93.0      97.9      99.4
other needs met %                   63.8      68.3      53.9      61.0      49.9      78.1      91.7
missed for coin, % of meals          4.5       3.1       6.5       3.7       7.0       2.1       0.6
born per 1,000                      33.4      34.0      32.7      33.7      32.5      34.3      34.8
died of hunger                       4.5       3.0       6.6       3.4       7.1       1.9       0.5
died otherwise                      25.6      24.8      25.7      24.8      25.6      25.2      26.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.2      16.3      35.9      14.4      50.7      12.0      17.4
food price x                         1.8       2.2       1.6       2.2       1.5       1.6       1.4
other prices x                       1.4       1.3       1.4       1.2       1.4       1.3       1.5
coin a head: who work               87.0      91.1      60.0      69.7      49.0     115.1     183.7
owners                              11.2       8.2      13.4       9.6      11.7      12.7      14.6
markets                             14.1      11.6      17.8      14.4      19.1       8.7      10.9
markets' debts                     -19.7     -15.6     -19.8     -25.6     -14.5     -31.6     -29.6
workshops                           29.8      38.9      20.4      50.6      16.4      47.9      46.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -1.6       1.4      -4.4       1.6      -2.4      -1.0
without a roof %                    11.5      20.9       4.8      24.2       5.0       4.9      13.6
without a place at work %            8.2       2.5      13.7       0.7      15.1       1.3       0.1
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 1.1, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 92%, inn 95%, warehouses 88%, flood banks 97%, harbour works 53%, paving 56%, monastery 54%, cathedral 77%, canal cut 93%, station 0%, quarantine of ships and houses 98%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.2%, crafts 89.9%, services 97.9%, owners 96.8%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 8, smithy 0.65 of 6, weaver 0.54 of 5, owners 0.50 of 15, spinner 0.47 of 5, bloomery 0.44 of 4, salter 0.37 of 4, coke furnace 0.22 of 2, domestic service 0.11 of 6
owners in towns under 100: 0.8% of all people, fed 99.2%, takings buy 2.3 days' food, purse 9 days'
owners in towns 100 to 300: 6.1% of all people, fed 99.8%, takings buy 4.4 days' food, purse 24 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 94.6%, takings buy 1.3 days' food, purse 6 days'
owners in towns over 1,000: 6.3% of all people, fed 93.9%, takings buy 0.7 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13245.6      -        0        0      0    1.04
bread               0.0   8508.5      -        0        0      0    0.80
fresh fish          0.0   2107.8      -        0        0     11    3.32
salt             1131.5   1278.3     63       37        1      2    1.07
salted fish         0.0    877.0      -        0        0      3    2.02
wool                0.0    345.4      -        0        0      2    1.89
cloth             505.2    399.6     62       38        0      1    1.50
yarn                0.0    364.6      -        0        0     20    1.19
iron ore            0.0    111.3      -        0        0      2    1.50
iron                0.0     55.3      -        0        0     11    1.04
tools              67.4     55.0     68       32        0      2    1.25
coal                0.0     46.4      -        0        0     20    0.82
furs                0.0     40.8      -        0        0     54    0.29
timber              0.0    149.5      -        0        0      0    1.18
workshop           made/d  hands% per head%  input%  idle%
grain farm        13206.8      43         0       0      0
bakery             8502.1      46        34       0     14
fishery            2103.7       2         0       0      0
salt pan           1069.0      33         0       0      2
salter              851.7      41        15      11     31
sheep pasture       337.2      40         0       0      7
weaver              242.1      54        14       0     27
spinner             357.3      45         6       3     44
iron mine           110.6      64         0       0      6
bloomery              9.0      28         0       1     71
smithy               53.9      65         1       0     33
coal pit             44.7      64         0       0     34
coke furnace         44.8      53         3       1     43
trapper              40.7      85         0       0      7
woodcutter          148.9      92         0       0      0
rock-salt mine      168.8      42         0       0      1
basket met by value, food left out: 63.2%
work: farming and fishing 35%, industry mining and forestry 41%, services and carrying 24%
spending of those who work: food 75%, salt 5.8%, cloth 10.8%, tools 2.1%, services 6.5%
spending of owners: food 49%, salt 3.6%, cloth 21.9%, tools 4.8%, services 21.1%
coin a head held by: those who work 88.5, owners 10.9, markets 13.6, markets' debts -20.1, workshops 29.6, traders 57.8, town chests 0.1, lords and realm 10.5, abroad 41.4; all 232.4
coin a head spent by households a day: those who work 8.365, owners 2.348
made in a year at usual prices, x the first year: 2.67; coin struck so far, a head: 152.7
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           83   100    95    82      38362
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 77% of them
    seed drills, from 1780: 72% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2470
salt pan             13    90     0     0       1289
    iron evaporation pans, from 1580: 90% of them
sheep pasture        18    72     0     0        572
    clover and winter roots, from 1705: 72% of them
weaver               31    78    56     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 0% of them
spinner              44    71    31     0          -
    treadle spinning wheel, from 1535: 69% of them
    spinning jenny and water frame, from 1770: 32% of them
iron mine            18     0     0     0       1041
bloomery             47    41     3     0          -
    water-powered bellows, from 1560: 41% of them
    coke blast, from 1740: 3% of them
coal pit             13     0     0     0       2114
trapper              33     0     0     0        422
woodcutter           33     0     0     0       1513
rock-salt mine        9     0     0     0        756
from over the sea: grain              21.0 a day, listed at most 240.0 a day
from over the sea: salt               41.8 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                5.4 a day, listed at most 90.0 a day
from over the sea: cloth             153.5 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 14072 people, food 95.6%, other needs 62.0%
each world, people (food met): 13889 (95.0%), 16584 (95.3%), 10964 (95.9%), 14848 (96.0%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                           14071.6    3593.1    7597.3     543.5    6774.3    2675.3    2881.2
people, x day 0                     3.73      3.40      2.79      1.11      3.62      1.96         -
food met %                          95.6      96.7      93.8      98.0      93.2      97.8      98.9
other needs met %                   62.0      76.2      44.9      82.5      39.7      82.5      90.4
missed for coin, % of meals          4.4       3.3       6.2       2.0       6.8       2.2       1.1
born per 1,000                      33.5      33.9      33.0      34.4      32.7      34.2      34.6
died of hunger                       4.2       3.1       5.8       1.9       6.4       2.2       1.1
died otherwise                      22.7      23.1      22.5      23.4      22.5      22.9      22.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 25.3      18.9      40.0      14.1      54.5      14.5      20.4
food price x                         2.1       2.6       1.7       2.7       1.6       1.8       1.7
other prices x                       1.4       1.3       1.4       1.3       1.3       1.3       1.4
coin a head: who work               92.4     112.0      51.7     125.1      38.1     139.3     181.4
owners                               9.9      12.1       6.4      15.1       4.7      14.3      16.4
markets                              7.6      11.7       5.0      12.6       5.0       8.5       8.9
markets' debts                     -24.3     -24.7     -20.4     -43.0     -16.4     -34.7     -34.8
workshops                           24.8      34.2      15.5      58.0      12.5      41.2      38.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -3.7       2.9      -4.1       2.1      -2.9      -2.1
without a roof %                     5.5       4.7       6.7       5.7       7.2       2.2       4.4
without a place at work %            9.1       3.0      15.0       0.4      16.7       2.2       0.7
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.2, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 97%, inn 98%, warehouses 96%, flood banks 98%, harbour works 67%, paving 67%, monastery 62%, cathedral 91%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.9%, services 98.1%, owners 96.4%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 8, smithy 0.66 of 7, owners 0.53 of 15, weaver 0.50 of 5, salter 0.46 of 5, spinner 0.45 of 5, bloomery 0.42 of 5, coke furnace 0.22 of 2, domestic service 0.11 of 7
owners in towns under 100: 0.5% of all people, fed 99.3%, takings buy 3.2 days' food, purse 13 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.8%, takings buy 4.0 days' food, purse 20 days'
owners in towns 300 to 1,000: 3.4% of all people, fed 97.5%, takings buy 2.9 days' food, purse 19 days'
owners in towns over 1,000: 6.4% of all people, fed 93.3%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17745.6      -        0        0      0    1.18
bread               0.0  11181.0      -        0        0      0    0.91
fresh fish          0.0   2148.4      -        0        0      8    4.09
salt             1512.5   1574.3     62       38        0      0    0.99
salted fish         0.0   1040.6      -        0        0      1    2.26
wool                0.0    391.6      -        0        0      2    2.23
cloth             675.4    532.8     60       40        0      0    1.40
yarn                0.0    437.8      -        0        0     10    1.53
iron ore            0.0    152.8      -        0        0      1    1.50
iron                0.0     75.7      -        0        0     10    1.00
tools              90.0     74.1     68       32        0      1    1.06
coal                0.0     73.5      -        0        0     13    0.74
furs                0.0     54.1      -        0        0     52    0.29
timber              0.0    263.5      -        0        0      0    1.24
workshop           made/d  hands% per head%  input%  idle%
grain farm        17678.0      22         0       0      0
bakery            11211.3      40        39       0     15
fishery            2145.5       1         0       0      0
salt pan           1209.9      18         0       0      1
salter              984.9      34        13       8     42
sheep pasture       382.3      32         0       0      3
weaver              277.1      46         8       0     43
spinner             433.0      47         5       4     41
iron mine           151.6      60         0       0      4
bloomery              4.9      16         0       1     83
smithy               72.0      61         0       0     37
coal pit             71.1      64         0       0     32
coke furnace         69.2      52         4       1     44
trapper              53.8      82         0       0      6
woodcutter          262.5      85         0       0      0
rock-salt mine      231.5      45         0       0      1
basket met by value, food left out: 61.5%
work: farming and fishing 33%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 74%, salt 6.3%, cloth 10.9%, tools 1.9%, services 7.0%
spending of owners: food 52%, salt 3.7%, cloth 21.1%, tools 4.2%, services 19.4%
coin a head held by: those who work 91.9, owners 9.7, markets 7.6, markets' debts -23.3, workshops 24.5, traders 65.2, town chests 0.1, lords and realm 14.1, abroad 40.9; all 230.7
coin a head spent by households a day: those who work 8.445, owners 2.215
made in a year at usual prices, x the first year: 3.55; coin struck so far, a head: 176.0
coin Gini: everyone 0.77, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           94   100    98    88      45082
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 83% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 0% of them
bakery               47   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2470
salt pan             13    96     0     0       1289
    iron evaporation pans, from 1580: 96% of them
sheep pasture        18    78     0     0        573
    clover and winter roots, from 1705: 78% of them
weaver               38    75    56    33          -
    fulling stock, from 1480: 70% of them
    flying shuttle, from 1735: 55% of them
    power looms, from 1805: 38% of them
spinner              46    79    44     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 47% of them
iron mine            18     0     0     0       1041
bloomery             48    42     5     0          -
    water-powered bellows, from 1560: 42% of them
    coke blast, from 1740: 5% of them
coal pit             13     0     0     0       2302
trapper              33     0     0     0        422
woodcutter           33     0     0     0       1512
rock-salt mine        9     0     0     0        786
from over the sea: grain              54.5 a day, listed at most 240.0 a day
from over the sea: salt              126.8 a day, listed at most 250.0 a day
from over the sea: salted fish        10.9 a day, listed at most 120.0 a day
from over the sea: wool                6.6 a day, listed at most 90.0 a day
from over the sea: cloth             248.1 a day, listed at most 180.0 a day
from over the sea: furs                1.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 15963 people, food 94.6%, other needs 57.7%
each world, people (food met): 15411 (94.4%), 18987 (94.6%), 12533 (95.0%), 16918 (94.6%)
kinds of town, as they began         all     small     large    upland       sea     river       new
towns                               40.0      18.0       9.0       7.0       5.0      12.5      13.0
deserted %                           0.0       0.0       0.0       0.0       0.0       0.0       0.0
people                           15962.6    3807.9    8977.0     552.9    8021.5    2987.9    3177.7
people, x day 0                     4.23      3.60      3.30      1.14      4.28      2.18         -
food met %                          94.6      96.6      92.5      98.4      91.9      97.4      98.6
other needs met %                   57.7      74.9      40.0      86.6      34.7      80.9      89.5
missed for coin, % of meals          5.4       3.4       7.5       1.6       8.1       2.6       1.4
born per 1,000                      33.2      33.8      32.5      34.4      32.3      34.1      34.6
died of hunger                       5.1       3.4       7.1       1.5       7.7       2.6       1.3
died otherwise                      21.3      21.5      21.2      22.5      21.2      21.5      21.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 26.4      20.4      39.9      14.4      53.1      16.2      22.0
food price x                         2.2       2.7       1.7       2.9       1.6       1.9       1.8
other prices x                       1.5       1.4       1.5       1.3       1.4       1.4       1.6
coin a head: who work               95.9     124.4      49.1     145.0      35.3     152.2     202.4
owners                               9.8      13.1       5.5      17.4       3.8      14.4      18.7
markets                              6.2      10.5       3.5      10.4       3.1       8.2       8.2
markets' debts                     -26.9     -28.7     -20.7     -57.9     -17.3     -36.4     -43.9
workshops                           23.0      34.0      14.2      62.1      11.7      38.8      36.5
town chests                          0.0       0.1       0.0       0.1       0.0       0.1       0.1
moved in, net, per 1,000             0.0      -1.6       0.4      -8.4       0.3      -0.3      -1.2
without a roof %                     6.6       5.7       7.8       5.8       8.5       2.5       5.1
without a place at work %           10.0       3.4      15.6       0.7      17.1       2.8       1.2
meals missed: 0.0% for lack of food on sale, 5.4% for lack of coin
a year per 1,000: born 33.2; died of hunger 5.1, of sickness and calamity 0.3, otherwise 21.0
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 97%, flood banks 99%, harbour works 72%, paving 73%, monastery 69%, cathedral 94%, canal cut 98%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 88%
food met by living: land 99.3%, crafts 90.1%, services 97.6%, owners 95.1%
meals missed, points of all meals, of each one's share of people: smithy 0.88 of 7, bakery 0.76 of 8, owners 0.72 of 15, bloomery 0.59 of 6, weaver 0.58 of 6, salter 0.54 of 5, spinner 0.45 of 5, coke furnace 0.26 of 3, domestic service 0.12 of 6
owners in towns under 100: 0.4% of all people, fed 99.3%, takings buy 3.6 days' food, purse 15 days'
owners in towns 100 to 300: 4.0% of all people, fed 99.8%, takings buy 4.9 days' food, purse 25 days'
owners in towns 300 to 1,000: 3.9% of all people, fed 97.7%, takings buy 2.0 days' food, purse 8 days'
owners in towns over 1,000: 6.8% of all people, fed 90.8%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  20442.6      -        0        0      0    1.15
bread               0.0  12506.6      -        0        0      0    0.88
fresh fish          0.0   2168.2      -        0        0      9    4.37
salt             1715.8   1664.8     58       42        0      0    1.02
salted fish         0.0   1059.6      -        0        0      1    2.39
wool                0.0    406.1      -        0        0      4    2.48
cloth             766.1    572.3     56       44        0      0    1.48
yarn                0.0    460.6      -        0        0     11    1.68
iron ore            0.0    164.0      -        0        0      2    1.59
iron                0.0     80.6      -        0        0     11    1.05
tools             102.1     78.7     63       37        0      1    1.10
coal                0.0     79.5      -        0        0     13    0.74
furs                0.0     42.0      -        0        0     52    0.28
timber              0.0    295.8      -        0        0      0    1.38
workshop           made/d  hands% per head%  input%  idle%
grain farm        20393.8      18         0       0      0
bakery            12532.6      37        41       0     15
fishery            2164.7       1         0       0      0
salt pan           1244.6      12         0       0      0
salter             1001.6      31        13       9     44
sheep pasture       396.7      33         0       0      1
weaver              288.9      40        10       0     47
spinner             451.7      44         7       9     38
iron mine           161.2      54         0       0      6
bloomery              3.6      12         0       2     85
smithy               76.4      58         0       0     40
coal pit             75.7      63         0       0     33
coke furnace         74.7      47         4       3     45
trapper              41.7      78         0       0     10
woodcutter          293.7      81         0       0      0
rock-salt mine      230.9      46         0       0      1
basket met by value, food left out: 57.3%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 74%, salt 6.5%, cloth 11.3%, tools 2.0%, services 6.5%
spending of owners: food 52%, salt 3.8%, cloth 21.9%, tools 4.3%, services 17.9%
coin a head held by: those who work 95.0, owners 9.6, markets 6.3, markets' debts -25.4, workshops 22.6, traders 66.2, town chests 0.0, lords and realm 12.8, abroad 43.5; all 230.6
coin a head spent by households a day: those who work 8.161, owners 2.085
made in a year at usual prices, x the first year: 3.94; coin struck so far, a head: 183.5
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           96   100    99    91      46280
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 84% of them
    seed drills, from 1780: 90% of them
    reapers, from 1855: 73% of them
bakery               47   100     0     0          -
    water mill: 100% of them
fishery              31     0     0     0       2470
salt pan             13    96     0     0       1289
    iron evaporation pans, from 1580: 96% of them
sheep pasture        18    83     0     0        572
    clover and winter roots, from 1705: 83% of them
weaver               39    76    58    41          -
    fulling stock, from 1480: 71% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 46% of them
spinner              46    81    46     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 51% of them
iron mine            18     0     0     0       1041
bloomery             48    42     5     0          -
    water-powered bellows, from 1560: 42% of them
    coke blast, from 1740: 5% of them
coal pit             14     0     0     0       2382
trapper              33     0     0     0        422
woodcutter           33     0     0     0       1513
rock-salt mine        9     0     0     0        785
from over the sea: grain              42.5 a day, listed at most 240.0 a day
from over the sea: salt              185.4 a day, listed at most 250.0 a day
from over the sea: salted fish        13.8 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth             276.2 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
```
