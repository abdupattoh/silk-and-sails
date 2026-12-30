# R-042: Falling deaths with dates from sources and the salt works, with inoculation sparing 4% and nothing, 1400 to 1870; compare R-039 and R-041

- Build: v0.30.358, commit 0ed863e
- Command: `tools/try-each.sh - trials/deaths/d_no_inoculation.toml target/abl/diagnose.s15 --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,port,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml`

```text
== -

=== 1700 (4 worlds, last 10 years): 7491 people, food 96.0%, other needs 69.5%
each world, people (food met): 7207 (95.3%), 8525 (96.5%), 7135 (95.9%), 7097 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       8.3       0.0      16.1       4.3       0.0
people                            7491.0    1743.1    4090.5     325.2    4874.0    1657.4
people, x day 0                     1.99      1.65      1.50      0.65      1.52         -
food met %                          96.0      98.5      93.6      98.8      94.5      99.4
other needs met %                   69.5      80.5      58.2      80.5      62.3      88.9
missed for coin, % of meals          4.0       1.5       6.4       1.2       5.5       0.6
born per 1,000                      33.6      34.5      32.8      34.5      33.1      34.8
died of hunger                       3.9       1.3       6.4       1.1       5.4       0.5
died otherwise                      32.2      30.4      32.3      28.7      32.0      35.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 13.4      12.3      18.8      11.3      14.3       9.8
food price x                         1.7       2.2       1.4       2.8       1.4       1.2
other prices x                       2.4       2.2       2.3       2.0       2.2       2.7
coin a head: who work               63.4      78.7      47.6      72.8      54.4      93.3
owners                              15.2      20.5      14.9      11.8      15.2      15.6
markets                             12.5      11.3      15.8       9.8      14.4       9.8
markets' debts                     -16.6     -15.0     -17.3     -29.7     -17.1     -19.1
workshops                           37.2      58.0      23.3      75.9      30.2      53.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 6.7, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 91%, inn 94%, warehouses 85%, flood banks 96%, harbour works 47%, paving 48%, monastery 48%, cathedral 73%, canal cut 88%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 89.9%, services 97.1%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, smithy 0.66 of 5, bloomery 0.60 of 6, salter 0.38 of 4, weaver 0.35 of 5, owners 0.27 of 15, spinner 0.24 of 4, domestic service 0.19 of 7, grain farm 0.09 of 26
owners in towns under 100: 1.7% of all people, fed 99.9%, takings buy 3.7 days' food, purse 12 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 3.6 days' food, purse 17 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 96.9%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 5.3% of all people, fed 96.2%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8070.1      -        0        0      0    1.27
bread               0.0   5745.7      -        0        0      0    1.03
fresh fish          0.0   2242.5      -        0        0      6    2.84
salt              805.3   1097.8     73       27        0      1    0.95
salted fish         0.0    871.3      -        0        0      0    1.68
wool                0.0    214.9      -        0        0     19    4.02
cloth             359.6    254.3     60       28       11      6    3.46
yarn                0.0    191.8      -        0        0     42    2.51
iron ore            0.0     78.9      -        0        0      5    2.02
iron                0.0     39.3      -        0        0     18    1.69
tools              47.9     39.3     75       24        1      1    1.84
furs                0.0     26.5      -        0        0     81    0.34
timber              0.0    164.1      -        0        0      0    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm         8042.1      64         0       0      0
bakery             5736.8      71        14       0      9
fishery            2242.2       4         0       0      0
salt pan            985.0      57         0       0      2
salter              865.4      53        12       7     26
sheep pasture       211.5      48         0       0      0
weaver              147.5      52        16      18     12
spinner             191.6      42         8      24     25
iron mine            78.5      76         0       0      4
bloomery             38.7      58         0       7     32
smithy               38.4      64         0       2     31
trapper              26.4      91         0       0      2
woodcutter          158.5      92         0       0      0
rock-salt mine      109.4      90         0       0      1
basket met by value, food left out: 66.2%
work: farming and fishing 36%, industry mining and forestry 35%, services and carrying 29%
spending of those who work: food 71%, salt 3.8%, cloth 16.6%, tools 2.5%, services 6.4%
spending of owners: food 38%, salt 2.7%, cloth 32.6%, tools 5.8%, services 21.4%
coin a head held by: those who work 63.5, owners 15.1, markets 12.3, markets' debts -16.6, workshops 37.3, traders 60.5, town chests 0.1, lords and realm 8.9, abroad 59.9; all 241.0
coin a head spent by households a day: those who work 9.658, owners 3.282
made in a year at usual prices, x the first year: 1.92; coin struck so far, a head: 123.9
coin Gini: everyone 0.74, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    93     0      36422
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    81     0     0       1427
    iron evaporation pans, from 1580: 81% of them
sheep pasture        16     0     0     0        471
    clover and winter roots, from 1705: 0% of them
weaver               27    81     0     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    46     0     0          -
    water-powered bellows, from 1560: 46% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        381
woodcutter           30     0     0     0       1422
rock-salt mine        6     0     0     0        466
from over the sea: grain              25.8 a day, listed at most 240.0 a day
from over the sea: salt                2.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                3.1 a day, listed at most 90.0 a day
from over the sea: cloth             105.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              5.4 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8528 people, food 95.7%, other needs 67.4%
each world, people (food met): 7845 (94.6%), 9687 (96.4%), 8406 (96.1%), 8173 (95.5%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       8.3       0.0      16.1       4.3       0.0
people                            8528.1    1906.6    4735.5     287.6    5556.9    1886.0
people, x day 0                     2.26      1.81      1.74      0.57      1.73         -
food met %                          95.7      98.9      93.0      99.1      94.0      99.5
other needs met %                   67.4      83.2      54.0      83.3      58.6      92.0
missed for coin, % of meals          4.3       1.1       7.0       1.0       6.0       0.5
born per 1,000                      33.5      34.6      32.6      34.4      32.9      34.9
died of hunger                       4.2       1.1       6.8       0.9       5.9       0.4
died otherwise                      25.6      25.8      25.6      25.5      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.0      15.1      28.8      14.0      21.3      14.7
food price x                         1.7       2.2       1.4       3.1       1.5       1.3
other prices x                       1.9       1.8       1.8       2.0       1.8       2.0
coin a head: who work               73.4     100.8      45.9      95.8      55.5     138.4
owners                              11.3      11.9      10.9      11.4      10.8      16.2
markets                             15.5      11.7      21.6      10.7      19.4       8.1
markets' debts                     -19.2     -18.9     -14.5     -41.7     -15.2     -35.6
workshops                           34.1      56.0      21.6      82.1      27.5      50.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 93%, inn 95%, warehouses 89%, flood banks 97%, harbour works 50%, paving 51%, monastery 50%, cathedral 81%, canal cut 92%, station 0%, quarantine of ships and houses 98%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 89.4%, services 97.6%, owners 97.9%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 8, smithy 0.69 of 6, weaver 0.56 of 5, bloomery 0.44 of 4, spinner 0.41 of 4, salter 0.39 of 4, owners 0.30 of 15, coke furnace 0.20 of 2, domestic service 0.12 of 7
owners in towns under 100: 1.3% of all people, fed 99.8%, takings buy 3.7 days' food, purse 13 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 4.0 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 97.4%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 5.9% of all people, fed 95.8%, takings buy 0.8 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10305.8      -        0        0      0    1.14
bread               0.0   6905.6      -        0        0      0    0.93
fresh fish          0.0   2172.8      -        0        0      6    2.99
salt              916.7   1158.8     68       32        0      1    1.02
salted fish         0.0    860.6      -        0        0      0    1.79
wool                0.0    275.8      -        0        0      3    2.55
cloth             409.3    331.2     65       33        2      1    2.33
yarn                0.0    255.4      -        0        0     29    1.59
iron ore            0.0     91.3      -        0        0      5    2.13
iron                0.0     45.3      -        0        0     17    1.39
tools              54.6     45.0     71       27        2      1    1.59
coal                0.0     38.5      -        0        0     34    0.84
furs                0.0     36.1      -        0        0     74    0.35
timber              0.0    125.9      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm        10292.1      52         0       0      0
bakery             6897.6      60        22       0     11
fishery            2170.2       7         0       0      0
salt pan           1045.6      48         0       0      3
salter              851.2      48        14       7     29
sheep pasture       272.5      46         0       0      0
weaver              189.5      59        13       3     20
spinner             253.5      54         6       4     33
iron mine            90.1      72         0       0      1
bloomery              7.2      31         0       5     64
smithy               44.0      66         0       3     30
coal pit             36.9      71         0       0     28
coke furnace         36.6      49         4       3     43
trapper              35.9      89         0       0      3
woodcutter          120.0      93         0       0      0
rock-salt mine      107.4      75         0       0      1
basket met by value, food left out: 66.2%
work: farming and fishing 36%, industry mining and forestry 38%, services and carrying 27%
spending of those who work: food 73%, salt 4.5%, cloth 13.3%, tools 2.5%, services 6.7%
spending of owners: food 43%, salt 3.0%, cloth 26.5%, tools 5.5%, services 21.6%
coin a head held by: those who work 72.9, owners 11.3, markets 15.8, markets' debts -18.9, workshops 34.1, traders 62.4, town chests 0.1, lords and realm 9.1, abroad 45.1; all 231.8
coin a head spent by households a day: those who work 8.538, owners 2.654
made in a year at usual prices, x the first year: 2.22; coin struck so far, a head: 133.2
coin Gini: everyone 0.73, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    95    71      37479
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 71% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    82     0     0       1427
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16    84     0     0        471
    clover and winter roots, from 1705: 84% of them
weaver               29    83    38     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 38% of them
    power looms, from 1805: 0% of them
spinner              42    66     0     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    48     1     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 1% of them
coal pit              9     0     0     0       1189
trapper              31     0     0     0        384
woodcutter           30     0     0     0       1421
rock-salt mine        6     0     0     0        471
from over the sea: grain              10.5 a day, listed at most 240.0 a day
from over the sea: salt                2.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                2.4 a day, listed at most 90.0 a day
from over the sea: cloth             140.4 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              5.4 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9966 people, food 95.1%, other needs 62.2%
each world, people (food met): 9091 (94.8%), 11233 (95.6%), 10142 (95.1%), 9400 (95.0%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.0      11.1       0.0      23.8       5.8       0.0
people                            9966.5    1884.0    6022.7     296.3    6921.8    2059.8
people, x day 0                     2.65      1.78      2.22      0.61      2.16         -
food met %                          95.1      99.3      92.3      99.3      93.2      99.6
other needs met %                   62.2      90.5      43.2      89.3      49.5      93.1
missed for coin, % of meals          4.9       0.7       7.7       0.7       6.8       0.4
born per 1,000                      33.4      34.8      32.5      34.9      32.8      34.9
died of hunger                       4.6       0.6       7.3       0.7       6.4       0.4
died otherwise                      25.2      24.8      25.1      24.5      25.0      25.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.6      13.4      32.8      12.3      23.4      14.7
food price x                         1.8       2.4       1.5       2.6       1.6       1.4
other prices x                       1.8       1.8       1.8       1.8       1.8       1.9
coin a head: who work               88.8     138.2      49.4     140.3      63.2     164.7
owners                              12.0      15.2       9.0      13.5       9.7      18.1
markets                              6.5       8.9       5.9       8.3       6.1       6.7
markets' debts                     -29.8     -34.1     -21.0     -46.9     -22.9     -51.9
workshops                           31.8      58.7      17.2      80.5      23.2      51.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.7, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 96%, inn 97%, warehouses 92%, flood banks 98%, harbour works 62%, paving 55%, monastery 54%, cathedral 85%, canal cut 95%, station 0%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.6%, services 98.1%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.89 of 15, smithy 0.83 of 7, bakery 0.63 of 8, bloomery 0.55 of 6, weaver 0.54 of 5, salter 0.47 of 5, spinner 0.39 of 5, coke furnace 0.18 of 2, domestic service 0.07 of 6
owners in towns under 100: 1.0% of all people, fed 99.8%, takings buy 3.9 days' food, purse 14 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 4.6 days' food, purse 24 days'
owners in towns 300 to 1,000: 1.1% of all people, fed 99.8%, takings buy 2.6 days' food, purse 15 days'
owners in towns over 1,000: 6.9% of all people, fed 87.2%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12745.8      -        0        0      0    1.10
bread               0.0   7576.4      -        0        0      0    0.89
fresh fish          0.0   2177.5      -        0        0      4    3.35
salt             1071.3   1296.4     64       36        0      1    0.96
salted fish         0.0    881.0      -        0        0      1    2.02
wool                0.0    299.5      -        0        0      2    2.80
cloth             478.4    355.1     58       42        0      1    2.11
yarn                0.0    324.3      -        0        0     24    1.82
iron ore            0.0     97.9      -        0        0      4    2.04
iron                0.0     48.7      -        0        0     13    1.40
tools              63.8     48.5     63       37        0      1    1.56
coal                0.0     44.0      -        0        0     25    0.89
furs                0.0     17.7      -        0        0     88    0.37
timber              0.0     89.6      -        0        0      0    1.74
workshop           made/d  hands% per head%  input%  idle%
grain farm        12737.3      45         0       0      0
bakery             7576.5      56        24       0     13
fishery            2172.6       7         0       0      0
salt pan           1167.8      39         0       0      2
salter              867.3      45        14       5     34
sheep pasture       297.0      43         0       0      0
weaver              214.7      60         9       1     25
spinner             318.8      50         4       5     39
iron mine            97.0      69         0       0      1
bloomery              5.2      26         0       5     69
smithy               47.5      71         0       0     28
coal pit             42.7      84         0       0     15
coke furnace         42.3      62         4       5     30
trapper              17.6      94         0       0      1
woodcutter           89.3      94         0       0      0
rock-salt mine      118.3      85         0       0      1
basket met by value, food left out: 60.3%
work: farming and fishing 33%, industry mining and forestry 44%, services and carrying 23%
spending of those who work: food 72%, salt 5.0%, cloth 14.3%, tools 2.6%, services 6.5%
spending of owners: food 46%, salt 3.1%, cloth 26.8%, tools 5.3%, services 18.8%
coin a head held by: those who work 88.5, owners 12.1, markets 6.6, markets' debts -30.0, workshops 31.9, traders 61.6, town chests 0.1, lords and realm 10.5, abroad 51.4; all 232.5
coin a head spent by households a day: those who work 8.538, owners 2.329
made in a year at usual prices, x the first year: 2.56; coin struck so far, a head: 148.2
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    97    90      39234
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 86% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2578
salt pan             14    86     0     0       1427
    iron evaporation pans, from 1580: 86% of them
sheep pasture        15    85     0     0        440
    clover and winter roots, from 1705: 85% of them
weaver               32    81    57     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 0% of them
spinner              43    71    35     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 36% of them
iron mine            15     0     0     0        745
bloomery             44    48     4     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 4% of them
coal pit             10     0     0     0       1359
trapper              30     0     0     0        391
woodcutter           30     0     0     0       1405
rock-salt mine        6     0     0     0        476
from over the sea: grain               3.3 a day, listed at most 240.0 a day
from over the sea: salt                8.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth             137.2 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12923 people, food 95.1%, other needs 60.6%
each world, people (food met): 11669 (94.8%), 14893 (95.5%), 12767 (95.0%), 12363 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.1      11.4       0.0      24.6       6.1       0.0
people                           12923.1    2540.4    7674.6     361.8    8815.4    2708.1
people, x day 0                     3.43      2.40      2.83      0.75      2.75         -
food met %                          95.1      99.0      92.5      98.9      93.4      99.1
other needs met %                   60.6      89.0      40.9      88.6      47.6      91.5
missed for coin, % of meals          4.9       1.0       7.5       1.1       6.6       0.9
born per 1,000                      33.4      34.7      32.5      34.6      32.8      34.7
died of hunger                       4.6       1.0       7.0       1.0       6.2       0.8
died otherwise                      23.0      23.1      23.1      23.1      23.1      22.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.6      16.0      36.9      13.5      27.2      20.4
food price x                         2.2       2.9       1.7       3.2       1.8       1.6
other prices x                       1.6       1.7       1.6       1.7       1.6       1.7
coin a head: who work               91.5     152.9      43.5     150.6      61.8     173.9
owners                              11.5      19.8       5.6      14.8       7.3      20.2
markets                              5.2       8.0       4.2      12.6       4.5       5.7
markets' debts                     -33.6     -46.8     -19.8     -47.6     -24.2     -60.8
workshops                           26.5      49.0      15.0      69.1      19.7      40.4
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.5, otherwise 22.5
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 98%, harbour works 71%, paving 62%, monastery 59%, cathedral 91%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.6%, services 98.0%, owners 94.7%
meals missed, points of all meals, of each one's share of people: smithy 0.87 of 8, owners 0.78 of 15, bloomery 0.67 of 6, bakery 0.59 of 8, salter 0.50 of 5, weaver 0.46 of 5, spinner 0.38 of 5, coke furnace 0.22 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.4% of all people, fed 99.5%, takings buy 3.3 days' food, purse 19 days'
owners in towns 100 to 300: 5.8% of all people, fed 99.8%, takings buy 4.3 days' food, purse 23 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 99.2%, takings buy 2.1 days' food, purse 10 days'
owners in towns over 1,000: 7.0% of all people, fed 89.2%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16751.4      -        0        0      0    1.19
bread               0.0   9669.7      -        0        0      0    0.97
fresh fish          0.0   2235.8      -        0        0      4    4.17
salt             1389.1   1558.2     61       39        0      1    1.00
salted fish         0.0   1013.6      -        0        0      0    2.28
wool                0.0    341.0      -        0        0      3    2.74
cloth             620.3    463.2     57       43        0      1    1.73
yarn                0.0    381.6      -        0        0     16    1.82
iron ore            0.0    127.8      -        0        0      2    1.77
iron                0.0     63.7      -        0        0     11    1.19
tools              82.7     63.7     63       37        0      0    1.29
coal                0.0     61.2      -        0        0     15    0.85
furs                0.0     22.6      -        0        0     72    0.33
timber              0.0    135.6      -        0        0      0    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm        16734.0      24         0       0      0
bakery             9687.2      48        28       0     16
fishery            2233.7       5         0       0      0
salt pan           1353.2      20         0       0      1
salter              999.2      39        12       5     42
sheep pasture       337.3      32         0       0      1
weaver              241.4      47         7       0     42
spinner             372.9      45         3       9     40
iron mine           126.4      62         0       0      3
bloomery              3.0      14         0       2     84
smithy               62.5      67         0       0     31
coal pit             59.7      81         0       0     17
coke furnace         59.3      60         3       3     33
trapper              22.1      90         0       0      3
woodcutter          134.9      92         0       0      0
rock-salt mine      179.0      71         0       0      1
basket met by value, food left out: 58.9%
work: farming and fishing 32%, industry mining and forestry 46%, services and carrying 21%
spending of those who work: food 73%, salt 5.4%, cloth 12.4%, tools 2.2%, services 6.6%
spending of owners: food 51%, salt 3.3%, cloth 23.2%, tools 4.6%, services 18.3%
coin a head held by: those who work 91.3, owners 11.4, markets 5.3, markets' debts -33.3, workshops 26.3, traders 70.3, town chests 0.1, lords and realm 13.7, abroad 46.5; all 231.4
coin a head spent by households a day: those who work 8.555, owners 2.201
made in a year at usual prices, x the first year: 3.31; coin struck so far, a head: 170.0
coin Gini: everyone 0.76, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    98    94      44750
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 90% of them
    seed drills, from 1780: 94% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2576
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    90     0     0        436
    clover and winter roots, from 1705: 90% of them
weaver               36    81    59    40          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 42% of them
spinner              44    76    47     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 49% of them
iron mine            15     0     0     0        740
bloomery             45    48     4     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 4% of them
coal pit             11     0     0     0       1687
trapper              30     0     0     0        390
woodcutter           30     0     0     0       1403
rock-salt mine        7     0     0     0        574
from over the sea: grain               6.5 a day, listed at most 240.0 a day
from over the sea: salt               24.8 a day, listed at most 250.0 a day
from over the sea: salted fish         1.8 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth             214.4 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 14728 people, food 94.9%, other needs 58.6%
each world, people (food met): 13234 (95.1%), 16918 (94.6%), 14588 (94.9%), 14170 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.2      12.5       2.8      32.1       8.8       0.0
people                           14727.7    2749.9    8980.9     416.3   10266.8    2996.9
people, x day 0                     3.91      2.60      3.31      0.87      3.21         -
food met %                          94.9      99.0      92.4      98.4      93.2      99.0
other needs met %                   58.6      89.8      38.6      86.8      45.2      91.6
missed for coin, % of meals          5.1       1.0       7.6       1.6       6.8       1.0
born per 1,000                      33.3      34.7      32.5      34.5      32.8      34.7
died of hunger                       4.8       1.0       7.2       1.4       6.4       0.9
died otherwise                      21.4      22.0      21.2      22.4      21.3      21.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 25.7      17.7      39.5      13.8      29.9      22.2
food price x                         2.2       2.9       1.7       3.2       1.8       1.7
other prices x                       1.6       1.6       1.6       1.5       1.6       1.7
coin a head: who work               94.5     163.9      43.7     157.3      62.1     188.8
owners                              11.6      20.4       5.5      12.3       7.0      21.4
markets                              4.7       7.6       3.6      13.4       4.0       5.4
markets' debts                     -36.5     -50.8     -21.5     -39.8     -25.2     -68.0
workshops                           24.0      45.8      14.2      62.1      18.1      36.2
town chests                          0.0       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.5, otherwise 21.0
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 97%, flood banks 99%, harbour works 76%, paving 69%, monastery 61%, cathedral 93%, canal cut 98%, station 98%, quarantine of ships and houses 100%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 87%
food met by living: land 99.7%, crafts 90.8%, services 97.8%, owners 94.4%
meals missed, points of all meals, of each one's share of people: smithy 0.94 of 8, owners 0.84 of 15, bloomery 0.66 of 7, bakery 0.63 of 8, salter 0.52 of 5, weaver 0.50 of 5, spinner 0.37 of 5, coke furnace 0.22 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.3% of all people, fed 99.6%, takings buy 3.9 days' food, purse 15 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.8%, takings buy 6.5 days' food, purse 45 days'
owners in towns 300 to 1,000: 2.3% of all people, fed 99.8%, takings buy 4.6 days' food, purse 29 days'
owners in towns over 1,000: 7.7% of all people, fed 89.3%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19815.0      -        0        0      0    1.07
bread               0.0  11297.4      -        0        0      0    0.84
fresh fish          0.0   2235.1      -        0        0      5    4.49
salt             1583.0   1633.0     59       41        0      0    0.96
salted fish         0.0   1006.5      -        0        0      0    2.33
wool                0.0    338.4      -        0        0      4    2.80
cloth             706.8    519.2     55       45        0      0    1.61
yarn                0.0    385.4      -        0        0     13    1.85
iron ore            0.0    149.6      -        0        0      1    1.92
iron                0.0     73.3      -        0        0     11    1.24
tools              94.2     71.2     61       39        0      0    1.27
coal                0.0     73.4      -        0        0     11    0.84
furs                0.0     24.2      -        0        0     67    0.33
timber              0.0    184.3      -        0        0      0    1.59
workshop           made/d  hands% per head%  input%  idle%
grain farm        19789.1      20         0       0      0
bakery            11320.5      41        36       0     16
fishery            2230.9       3         0       0      0
salt pan           1384.7      14         0       0      1
salter              991.5      33        13       5     46
sheep pasture       333.5      30         0       0      1
weaver              239.5      39         6       0     51
spinner             376.1      41         4      11     43
iron mine           147.8      54         0       0      3
bloomery              2.1      12         0       2     85
smithy               69.3      65         0       0     33
coal pit             71.8      80         0       0     19
coke furnace         69.3      55         4       3     38
trapper              23.1      87         0       0      6
woodcutter          166.2      90         0       0      0
rock-salt mine      189.7      59         0       0      1
basket met by value, food left out: 57.1%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 73%, salt 6.0%, cloth 12.6%, tools 2.3%, services 6.4%
spending of owners: food 50%, salt 3.5%, cloth 23.5%, tools 4.8%, services 17.8%
coin a head held by: those who work 94.2, owners 11.6, markets 4.8, markets' debts -36.3, workshops 23.8, traders 72.7, town chests 0.0, lords and realm 12.8, abroad 47.0; all 230.6
coin a head spent by households a day: those who work 8.006, owners 2.062
made in a year at usual prices, x the first year: 3.75; coin struck so far, a head: 179.2
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           91   100    98    95      45229
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 77% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2553
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        14    92     0     0        407
    clover and winter roots, from 1705: 92% of them
weaver               38    81    60    41          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 62% of them
    power looms, from 1805: 47% of them
spinner              44    77    50     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            14     0     0     0        685
bloomery             45    47     4     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1698
trapper              30     0     0     0        386
woodcutter           30     0     0     0       1389
rock-salt mine        8     0     0     0        588
from over the sea: grain              13.6 a day, listed at most 240.0 a day
from over the sea: salt               56.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.1 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth             270.7 a day, listed at most 180.0 a day
from over the sea: furs                1.0 a day, listed at most 45.0 a day
from over the sea: timber             17.4 a day, listed at most 270.0 a day
== trials/deaths/d_no_inoculation.toml

=== 1700 (4 worlds, last 10 years): 7491 people, food 96.0%, other needs 69.5%
each world, people (food met): 7207 (95.3%), 8525 (96.5%), 7135 (95.9%), 7097 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       8.3       0.0      16.1       4.3       0.0
people                            7491.0    1743.1    4090.5     325.2    4874.0    1657.4
people, x day 0                     1.99      1.65      1.50      0.65      1.52         -
food met %                          96.0      98.5      93.6      98.8      94.5      99.4
other needs met %                   69.5      80.5      58.2      80.5      62.3      88.9
missed for coin, % of meals          4.0       1.5       6.4       1.2       5.5       0.6
born per 1,000                      33.6      34.5      32.8      34.5      33.1      34.8
died of hunger                       3.9       1.3       6.4       1.1       5.4       0.5
died otherwise                      32.2      30.4      32.3      28.7      32.0      35.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 13.4      12.3      18.8      11.3      14.3       9.8
food price x                         1.7       2.2       1.4       2.8       1.4       1.2
other prices x                       2.4       2.2       2.3       2.0       2.2       2.7
coin a head: who work               63.4      78.7      47.6      72.8      54.4      93.3
owners                              15.2      20.5      14.9      11.8      15.2      15.6
markets                             12.5      11.3      15.8       9.8      14.4       9.8
markets' debts                     -16.6     -15.0     -17.3     -29.7     -17.1     -19.1
workshops                           37.2      58.0      23.3      75.9      30.2      53.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 6.7, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 91%, inn 94%, warehouses 85%, flood banks 96%, harbour works 47%, paving 48%, monastery 48%, cathedral 73%, canal cut 88%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 89.9%, services 97.1%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, smithy 0.66 of 5, bloomery 0.60 of 6, salter 0.38 of 4, weaver 0.35 of 5, owners 0.27 of 15, spinner 0.24 of 4, domestic service 0.19 of 7, grain farm 0.09 of 26
owners in towns under 100: 1.7% of all people, fed 99.9%, takings buy 3.7 days' food, purse 12 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 3.6 days' food, purse 17 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 96.9%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 5.3% of all people, fed 96.2%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8070.1      -        0        0      0    1.27
bread               0.0   5745.7      -        0        0      0    1.03
fresh fish          0.0   2242.5      -        0        0      6    2.84
salt              805.3   1097.8     73       27        0      1    0.95
salted fish         0.0    871.3      -        0        0      0    1.68
wool                0.0    214.9      -        0        0     19    4.02
cloth             359.6    254.3     60       28       11      6    3.46
yarn                0.0    191.8      -        0        0     42    2.51
iron ore            0.0     78.9      -        0        0      5    2.02
iron                0.0     39.3      -        0        0     18    1.69
tools              47.9     39.3     75       24        1      1    1.84
furs                0.0     26.5      -        0        0     81    0.34
timber              0.0    164.1      -        0        0      0    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm         8042.1      64         0       0      0
bakery             5736.8      71        14       0      9
fishery            2242.2       4         0       0      0
salt pan            985.0      57         0       0      2
salter              865.4      53        12       7     26
sheep pasture       211.5      48         0       0      0
weaver              147.5      52        16      18     12
spinner             191.6      42         8      24     25
iron mine            78.5      76         0       0      4
bloomery             38.7      58         0       7     32
smithy               38.4      64         0       2     31
trapper              26.4      91         0       0      2
woodcutter          158.5      92         0       0      0
rock-salt mine      109.4      90         0       0      1
basket met by value, food left out: 66.2%
work: farming and fishing 36%, industry mining and forestry 35%, services and carrying 29%
spending of those who work: food 71%, salt 3.8%, cloth 16.6%, tools 2.5%, services 6.4%
spending of owners: food 38%, salt 2.7%, cloth 32.6%, tools 5.8%, services 21.4%
coin a head held by: those who work 63.5, owners 15.1, markets 12.3, markets' debts -16.6, workshops 37.3, traders 60.5, town chests 0.1, lords and realm 8.9, abroad 59.9; all 241.0
coin a head spent by households a day: those who work 9.658, owners 3.282
made in a year at usual prices, x the first year: 1.92; coin struck so far, a head: 123.9
coin Gini: everyone 0.74, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    93     0      36422
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    81     0     0       1427
    iron evaporation pans, from 1580: 81% of them
sheep pasture        16     0     0     0        471
    clover and winter roots, from 1705: 0% of them
weaver               27    81     0     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    46     0     0          -
    water-powered bellows, from 1560: 46% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        381
woodcutter           30     0     0     0       1422
rock-salt mine        6     0     0     0        466
from over the sea: grain              25.8 a day, listed at most 240.0 a day
from over the sea: salt                2.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                3.1 a day, listed at most 90.0 a day
from over the sea: cloth             105.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              5.4 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8528 people, food 95.7%, other needs 67.4%
each world, people (food met): 7845 (94.6%), 9687 (96.4%), 8406 (96.1%), 8173 (95.5%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       8.3       0.0      16.1       4.3       0.0
people                            8528.1    1906.6    4735.5     287.6    5556.9    1886.0
people, x day 0                     2.26      1.81      1.74      0.57      1.73         -
food met %                          95.7      98.9      93.0      99.1      94.0      99.5
other needs met %                   67.4      83.2      54.0      83.3      58.6      92.0
missed for coin, % of meals          4.3       1.1       7.0       1.0       6.0       0.5
born per 1,000                      33.5      34.6      32.6      34.4      32.9      34.9
died of hunger                       4.2       1.1       6.8       0.9       5.9       0.4
died otherwise                      25.6      25.8      25.6      25.5      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.0      15.1      28.8      14.0      21.3      14.7
food price x                         1.7       2.2       1.4       3.1       1.5       1.3
other prices x                       1.9       1.8       1.8       2.0       1.8       2.0
coin a head: who work               73.4     100.8      45.9      95.8      55.5     138.4
owners                              11.3      11.9      10.9      11.4      10.8      16.2
markets                             15.5      11.7      21.6      10.7      19.4       8.1
markets' debts                     -19.2     -18.9     -14.5     -41.7     -15.2     -35.6
workshops                           34.1      56.0      21.6      82.1      27.5      50.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 93%, inn 95%, warehouses 89%, flood banks 97%, harbour works 50%, paving 51%, monastery 50%, cathedral 81%, canal cut 92%, station 0%, quarantine of ships and houses 98%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 89.4%, services 97.6%, owners 97.9%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 8, smithy 0.69 of 6, weaver 0.56 of 5, bloomery 0.44 of 4, spinner 0.41 of 4, salter 0.39 of 4, owners 0.30 of 15, coke furnace 0.20 of 2, domestic service 0.12 of 7
owners in towns under 100: 1.3% of all people, fed 99.8%, takings buy 3.7 days' food, purse 13 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 4.0 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 97.4%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 5.9% of all people, fed 95.8%, takings buy 0.8 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10305.8      -        0        0      0    1.14
bread               0.0   6905.6      -        0        0      0    0.93
fresh fish          0.0   2172.8      -        0        0      6    2.99
salt              916.7   1158.8     68       32        0      1    1.02
salted fish         0.0    860.6      -        0        0      0    1.79
wool                0.0    275.8      -        0        0      3    2.55
cloth             409.3    331.2     65       33        2      1    2.33
yarn                0.0    255.4      -        0        0     29    1.59
iron ore            0.0     91.3      -        0        0      5    2.13
iron                0.0     45.3      -        0        0     17    1.39
tools              54.6     45.0     71       27        2      1    1.59
coal                0.0     38.5      -        0        0     34    0.84
furs                0.0     36.1      -        0        0     74    0.35
timber              0.0    125.9      -        0        0      0    1.52
workshop           made/d  hands% per head%  input%  idle%
grain farm        10292.1      52         0       0      0
bakery             6897.6      60        22       0     11
fishery            2170.2       7         0       0      0
salt pan           1045.6      48         0       0      3
salter              851.2      48        14       7     29
sheep pasture       272.5      46         0       0      0
weaver              189.5      59        13       3     20
spinner             253.5      54         6       4     33
iron mine            90.1      72         0       0      1
bloomery              7.2      31         0       5     64
smithy               44.0      66         0       3     30
coal pit             36.9      71         0       0     28
coke furnace         36.6      49         4       3     43
trapper              35.9      89         0       0      3
woodcutter          120.0      93         0       0      0
rock-salt mine      107.4      75         0       0      1
basket met by value, food left out: 66.2%
work: farming and fishing 36%, industry mining and forestry 38%, services and carrying 27%
spending of those who work: food 73%, salt 4.5%, cloth 13.3%, tools 2.5%, services 6.7%
spending of owners: food 43%, salt 3.0%, cloth 26.5%, tools 5.5%, services 21.6%
coin a head held by: those who work 72.9, owners 11.3, markets 15.8, markets' debts -18.9, workshops 34.1, traders 62.4, town chests 0.1, lords and realm 9.1, abroad 45.1; all 231.8
coin a head spent by households a day: those who work 8.538, owners 2.654
made in a year at usual prices, x the first year: 2.22; coin struck so far, a head: 133.2
coin Gini: everyone 0.73, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    95    71      37479
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 71% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    82     0     0       1427
    iron evaporation pans, from 1580: 82% of them
sheep pasture        16    84     0     0        471
    clover and winter roots, from 1705: 84% of them
weaver               29    83    38     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 38% of them
    power looms, from 1805: 0% of them
spinner              42    66     0     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    48     1     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 1% of them
coal pit              9     0     0     0       1189
trapper              31     0     0     0        384
woodcutter           30     0     0     0       1421
rock-salt mine        6     0     0     0        471
from over the sea: grain              10.5 a day, listed at most 240.0 a day
from over the sea: salt                2.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                2.4 a day, listed at most 90.0 a day
from over the sea: cloth             140.4 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              5.4 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9469 people, food 95.5%, other needs 64.9%
each world, people (food met): 8843 (95.1%), 10886 (95.5%), 9311 (96.3%), 8838 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.0      11.1       0.0      23.8       5.8       0.0
people                            9469.3    1870.6    5447.4     279.0    6244.8    2151.3
people, x day 0                     2.51      1.77      2.00      0.56      1.94         -
food met %                          95.5      99.2      92.8      99.1      93.6      99.5
other needs met %                   64.9      86.0      48.8      84.3      53.8      92.2
missed for coin, % of meals          4.5       0.8       7.2       0.9       6.4       0.5
born per 1,000                      33.5      34.8      32.5      34.6      32.8      34.9
died of hunger                       4.3       0.7       7.0       0.8       6.2       0.4
died otherwise                      26.9      26.3      26.9      25.8      26.8      27.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 21.3      15.4      33.8      12.4      24.7      16.8
food price x                         1.7       2.1       1.4       2.5       1.4       1.3
other prices x                       1.8       1.7       1.7       1.8       1.7       1.9
coin a head: who work               81.3     117.5      48.9     108.6      59.9     149.9
owners                              11.6      12.5      10.6      10.3      10.8      16.1
markets                             10.9       9.6      14.0       7.8      13.1       7.2
markets' debts                     -23.6     -27.0     -16.2     -50.0     -17.8     -41.9
workshops                           31.8      56.3      18.6      80.3      24.3      48.1
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 1.4, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 95%, inn 97%, warehouses 93%, flood banks 98%, harbour works 58%, paving 53%, monastery 51%, cathedral 86%, canal cut 95%, station 0%, quarantine of ships and houses 98%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.1%, services 97.9%, owners 96.2%
meals missed, points of all meals, of each one's share of people: smithy 0.77 of 6, bakery 0.57 of 7, owners 0.56 of 15, bloomery 0.55 of 5, weaver 0.49 of 5, salter 0.49 of 5, spinner 0.41 of 4, coke furnace 0.20 of 2, domestic service 0.09 of 6
owners in towns under 100: 1.2% of all people, fed 99.7%, takings buy 3.7 days' food, purse 16 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.8%, takings buy 5.5 days' food, purse 35 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 99.3%, takings buy 2.1 days' food, purse 11 days'
owners in towns over 1,000: 6.3% of all people, fed 91.5%, takings buy 0.6 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12204.0      -        0        0      0    0.98
bread               0.0   7645.0      -        0        0      0    0.81
fresh fish          0.0   2177.3      -        0        0      5    3.02
salt             1017.9   1268.0     65       35        0      0    0.90
salted fish         0.0    873.6      -        0        0      0    1.81
wool                0.0    275.8      -        0        0      1    2.54
cloth             454.5    360.9     62       37        0      1    1.90
yarn                0.0    303.2      -        0        0     23    1.59
iron ore            0.0     97.4      -        0        0      5    2.22
iron                0.0     48.6      -        0        0     14    1.43
tools              60.6     48.5     67       33        0      1    1.55
coal                0.0     44.0      -        0        0     25    0.89
furs                0.0     32.4      -        0        0     80    0.36
timber              0.0    120.9      -        0        0      0    1.63
workshop           made/d  hands% per head%  input%  idle%
grain farm        12205.3      45         0       0      0
bakery             7639.8      54        27       0     13
fishery            2173.2       6         0       0      0
salt pan           1150.7      39         0       0      3
salter              862.6      44        13       6     34
sheep pasture       265.3      43         0       0      1
weaver              196.2      55        10       1     30
spinner             297.9      47         4       3     42
iron mine            96.3      66         0       0      1
bloomery              5.9      26         0       6     68
smithy               47.4      65         0       0     33
coal pit             42.2      79         0       0     19
coke furnace         41.1      52         5       5     39
trapper              32.0      91         0       0      1
woodcutter          120.6      93         0       0      0
rock-salt mine      105.8      81         0       0      1
basket met by value, food left out: 63.6%
work: farming and fishing 34%, industry mining and forestry 41%, services and carrying 25%
spending of those who work: food 73%, salt 4.8%, cloth 13.3%, tools 2.8%, services 6.5%
spending of owners: food 45%, salt 3.1%, cloth 25.8%, tools 5.8%, services 20.3%
coin a head held by: those who work 80.9, owners 11.6, markets 11.0, markets' debts -23.6, workshops 31.7, traders 67.3, town chests 0.0, lords and realm 9.3, abroad 47.8; all 236.0
coin a head spent by households a day: those who work 8.034, owners 2.369
made in a year at usual prices, x the first year: 2.47; coin struck so far, a head: 144.9
coin Gini: everyone 0.74, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    96    88      39766
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 85% of them
    seed drills, from 1780: 84% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2578
salt pan             14    86     0     0       1427
    iron evaporation pans, from 1580: 86% of them
sheep pasture        15    85     0     0        440
    clover and winter roots, from 1705: 85% of them
weaver               33    81    58     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 0% of them
spinner              43    73    31     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 33% of them
iron mine            15     0     0     0        745
bloomery             44    48     4     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 4% of them
coal pit             10     0     0     0       1360
trapper              30     0     0     0        390
woodcutter           30     0     0     0       1405
rock-salt mine        6     0     0     0        476
from over the sea: grain               8.8 a day, listed at most 240.0 a day
from over the sea: salt               11.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                8.6 a day, listed at most 90.0 a day
from over the sea: cloth             160.5 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11760 people, food 95.1%, other needs 60.7%
each world, people (food met): 10928 (94.9%), 14191 (95.0%), 11316 (95.2%), 10604 (95.2%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.2      13.9       0.0      28.0       8.8       0.0
people                           11759.9    2228.6    7092.2     319.2    8099.2    2439.1
people, x day 0                     3.12      2.11      2.61      0.67      2.53         -
food met %                          95.1      99.2      92.4      99.2      93.3      99.2
other needs met %                   60.7      91.4      40.8      90.6      47.3      91.8
missed for coin, % of meals          4.9       0.8       7.6       0.8       6.7       0.8
born per 1,000                      33.3      34.7      32.5      34.7      32.8      34.7
died of hunger                       4.7       0.8       7.2       0.7       6.4       0.7
died otherwise                      24.6      24.4      24.6      24.2      24.6      24.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.0      15.5      36.3      13.9      27.0      19.1
food price x                         2.2       3.0       1.6       3.5       1.7       1.5
other prices x                       1.7       1.7       1.7       1.9       1.7       1.8
coin a head: who work               94.1     166.3      43.7     169.5      62.2     179.3
owners                              11.2      20.1       5.4      14.9       6.8      19.2
markets                              5.6       8.8       4.5      11.3       4.9       6.1
markets' debts                     -33.3     -46.2     -19.8     -54.9     -23.0     -59.5
workshops                           27.5      51.7      15.2      87.2      20.1      43.0
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 1.2, otherwise 23.5
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 98%, harbour works 69%, paving 64%, monastery 59%, cathedral 90%, canal cut 97%, station 97%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.6%, services 98.0%, owners 94.5%
meals missed, points of all meals, of each one's share of people: smithy 0.87 of 7, owners 0.81 of 15, bloomery 0.70 of 7, bakery 0.57 of 8, salter 0.50 of 5, weaver 0.46 of 5, spinner 0.42 of 5, coke furnace 0.23 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.6% of all people, fed 99.7%, takings buy 3.7 days' food, purse 14 days'
owners in towns 100 to 300: 5.6% of all people, fed 99.8%, takings buy 4.5 days' food, purse 26 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.1%, takings buy 2.2 days' food, purse 11 days'
owners in towns over 1,000: 7.1% of all people, fed 88.9%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15180.0      -        0        0      0    1.18
bread               0.0   8770.0      -        0        0      0    0.96
fresh fish          0.0   2187.9      -        0        0      3    4.30
salt             1264.1   1449.6     61       39        0      0    0.97
salted fish         0.0    967.8      -        0        0      0    2.21
wool                0.0    317.5      -        0        0      3    2.78
cloth             564.4    426.3     57       43        0      0    1.78
yarn                0.0    353.8      -        0        0     18    1.81
iron ore            0.0    117.8      -        0        0      1    1.94
iron                0.0     58.4      -        0        0     12    1.32
tools              75.3     57.8     62       38        0      0    1.42
coal                0.0     53.7      -        0        0     20    0.99
furs                0.0     20.2      -        0        0     75    0.34
timber              0.0    140.7      -        0        0      0    1.70
workshop           made/d  hands% per head%  input%  idle%
grain farm        15168.4      27         0       0      0
bakery             8779.8      50        27       0     16
fishery            2184.9       5         0       0      0
salt pan           1291.6      25         0       0      1
salter              957.2      40        13       4     41
sheep pasture       313.6      33         0       0      0
weaver              224.7      50         6       1     39
spinner             346.7      46         3       8     41
iron mine           116.5      65         0       0      1
bloomery              5.5      18         0       2     80
smithy               56.3      68         0       0     30
coal pit             52.5      87         0       0     11
coke furnace         52.1      59         3       2     35
trapper              19.7      92         0       0      2
woodcutter          117.7      93         0       0      0
rock-salt mine      146.6      82         0       0      1
basket met by value, food left out: 58.7%
work: farming and fishing 32%, industry mining and forestry 47%, services and carrying 21%
spending of those who work: food 73%, salt 5.1%, cloth 12.7%, tools 2.4%, services 6.6%
spending of owners: food 50%, salt 3.1%, cloth 23.6%, tools 4.9%, services 18.0%
coin a head held by: those who work 93.9, owners 11.2, markets 5.6, markets' debts -33.6, workshops 27.2, traders 68.5, town chests 0.1, lords and realm 13.3, abroad 46.6; all 232.9
coin a head spent by households a day: those who work 8.554, owners 2.187
made in a year at usual prices, x the first year: 3.02; coin struck so far, a head: 162.4
coin Gini: everyone 0.75, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    98    95      41987
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2556
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        14    91     0     0        417
    clover and winter roots, from 1705: 91% of them
weaver               35    81    63    43          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 47% of them
spinner              42    77    46     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 48% of them
iron mine            14     0     0     0        713
bloomery             45    48     5     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 5% of them
coal pit             10     0     0     0       1484
trapper              30     0     0     0        387
woodcutter           30     0     0     0       1393
rock-salt mine        7     0     0     0        534
from over the sea: grain               6.5 a day, listed at most 240.0 a day
from over the sea: salt                8.3 a day, listed at most 250.0 a day
from over the sea: salted fish         1.9 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth             194.4 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber             22.6 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 13125 people, food 95.0%, other needs 58.8%
each world, people (food met): 12118 (94.6%), 15867 (95.3%), 12652 (94.9%), 11863 (95.0%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           7.7      15.3       3.6      37.5      10.7       0.0
people                           13125.1    2361.8    8193.5     326.3    9283.4    2569.8
people, x day 0                     3.48      2.23      3.02      0.69      2.90         -
food met %                          95.0      99.3      92.5      99.2      93.3      99.1
other needs met %                   58.8      92.3      39.1      90.7      45.5      92.5
missed for coin, % of meals          5.0       0.7       7.5       0.8       6.7       0.9
born per 1,000                      33.3      34.8      32.5      34.6      32.8      34.7
died of hunger                       4.7       0.6       7.1       0.8       6.4       0.7
died otherwise                      22.5      23.0      22.3      24.1      22.4      22.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 24.0      15.7      38.1      12.2      28.4      20.4
food price x                         2.1       2.9       1.6       3.0       1.7       1.6
other prices x                       1.7       1.7       1.7       1.8       1.7       1.8
coin a head: who work               97.2     175.9      44.1     177.8      62.8     201.3
owners                              10.9      19.6       5.3      14.3       6.7      20.1
markets                              4.8       7.4       4.0      10.3       4.3       5.4
markets' debts                     -35.2     -49.5     -21.9     -55.2     -25.4     -63.1
workshops                           25.7      50.4      14.6      73.2      18.9      40.7
town chests                          0.0       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 0.7, otherwise 21.9
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 98%, harbour works 73%, paving 68%, monastery 61%, cathedral 92%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 83%
food met by living: land 99.8%, crafts 90.9%, services 97.8%, owners 94.2%
meals missed, points of all meals, of each one's share of people: smithy 0.92 of 8, owners 0.86 of 15, bloomery 0.69 of 8, bakery 0.55 of 8, salter 0.51 of 5, weaver 0.47 of 5, spinner 0.40 of 5, coke furnace 0.22 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.6% of all people, fed 99.5%, takings buy 3.9 days' food, purse 14 days'
owners in towns 100 to 300: 4.8% of all people, fed 99.8%, takings buy 5.3 days' food, purse 31 days'
owners in towns 300 to 1,000: 2.2% of all people, fed 99.6%, takings buy 3.2 days' food, purse 17 days'
owners in towns over 1,000: 7.5% of all people, fed 88.8%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17754.5      -        0        0      0    1.04
bread               0.0   9932.9      -        0        0      0    0.83
fresh fish          0.0   2188.1      -        0        0      4    4.37
salt             1410.8   1490.6     59       41        0      0    0.97
salted fish         0.0    950.9      -        0        0      0    2.25
wool                0.0    319.0      -        0        0      3    2.76
cloth             629.9    466.6     55       45        0      0    1.63
yarn                0.0    364.2      -        0        0     16    1.79
iron ore            0.0    130.9      -        0        0      2    2.21
iron                0.0     64.3      -        0        0     12    1.43
tools              84.0     63.0     60       40        0      1    1.48
coal                0.0     62.1      -        0        0     17    0.91
furs                0.0     22.4      -        0        0     75    0.35
timber              0.0    130.5      -        0        0      0    1.72
workshop           made/d  hands% per head%  input%  idle%
grain farm        17750.0      27         0       0      0
bakery             9955.9      44        33       0     16
fishery            2184.7       4         0       0      0
salt pan           1309.8      22         0       0      1
salter              935.1      35        14       4     45
sheep pasture       314.3      30         0       0      0
weaver              224.4      45         6       0     46
spinner             356.3      45         3       9     41
iron mine           129.3      57         0       0      3
bloomery              3.0      16         0       3     81
smithy               61.6      67         0       0     31
coal pit             60.7      86         0       0     13
coke furnace         59.9      56         3       4     36
trapper              21.5      92         0       0      1
woodcutter          121.6      91         0       0      0
rock-salt mine      152.4      76         0       0      0
basket met by value, food left out: 57.0%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 73%, salt 5.7%, cloth 12.6%, tools 2.7%, services 6.3%
spending of owners: food 50%, salt 3.4%, cloth 23.4%, tools 5.3%, services 17.4%
coin a head held by: those who work 96.7, owners 11.0, markets 5.0, markets' debts -35.5, workshops 25.4, traders 70.3, town chests 0.0, lords and realm 12.7, abroad 45.3; all 231.0
coin a head spent by households a day: those who work 8.005, owners 2.050
made in a year at usual prices, x the first year: 3.35; coin struck so far, a head: 171.0
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    99    95      43290
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 92% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 78% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2538
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        14    94     0     0        384
    clover and winter roots, from 1705: 94% of them
weaver               35    81    63    47          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 54% of them
spinner              42    77    49     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 51% of them
iron mine            14     0     0     0        632
bloomery             44    48     5     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 5% of them
coal pit             10     0     0     0       1484
trapper              29     0     0     0        382
woodcutter           29     0     0     0       1377
rock-salt mine        7     0     0     0        496
from over the sea: grain               7.9 a day, listed at most 240.0 a day
from over the sea: salt               25.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool                0.7 a day, listed at most 90.0 a day
from over the sea: cloth             232.4 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              8.3 a day, listed at most 270.0 a day
```
