# R-041: Who holds the coin, and in which towns, 1450 to 1870, with the 1400 candidate, public works and salt works

- Build: v0.30.358, commit 0ed863e
- Command: `target/abl/diagnose.s15 --years 470 --window 10 --at 1450,1700,1800,1870 --seeds 4 --towns all,small,large,upland,port,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/b_with_salt.toml`

```text

=== 1450 (4 worlds, last 10 years): 4345 people, food 96.0%, other needs 59.5%
each world, people (food met): 4658 (95.9%), 4239 (96.3%), 4039 (95.9%), 4444 (95.9%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               31.1      18.0       9.0       7.0      17.5       4.1
deserted %                           0.1       0.2       0.0       0.4       0.0       0.0
people                            4344.7    1227.9    2901.5     304.7    3544.5     215.3
people, x day 0                     1.15      1.16      1.07      0.59      1.10         -
food met %                          96.0      98.4      94.7      97.9      95.5      99.0
other needs met %                   59.5      47.2      64.5      43.1      61.2      81.4
missed for coin, % of meals          4.0       1.6       5.3       2.1       4.5       1.0
born per 1,000                      33.7      34.8      33.2      34.7      33.5      34.8
died of hunger                       3.9       1.5       5.1       2.1       4.4       0.9
died otherwise                      25.8      25.7      25.8      25.7      25.8      25.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 17.5      20.0      14.1      18.5      14.7      19.9
food price x                         1.6       1.7       1.5       2.3       1.3       1.2
other prices x                       2.1       2.0       2.2       2.0       2.0       2.4
coin a head: who work               45.6      22.8      53.1      30.4      46.7     108.3
owners                              20.5      11.4      26.3      20.4      22.2      26.1
markets                             19.8       9.0      25.7       8.9      21.7       9.6
markets' debts                     -16.4     -20.5     -14.6     -31.9     -16.3     -22.2
workshops                           39.5      54.3      32.8      74.4      36.6      52.5
town chests                          0.0       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.9, of sickness and calamity 0.3, otherwise 25.5
people living where it stands: wells 88%, chapel 87%, quay 79%, market hall 69%, inn 72%, warehouses 68%, flood banks 78%, harbour works 48%, paving 48%, monastery 48%, cathedral 62%, canal cut 0%, station 0%, quarantine and dispensary 0%, piped water and sewers 0%
food met by living: land 98.9%, crafts 88.6%, services 96.8%, owners 98.8%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 6, smithy 0.51 of 4, spinner 0.44 of 4, weaver 0.42 of 4, bloomery 0.36 of 3, salter 0.32 of 3, grain farm 0.27 of 30, domestic service 0.23 of 8, owners 0.18 of 15
owners in towns under 100: 3.5% of all people, fed 99.7%, takings buy 3.7 days' food, purse 14 days'
owners in towns 100 to 300: 4.2% of all people, fed 99.8%, takings buy 3.0 days' food, purse 12 days'
owners in towns 300 to 1,000: 7.0% of all people, fed 98.0%, takings buy 1.5 days' food, purse 10 days'
owners in towns over 1,000: 0.2% of all people, fed 93.2%, takings buy 0.4 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4331.0      -        0        0      0    1.22
bread               0.0   3556.4      -        0        0      0    0.98
fresh fish          0.0   1475.3      -        0        0     14    2.39
salt              467.0    470.4     59       37        4      7    2.03
salted fish         0.0    480.4      -        0        0      1    1.80
wool                0.0    166.0      -        0        0      6    2.05
cloth             208.5    150.6     60       31       10     11    2.92
yarn                0.0    154.3      -        0        0     48    1.07
iron ore            0.0     42.9      -        0        0     17    1.60
iron                0.0     21.4      -        0        0     53    0.95
tools              27.8     21.2     70       23        7     13    2.27
furs                0.0     32.2      -        0        0     49    0.38
timber              0.0    109.1      -        0        0      0    1.18
workshop           made/d  hands% per head%  input%  idle%
grain farm         4259.1      58         0       0      0
bakery             3550.4      72        18       0      6
fishery            1475.7       9         0       0      0
salt pan            463.5      44         0       0      3
salter              471.0      47        11      20     21
sheep pasture       162.1      79         0       0      1
weaver              115.3      46        38      10      5
spinner             155.1      45         5       6     40
iron mine            42.5      76         0       0     16
bloomery             21.3      38         0       9     51
smithy               20.9      49         0       5     44
trapper              32.0      72         0       0     21
woodcutter          108.6      93         0       0      0
basket met by value, food left out: 60.7%
work: farming and fishing 41%, industry mining and forestry 29%, services and carrying 30%
spending of those who work: food 74%, salt 5.4%, cloth 11.4%, tools 2.3%, services 6.4%
spending of owners: food 36%, salt 4.6%, cloth 27.4%, tools 5.8%, services 25.7%
coin a head held by: those who work 45.6, owners 20.3, markets 19.8, markets' debts -16.1, workshops 39.4, traders 60.8, town chests 0.0, lords and realm 4.8, abroad 57.5; all 232.2
coin a head spent by households a day: those who work 9.374, owners 3.513
made in a year at usual prices, x the first year: 1.10; coin struck so far, a head: 34.2
coin Gini: everyone 0.78, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    99     0     0      22544
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    92     0     0          -
    water mill: 92% of them
fishery              22     0     0     0       1847
salt pan              9     0     0     0        936
    iron evaporation pans, from 1580: 0% of them
sheep pasture        16     0     0     0        530
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        979
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        342
woodcutter           27     0     0     0       1262
from over the sea: grain              65.9 a day, listed at most 240.0 a day
from over the sea: salt                6.5 a day, listed at most 250.0 a day
from over the sea: salted fish         4.1 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth              35.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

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
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 91%, inn 94%, warehouses 85%, flood banks 96%, harbour works 47%, paving 48%, monastery 48%, cathedral 73%, canal cut 88%, station 0%, quarantine and dispensary 0%, piped water and sewers 0%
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

=== 1800 (4 worlds, last 10 years): 10423 people, food 95.1%, other needs 62.6%
each world, people (food met): 9267 (95.0%), 12800 (95.3%), 10111 (95.1%), 9514 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           4.8      10.7       0.0      22.2       4.3       0.0
people                           10423.1    1905.0    6345.5     290.8    7129.6    2172.6
people, x day 0                     2.76      1.80      2.34      0.58      2.22         -
food met %                          95.1      99.2      92.5      99.2      93.3      99.5
other needs met %                   62.6      90.9      44.2      89.7      49.6      93.0
missed for coin, % of meals          4.9       0.8       7.5       0.8       6.7       0.5
born per 1,000                      33.4      34.7      32.5      34.7      32.7      34.9
died of hunger                       4.7       0.7       7.2       0.7       6.4       0.5
died otherwise                      25.0      24.3      25.0      24.1      25.0      25.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 20.7      13.9      33.9      13.1      24.4      16.4
food price x                         1.9       2.6       1.6       2.8       1.6       1.4
other prices x                       1.9       1.8       1.8       1.7       1.9       1.9
coin a head: who work               89.7     152.9      47.1     143.8      62.0     167.6
owners                              12.0      18.0       8.1      13.0       9.0      18.6
markets                              6.7       9.3       5.9       9.2       6.2       6.7
markets' debts                     -29.6     -37.8     -19.7     -45.1     -22.0     -51.7
workshops                           30.4      58.0      17.2      82.9      22.5      47.2
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.7, of sickness and calamity 1.5, otherwise 23.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 95%, inn 97%, warehouses 92%, flood banks 98%, harbour works 62%, paving 58%, monastery 54%, cathedral 86%, canal cut 94%, station 0%, quarantine and dispensary 99%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.7%, services 98.0%, owners 94.3%
meals missed, points of all meals, of each one's share of people: smithy 0.88 of 7, owners 0.85 of 15, bloomery 0.61 of 6, bakery 0.57 of 8, salter 0.51 of 5, weaver 0.46 of 5, spinner 0.40 of 5, coke furnace 0.19 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.1% of all people, fed 99.7%, takings buy 4.1 days' food, purse 16 days'
owners in towns 100 to 300: 5.6% of all people, fed 99.9%, takings buy 4.4 days' food, purse 22 days'
owners in towns 300 to 1,000: 1.1% of all people, fed 99.7%, takings buy 2.9 days' food, purse 16 days'
owners in towns over 1,000: 7.2% of all people, fed 88.4%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13234.2      -        0        0      0    1.17
bread               0.0   7907.2      -        0        0      0    0.96
fresh fish          0.0   2193.2      -        0        0      4    3.58
salt             1120.4   1371.1     63       37        0      0    0.97
salted fish         0.0    900.5      -        0        0      0    2.07
wool                0.0    293.3      -        0        0      3    2.97
cloth             500.3    375.1     58       41        0      0    2.09
yarn                0.0    324.5      -        0        0     26    1.84
iron ore            0.0    102.8      -        0        0      4    2.16
iron                0.0     51.2      -        0        0     14    1.40
tools              66.7     51.1     64       36        0      0    1.53
coal                0.0     46.3      -        0        0     27    0.86
furs                0.0     21.6      -        0        0     83    0.36
timber              0.0    102.3      -        0        0      0    1.68
workshop           made/d  hands% per head%  input%  idle%
grain farm        13225.2      41         0       0      0
bakery             7899.5      55        26       0     14
fishery            2189.9       7         0       0      0
salt pan           1235.5      30         0       0      1
salter              888.5      43        15       4     36
sheep pasture       290.1      40         0       0      0
weaver              211.2      54        10       2     30
spinner             321.1      47         5       6     39
iron mine           101.7      67         0       0      2
bloomery              5.0      24         0       5     71
smithy               50.2      70         0       0     29
coal pit             44.9      87         0       0     12
coke furnace         44.6      57         4       6     33
trapper              21.4      93         0       0      0
woodcutter          101.8      93         0       0      0
rock-salt mine      129.2      80         0       0      1
basket met by value, food left out: 60.4%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 23%
spending of those who work: food 72%, salt 5.1%, cloth 14.1%, tools 2.6%, services 6.5%
spending of owners: food 46%, salt 3.2%, cloth 26.7%, tools 5.2%, services 18.8%
coin a head held by: those who work 89.6, owners 12.2, markets 6.7, markets' debts -30.0, workshops 30.2, traders 62.8, town chests 0.1, lords and realm 10.9, abroad 51.1; all 233.5
coin a head spent by households a day: those who work 8.632, owners 2.348
made in a year at usual prices, x the first year: 2.68; coin struck so far, a head: 152.6
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    96    90      38978
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    88     0     0       1427
    iron evaporation pans, from 1580: 88% of them
sheep pasture        15    92     0     0        445
    clover and winter roots, from 1705: 92% of them
weaver               32    81    58     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 0% of them
spinner              43    73    34     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 35% of them
iron mine            15     0     0     0        745
bloomery             45    47     3     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 3% of them
coal pit             10     0     0     0       1370
trapper              30     0     0     0        384
woodcutter           30     0     0     0       1408
rock-salt mine        7     0     0     0        516
from over the sea: grain               4.5 a day, listed at most 240.0 a day
from over the sea: salt                5.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth             160.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 16346 people, food 94.6%, other needs 57.6%
each world, people (food met): 14439 (94.5%), 20048 (94.1%), 16213 (94.7%), 14685 (95.0%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.3      11.1       1.1      24.9       4.9       0.0
people                           16346.2    3209.4    9583.1     421.7   11142.2    3553.7
people, x day 0                     4.34      3.03      3.54      0.86      3.48         -
food met %                          94.6      98.4      92.2      98.4      93.1      98.0
other needs met %                   57.6      86.3      39.7      88.4      46.1      86.7
missed for coin, % of meals          5.4       1.6       7.8       1.6       6.9       2.0
born per 1,000                      33.2      34.5      32.4      34.5      32.7      34.4
died of hunger                       5.1       1.5       7.3       1.5       6.5       1.8
died otherwise                      20.6      20.6      20.6      21.4      20.6      20.5
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 28.2      19.7      40.7      13.1      31.2      26.3
food price x                         2.2       2.8       1.8       3.0       1.9       1.8
other prices x                       1.7       1.7       1.7       1.6       1.7       1.8
coin a head: who work               91.5     162.2      44.0     194.0      63.1     172.1
owners                              11.1      19.7       5.7      17.8       7.4      19.4
markets                              5.7       8.4       4.4      11.7       4.8       6.5
markets' debts                     -32.3     -49.4     -19.6     -54.2     -23.5     -56.7
workshops                           22.1      42.0      13.6      64.1      17.3      31.6
town chests                          0.0       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.4% for lack of coin
a year per 1,000: born 33.2; died of hunger 5.1, of sickness and calamity 0.3, otherwise 20.2
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 99%, warehouses 97%, flood banks 99%, harbour works 76%, paving 75%, monastery 71%, cathedral 95%, canal cut 98%, station 99%, quarantine and dispensary 100%, piped water and sewers 99%
food met by living: land 99.4%, crafts 90.1%, services 97.4%, owners 94.7%
meals missed, points of all meals, of each one's share of people: smithy 0.93 of 8, owners 0.76 of 15, bakery 0.75 of 8, bloomery 0.65 of 7, salter 0.55 of 5, weaver 0.53 of 5, spinner 0.44 of 5, coke furnace 0.25 of 3, domestic service 0.13 of 6
owners in towns under 100: 0.2% of all people, fed 99.3%, takings buy 4.0 days' food, purse 20 days'
owners in towns 100 to 300: 3.8% of all people, fed 99.8%, takings buy 5.0 days' food, purse 27 days'
owners in towns 300 to 1,000: 3.6% of all people, fed 99.4%, takings buy 3.5 days' food, purse 26 days'
owners in towns over 1,000: 7.4% of all people, fed 90.0%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  21090.4      -        0        0      0    1.21
bread               0.0  12744.6      -        0        0      0    0.94
fresh fish          0.0   2247.7      -        0        0      5    4.39
salt             1757.0   1714.4     58       42        0      0    1.00
salted fish         0.0   1105.0      -        0        0      0    2.39
wool                0.0    353.7      -        0        0      4    2.95
cloth             784.5    578.5     56       44        0      0    1.66
yarn                0.0    402.9      -        0        0     13    1.93
iron ore            0.0    162.7      -        0        0      3    2.20
iron                0.0     80.2      -        0        0     11    1.35
tools             104.6     78.7     62       38        0      1    1.33
coal                0.0     79.9      -        0        0     11    0.79
furs                0.0     44.2      -        0        0     61    0.33
timber              0.0    342.6      -        0        0      0    1.49
workshop           made/d  hands% per head%  input%  idle%
grain farm        21015.5      16         0       0      0
bakery            12787.1      36        41       0     16
fishery            2245.2       4         0       0      0
salt pan           1453.6       6         0       0      0
salter             1055.3      30        13       6     47
sheep pasture       344.2      30         0       0      0
weaver              250.9      32         8       1     55
spinner             394.4      36         5      12     45
iron mine           160.5      49         0       0      3
bloomery              2.5      12         0       3     85
smithy               76.1      54         0       1     44
coal pit             77.4      66         0       0     30
coke furnace         75.6      44         5       3     48
trapper              42.3      80         0       0      8
woodcutter          293.0      81         0       0      0
rock-salt mine      184.0      48         0       0      1
basket met by value, food left out: 56.9%
work: farming and fishing 29%, industry mining and forestry 50%, services and carrying 21%
spending of those who work: food 74%, salt 5.9%, cloth 12.0%, tools 2.3%, services 6.2%
spending of owners: food 51%, salt 3.5%, cloth 23.1%, tools 4.8%, services 18.0%
coin a head held by: those who work 90.5, owners 10.9, markets 6.1, markets' debts -30.9, workshops 21.6, traders 72.6, town chests 0.0, lords and realm 12.8, abroad 46.7; all 230.4
coin a head spent by households a day: those who work 8.266, owners 2.179
made in a year at usual prices, x the first year: 4.15; coin struck so far, a head: 185.4
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           93   100    99    94      46532
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 76% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2584
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    97     0     0        435
    clover and winter roots, from 1705: 97% of them
weaver               38    78    60    42          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 48% of them
spinner              44    81    47     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 50% of them
iron mine            15     0     0     0        720
bloomery             47    46     4     0          -
    water-powered bellows, from 1560: 46% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1768
trapper              30     0     0     0        382
woodcutter           30     0     0     0       1402
rock-salt mine        7     0     0     0        552
from over the sea: grain              46.1 a day, listed at most 240.0 a day
from over the sea: salt               73.8 a day, listed at most 250.0 a day
from over the sea: salted fish         3.9 a day, listed at most 120.0 a day
from over the sea: wool                6.4 a day, listed at most 90.0 a day
from over the sea: cloth             319.5 a day, listed at most 180.0 a day
from over the sea: furs                2.5 a day, listed at most 45.0 a day
from over the sea: timber             49.7 a day, listed at most 270.0 a day
```
