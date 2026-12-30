# R-043: Coin that follows output, coin to households, both, and shops that keep less, over deaths dated from sources; compare R-042

- Build: v0.30.359, commit 5706022
- Command: `tools/try-each.sh trials/living/a_coin_follows_output.toml trials/living/b_coin_to_households.toml trials/living/c_both.toml trials/living/d_idle_shops_keep_less.toml target/abl/diagnose.s15 --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 --towns all,small,large,upland,port,new packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml`

```text
== trials/living/a_coin_follows_output.toml

=== 1700 (4 worlds, last 10 years): 7361 people, food 95.8%, other needs 67.8%
each world, people (food met): 7207 (95.3%), 7126 (96.0%), 8014 (95.4%), 7097 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       6.9       2.8      16.1       4.2       0.0
people                            7361.1    1818.2    4049.6     330.0    4745.5    1493.3
people, x day 0                     1.96      1.72      1.49      0.66      1.48         -
food met %                          95.8      97.9      93.6      98.9      94.4      99.4
other needs met %                   67.8      76.8      57.5      80.0      61.4      88.5
missed for coin, % of meals          4.3       2.1       6.4       1.1       5.6       0.6
born per 1,000                      33.5      34.3      32.8      34.3      33.1      34.7
died of hunger                       4.1       2.0       6.2       1.0       5.4       0.6
died otherwise                      30.0      30.4      28.0      27.5      28.3      34.2
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 13.8      12.1      19.9      11.6      14.8      10.7
food price x                         1.8       2.2       1.6       2.9       1.5       1.3
other prices x                       2.5       2.3       2.5       2.2       2.4       2.8
coin a head: who work               66.0      72.8      53.5      76.8      59.9     102.7
owners                              16.7      18.7      17.9      12.2      18.4      16.5
markets                              9.3       9.6       9.8      10.0       9.9       8.6
markets' debts                     -18.5     -17.6     -17.2     -21.8     -17.4     -23.4
workshops                           36.8      55.5      23.4      73.0      30.4      54.8
town chests                          0.1       0.1       0.0       0.1       0.1       0.1
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.1, of sickness and calamity 4.5, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 89%, inn 92%, warehouses 82%, flood banks 95%, harbour works 48%, paving 52%, monastery 50%, cathedral 71%, canal cut 85%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.4%, crafts 90.0%, services 97.0%, owners 97.4%
meals missed, points of all meals, of each one's share of people: bakery 0.82 of 7, smithy 0.66 of 6, bloomery 0.61 of 6, salter 0.41 of 4, weaver 0.40 of 5, owners 0.39 of 15, spinner 0.25 of 4, domestic service 0.20 of 7, grain farm 0.13 of 26
owners in towns under 100: 2.1% of all people, fed 99.9%, takings buy 3.7 days' food, purse 13 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 3.8 days' food, purse 17 days'
owners in towns 300 to 1,000: 2.7% of all people, fed 96.3%, takings buy 1.7 days' food, purse 11 days'
owners in towns over 1,000: 4.9% of all people, fed 94.3%, takings buy 0.6 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7827.0      -        0        0      0    1.34
bread               0.0   5615.9      -        0        0      0    1.09
fresh fish          0.0   2182.3      -        0        0      6    2.87
salt              791.3   1038.5     71       29        0      1    1.05
salted fish         0.0    819.8      -        0        0      0    1.77
wool                0.0    205.2      -        0        0     18    4.10
cloth             353.3    238.8     58       31       11      6    3.60
yarn                0.0    175.9      -        0        0     46    2.40
iron ore            0.0     73.9      -        0        0      6    2.11
iron                0.0     36.9      -        0        0     24    1.72
tools              47.1     37.0     72       27        1      2    2.03
furs                0.0     24.3      -        0        0     83    0.37
timber              0.0    136.8      -        0        0      0    1.70
workshop           made/d  hands% per head%  input%  idle%
grain farm         7819.8      62         0       0      0
bakery             5600.9      71        14       0      9
fishery            2182.8       5         0       0      0
salt pan            928.3      56         0       0      3
salter              813.7      51        15       7     25
sheep pasture       204.2      49         0       0      0
weaver              138.9      49        15      17     15
spinner             175.2      42         6      21     29
iron mine            73.5      77         0       0      4
bloomery             36.1      54         0      10     34
smithy               35.9      63         0       3     31
trapper              24.3      93         0       0      0
woodcutter          136.5      92         0       0      0
rock-salt mine      106.9      91         0       0      2
basket met by value, food left out: 64.2%
work: farming and fishing 36%, industry mining and forestry 36%, services and carrying 28%
spending of those who work: food 70%, salt 4.1%, cloth 17.0%, tools 2.7%, services 6.3%
spending of owners: food 37%, salt 2.9%, cloth 33.3%, tools 6.0%, services 20.4%
coin a head held by: those who work 66.3, owners 16.7, markets 9.3, markets' debts -18.7, workshops 36.8, traders 60.8, town chests 0.1, lords and realm 9.1, abroad 61.1; all 241.4
coin a head spent by households a day: those who work 9.849, owners 3.276
made in a year at usual prices, x the first year: 1.89; coin struck so far, a head: 122.0
coin Gini: everyone 0.75, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    94     0      35617
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2553
salt pan             14    75     0     0       1391
    iron evaporation pans, from 1580: 75% of them
sheep pasture        16     0     0     0        483
    clover and winter roots, from 1705: 0% of them
weaver               25    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    64     0     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        802
bloomery             44    49     0     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        384
woodcutter           31     0     0     0       1432
rock-salt mine        6     0     0     0        476
from over the sea: grain               5.4 a day, listed at most 240.0 a day
from over the sea: salt                1.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth              98.4 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8226 people, food 95.5%, other needs 66.7%
each world, people (food met): 7845 (94.6%), 8007 (96.2%), 8877 (95.8%), 8173 (95.5%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.8       6.9       2.8      16.1       4.2       0.0
people                            8225.7    1969.9    4554.8     274.0    5218.2    1701.1
people, x day 0                     2.19      1.87      1.68      0.54      1.63         -
food met %                          95.5      98.1      93.3      99.0      94.1      99.5
other needs met %                   66.7      79.6      55.4      83.9      59.2      91.8
missed for coin, % of meals          4.5       1.9       6.7       1.0       5.9       0.5
born per 1,000                      33.5      34.4      32.7      34.7      33.0      34.9
died of hunger                       4.3       1.8       6.5       1.0       5.8       0.4
died otherwise                      25.7      25.9      25.6      25.5      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.7      14.9      28.0      13.7      20.5      15.4
food price x                         1.8       2.3       1.5       3.1       1.5       1.3
other prices x                       1.9       1.9       1.9       2.0       1.9       2.1
coin a head: who work               78.1     100.4      55.0      99.6      63.1     145.6
owners                              12.9      12.5      14.4      14.8      14.1      15.6
markets                             13.4       9.3      19.2      10.3      17.8       7.4
markets' debts                     -21.2     -21.7     -16.7     -42.5     -17.5     -36.0
workshops                           34.2      55.5      21.8      81.5      27.9      51.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.2, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 92%, inn 94%, warehouses 87%, flood banks 97%, harbour works 51%, paving 55%, monastery 53%, cathedral 78%, canal cut 91%, station 0%, quarantine of ships and houses 97%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 89.5%, services 97.6%, owners 97.2%
meals missed, points of all meals, of each one's share of people: bakery 0.79 of 8, smithy 0.72 of 6, weaver 0.62 of 6, spinner 0.44 of 4, owners 0.41 of 15, bloomery 0.41 of 4, salter 0.35 of 3, coke furnace 0.18 of 2, domestic service 0.12 of 7
owners in towns under 100: 1.6% of all people, fed 99.8%, takings buy 3.4 days' food, purse 12 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.9%, takings buy 4.4 days' food, purse 23 days'
owners in towns 300 to 1,000: 2.2% of all people, fed 95.5%, takings buy 1.7 days' food, purse 10 days'
owners in towns over 1,000: 5.9% of all people, fed 94.9%, takings buy 0.8 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9756.8      -        0        0      0    1.16
bread               0.0   6556.9      -        0        0      0    0.95
fresh fish          0.0   2132.4      -        0        0      6    3.16
salt              884.2   1079.3     67       32        0      1    1.08
salted fish         0.0    814.1      -        0        0      0    1.88
wool                0.0    287.7      -        0        0      3    2.65
cloth             394.8    311.1     63       35        2      2    2.44
yarn                0.0    272.2      -        0        0     33    1.63
iron ore            0.0     84.0      -        0        0      5    2.10
iron                0.0     41.8      -        0        0     21    1.40
tools              52.6     41.9     69       29        2      1    1.69
coal                0.0     33.7      -        0        0     39    0.86
furs                0.0     29.0      -        0        0     80    0.35
timber              0.0    109.1      -        0        0      0    1.61
workshop           made/d  hands% per head%  input%  idle%
grain farm         9742.2      56         0       0      0
bakery             6542.9      61        21       0     11
fishery            2130.2       7         0       0      0
salt pan            970.9      49         0       0      3
salter              802.8      45        19       7     27
sheep pasture       284.2      47         0       0      0
weaver              199.7      59        14       3     18
spinner             270.9      52         6       5     34
iron mine            83.4      74         0       0      3
bloomery              7.8      31         0       5     64
smithy               41.0      64         0       3     31
coal pit             32.7      73         0       0     25
coke furnace         32.9      52         4       4     40
trapper              28.9      91         0       0      3
woodcutter          108.8      93         0       0      0
rock-salt mine      102.8      79         0       0      1
basket met by value, food left out: 65.1%
work: farming and fishing 35%, industry mining and forestry 38%, services and carrying 27%
spending of those who work: food 73%, salt 4.7%, cloth 13.5%, tools 2.5%, services 6.7%
spending of owners: food 43%, salt 3.1%, cloth 26.5%, tools 5.4%, services 21.9%
coin a head held by: those who work 77.8, owners 13.0, markets 13.6, markets' debts -21.3, workshops 34.2, traders 62.1, town chests 0.1, lords and realm 9.4, abroad 47.3; all 236.3
coin a head spent by households a day: those who work 8.992, owners 2.777
made in a year at usual prices, x the first year: 2.12; coin struck so far, a head: 133.5
coin Gini: everyone 0.73, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    96    71      36298
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 71% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2553
salt pan             14    78     0     0       1391
    iron evaporation pans, from 1580: 78% of them
sheep pasture        16    83     0     0        483
    clover and winter roots, from 1705: 83% of them
weaver               28    84    39     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 40% of them
    power looms, from 1805: 0% of them
spinner              42    69     0     0          -
    treadle spinning wheel, from 1535: 69% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        802
bloomery             45    54     1     0          -
    water-powered bellows, from 1560: 54% of them
    coke blast, from 1740: 1% of them
coal pit              9     0     0     0       1159
trapper              31     0     0     0        391
woodcutter           31     0     0     0       1432
rock-salt mine        6     0     0     0        476
from over the sea: grain              10.2 a day, listed at most 240.0 a day
from over the sea: salt                3.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                3.2 a day, listed at most 90.0 a day
from over the sea: cloth             110.2 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9548 people, food 95.0%, other needs 61.5%
each world, people (food met): 9091 (94.8%), 9434 (95.5%), 10268 (94.7%), 9400 (95.0%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.0       9.7       2.8      23.8       5.7       0.0
people                            9548.4    2042.6    5631.9     292.0    6372.7    1873.9
people, x day 0                     2.54      1.94      2.08      0.59      1.99         -
food met %                          95.0      98.0      92.6      99.3      93.4      99.5
other needs met %                   61.5      82.2      45.2      89.1      50.4      92.5
missed for coin, % of meals          5.0       2.0       7.4       0.7       6.6       0.5
born per 1,000                      33.3      34.3      32.5      34.4      32.8      34.8
died of hunger                       4.8       1.9       7.1       0.6       6.3       0.5
died otherwise                      25.0      24.7      24.9      24.3      24.8      25.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.2      14.0      31.4      12.9      22.6      13.7
food price x                         1.9       2.4       1.6       2.7       1.6       1.4
other prices x                       1.9       1.8       1.9       1.9       1.9       2.0
coin a head: who work               90.3     125.7      56.7     138.5      68.7     166.8
owners                              12.0      14.0       9.6      12.9       9.9      17.8
markets                              6.8       8.3       7.0       8.5       7.3       5.8
markets' debts                     -29.3     -31.0     -21.4     -44.1     -22.7     -51.8
workshops                           32.1      53.4      18.9      76.8      24.6      52.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.6, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 94%, inn 95%, warehouses 90%, flood banks 98%, harbour works 57%, paving 59%, monastery 57%, cathedral 83%, canal cut 94%, station 0%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.5%, services 98.0%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.89 of 15, smithy 0.87 of 7, bakery 0.71 of 8, weaver 0.58 of 6, bloomery 0.47 of 6, salter 0.47 of 5, spinner 0.42 of 5, coke furnace 0.16 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.4% of all people, fed 99.7%, takings buy 3.7 days' food, purse 12 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 4.9 days' food, purse 27 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 96.7%, takings buy 1.9 days' food, purse 10 days'
owners in towns over 1,000: 6.6% of all people, fed 87.6%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11913.8      -        0        0      0    1.14
bread               0.0   7158.9      -        0        0      0    0.93
fresh fish          0.0   2133.7      -        0        0      4    3.45
salt             1026.4   1201.1     63       37        0      1    1.03
salted fish         0.0    842.0      -        0        0      1    2.05
wool                0.0    304.4      -        0        0      3    2.82
cloth             458.3    333.9     57       43        0      1    2.18
yarn                0.0    334.0      -        0        0     29    1.76
iron ore            0.0     91.6      -        0        0      5    2.07
iron                0.0     45.5      -        0        0     18    1.43
tools              61.1     45.3     62       38        0      1    1.68
coal                0.0     38.3      -        0        0     32    0.87
furs                0.0     18.1      -        0        0     89    0.38
timber              0.0     92.0      -        0        0      0    1.78
workshop           made/d  hands% per head%  input%  idle%
grain farm        11903.6      46         0       0      0
bakery             7167.7      57        22       0     14
fishery            2130.8       8         0       0      0
salt pan           1075.4      46         0       0      2
salter              830.4      44        17       5     33
sheep pasture       302.5      41         0       0      0
weaver              219.7      58        11       2     23
spinner             328.8      48         5       5     39
iron mine            90.7      72         0       0      1
bloomery              7.0      27         0       7     65
smithy               44.5      68         0       0     31
coal pit             37.3      84         0       0     14
coke furnace         37.1      63         3       8     26
trapper              17.9      93         0       0      0
woodcutter           91.6      93         0       0      0
rock-salt mine      117.8      78         0       0      1
basket met by value, food left out: 59.5%
work: farming and fishing 33%, industry mining and forestry 44%, services and carrying 23%
spending of those who work: food 72%, salt 5.1%, cloth 14.0%, tools 2.6%, services 6.5%
spending of owners: food 46%, salt 3.2%, cloth 26.1%, tools 5.4%, services 19.0%
coin a head held by: those who work 90.3, owners 12.1, markets 6.8, markets' debts -29.6, workshops 32.1, traders 58.4, town chests 0.1, lords and realm 10.6, abroad 53.7; all 234.3
coin a head spent by households a day: those who work 8.905, owners 2.409
made in a year at usual prices, x the first year: 2.44; coin struck so far, a head: 145.3
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    97    90      37090
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 86% of them
    reapers, from 1855: 0% of them
bakery               44    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2541
salt pan             14    82     0     0       1391
    iron evaporation pans, from 1580: 82% of them
sheep pasture        15    90     0     0        451
    clover and winter roots, from 1705: 90% of them
weaver               31    82    58     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 0% of them
spinner              43    74    32     0          -
    treadle spinning wheel, from 1535: 73% of them
    spinning jenny and water frame, from 1770: 33% of them
iron mine            15     0     0     0        731
bloomery             45    54     7     0          -
    water-powered bellows, from 1560: 54% of them
    coke blast, from 1740: 7% of them
coal pit             10     0     0     0       1331
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1416
rock-salt mine        6     0     0     0        476
from over the sea: grain               3.5 a day, listed at most 240.0 a day
from over the sea: salt                5.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth             111.4 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 12302 people, food 95.1%, other needs 60.8%
each world, people (food met): 11669 (94.8%), 11992 (95.7%), 13182 (94.7%), 12363 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.0       9.7       2.8      23.8       5.7       0.0
people                           12301.8    2427.7    7377.0     348.5    8389.0    2497.1
people, x day 0                     3.27      2.30      2.72      0.72      2.62         -
food met %                          95.1      98.3      92.7      98.8      93.5      99.2
other needs met %                   60.8      85.8      42.8      88.6      48.6      91.9
missed for coin, % of meals          4.9       1.7       7.3       1.2       6.5       0.8
born per 1,000                      33.4      34.5      32.7      34.6      32.9      34.8
died of hunger                       4.5       1.5       6.7       1.1       5.9       0.7
died otherwise                      23.4      23.6      23.3      23.2      23.4      23.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.8      15.7      37.5      12.3      26.7      17.9
food price x                         2.1       2.7       1.6       3.0       1.7       1.6
other prices x                       1.6       1.6       1.5       1.6       1.6       1.6
coin a head: who work               93.1     140.5      51.8     145.9      67.7     177.4
owners                              12.1      19.0       6.8      15.4       8.2      20.7
markets                              4.6       8.3       3.3      11.2       3.8       4.6
markets' debts                     -36.9     -47.2     -22.5     -54.8     -26.2     -68.9
workshops                           27.5      48.0      16.7      70.1      21.3      42.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.9, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 98%, warehouses 94%, flood banks 98%, harbour works 64%, paving 59%, monastery 55%, cathedral 89%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.6%, services 98.1%, owners 94.4%
meals missed, points of all meals, of each one's share of people: smithy 0.84 of 7, owners 0.84 of 15, bloomery 0.73 of 7, bakery 0.56 of 8, weaver 0.45 of 5, salter 0.45 of 5, spinner 0.38 of 5, coke furnace 0.26 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.5% of all people, fed 99.4%, takings buy 3.1 days' food, purse 12 days'
owners in towns 100 to 300: 5.9% of all people, fed 99.8%, takings buy 4.3 days' food, purse 24 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 99.3%, takings buy 2.2 days' food, purse 11 days'
owners in towns over 1,000: 6.5% of all people, fed 87.5%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16111.7      -        0        0      0    1.14
bread               0.0   9323.5      -        0        0      0    0.92
fresh fish          0.0   2192.4      -        0        0      5    3.95
salt             1322.3   1461.3     61       39        0      1    1.00
salted fish         0.0    940.4      -        0        0      0    2.27
wool                0.0    334.2      -        0        0      3    2.53
cloth             590.4    448.9     58       42        0      1    1.67
yarn                0.0    372.4      -        0        0     17    1.67
iron ore            0.0    121.9      -        0        0      2    1.67
iron                0.0     61.0      -        0        0     12    1.15
tools              78.7     60.9     63       37        0      0    1.30
coal                0.0     58.7      -        0        0     18    0.87
furs                0.0     24.3      -        0        0     85    0.37
timber              0.0    112.1      -        0        0      0    1.60
workshop           made/d  hands% per head%  input%  idle%
grain farm        16092.9      29         0       0      0
bakery             9324.7      50        28       0     15
fishery            2190.0       4         0       0      0
salt pan           1269.2      25         0       0      1
salter              929.0      39        14       6     39
sheep pasture       330.1      33         0       0      1
weaver              234.9      51         6       0     39
spinner             365.6      48         3       8     39
iron mine           120.2      67         0       0      1
bloomery              2.9      16         0       0     84
smithy               59.6      69         0       0     29
coal pit             57.4      83         0       0     14
coke furnace         56.4      60         3       0     36
trapper              23.9      93         0       0      0
woodcutter          111.6      93         0       0      0
rock-salt mine      170.8      72         0       0      2
basket met by value, food left out: 59.6%
work: farming and fishing 33%, industry mining and forestry 46%, services and carrying 21%
spending of those who work: food 73%, salt 5.5%, cloth 12.1%, tools 2.2%, services 6.8%
spending of owners: food 50%, salt 3.4%, cloth 23.1%, tools 4.7%, services 19.2%
coin a head held by: those who work 93.1, owners 12.2, markets 4.5, markets' debts -37.4, workshops 27.4, traders 75.0, town chests 0.1, lords and realm 12.5, abroad 45.5; all 233.0
coin a head spent by households a day: those who work 8.473, owners 2.208
made in a year at usual prices, x the first year: 3.17; coin struck so far, a head: 168.0
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    98    95      43779
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 0% of them
bakery               45    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2541
salt pan             14    92     0     0       1391
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    93     0     0        451
    clover and winter roots, from 1705: 93% of them
weaver               35    78    61    45          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 48% of them
spinner              44    78    46     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 49% of them
iron mine            15     0     0     0        730
bloomery             45    54     8     0          -
    water-powered bellows, from 1560: 54% of them
    coke blast, from 1740: 8% of them
coal pit             11     0     0     0       1572
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1415
rock-salt mine        8     0     0     0        585
from over the sea: grain               4.5 a day, listed at most 240.0 a day
from over the sea: salt               17.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth             205.3 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 14075 people, food 95.1%, other needs 58.9%
each world, people (food met): 13234 (95.1%), 13822 (95.4%), 15073 (94.9%), 14170 (95.1%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.0       9.7       2.8      23.8       5.7       0.0
people                           14074.9    2512.5    8718.5     378.0    9797.4    2843.9
people, x day 0                     3.74      2.38      3.22      0.78      3.06         -
food met %                          95.1      98.5      92.9      98.9      93.6      99.2
other needs met %                   58.9      87.4      40.5      89.8      46.2      92.2
missed for coin, % of meals          4.9       1.5       7.1       1.1       6.4       0.8
born per 1,000                      33.4      34.6      32.7      34.7      32.9      34.8
died of hunger                       4.5       1.3       6.6       1.0       5.9       0.7
died otherwise                      21.5      22.0      21.2      22.8      21.4      21.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 23.6      15.7      38.2      11.6      27.4      19.5
food price x                         2.1       2.7       1.6       2.8       1.7       1.6
other prices x                       1.6       1.6       1.6       1.6       1.6       1.6
coin a head: who work               96.3     159.1      51.1     179.6      67.7     188.0
owners                              12.2      20.7       6.4      14.8       7.8      22.4
markets                              3.6       7.3       2.4      11.0       2.9       4.2
markets' debts                     -41.3     -56.3     -24.5     -64.3     -28.8     -78.3
workshops                           25.3      46.6      15.7      67.2      19.7      38.2
town chests                          0.0       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.5, otherwise 21.0
people living where it stands: wells 99%, chapel 99%, quay 99%, market hall 97%, inn 98%, warehouses 96%, flood banks 99%, harbour works 73%, paving 64%, monastery 58%, cathedral 91%, canal cut 97%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 85%
food met by living: land 99.7%, crafts 91.2%, services 98.1%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.90 of 15, smithy 0.87 of 8, bloomery 0.73 of 7, bakery 0.54 of 8, salter 0.45 of 5, weaver 0.45 of 5, spinner 0.34 of 5, coke furnace 0.24 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.4% of all people, fed 99.5%, takings buy 3.5 days' food, purse 13 days'
owners in towns 100 to 300: 5.1% of all people, fed 99.8%, takings buy 5.8 days' food, purse 39 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 99.4%, takings buy 6.0 days' food, purse 42 days'
owners in towns over 1,000: 7.5% of all people, fed 88.3%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  19377.3      -        0        0      0    1.03
bread               0.0  10871.5      -        0        0      0    0.81
fresh fish          0.0   2214.1      -        0        0      5    4.20
salt             1512.9   1565.8     59       41        0      0    0.99
salted fish         0.0    946.3      -        0        0      0    2.35
wool                0.0    332.3      -        0        0      3    2.64
cloth             675.5    501.2     56       44        0      1    1.63
yarn                0.0    374.4      -        0        0     15    1.76
iron ore            0.0    142.4      -        0        0      2    1.78
iron                0.0     70.3      -        0        0     12    1.19
tools              90.1     68.5     61       39        0      0    1.28
coal                0.0     69.2      -        0        0     17    0.83
furs                0.0     22.9      -        0        0     83    0.37
timber              0.0    126.9      -        0        0      0    1.61
workshop           made/d  hands% per head%  input%  idle%
grain farm        19353.4      23         0       0      0
bakery            10875.7      45        34       0     14
fishery            2209.7       4         0       0      0
salt pan           1334.9      16         0       0      1
salter              933.2      35        15       6     43
sheep pasture       327.2      32         0       0      1
weaver              232.2      47         6       0     44
spinner             365.1      47         3      10     38
iron mine           140.6      61         0       0      1
bloomery              3.2      14         0       1     85
smithy               67.2      69         0       0     28
coal pit             67.5      83         0       0     14
coke furnace         65.5      57         4       2     36
trapper              22.0      94         0       0      0
woodcutter          126.1      93         0       0      0
rock-salt mine      175.7      66         0       0      1
basket met by value, food left out: 57.7%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 21%
spending of those who work: food 72%, salt 6.1%, cloth 12.6%, tools 2.3%, services 6.5%
spending of owners: food 49%, salt 3.6%, cloth 23.8%, tools 4.8%, services 18.7%
coin a head held by: those who work 96.3, owners 12.4, markets 3.6, markets' debts -41.8, workshops 25.2, traders 77.4, town chests 0.0, lords and realm 12.7, abroad 45.4; all 231.1
coin a head spent by households a day: those who work 7.902, owners 2.064
made in a year at usual prices, x the first year: 3.61; coin struck so far, a head: 176.8
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           89   100    98    95      44768
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 92% of them
    seed drills, from 1780: 96% of them
    reapers, from 1855: 76% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2541
salt pan             14    92     0     0       1391
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    93     0     0        451
    clover and winter roots, from 1705: 93% of them
weaver               36    79    63    46          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 65% of them
    power looms, from 1805: 51% of them
spinner              44    80    50     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            15     0     0     0        730
bloomery             45    53     8     0          -
    water-powered bellows, from 1560: 53% of them
    coke blast, from 1740: 8% of them
coal pit             11     0     0     0       1583
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1415
rock-salt mine        8     0     0     0        585
from over the sea: grain               8.1 a day, listed at most 240.0 a day
from over the sea: salt               51.6 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth             258.3 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/living/b_coin_to_households.toml

=== 1700 (4 worlds, last 10 years): 6889 people, food 96.1%, other needs 68.4%
each world, people (food met): 7060 (95.4%), 7150 (95.9%), 6784 (96.6%), 6562 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           4.0       6.9       4.1      18.8       3.5       0.0
people                            6888.9    1499.0    3927.6     264.1    4680.6    1462.3
people, x day 0                     1.83      1.42      1.45      0.52      1.46         -
food met %                          96.1      99.0      93.7      98.9      94.5      99.5
other needs met %                   68.4      80.8      57.1      75.8      60.3      87.3
missed for coin, % of meals          3.9       1.0       6.3       1.1       5.5       0.5
born per 1,000                      33.6      34.7      32.8      34.7      33.1      34.8
died of hunger                       3.9       0.9       6.3       1.1       5.5       0.5
died otherwise                      34.8      31.7      34.4      29.5      34.0      39.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 14.0      12.0      20.2      12.5      14.8      11.5
food price x                         1.6       2.0       1.5       2.5       1.5       1.2
other prices x                       2.4       2.3       2.4       2.3       2.3       2.6
coin a head: who work               64.6      73.5      54.8      63.9      57.2      92.9
owners                              17.9      15.8      21.1      12.1      19.5      14.8
markets                             13.4       9.6      17.4       7.3      15.8       9.0
markets' debts                     -15.9     -17.2     -15.4     -26.4     -16.0     -17.7
workshops                           38.0      61.1      24.3      76.2      30.7      54.0
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 9.3, otherwise 25.5
people living where it stands: wells 97%, chapel 97%, quay 95%, market hall 88%, inn 90%, warehouses 83%, flood banks 94%, harbour works 53%, paving 50%, monastery 49%, cathedral 67%, canal cut 82%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 90.2%, services 97.2%, owners 98.0%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 7, smithy 0.60 of 5, bloomery 0.50 of 5, salter 0.44 of 4, weaver 0.42 of 5, owners 0.31 of 15, spinner 0.29 of 4, domestic service 0.19 of 7, grain farm 0.10 of 27
owners in towns under 100: 2.4% of all people, fed 99.8%, takings buy 4.1 days' food, purse 22 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 3.1 days' food, purse 11 days'
owners in towns 300 to 1,000: 2.3% of all people, fed 96.8%, takings buy 1.9 days' food, purse 9 days'
owners in towns over 1,000: 5.1% of all people, fed 95.6%, takings buy 1.0 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7449.5      -        0        0      0    1.23
bread               0.0   5321.1      -        0        0      0    1.02
fresh fish          0.0   2088.6      -        0        0      7    2.46
salt              740.6    960.2     71       28        0      1    1.13
salted fish         0.0    773.5      -        0        0      0    1.68
wool                0.0    207.5      -        0        0     13    3.45
cloth             330.7    233.1     60       30       10      6    3.19
yarn                0.0    190.1      -        0        0     43    2.09
iron ore            0.0     68.9      -        0        0      9    2.23
iron                0.0     34.4      -        0        0     31    1.66
tools              44.1     34.4     71       24        5      4    2.16
furs                0.0     28.6      -        0        0     81    0.36
timber              0.0    129.1      -        0        0      0    1.67
workshop           made/d  hands% per head%  input%  idle%
grain farm         7440.3      62         0       0      0
bakery             5312.5      72        13       0      9
fishery            2089.1       6         0       0      0
salt pan            850.6      53         0       0      4
salter              766.2      54        12       8     24
sheep pasture       205.8      55         0       0      0
weaver              143.2      56        14      13     12
spinner             189.9      47         6      16     29
iron mine            68.6      79         0       0      4
bloomery             34.2      49         0       9     40
smithy               33.2      61         0       5     32
trapper              28.5      93         0       0      1
woodcutter          128.8      93         0       0      0
rock-salt mine      106.6      88         0       0      2
basket met by value, food left out: 65.4%
work: farming and fishing 36%, industry mining and forestry 34%, services and carrying 30%
spending of those who work: food 71%, salt 4.2%, cloth 15.5%, tools 2.8%, services 6.5%
spending of owners: food 38%, salt 3.0%, cloth 30.8%, tools 6.2%, services 22.3%
coin a head held by: those who work 64.6, owners 17.9, markets 13.4, markets' debts -16.1, workshops 38.0, traders 56.8, town chests 0.1, lords and realm 7.7, abroad 58.7; all 241.1
coin a head spent by households a day: those who work 9.737, owners 3.318
made in a year at usual prices, x the first year: 1.76; coin struck so far, a head: 113.5
coin Gini: everyone 0.75, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           71   100    96     0      32421
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2449
salt pan             12    84     0     0       1276
    iron evaporation pans, from 1580: 84% of them
sheep pasture        17     0     0     0        516
    clover and winter roots, from 1705: 0% of them
weaver               25    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    59     0     0          -
    treadle spinning wheel, from 1535: 59% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        859
bloomery             43    46     0     0          -
    water-powered bellows, from 1560: 46% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        397
woodcutter           31     0     0     0       1480
rock-salt mine        6     0     0     0        449
from over the sea: grain               6.5 a day, listed at most 240.0 a day
from over the sea: salt                1.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth              88.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7760 people, food 95.7%, other needs 67.2%
each world, people (food met): 8099 (94.6%), 8160 (95.8%), 7268 (96.8%), 7513 (95.5%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.9      10.4       5.6      28.0       8.0       0.0
people                            7760.1    1489.5    4663.7     247.0    5386.8    1607.0
people, x day 0                     2.06      1.41      1.72      0.49      1.67         -
food met %                          95.7      99.2      93.4      99.3      94.1      99.4
other needs met %                   67.2      87.5      54.1      85.0      57.9      90.5
missed for coin, % of meals          4.3       0.8       6.7       0.7       5.9       0.6
born per 1,000                      33.5      34.8      32.7      34.7      33.0      34.7
died of hunger                       4.3       0.7       6.6       0.7       5.9       0.6
died otherwise                      25.6      25.7      25.6      25.6      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.3      13.5      29.5      13.6      21.1      14.2
food price x                         1.8       2.4       1.5       2.9       1.5       1.3
other prices x                       2.1       2.1       2.0       2.1       2.0       2.2
coin a head: who work               83.5     126.2      59.4     105.8      66.5     133.2
owners                              11.1      14.7      10.1      12.9      10.0      13.3
markets                             10.6       9.3      13.6       7.2      12.4       7.9
markets' debts                     -19.9     -26.7     -16.2     -39.3     -17.4     -28.7
workshops                           35.3      64.0      21.2      76.8      26.9      53.7
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 97%, market hall 91%, inn 92%, warehouses 88%, flood banks 96%, harbour works 57%, paving 55%, monastery 52%, cathedral 73%, canal cut 88%, station 0%, quarantine of ships and houses 96%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.1%, services 98.1%, owners 96.5%
meals missed, points of all meals, of each one's share of people: bakery 0.78 of 8, smithy 0.68 of 6, weaver 0.64 of 6, owners 0.54 of 15, spinner 0.43 of 4, salter 0.39 of 4, bloomery 0.37 of 4, coke furnace 0.12 of 2, domestic service 0.09 of 6
owners in towns under 100: 2.0% of all people, fed 99.8%, takings buy 3.6 days' food, purse 13 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 3.6 days' food, purse 15 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 99.7%, takings buy 2.6 days' food, purse 13 days'
owners in towns over 1,000: 6.6% of all people, fed 92.0%, takings buy 0.5 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9139.2      -        0        0      0    1.22
bread               0.0   5952.7      -        0        0      0    0.98
fresh fish          0.0   2081.5      -        0        0      6    3.04
salt              834.2   1043.0     68       32        0      1    1.15
salted fish         0.0    794.8      -        0        0      0    1.88
wool                0.0    283.7      -        0        0      2    2.51
cloth             372.5    290.5     63       37        1      1    2.34
yarn                0.0    257.9      -        0        0     32    1.62
iron ore            0.0     77.7      -        0        0      6    2.59
iron                0.0     38.8      -        0        0     28    1.62
tools              49.7     38.6     67       33        1      2    2.06
coal                0.0     27.6      -        0        0     44    0.88
furs                0.0     28.0      -        0        0     76    0.33
timber              0.0     93.9      -        0        0      0    1.72
workshop           made/d  hands% per head%  input%  idle%
grain farm         9132.6      53         0       0      0
bakery             5944.9      65        18       0     12
fishery            2080.2       5         0       0      0
salt pan            918.6      51         0       0      4
salter              785.3      51        13       7     28
sheep pasture       282.2      49         0       0      0
weaver              193.6      61        11       2     20
spinner             257.1      57         4       4     33
iron mine            77.0      72         0       0      3
bloomery             11.6      35         0       8     56
smithy               37.4      62         0       1     36
coal pit             27.0      80         0       0     19
coke furnace         26.0      50         4      10     37
trapper              27.8      92         0       0      2
woodcutter           93.6      94         0       0      0
rock-salt mine      121.2      78         0       0      1
basket met by value, food left out: 65.1%
work: farming and fishing 35%, industry mining and forestry 39%, services and carrying 26%
spending of those who work: food 71%, salt 5.0%, cloth 13.5%, tools 3.2%, services 6.9%
spending of owners: food 43%, salt 3.3%, cloth 26.3%, tools 6.6%, services 20.3%
coin a head held by: those who work 83.9, owners 11.1, markets 10.4, markets' debts -20.2, workshops 35.2, traders 51.3, town chests 0.1, lords and realm 10.1, abroad 50.2; all 232.0
coin a head spent by households a day: those who work 9.186, owners 2.651
made in a year at usual prices, x the first year: 1.99; coin struck so far, a head: 123.0
coin Gini: everyone 0.73, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    98    74      32124
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 74% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2413
salt pan             12    84     0     0       1276
    iron evaporation pans, from 1580: 84% of them
sheep pasture        16    82     0     0        477
    clover and winter roots, from 1705: 82% of them
weaver               27    83    41     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 41% of them
    power looms, from 1805: 0% of them
spinner              41    62     0     0          -
    treadle spinning wheel, from 1535: 62% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        765
bloomery             44    47     2     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 2% of them
coal pit              8     0     0     0       1083
trapper              30     0     0     0        391
woodcutter           30     0     0     0       1461
rock-salt mine        7     0     0     0        489
from over the sea: grain               3.5 a day, listed at most 240.0 a day
from over the sea: salt                1.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth              93.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8792 people, food 95.3%, other needs 62.0%
each world, people (food met): 9123 (94.6%), 9488 (95.6%), 8125 (95.6%), 8430 (95.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.9      12.5       5.6      31.5       8.7       0.0
people                            8791.8    1519.8    5617.6     251.2    6378.6    1654.5
people, x day 0                     2.33      1.44      2.07      0.49      1.99         -
food met %                          95.3      99.4      92.9      99.5      93.7      99.6
other needs met %                   62.0      90.7      45.6      88.3      50.7      92.7
missed for coin, % of meals          4.7       0.6       7.1       0.5       6.4       0.4
born per 1,000                      33.3      34.8      32.5      34.9      32.8      34.8
died of hunger                       4.7       0.5       7.1       0.5       6.3       0.4
died otherwise                      25.4      25.3      25.1      24.8      25.2      26.3
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.7      13.9      31.9      13.7      22.6      15.0
food price x                         1.9       2.4       1.5       2.5       1.5       1.4
other prices x                       2.0       2.0       2.0       1.9       1.9       2.2
coin a head: who work               93.8     153.4      58.6     143.0      70.2     169.3
owners                              11.9      17.7       9.3      14.5      10.0      16.4
markets                              7.2       8.5       7.3       7.4       7.3       6.3
markets' debts                     -30.2     -38.9     -23.2     -47.9     -24.5     -50.3
workshops                           32.7      63.3      18.8      73.6      24.5      53.8
town chests                          0.1       0.1       0.0       0.2       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 0.9, otherwise 24.5
people living where it stands: wells 98%, chapel 98%, quay 97%, market hall 93%, inn 94%, warehouses 91%, flood banks 96%, harbour works 63%, paving 61%, monastery 57%, cathedral 83%, canal cut 92%, station 0%, quarantine of ships and houses 98%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.7%, crafts 91.1%, services 98.0%, owners 94.1%
meals missed, points of all meals, of each one's share of people: owners 0.89 of 15, smithy 0.79 of 7, bakery 0.62 of 8, bloomery 0.50 of 6, weaver 0.50 of 5, salter 0.50 of 5, spinner 0.43 of 5, coke furnace 0.16 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.8% of all people, fed 99.8%, takings buy 3.8 days' food, purse 13 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.9%, takings buy 4.4 days' food, purse 22 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.8%, takings buy 3.5 days' food, purse 20 days'
owners in towns over 1,000: 6.9% of all people, fed 87.3%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10981.1      -        0        0      0    1.17
bread               0.0   6569.8      -        0        0      0    0.93
fresh fish          0.0   2045.6      -        0        0      4    3.31
salt              945.1   1096.7     63       37        0      1    1.10
salted fish         0.0    781.6      -        0        0      0    2.03
wool                0.0    295.9      -        0        0      1    2.56
cloth             422.0    313.2     58       42        0      1    2.15
yarn                0.0    324.0      -        0        0     30    1.61
iron ore            0.0     82.9      -        0        0      4    2.67
iron                0.0     41.3      -        0        0     26    1.65
tools              56.3     41.0     61       36        3      2    2.04
coal                0.0     35.2      -        0        0     35    0.92
furs                0.0     20.6      -        0        0     86    0.38
timber              0.0     93.0      -        0        0      0    1.83
workshop           made/d  hands% per head%  input%  idle%
grain farm        10976.1      48         0       0      0
bakery             6573.5      59        23       0     13
fishery            2042.3       7         0       0      0
salt pan            959.1      44         0       0      2
salter              774.2      45        14       4     34
sheep pasture       294.0      49         0       0      0
weaver              213.2      60         9       1     25
spinner             319.7      52         3       3     39
iron mine            82.2      71         0       0      1
bloomery              6.4      28         0       7     65
smithy               40.1      65         0       2     32
coal pit             34.5      88         0       0     11
coke furnace         33.7      59         3       6     31
trapper              20.4      93         0       0      1
woodcutter           92.7      94         0       0      0
rock-salt mine      129.8      69         0       0      1
basket met by value, food left out: 59.9%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 24%
spending of those who work: food 71%, salt 5.7%, cloth 13.6%, tools 3.1%, services 6.4%
spending of owners: food 46%, salt 3.6%, cloth 26.1%, tools 6.4%, services 18.1%
coin a head held by: those who work 93.9, owners 11.9, markets 7.2, markets' debts -30.3, workshops 32.6, traders 57.2, town chests 0.1, lords and realm 10.8, abroad 51.6; all 234.8
coin a head spent by households a day: those who work 8.796, owners 2.381
made in a year at usual prices, x the first year: 2.24; coin struck so far, a head: 137.3
coin Gini: everyone 0.73, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    99    92      34682
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 88% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2408
salt pan             12    89     0     0       1276
    iron evaporation pans, from 1580: 89% of them
sheep pasture        16    91     0     0        460
    clover and winter roots, from 1705: 91% of them
weaver               30    83    55     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 55% of them
    power looms, from 1805: 0% of them
spinner              42    65    32     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 33% of them
iron mine            16     0     0     0        718
bloomery             44    47     5     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 5% of them
coal pit              9     0     0     0       1231
trapper              30     0     0     0        388
woodcutter           30     0     0     0       1452
rock-salt mine        7     0     0     0        512
from over the sea: grain               1.4 a day, listed at most 240.0 a day
from over the sea: salt                5.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth              96.8 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11356 people, food 95.2%, other needs 61.0%
each world, people (food met): 11620 (94.7%), 12407 (95.3%), 10897 (95.6%), 10500 (95.4%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.9      12.5       5.6      31.5       8.7       0.0
people                           11356.0    2078.5    7118.2     342.8    8138.6    2159.4
people, x day 0                     3.01      1.97      2.62      0.68      2.54         -
food met %                          95.2      99.1      92.9      98.7      93.7      99.3
other needs met %                   61.0      90.9      43.3      89.3      49.3      91.7
missed for coin, % of meals          4.8       0.9       7.1       1.3       6.3       0.7
born per 1,000                      33.4      34.8      32.6      34.9      32.9      34.7
died of hunger                       4.5       0.7       6.7       1.1       5.9       0.7
died otherwise                      23.2      23.8      22.7      23.3      23.0      24.1
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.6      15.0      37.4      13.7      26.4      18.0
food price x                         2.0       2.7       1.6       2.8       1.7       1.5
other prices x                       1.7       1.7       1.6       1.5       1.6       1.7
coin a head: who work               94.0     153.0      54.8     143.3      68.5     169.8
owners                              11.1      18.5       7.1      14.1       8.2      16.9
markets                              4.7       9.1       3.2      10.3       3.9       5.6
markets' debts                     -34.4     -45.1     -23.6     -46.0     -26.2     -60.5
workshops                           28.3      52.2      16.7      62.6      21.7      44.2
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.7, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 95%, inn 95%, warehouses 92%, flood banks 97%, harbour works 69%, paving 63%, monastery 56%, cathedral 86%, canal cut 94%, station 97%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.8%, services 98.2%, owners 94.5%
meals missed, points of all meals, of each one's share of people: owners 0.82 of 15, smithy 0.79 of 7, bakery 0.63 of 8, bloomery 0.58 of 6, weaver 0.53 of 6, salter 0.48 of 5, spinner 0.38 of 4, coke furnace 0.23 of 3, domestic service 0.07 of 6
owners in towns under 100: 0.9% of all people, fed 99.5%, takings buy 3.7 days' food, purse 14 days'
owners in towns 100 to 300: 5.1% of all people, fed 99.8%, takings buy 3.9 days' food, purse 20 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 99.7%, takings buy 3.5 days' food, purse 17 days'
owners in towns over 1,000: 7.0% of all people, fed 88.5%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14774.9      -        0        0      0    1.17
bread               0.0   8653.7      -        0        0      0    0.93
fresh fish          0.0   2113.3      -        0        0      4    3.81
salt             1220.7   1358.4     62       38        0      0    0.97
salted fish         0.0    886.3      -        0        0      0    2.16
wool                0.0    320.3      -        0        0      1    2.33
cloth             545.0    416.8     58       42        0      0    1.64
yarn                0.0    356.7      -        0        0     25    1.46
iron ore            0.0    113.8      -        0        0      3    1.96
iron                0.0     56.7      -        0        0     23    1.22
tools              72.7     56.1     63       37        0      1    1.53
coal                0.0     52.3      -        0        0     25    0.89
furs                0.0     25.0      -        0        0     83    0.38
timber              0.0    109.1      -        0        0      0    1.61
workshop           made/d  hands% per head%  input%  idle%
grain farm        14752.5      30         0       0      0
bakery             8648.5      55        27       0     13
fishery            2110.4       2         0       0      0
salt pan           1172.5      25         0       0      1
salter              876.9      41        14       4     39
sheep pasture       317.1      42         0       0      1
weaver              225.0      52         5       0     39
spinner             349.5      49         3       4     42
iron mine           113.0      64         0       0      2
bloomery              4.8      20         0       1     79
smithy               55.1      68         0       0     30
coal pit             51.3      82         0       0     17
coke furnace         50.3      57         3       2     38
trapper              24.5      94         0       0      0
woodcutter          108.7      94         0       0      0
rock-salt mine      165.1      78         0       0      1
basket met by value, food left out: 59.7%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 73%, salt 5.7%, cloth 12.0%, tools 2.6%, services 6.7%
spending of owners: food 49%, salt 3.6%, cloth 23.0%, tools 5.3%, services 18.8%
coin a head held by: those who work 94.1, owners 11.1, markets 4.7, markets' debts -34.6, workshops 28.2, traders 70.3, town chests 0.1, lords and realm 12.2, abroad 45.2; all 231.3
coin a head spent by households a day: those who work 8.508, owners 2.203
made in a year at usual prices, x the first year: 2.91; coin struck so far, a head: 160.8
coin Gini: everyone 0.76, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    99    97      40056
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2408
salt pan             12    90     0     0       1276
    iron evaporation pans, from 1580: 90% of them
sheep pasture        16    93     0     0        460
    clover and winter roots, from 1705: 93% of them
weaver               32    84    58    44          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 48% of them
spinner              42    67    44     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 45% of them
iron mine            16     0     0     0        718
bloomery             44    47     8     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 8% of them
coal pit             11     0     0     0       1693
trapper              30     0     0     0        396
woodcutter           30     0     0     0       1452
rock-salt mine        8     0     0     0        568
from over the sea: grain               4.3 a day, listed at most 240.0 a day
from over the sea: salt               19.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth             184.3 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 12914 people, food 95.2%, other needs 58.8%
each world, people (food met): 13047 (94.6%), 14307 (95.6%), 12382 (95.5%), 11920 (95.2%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.9      12.5       5.6      31.5       8.7       0.0
people                           12914.0    2260.3    8193.0     356.0    9347.4    2460.7
people, x day 0                     3.43      2.14      3.02      0.72      2.91         -
food met %                          95.2      99.2      93.0      99.0      93.8      99.1
other needs met %                   58.8      91.2      40.4      89.0      46.7      90.8
missed for coin, % of meals          4.8       0.8       7.0       1.0       6.2       0.9
born per 1,000                      33.4      34.8      32.6      35.1      32.9      34.7
died of hunger                       4.6       0.7       6.7       1.0       6.0       0.8
died otherwise                      21.5      22.0      21.3      22.6      21.4      21.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.4      14.6      36.2      12.3      26.1      18.9
food price x                         2.1       2.8       1.6       2.6       1.7       1.6
other prices x                       1.7       1.7       1.7       1.5       1.7       1.8
coin a head: who work               97.6     165.9      54.2     143.6      69.8     179.1
owners                              11.3      20.3       6.7      12.1       8.0      18.3
markets                              4.3       7.3       3.4      10.0       3.7       4.7
markets' debts                     -37.1     -52.4     -23.4     -46.0     -26.9     -69.7
workshops                           26.2      50.4      15.7      62.3      20.3      39.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.4, otherwise 21.1
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 95%, inn 95%, warehouses 94%, flood banks 98%, harbour works 74%, paving 66%, monastery 60%, cathedral 89%, canal cut 95%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 80%
food met by living: land 99.8%, crafts 91.5%, services 98.1%, owners 93.9%
meals missed, points of all meals, of each one's share of people: owners 0.92 of 15, smithy 0.87 of 8, bloomery 0.57 of 7, bakery 0.56 of 8, weaver 0.47 of 5, salter 0.47 of 5, spinner 0.37 of 5, coke furnace 0.19 of 3, domestic service 0.07 of 6
owners in towns under 100: 0.7% of all people, fed 99.6%, takings buy 4.0 days' food, purse 14 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.8%, takings buy 5.7 days' food, purse 38 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 99.7%, takings buy 4.3 days' food, purse 26 days'
owners in towns over 1,000: 7.4% of all people, fed 87.9%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17429.4      -        0        0      0    1.09
bread               0.0   9861.1      -        0        0      0    0.86
fresh fish          0.0   2104.7      -        0        0      4    4.25
salt             1388.1   1448.2     59       41        0      0    1.01
salted fish         0.0    895.2      -        0        0      0    2.31
wool                0.0    336.9      -        0        0      2    2.40
cloth             619.8    460.3     56       44        0      0    1.66
yarn                0.0    380.8      -        0        0     22    1.56
iron ore            0.0    129.7      -        0        0      3    2.16
iron                0.0     63.6      -        0        0     22    1.34
tools              82.6     61.7     60       40        0      1    1.62
coal                0.0     60.6      -        0        0     23    0.94
furs                0.0     24.7      -        0        0     80    0.35
timber              0.0    115.9      -        0        0      0    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm        17411.9      25         0       0      0
bakery             9881.5      47        33       0     14
fishery            2100.8       2         0       0      0
salt pan           1212.7      17         0       0      1
salter              882.2      38        14       5     42
sheep pasture       332.5      39         0       0      2
weaver              236.0      49         6       0     41
spinner             372.2      49         3       6     40
iron mine           128.0      60         0       0      2
bloomery              3.7      19         0       5     75
smithy               60.1      67         0       0     31
coal pit             59.2      84         0       0     15
coke furnace         57.8      56         4       6     34
trapper              24.1      94         0       0      0
woodcutter          115.4      94         0       0      0
rock-salt mine      183.5      66         0       0      1
basket met by value, food left out: 57.5%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 22%
spending of those who work: food 72%, salt 6.2%, cloth 12.3%, tools 2.8%, services 6.4%
spending of owners: food 49%, salt 3.7%, cloth 23.2%, tools 5.6%, services 18.2%
coin a head held by: those who work 97.6, owners 11.4, markets 4.3, markets' debts -37.4, workshops 26.1, traders 71.5, town chests 0.1, lords and realm 12.0, abroad 45.1; all 230.6
coin a head spent by households a day: those who work 8.174, owners 2.108
made in a year at usual prices, x the first year: 3.29; coin struck so far, a head: 171.1
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    99    98      41507
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 73% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2408
salt pan             12    90     0     0       1276
    iron evaporation pans, from 1580: 90% of them
sheep pasture        16    95     0     0        460
    clover and winter roots, from 1705: 95% of them
weaver               32    83    58    46          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 49% of them
spinner              43    68    45     0          -
    treadle spinning wheel, from 1535: 67% of them
    spinning jenny and water frame, from 1770: 46% of them
iron mine            16     0     0     0        718
bloomery             44    47     9     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 9% of them
coal pit             12     0     0     0       1890
trapper              30     0     0     0        396
woodcutter           30     0     0     0       1452
rock-salt mine        8     0     0     0        617
from over the sea: grain               5.2 a day, listed at most 240.0 a day
from over the sea: salt               46.4 a day, listed at most 250.0 a day
from over the sea: salted fish         1.3 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth             214.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/living/c_both.toml

=== 1700 (4 worlds, last 10 years): 6803 people, food 96.1%, other needs 70.1%
each world, people (food met): 7060 (95.4%), 6339 (96.5%), 7250 (96.2%), 6562 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           3.6       8.0       0.0      15.9       2.6       0.0
people                            6802.7    1547.2    3774.7     259.2    4436.6    1480.8
people, x day 0                     1.81      1.47      1.39      0.51      1.38         -
food met %                          96.1      98.7      94.0      98.7      94.8      99.5
other needs met %                   70.1      80.1      61.2      75.1      64.2      87.4
missed for coin, % of meals          3.9       1.3       6.0       1.3       5.2       0.5
born per 1,000                      33.7      34.5      32.9      34.6      33.2      34.8
died of hunger                       3.8       1.3       6.0       1.1       5.2       0.5
died otherwise                      32.5      31.2      31.1      29.8      31.0      38.1
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 13.7      12.4      18.0      12.0      13.3      11.9
food price x                         1.6       2.0       1.6       2.7       1.6       1.2
other prices x                       2.3       2.2       2.4       2.3       2.3       2.4
coin a head: who work               64.4      74.1      54.9      56.7      58.3      91.2
owners                              17.6      16.4      21.4      14.0      19.7      15.3
markets                             13.6      10.9      17.9       8.4      16.4       9.5
markets' debts                     -16.2     -15.1     -17.1     -28.2     -16.9     -18.3
workshops                           37.7      59.8      24.4      78.9      31.4      53.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 7.0, otherwise 25.5
people living where it stands: wells 97%, chapel 97%, quay 95%, market hall 86%, inn 88%, warehouses 81%, flood banks 94%, harbour works 49%, paving 49%, monastery 49%, cathedral 65%, canal cut 81%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 90.2%, services 97.0%, owners 98.1%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, smithy 0.59 of 5, bloomery 0.50 of 5, salter 0.43 of 4, weaver 0.37 of 4, owners 0.28 of 15, spinner 0.28 of 4, domestic service 0.22 of 8, porterage 0.09 of 2
owners in towns under 100: 2.7% of all people, fed 99.9%, takings buy 4.0 days' food, purse 21 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 3.3 days' food, purse 13 days'
owners in towns 300 to 1,000: 2.6% of all people, fed 95.8%, takings buy 1.5 days' food, purse 8 days'
owners in towns over 1,000: 4.8% of all people, fed 96.6%, takings buy 1.1 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7348.2      -        0        0      0    1.29
bread               0.0   5477.2      -        0        0      0    1.06
fresh fish          0.0   2021.6      -        0        0      7    2.46
salt              731.3    984.7     73       27        0      1    1.19
salted fish         0.0    774.4      -        0        0      0    1.70
wool                0.0    202.8      -        0        0     11    3.21
cloth             326.5    240.5     62       28        9      5    3.02
yarn                0.0    181.4      -        0        0     43    1.89
iron ore            0.0     70.5      -        0        0      9    2.25
iron                0.0     35.2      -        0        0     32    1.61
tools              43.5     35.0     72       23        4      4    2.16
furs                0.0     31.7      -        0        0     78    0.36
timber              0.0    145.1      -        0        0      0    1.65
workshop           made/d  hands% per head%  input%  idle%
grain farm         7333.7      61         0       0      0
bakery             5466.3      72        16       0      7
fishery            2021.4       7         0       0      0
salt pan            880.3      48         0       0      3
salter              765.4      58         9       8     22
sheep pasture       199.5      57         0       0      0
weaver              138.6      58        15      12     12
spinner             182.4      49         6      14     30
iron mine            70.4      75         0       0      4
bloomery             35.1      48         0      10     40
smithy               34.0      61         0       6     31
trapper              31.7      93         0       0      1
woodcutter          144.9      92         0       0      0
rock-salt mine      102.6      90         0       0      1
basket met by value, food left out: 67.1%
work: farming and fishing 36%, industry mining and forestry 34%, services and carrying 30%
spending of those who work: food 71%, salt 4.5%, cloth 15.3%, tools 2.9%, services 6.7%
spending of owners: food 38%, salt 3.1%, cloth 30.2%, tools 6.5%, services 22.6%
coin a head held by: those who work 64.3, owners 17.6, markets 13.7, markets' debts -16.4, workshops 37.6, traders 62.4, town chests 0.1, lords and realm 7.8, abroad 54.9; all 242.1
coin a head spent by households a day: those who work 9.504, owners 3.228
made in a year at usual prices, x the first year: 1.77; coin struck so far, a head: 113.1
coin Gini: everyone 0.75, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           68   100    96     0      30685
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2381
salt pan             12    83     0     0       1215
    iron evaporation pans, from 1580: 83% of them
sheep pasture        17     0     0     0        522
    clover and winter roots, from 1705: 0% of them
weaver               24    89     0     0          -
    fulling stock, from 1480: 89% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    56     0     0          -
    treadle spinning wheel, from 1535: 56% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        893
bloomery             42    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        403
woodcutter           32     0     0     0       1476
rock-salt mine        6     0     0     0        442
from over the sea: grain              14.1 a day, listed at most 240.0 a day
from over the sea: salt                0.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                3.2 a day, listed at most 90.0 a day
from over the sea: cloth             100.9 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7708 people, food 95.4%, other needs 65.6%
each world, people (food met): 8099 (94.6%), 7239 (95.5%), 7982 (95.8%), 7513 (95.5%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           5.3      10.4       2.8      23.8       6.5       0.0
people                            7708.4    1333.9    4899.3     225.1    5498.6    1475.2
people, x day 0                     2.05      1.27      1.81      0.44      1.71         -
food met %                          95.4      99.4      93.1      99.5      93.8      99.5
other needs met %                   65.6      90.5      51.4      88.9      55.7      91.8
missed for coin, % of meals          4.6       0.6       6.9       0.5       6.2       0.5
born per 1,000                      33.4      34.8      32.6      35.1      32.9      34.7
died of hunger                       4.5       0.6       6.8       0.5       6.1       0.5
died otherwise                      25.7      25.8      25.6      25.9      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 17.9      13.9      27.8      13.6      19.6      13.3
food price x                         2.0       2.6       1.6       3.2       1.6       1.4
other prices x                       2.2       2.3       2.0       2.4       2.1       2.3
coin a head: who work               90.2     153.2      58.0     138.3      68.9     150.8
owners                              12.0      20.0       9.0      17.3       9.5      16.0
markets                              6.9       9.2       6.2       7.3       6.6       7.3
markets' debts                     -23.6     -31.3     -18.8     -51.6     -20.1     -35.5
workshops                           35.1      68.2      20.0      87.2      26.3      57.6
town chests                          0.1       0.1       0.0       0.2       0.1       0.1
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 96%, market hall 90%, inn 92%, warehouses 87%, flood banks 95%, harbour works 58%, paving 57%, monastery 56%, cathedral 74%, canal cut 88%, station 0%, quarantine of ships and houses 96%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.4%, services 97.9%, owners 95.3%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 8, owners 0.70 of 15, smithy 0.70 of 6, weaver 0.60 of 6, salter 0.46 of 4, spinner 0.46 of 5, bloomery 0.41 of 5, coke furnace 0.14 of 2, domestic service 0.11 of 6
owners in towns under 100: 2.1% of all people, fed 99.9%, takings buy 4.0 days' food, purse 14 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.9%, takings buy 3.8 days' food, purse 17 days'
owners in towns 300 to 1,000: 1.1% of all people, fed 99.8%, takings buy 3.2 days' food, purse 17 days'
owners in towns over 1,000: 7.3% of all people, fed 90.5%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8977.5      -        0        0      0    1.35
bread               0.0   5700.1      -        0        0      0    1.09
fresh fish          0.0   1989.8      -        0        0      4    3.37
salt              828.6   1017.8     67       33        0      1    1.30
salted fish         0.0    771.2      -        0        0      0    2.06
wool                0.0    277.8      -        0        0      4    2.93
cloth             370.0    275.9     60       39        1      1    2.67
yarn                0.0    256.3      -        0        0     39    1.81
iron ore            0.0     75.3      -        0        0      6    2.25
iron                0.0     37.6      -        0        0     31    1.41
tools              49.3     37.3     64       34        1      1    2.01
coal                0.0     32.2      -        0        0     49    0.74
furs                0.0     21.2      -        0        0     86    0.34
timber              0.0     85.9      -        0        0      0    1.94
workshop           made/d  hands% per head%  input%  idle%
grain farm         8969.4      53         0       0      0
bakery             5697.3      67        16       0     12
fishery            1988.0      10         0       0      0
salt pan            897.5      51         0       0      1
salter              762.4      55        11       5     28
sheep pasture       277.1      53         0       0      0
weaver              191.3      54        16       3     20
spinner             255.5      51         5       5     36
iron mine            74.7      76         0       0      1
bloomery              6.3      30         0       8     61
smithy               36.2      66         0       2     31
coal pit             31.2      88         0       0     11
coke furnace         30.4      58         6       7     30
trapper              21.1      93         0       0      0
woodcutter           85.6      93         0       0      0
rock-salt mine      117.8      80         0       0      1
basket met by value, food left out: 62.6%
work: farming and fishing 34%, industry mining and forestry 41%, services and carrying 25%
spending of those who work: food 71%, salt 5.4%, cloth 14.7%, tools 2.8%, services 6.6%
spending of owners: food 44%, salt 3.5%, cloth 28.2%, tools 5.8%, services 18.4%
coin a head held by: those who work 90.4, owners 12.0, markets 6.9, markets' debts -23.9, workshops 35.0, traders 50.5, town chests 0.1, lords and realm 11.3, abroad 51.4; all 233.7
coin a head spent by households a day: those who work 9.501, owners 2.621
made in a year at usual prices, x the first year: 1.96; coin struck so far, a head: 123.6
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           67   100    98    80      30298
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 80% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2348
salt pan             12    83     0     0       1215
    iron evaporation pans, from 1580: 83% of them
sheep pasture        16    84     0     0        491
    clover and winter roots, from 1705: 84% of them
weaver               25    88    47     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 47% of them
    power looms, from 1805: 0% of them
spinner              41    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        796
bloomery             44    48     0     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 0% of them
coal pit              8     0     0     0        985
trapper              31     0     0     0        399
woodcutter           31     0     0     0       1461
rock-salt mine        7     0     0     0        502
from over the sea: grain               5.1 a day, listed at most 240.0 a day
from over the sea: salt                1.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.3 a day, listed at most 90.0 a day
from over the sea: cloth              82.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8789 people, food 95.1%, other needs 61.5%
each world, people (food met): 9123 (94.6%), 8258 (95.3%), 9345 (95.1%), 8430 (95.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.2      12.5       2.8      27.4       7.2       0.0
people                            8789.0    1488.8    5671.9     226.8    6389.3    1628.2
people, x day 0                     2.34      1.41      2.09      0.44      1.99         -
food met %                          95.1      99.4      92.7      99.7      93.4      99.6
other needs met %                   61.5      91.4      45.0      92.0      50.3      93.0
missed for coin, % of meals          4.9       0.6       7.4       0.3       6.6       0.4
born per 1,000                      33.3      34.7      32.5      35.1      32.8      34.8
died of hunger                       4.8       0.6       7.1       0.3       6.4       0.4
died otherwise                      25.6      25.1      25.7      24.8      25.6      26.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 19.4      14.0      30.1      14.2      21.5      15.1
food price x                         2.0       2.6       1.6       2.8       1.7       1.5
other prices x                       2.2       2.2       2.0       2.1       2.1       2.3
coin a head: who work               96.5     173.1      55.4     179.2      69.3     178.8
owners                              12.3      21.4       8.2      16.9       9.0      19.2
markets                              7.4       8.8       7.3       7.8       7.6       6.4
markets' debts                     -30.0     -39.4     -21.8     -62.8     -23.4     -53.7
workshops                           32.5      64.7      18.2      84.2      24.0      54.6
town chests                          0.1       0.1       0.0       0.2       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 1.1, otherwise 24.5
people living where it stands: wells 98%, chapel 98%, quay 97%, market hall 92%, inn 93%, warehouses 90%, flood banks 96%, harbour works 62%, paving 60%, monastery 58%, cathedral 80%, canal cut 91%, station 0%, quarantine of ships and houses 98%, general inoculation 99%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.9%, services 97.7%, owners 94.2%
meals missed, points of all meals, of each one's share of people: owners 0.87 of 15, smithy 0.83 of 8, bakery 0.66 of 8, bloomery 0.54 of 7, salter 0.53 of 5, weaver 0.50 of 5, spinner 0.41 of 5, coke furnace 0.18 of 2, domestic service 0.10 of 5
owners in towns under 100: 1.8% of all people, fed 99.8%, takings buy 4.4 days' food, purse 18 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.9%, takings buy 4.6 days' food, purse 22 days'
owners in towns 300 to 1,000: 1.0% of all people, fed 99.9%, takings buy 3.7 days' food, purse 22 days'
owners in towns over 1,000: 7.7% of all people, fed 88.9%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10903.6      -        0        0      0    1.26
bread               0.0   6505.2      -        0        0      0    1.02
fresh fish          0.0   1967.3      -        0        0      2    3.55
salt              944.8   1077.1     63       37        0      0    1.20
salted fish         0.0    773.4      -        0        0      0    2.17
wool                0.0    280.1      -        0        0      4    3.02
cloth             421.9    301.5     56       42        1      1    2.48
yarn                0.0    299.8      -        0        0     37    1.80
iron ore            0.0     80.9      -        0        0      6    2.51
iron                0.0     40.3      -        0        0     29    1.54
tools              56.2     40.0     60       37        3      1    2.07
coal                0.0     36.4      -        0        0     39    0.85
furs                0.0     18.7      -        0        0     88    0.38
timber              0.0     86.8      -        0        0      0    1.96
workshop           made/d  hands% per head%  input%  idle%
grain farm        10893.6      49         0       0      0
bakery             6510.4      61        21       0     13
fishery            1964.1      10         0       0      0
salt pan            940.4      45         0       0      1
salter              762.4      45        15       3     35
sheep pasture       278.4      52         0       0      0
weaver              201.5      52        15       3     25
spinner             296.0      45         5       6     41
iron mine            80.0      74         0       0      1
bloomery              4.8      25         0      10     65
smithy               39.1      65         0       4     29
coal pit             35.3      88         0       0     11
coke furnace         34.9      61         4       8     26
trapper              18.6      93         0       0      1
woodcutter           86.6      94         0       0      0
rock-salt mine      131.0      75         0       0      1
basket met by value, food left out: 58.8%
work: farming and fishing 32%, industry mining and forestry 45%, services and carrying 23%
spending of those who work: food 71%, salt 5.7%, cloth 14.6%, tools 3.0%, services 6.0%
spending of owners: food 46%, salt 3.6%, cloth 27.6%, tools 6.0%, services 16.9%
coin a head held by: those who work 96.5, owners 12.3, markets 7.3, markets' debts -30.2, workshops 32.4, traders 56.4, town chests 0.1, lords and realm 11.6, abroad 50.2; all 236.5
coin a head spent by households a day: those who work 9.018, owners 2.418
made in a year at usual prices, x the first year: 2.23; coin struck so far, a head: 138.4
coin Gini: everyone 0.74, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    99    93      34074
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 89% of them
    seed drills, from 1780: 88% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2343
salt pan             12    85     0     0       1215
    iron evaporation pans, from 1580: 85% of them
sheep pasture        16    93     0     0        474
    clover and winter roots, from 1705: 93% of them
weaver               28    89    59     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 0% of them
spinner              42    64    30     0          -
    treadle spinning wheel, from 1535: 63% of them
    spinning jenny and water frame, from 1770: 31% of them
iron mine            16     0     0     0        749
bloomery             44    47     1     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 1% of them
coal pit              8     0     0     0       1032
trapper              30     0     0     0        396
woodcutter           31     0     0     0       1453
rock-salt mine        8     0     0     0        549
from over the sea: grain               2.0 a day, listed at most 240.0 a day
from over the sea: salt                4.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.3 a day, listed at most 90.0 a day
from over the sea: cloth              97.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11192 people, food 95.2%, other needs 59.9%
each world, people (food met): 11620 (94.7%), 10729 (95.4%), 11920 (95.2%), 10500 (95.4%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.5      13.1       2.8      29.2       7.9       0.0
people                           11192.3    1995.5    7023.6     348.5    7950.0    2173.2
people, x day 0                     2.97      1.89      2.59      0.70      2.48         -
food met %                          95.2      99.3      92.7      99.3      93.5      99.3
other needs met %                   59.9      92.2      40.9      91.1      46.9      92.0
missed for coin, % of meals          4.8       0.7       7.3       0.7       6.5       0.7
born per 1,000                      33.4      34.8      32.6      34.7      32.8      34.7
died of hunger                       4.5       0.6       6.9       0.6       6.1       0.7
died otherwise                      23.5      23.6      23.3      23.2      23.4      23.9
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.7      14.5      38.3      13.6      27.1      17.4
food price x                         2.1       2.7       1.7       2.9       1.7       1.6
other prices x                       1.7       1.7       1.7       1.6       1.7       1.7
coin a head: who work               94.3     164.3      49.2     163.2      65.0     177.1
owners                              11.1      19.2       6.5      14.0       7.8      17.8
markets                              5.0       8.9       3.7      11.3       4.1       5.9
markets' debts                     -33.7     -44.7     -22.5     -41.3     -25.6     -59.6
workshops                           28.2      53.8      16.1      67.3      21.0      44.7
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 1.0, otherwise 22.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 94%, inn 95%, warehouses 91%, flood banks 97%, harbour works 68%, paving 63%, monastery 56%, cathedral 84%, canal cut 94%, station 96%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.8%, services 98.1%, owners 94.5%
meals missed, points of all meals, of each one's share of people: owners 0.83 of 15, smithy 0.80 of 7, bloomery 0.68 of 7, bakery 0.55 of 8, salter 0.50 of 5, weaver 0.49 of 5, spinner 0.40 of 5, coke furnace 0.25 of 3, domestic service 0.07 of 5
owners in towns under 100: 0.9% of all people, fed 99.7%, takings buy 4.0 days' food, purse 15 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.8%, takings buy 4.2 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.6% of all people, fed 99.5%, takings buy 3.3 days' food, purse 17 days'
owners in towns over 1,000: 7.3% of all people, fed 89.0%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14588.7      -        0        0      0    1.17
bread               0.0   8243.3      -        0        0      0    0.95
fresh fish          0.0   2027.6      -        0        0      3    3.97
salt             1203.1   1305.1     61       39        0      0    1.01
salted fish         0.0    871.8      -        0        0      0    2.24
wool                0.0    329.9      -        0        0      2    2.47
cloth             537.2    400.0     56       44        0      0    1.75
yarn                0.0    364.6      -        0        0     28    1.56
iron ore            0.0    108.2      -        0        0      3    1.93
iron                0.0     54.1      -        0        0     23    1.21
tools              71.6     54.0     61       39        0      1    1.55
coal                0.0     50.0      -        0        0     28    0.88
furs                0.0     20.1      -        0        0     83    0.37
timber              0.0    103.9      -        0        0      0    1.72
workshop           made/d  hands% per head%  input%  idle%
grain farm        14575.0      30         0       0      0
bakery             8247.2      54        25       0     15
fishery            2024.9       4         0       0      0
salt pan           1124.2      27         0       0      1
salter              863.4      42        13       3     40
sheep pasture       326.5      42         0       0      1
weaver              232.0      50         6       0     38
spinner             359.0      48         3       5     40
iron mine           107.4      67         0       0      1
bloomery              4.7      16         0       1     82
smithy               52.9      67         0       0     31
coal pit             49.1      88         0       0     11
coke furnace         48.2      60         4       1     36
trapper              19.5      94         0       0      0
woodcutter           99.6      94         0       0      0
rock-salt mine      160.6      76         0       0      1
basket met by value, food left out: 58.3%
work: farming and fishing 32%, industry mining and forestry 46%, services and carrying 22%
spending of those who work: food 73%, salt 5.7%, cloth 12.4%, tools 2.5%, services 6.4%
spending of owners: food 50%, salt 3.5%, cloth 23.2%, tools 5.2%, services 18.0%
coin a head held by: those who work 94.2, owners 11.2, markets 5.0, markets' debts -34.0, workshops 28.1, traders 69.1, town chests 0.1, lords and realm 12.9, abroad 45.6; all 232.2
coin a head spent by households a day: those who work 8.600, owners 2.210
made in a year at usual prices, x the first year: 2.86; coin struck so far, a head: 159.8
coin Gini: everyone 0.76, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           79   100    99    97      38239
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2337
salt pan             12    86     0     0       1215
    iron evaporation pans, from 1580: 86% of them
sheep pasture        16    95     0     0        466
    clover and winter roots, from 1705: 95% of them
weaver               31    86    59    44          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 47% of them
spinner              43    66    40     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 40% of them
iron mine            16     0     0     0        738
bloomery             44    47     4     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 4% of them
coal pit             10     0     0     0       1563
trapper              30     0     0     0        395
woodcutter           31     0     0     0       1448
rock-salt mine        8     0     0     0        549
from over the sea: grain               3.9 a day, listed at most 240.0 a day
from over the sea: salt               18.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth             161.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              3.8 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 12676 people, food 94.9%, other needs 57.7%
each world, people (food met): 13047 (94.6%), 12179 (94.9%), 13558 (94.9%), 11920 (95.2%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           8.0      15.0       5.6      39.2      11.5       0.0
people                           12676.1    2152.0    8106.4     382.7    9128.5    2417.7
people, x day 0                     3.37      2.04      2.99      0.77      2.85         -
food met %                          94.9      99.3      92.4      99.0      93.2      99.3
other needs met %                   57.7      92.1      38.4      89.4      44.5      91.7
missed for coin, % of meals          5.1       0.7       7.6       1.0       6.8       0.7
born per 1,000                      33.3      34.8      32.5      34.9      32.8      34.8
died of hunger                       4.8       0.6       7.1       0.9       6.3       0.7
died otherwise                      21.5      22.2      21.3      22.5      21.4      21.7
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.7      14.6      37.8      12.1      27.3      18.1
food price x                         2.1       2.8       1.6       2.9       1.7       1.6
other prices x                       1.7       1.7       1.7       1.4       1.7       1.7
coin a head: who work               97.6     170.2      51.6     152.2      68.4     186.5
owners                              11.0      20.3       6.2      12.4       7.6      18.5
markets                              4.4       7.5       3.4      11.7       3.7       5.1
markets' debts                     -35.9     -52.1     -23.2     -39.1     -26.7     -63.2
workshops                           25.9      50.3      15.2      59.3      19.5      40.6
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.4, otherwise 21.1
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 95%, inn 95%, warehouses 93%, flood banks 98%, harbour works 72%, paving 66%, monastery 60%, cathedral 87%, canal cut 95%, station 97%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 79%
food met by living: land 99.8%, crafts 91.0%, services 98.0%, owners 93.6%
meals missed, points of all meals, of each one's share of people: owners 0.97 of 15, smithy 0.93 of 8, bloomery 0.72 of 8, bakery 0.54 of 8, salter 0.48 of 5, weaver 0.47 of 5, spinner 0.41 of 5, coke furnace 0.22 of 3, domestic service 0.08 of 5
owners in towns under 100: 0.7% of all people, fed 99.5%, takings buy 3.8 days' food, purse 13 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.8%, takings buy 6.4 days' food, purse 46 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 99.7%, takings buy 4.4 days' food, purse 27 days'
owners in towns over 1,000: 7.4% of all people, fed 87.2%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17158.7      -        0        0      0    1.06
bread               0.0   9473.4      -        0        0      0    0.83
fresh fish          0.0   2012.9      -        0        0      5    4.26
salt             1362.5   1384.0     58       42        0      0    0.96
salted fish         0.0    863.3      -        0        0      0    2.35
wool                0.0    340.7      -        0        0      2    2.45
cloth             608.4    443.9     55       45        0      0    1.65
yarn                0.0    376.2      -        0        0     23    1.59
iron ore            0.0    123.5      -        0        0      3    2.05
iron                0.0     60.8      -        0        0     21    1.30
tools              81.1     59.5     59       41        0      1    1.54
coal                0.0     56.7      -        0        0     25    0.95
furs                0.0     21.3      -        0        0     82    0.35
timber              0.0    119.0      -        0        0      0    1.66
workshop           made/d  hands% per head%  input%  idle%
grain farm        17138.8      26         0       0      0
bakery             9489.9      47        31       0     15
fishery            2008.8       2         0       0      0
salt pan           1154.3      20         0       0      1
salter              850.2      38        13       5     42
sheep pasture       335.1      37         0       0      2
weaver              238.3      49         7       0     40
spinner             367.1      48         4       6     40
iron mine           122.0      61         0       0      2
bloomery              4.8      17         0       4     78
smithy               58.2      67         0       0     31
coal pit             55.3      89         0       0     10
coke furnace         55.0      57         4       5     33
trapper              20.7      94         0       0      0
woodcutter          117.6      94         0       0      0
rock-salt mine      178.8      67         0       0      1
basket met by value, food left out: 56.4%
work: farming and fishing 30%, industry mining and forestry 48%, services and carrying 21%
spending of those who work: food 73%, salt 6.2%, cloth 12.4%, tools 2.7%, services 6.1%
spending of owners: food 50%, salt 3.7%, cloth 23.4%, tools 5.4%, services 17.5%
coin a head held by: those who work 97.5, owners 11.1, markets 4.4, markets' debts -36.2, workshops 25.9, traders 70.7, town chests 0.1, lords and realm 12.1, abroad 45.4; all 230.8
coin a head spent by households a day: those who work 8.070, owners 2.056
made in a year at usual prices, x the first year: 3.22; coin struck so far, a head: 169.7
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    99    97      39383
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 71% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2308
salt pan             12    87     0     0       1215
    iron evaporation pans, from 1580: 87% of them
sheep pasture        15    95     0     0        428
    clover and winter roots, from 1705: 95% of them
weaver               32    82    57    46          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 47% of them
spinner              42    68    44     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 44% of them
iron mine            15     0     0     0        661
bloomery             44    48     5     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 5% of them
coal pit             11     0     0     0       1779
trapper              30     0     0     0        389
woodcutter           30     0     0     0       1430
rock-salt mine        8     0     0     0        602
from over the sea: grain               6.4 a day, listed at most 240.0 a day
from over the sea: salt               46.7 a day, listed at most 250.0 a day
from over the sea: salted fish         1.5 a day, listed at most 120.0 a day
from over the sea: wool                2.3 a day, listed at most 90.0 a day
from over the sea: cloth             197.4 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.8 a day, listed at most 270.0 a day
== trials/living/d_idle_shops_keep_less.toml

=== 1700 (4 worlds, last 10 years): 7103 people, food 95.8%, other needs 67.6%
each world, people (food met): 6436 (95.1%), 6396 (96.0%), 8090 (95.9%), 7491 (96.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.2      13.9       0.0      26.0       4.2       0.0
people                            7103.2    1550.1    4107.7     283.8    4902.5    1445.4
people, x day 0                     1.89      1.47      1.52      0.56      1.53         -
food met %                          95.8      98.6      93.7      98.9      94.5      99.4
other needs met %                   67.6      80.3      56.7      78.5      60.8      87.9
missed for coin, % of meals          4.2       1.4       6.3       1.1       5.6       0.6
born per 1,000                      33.6      34.5      32.9      34.7      33.1      34.8
died of hunger                       4.1       1.4       6.2       1.1       5.5       0.6
died otherwise                      32.1      32.0      30.5      28.4      30.7      37.0
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 13.3      12.6      18.2      12.6      13.7      10.1
food price x                         1.7       2.0       1.6       2.2       1.5       1.3
other prices x                       2.7       2.5       2.6       2.0       2.5       3.1
coin a head: who work               67.0      78.7      49.5      78.6      56.0     109.7
owners                              20.6      32.2      16.1      11.9      15.7      16.6
markets                             13.1      12.8      14.2       9.7      13.7      11.3
markets' debts                     -14.2     -13.1     -13.9     -21.3     -13.6     -16.7
workshops                           29.8      47.4      19.2      61.8      24.2      43.8
town chests                          0.1       0.1       0.0       0.1       0.1       0.1
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 6.6, otherwise 25.5
people living where it stands: wells 98%, chapel 98%, quay 95%, market hall 89%, inn 91%, warehouses 83%, flood banks 95%, harbour works 53%, paving 52%, monastery 52%, cathedral 73%, canal cut 82%, station 0%, quarantine of ships and houses 0%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.3%, crafts 90.6%, services 96.7%, owners 97.6%
meals missed, points of all meals, of each one's share of people: bakery 0.87 of 7, smithy 0.63 of 6, bloomery 0.49 of 6, salter 0.41 of 4, weaver 0.36 of 5, owners 0.36 of 15, spinner 0.27 of 4, domestic service 0.22 of 7, grain farm 0.12 of 26
owners in towns under 100: 2.4% of all people, fed 99.9%, takings buy 4.4 days' food, purse 34 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.9%, takings buy 3.4 days' food, purse 14 days'
owners in towns 300 to 1,000: 3.0% of all people, fed 96.1%, takings buy 1.3 days' food, purse 7 days'
owners in towns over 1,000: 4.7% of all people, fed 95.0%, takings buy 0.7 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7524.3      -        0        0      0    1.35
bread               0.0   5182.7      -        0        0      0    1.09
fresh fish          0.0   2070.0      -        0        0      6    2.52
salt              763.6    996.4     72       28        0      1    1.15
salted fish         0.0    820.6      -        0        0      0    1.77
wool                0.0    197.7      -        0        0     17    3.85
cloth             341.0    227.2     58       30       13      9    3.62
yarn                0.0    170.7      -        0        0     45    2.39
iron ore            0.0     66.4      -        0        0     10    2.71
iron                0.0     33.2      -        0        0     29    2.06
tools              45.5     33.3     67       23        9      6    2.54
furs                0.0     24.1      -        0        0     84    0.37
timber              0.0    128.5      -        0        0      0    1.77
workshop           made/d  hands% per head%  input%  idle%
grain farm         7510.0      61         0       0      0
bakery             5174.4      70        13       0     11
fishery            2069.5       7         0       0      0
salt pan            897.7      48         0       0      2
salter              812.9      53        14       8     23
sheep pasture       196.2      55         0       0      0
weaver              135.1      47        19      18     14
spinner             169.6      42         7      20     29
iron mine            66.1      78         0       0      4
bloomery             33.4      51         0      15     32
smithy               32.3      59         0      10     29
trapper              24.0      92         0       0      1
woodcutter          128.1      93         0       0      0
rock-salt mine       96.4      88         0       0      2
basket met by value, food left out: 63.2%
work: farming and fishing 36%, industry mining and forestry 36%, services and carrying 28%
spending of those who work: food 71%, salt 4.4%, cloth 16.0%, tools 2.9%, services 6.0%
spending of owners: food 38%, salt 3.2%, cloth 32.3%, tools 6.8%, services 19.6%
coin a head held by: those who work 66.8, owners 20.1, markets 13.1, markets' debts -14.5, workshops 29.8, traders 56.7, town chests 0.1, lords and realm 9.9, abroad 57.7; all 239.5
coin a head spent by households a day: those who work 9.997, owners 3.279
made in a year at usual prices, x the first year: 1.80; coin struck so far, a head: 116.0
coin Gini: everyone 0.75, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           73   100    94     0      34961
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2439
salt pan             12    86     0     0       1265
    iron evaporation pans, from 1580: 86% of them
sheep pasture        16     0     0     0        452
    clover and winter roots, from 1705: 0% of them
weaver               25    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    66     0     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        743
bloomery             43    49     0     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        374
woodcutter           30     0     0     0       1399
rock-salt mine        6     0     0     0        391
from over the sea: grain               6.5 a day, listed at most 240.0 a day
from over the sea: salt                1.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              91.6 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7923 people, food 95.3%, other needs 65.2%
each world, people (food met): 7398 (94.5%), 6554 (94.7%), 8835 (96.5%), 8904 (95.4%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.2      13.9       0.0      26.0       4.2       0.0
people                            7922.7    1525.9    4907.1     251.7    5740.3    1489.7
people, x day 0                     2.11      1.45      1.81      0.50      1.79         -
food met %                          95.3      99.1      92.9      99.4      93.7      99.6
other needs met %                   65.2      87.0      51.0      85.3      55.6      92.7
missed for coin, % of meals          4.7       0.9       7.1       0.6       6.3       0.4
born per 1,000                      33.4      34.8      32.6      34.9      32.9      34.8
died of hunger                       4.6       0.8       6.9       0.6       6.1       0.3
died otherwise                      25.6      25.7      25.6      25.7      25.6      25.6
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 16.4      13.8      25.0      14.0      18.2      11.9
food price x                         1.7       2.2       1.6       2.4       1.5       1.3
other prices x                       2.4       2.2       2.3       2.0       2.2       2.6
coin a head: who work               82.9     115.5      53.8     114.1      61.4     156.0
owners                              15.1      33.6       8.6      13.6       8.9      15.3
markets                             12.0       9.4      13.9       8.9      13.2       9.0
markets' debts                     -19.2     -27.4     -15.2     -32.2     -16.6     -26.4
workshops                           28.9      51.6      17.5      71.2      22.2      46.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.1, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 92%, inn 93%, warehouses 88%, flood banks 96%, harbour works 58%, paving 56%, monastery 56%, cathedral 79%, canal cut 89%, station 0%, quarantine of ships and houses 97%, general inoculation 0%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.5%, crafts 90.3%, services 97.1%, owners 95.6%
meals missed, points of all meals, of each one's share of people: bakery 0.79 of 8, owners 0.65 of 15, smithy 0.60 of 6, weaver 0.58 of 5, salter 0.53 of 4, bloomery 0.44 of 6, spinner 0.41 of 4, coke furnace 0.15 of 2, domestic service 0.15 of 6
owners in towns under 100: 2.1% of all people, fed 99.9%, takings buy 4.3 days' food, purse 25 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.9%, takings buy 3.7 days' food, purse 17 days'
owners in towns 300 to 1,000: 1.3% of all people, fed 98.9%, takings buy 1.4 days' food, purse 8 days'
owners in towns over 1,000: 6.9% of all people, fed 90.9%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9234.0      -        0        0      0    1.22
bread               0.0   5893.2      -        0        0      0    1.00
fresh fish          0.0   1997.1      -        0        0      4    2.88
salt              851.6   1043.9     67       32        0      1    1.11
salted fish         0.0    778.4      -        0        0      0    1.87
wool                0.0    269.8      -        0        0      3    2.74
cloth             380.3    283.9     60       37        2      2    2.56
yarn                0.0    253.4      -        0        0     34    1.81
iron ore            0.0     74.2      -        0        0      6    2.60
iron                0.0     36.8      -        0        0     25    1.81
tools              50.7     36.8     62       29        9      4    2.44
coal                0.0     21.0      -        0        0     54    1.80
furs                0.0     23.4      -        0        0     87    0.37
timber              0.0    100.0      -        0        0      0    1.87
workshop           made/d  hands% per head%  input%  idle%
grain farm         9225.2      52         0       0      0
bakery             5883.7      65        16       0     12
fishery            1996.4      11         0       0      0
salt pan            937.5      42         0       0      2
salter              769.3      50        14       5     28
sheep pasture       268.7      50         0       0      0
weaver              187.2      55        14       3     20
spinner             252.1      55         5       5     31
iron mine            73.6      76         0       0      3
bloomery             15.5      36         0      11     51
smithy               36.2      66         0       8     25
coal pit             20.4      86         0       0     14
coke furnace         20.8      49         2      20     29
trapper              23.3      93         0       0      1
woodcutter           99.6      94         0       0      0
rock-salt mine      100.9      74         0       0      1
basket met by value, food left out: 62.6%
work: farming and fishing 34%, industry mining and forestry 41%, services and carrying 26%
spending of those who work: food 71%, salt 5.0%, cloth 14.2%, tools 3.1%, services 6.5%
spending of owners: food 44%, salt 3.3%, cloth 27.4%, tools 6.5%, services 19.3%
coin a head held by: those who work 83.0, owners 14.4, markets 11.8, markets' debts -19.7, workshops 28.8, traders 53.5, town chests 0.1, lords and realm 10.4, abroad 50.2; all 232.5
coin a head spent by households a day: those who work 9.145, owners 2.633
made in a year at usual prices, x the first year: 2.02; coin struck so far, a head: 125.4
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    98    77      35707
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 77% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2439
salt pan             12    88     0     0       1265
    iron evaporation pans, from 1580: 88% of them
sheep pasture        16    89     0     0        452
    clover and winter roots, from 1705: 89% of them
weaver               27    81    48     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 49% of them
    power looms, from 1805: 0% of them
spinner              41    71     0     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        743
bloomery             44    57     5     0          -
    water-powered bellows, from 1560: 57% of them
    coke blast, from 1740: 5% of them
coal pit              8     0     0     0       1059
trapper              30     0     0     0        382
woodcutter           30     0     0     0       1399
rock-salt mine        7     0     0     0        472
from over the sea: grain               5.0 a day, listed at most 240.0 a day
from over the sea: salt                3.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              95.2 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8946 people, food 95.0%, other needs 61.1%
each world, people (food met): 8261 (94.7%), 7368 (94.7%), 9947 (95.2%), 10210 (95.4%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           6.9      13.9       2.8      30.2       5.7       0.0
people                            8946.4    1630.3    5653.4     262.6    6524.7    1662.8
people, x day 0                     2.38      1.55      2.09      0.52      2.04         -
food met %                          95.0      99.5      92.3      99.5      93.3      99.6
other needs met %                   61.1      91.0      43.2      89.9      49.2      93.1
missed for coin, % of meals          5.0       0.5       7.7       0.5       6.7       0.4
born per 1,000                      33.3      34.8      32.4      34.8      32.7      34.9
died of hunger                       5.0       0.5       7.6       0.5       6.7       0.3
died otherwise                      25.1      24.8      25.1      24.7      25.0      25.4
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 18.6      14.7      29.3      14.6      21.2      13.1
food price x                         1.9       2.4       1.5       2.6       1.6       1.4
other prices x                       2.1       2.0       2.0       1.9       2.0       2.3
coin a head: who work               88.7     145.6      46.1     150.2      59.4     179.9
owners                              14.5      32.1       7.7      17.3       8.5      18.2
markets                             11.2       9.1      12.3       8.3      11.9       9.0
markets' debts                     -22.5     -30.7     -16.0     -42.2     -17.6     -36.3
workshops                           27.3      50.9      15.6      70.9      20.4      44.4
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 5.0, of sickness and calamity 0.7, otherwise 24.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 92%, inn 94%, warehouses 89%, flood banks 97%, harbour works 63%, paving 60%, monastery 59%, cathedral 82%, canal cut 91%, station 0%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 90.7%, services 97.6%, owners 94.3%
meals missed, points of all meals, of each one's share of people: owners 0.87 of 15, smithy 0.81 of 7, bakery 0.66 of 8, weaver 0.54 of 5, bloomery 0.54 of 6, salter 0.52 of 5, spinner 0.43 of 5, coke furnace 0.17 of 2, domestic service 0.10 of 5
owners in towns under 100: 1.7% of all people, fed 99.9%, takings buy 5.1 days' food, purse 29 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.9%, takings buy 4.5 days' food, purse 22 days'
owners in towns 300 to 1,000: 1.3% of all people, fed 98.8%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 7.3% of all people, fed 88.5%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11078.3      -        0        0      0    1.17
bread               0.0   6589.2      -        0        0      0    0.94
fresh fish          0.0   1966.4      -        0        0      3    3.30
salt              961.7   1099.8     63       37        0      0    1.06
salted fish         0.0    786.9      -        0        0      0    2.01
wool                0.0    292.3      -        0        0      4    2.99
cloth             429.4    302.0     56       43        1      1    2.49
yarn                0.0    315.1      -        0        0     32    1.87
iron ore            0.0     81.5      -        0        0      5    2.46
iron                0.0     40.6      -        0        0     24    1.61
tools              57.3     40.4     59       36        5      2    2.04
coal                0.0     32.1      -        0        0     36    0.97
furs                0.0     17.5      -        0        0     85    0.36
timber              0.0     84.1      -        0        0      0    1.78
workshop           made/d  hands% per head%  input%  idle%
grain farm        11075.4      51         0       0      0
bakery             6589.1      58        21       0     14
fishery            1963.7      12         0       0      0
salt pan            971.8      43         0       0      2
salter              776.4      45        16       3     33
sheep pasture       290.0      43         0       0      0
weaver              209.9      52        15       2     24
spinner             308.0      47         6       6     37
iron mine            80.4      73         0       0      2
bloomery              8.9      27         0      11     62
smithy               39.3      66         0       5     28
coal pit             31.0      83         0       0     16
coke furnace         30.8      64         4       7     25
trapper              17.4      93         0       0      1
woodcutter           83.5      94         0       0      0
rock-salt mine      120.8      77         0       0      1
basket met by value, food left out: 58.4%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 24%
spending of those who work: food 71%, salt 5.2%, cloth 15.0%, tools 2.9%, services 6.0%
spending of owners: food 45%, salt 3.3%, cloth 28.2%, tools 6.1%, services 17.4%
coin a head held by: those who work 88.9, owners 14.0, markets 10.9, markets' debts -23.3, workshops 27.1, traders 53.3, town chests 0.1, lords and realm 10.2, abroad 51.8; all 232.9
coin a head spent by households a day: those who work 8.749, owners 2.405
made in a year at usual prices, x the first year: 2.27; coin struck so far, a head: 138.2
coin Gini: everyone 0.74, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    98    89      36548
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 86% of them
    seed drills, from 1780: 85% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2425
salt pan             12    89     0     0       1265
    iron evaporation pans, from 1580: 89% of them
sheep pasture        15    92     0     0        437
    clover and winter roots, from 1705: 92% of them
weaver               28    81    59     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 0% of them
spinner              42    74    32     0          -
    treadle spinning wheel, from 1535: 73% of them
    spinning jenny and water frame, from 1770: 33% of them
iron mine            15     0     0     0        709
bloomery             44    58    15     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 15% of them
coal pit             10     0     0     0       1406
trapper              30     0     0     0        379
woodcutter           30     0     0     0       1392
rock-salt mine        7     0     0     0        515
from over the sea: grain               2.3 a day, listed at most 240.0 a day
from over the sea: salt                5.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth              89.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11732 people, food 95.2%, other needs 60.0%
each world, people (food met): 10859 (94.9%), 9812 (95.5%), 12893 (95.0%), 13363 (95.3%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           8.1      15.3       5.6      34.3       8.6       0.0
people                           11731.7    2183.3    7279.9     317.6    8485.1    2268.5
people, x day 0                     3.12      2.07      2.69      0.63      2.65         -
food met %                          95.2      98.9      92.8      99.0      93.6      99.4
other needs met %                   60.0      89.1      41.3      90.1      47.5      92.5
missed for coin, % of meals          4.8       1.1       7.2       1.0       6.4       0.6
born per 1,000                      33.3      34.6      32.5      34.6      32.8      34.8
died of hunger                       4.7       1.1       7.0       0.9       6.3       0.6
died otherwise                      23.1      23.4      22.6      23.0      22.7      23.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 22.5      15.5      38.0      14.9      27.0      16.5
food price x                         2.1       2.8       1.6       3.0       1.7       1.6
other prices x                       1.8       1.8       1.6       1.7       1.7       1.9
coin a head: who work               94.6     156.2      45.4     169.1      61.4     196.7
owners                              10.9      20.9       5.4      16.2       6.7      18.0
markets                              7.0       8.7       6.1       8.1       6.2       8.0
markets' debts                     -29.4     -42.7     -19.5     -55.0     -22.4     -46.9
workshops                           23.2      42.0      13.4      58.1      17.2      37.3
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 0.5, otherwise 22.5
people living where it stands: wells 100%, chapel 99%, quay 98%, market hall 95%, inn 97%, warehouses 93%, flood banks 98%, harbour works 69%, paving 62%, monastery 59%, cathedral 87%, canal cut 95%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 0%
food met by living: land 99.7%, crafts 91.0%, services 98.1%, owners 94.7%
meals missed, points of all meals, of each one's share of people: smithy 0.85 of 8, owners 0.80 of 15, bloomery 0.66 of 7, bakery 0.59 of 8, weaver 0.50 of 5, salter 0.48 of 5, spinner 0.36 of 5, coke furnace 0.22 of 3, domestic service 0.08 of 5
owners in towns under 100: 0.7% of all people, fed 99.7%, takings buy 3.9 days' food, purse 16 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.8%, takings buy 4.8 days' food, purse 29 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 98.9%, takings buy 2.1 days' food, purse 10 days'
owners in towns over 1,000: 7.4% of all people, fed 89.6%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15033.6      -        0        0      0    1.18
bread               0.0   8794.9      -        0        0      0    0.95
fresh fish          0.0   2069.6      -        0        0      3    3.96
salt             1261.1   1336.4     60       40        0      0    1.01
salted fish         0.0    907.5      -        0        0      0    2.19
wool                0.0    331.3      -        0        0      3    2.69
cloth             563.1    408.8     56       44        0      0    1.80
yarn                0.0    368.6      -        0        0     21    1.75
iron ore            0.0    113.9      -        0        0      3    2.08
iron                0.0     56.4      -        0        0     14    1.38
tools              75.1     56.0     61       39        0      1    1.56
coal                0.0     52.7      -        0        0     20    0.93
furs                0.0     21.4      -        0        0     80    0.33
timber              0.0    105.3      -        0        0      0    1.74
workshop           made/d  hands% per head%  input%  idle%
grain farm        15017.4      31         0       0      0
bakery             8813.5      53        25       0     14
fishery            2066.7       5         0       0      0
salt pan           1145.1      29         0       0      1
salter              894.6      40        12       4     41
sheep pasture       328.0      36         0       0      0
weaver              235.4      48         6       0     40
spinner             360.4      46         4       7     41
iron mine           112.9      63         0       0      2
bloomery              4.6      20         0       5     75
smithy               54.6      67         0       0     32
coal pit             51.8      84         0       0     15
coke furnace         50.4      61         3       3     33
trapper              21.2      92         0       0      1
woodcutter          104.5      93         0       0      0
rock-salt mine      157.9      77         0       0      1
basket met by value, food left out: 57.9%
work: farming and fishing 32%, industry mining and forestry 47%, services and carrying 22%
spending of those who work: food 72%, salt 5.6%, cloth 13.0%, tools 2.6%, services 6.4%
spending of owners: food 50%, salt 3.4%, cloth 23.8%, tools 5.3%, services 17.8%
coin a head held by: those who work 94.0, owners 11.0, markets 6.9, markets' debts -30.3, workshops 23.0, traders 67.0, town chests 0.1, lords and realm 12.5, abroad 47.3; all 231.5
coin a head spent by households a day: those who work 8.417, owners 2.151
made in a year at usual prices, x the first year: 2.99; coin struck so far, a head: 163.2
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    99    95      41093
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2399
salt pan             12    94     0     0       1265
    iron evaporation pans, from 1580: 94% of them
sheep pasture        15    93     0     0        423
    clover and winter roots, from 1705: 93% of them
weaver               33    75    58    44          -
    fulling stock, from 1480: 71% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 49% of them
spinner              43    79    44     0          -
    treadle spinning wheel, from 1535: 78% of them
    spinning jenny and water frame, from 1770: 44% of them
iron mine            15     0     0     0        654
bloomery             44    58    18     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 18% of them
coal pit             11     0     0     0       1686
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1385
rock-salt mine        8     0     0     0        541
from over the sea: grain               4.4 a day, listed at most 240.0 a day
from over the sea: salt               32.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.8 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth             166.5 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 13258 people, food 95.1%, other needs 57.2%
each world, people (food met): 12151 (94.6%), 10994 (95.3%), 14752 (95.2%), 15134 (95.4%)
kinds of town, as they began         all     small     large    upland      port       new
towns                               40.0      18.0       9.0       7.0      17.5      13.0
deserted %                           8.1      15.3       5.6      34.3       8.6       0.0
people                           13257.6    2299.3    8403.7     319.8    9682.8    2554.6
people, x day 0                     3.53      2.18      3.11      0.64      3.03         -
food met %                          95.1      99.0      92.8      99.1      93.5      99.4
other needs met %                   57.2      88.2      38.1      90.6      44.3      93.0
missed for coin, % of meals          4.9       1.0       7.2       0.9       6.5       0.6
born per 1,000                      33.3      34.6      32.5      34.8      32.8      34.8
died of hunger                       4.8       1.1       7.0       0.8       6.3       0.5
died otherwise                      21.6      22.1      21.3      22.7      21.4      21.8
owners, % of people                 15.0      15.0      15.0      15.0      15.0      15.0
shops nearly idle %                 24.1      16.0      40.1      14.1      28.6      18.9
food price x                         2.1       2.8       1.7       2.8       1.8       1.7
other prices x                       1.8       1.8       1.7       1.7       1.8       2.0
coin a head: who work               99.0     166.0      45.3     174.7      62.2     220.6
owners                              11.4      20.2       5.9      15.9       7.2      20.8
markets                              7.2       7.9       6.9       7.1       6.7       7.6
markets' debts                     -32.9     -47.2     -21.4     -57.0     -24.7     -57.0
workshops                           21.6      40.8      12.7      59.2      16.2      34.5
town chests                          0.1       0.1       0.0       0.1       0.0       0.1
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.3, otherwise 21.2
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 97%, inn 97%, warehouses 95%, flood banks 98%, harbour works 74%, paving 66%, monastery 62%, cathedral 89%, canal cut 96%, station 98%, quarantine of ships and houses 99%, general inoculation 100%, vaccination and dispensary 100%, piped water and sewers 75%
food met by living: land 99.7%, crafts 91.4%, services 98.0%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.88 of 15, smithy 0.85 of 8, bloomery 0.66 of 7, bakery 0.57 of 8, weaver 0.49 of 5, salter 0.48 of 5, spinner 0.36 of 5, coke furnace 0.23 of 3, domestic service 0.08 of 5
owners in towns under 100: 0.5% of all people, fed 99.6%, takings buy 4.3 days' food, purse 21 days'
owners in towns 100 to 300: 4.8% of all people, fed 99.8%, takings buy 6.1 days' food, purse 40 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 99.6%, takings buy 3.1 days' food, purse 17 days'
owners in towns over 1,000: 7.9% of all people, fed 89.0%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17798.5      -        0        0      0    1.09
bread               0.0   9920.0      -        0        0      0    0.88
fresh fish          0.0   2062.7      -        0        0      4    4.24
salt             1425.0   1404.1     58       42        0      1    1.08
salted fish         0.0    910.0      -        0        0      0    2.32
wool                0.0    328.3      -        0        0      3    2.87
cloth             636.3    448.5     54       46        0      1    1.86
yarn                0.0    368.7      -        0        0     19    1.89
iron ore            0.0    122.9      -        0        0      3    2.25
iron                0.0     61.5      -        0        0     13    1.47
tools              84.8     61.0     59       41        0      1    1.58
coal                0.0     59.2      -        0        0     16    0.95
furs                0.0     22.3      -        0        0     78    0.35
timber              0.0    121.5      -        0        0      0    1.68
workshop           made/d  hands% per head%  input%  idle%
grain farm        17777.4      29         0       0      0
bakery             9950.8      45        32       0     16
fishery            2059.2       6         0       0      0
salt pan           1177.6      21         0       0      1
salter              889.2      36        13       5     44
sheep pasture       324.4      36         0       0      0
weaver              232.4      41         8       1     47
spinner             363.0      43         5       8     42
iron mine           121.5      60         0       0      2
bloomery              3.4      17         0       5     78
smithy               59.5      65         0       1     32
coal pit             58.1      85         0       0     14
coke furnace         56.6      55         4       3     38
trapper              21.7      92         0       0      1
woodcutter          118.9      92         0       0      0
rock-salt mine      162.3      69         0       0      1
basket met by value, food left out: 55.5%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 72%, salt 6.2%, cloth 13.2%, tools 2.7%, services 5.9%
spending of owners: food 50%, salt 3.7%, cloth 24.5%, tools 5.4%, services 16.8%
coin a head held by: those who work 97.9, owners 11.5, markets 7.1, markets' debts -33.9, workshops 21.4, traders 67.9, town chests 0.1, lords and realm 11.9, abroad 47.1; all 230.9
coin a head spent by households a day: those who work 8.066, owners 2.062
made in a year at usual prices, x the first year: 3.34; coin struck so far, a head: 172.8
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    99    97      42884
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 72% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2400
salt pan             12    94     0     0       1265
    iron evaporation pans, from 1580: 94% of them
sheep pasture        15    95     0     0        423
    clover and winter roots, from 1705: 95% of them
weaver               34    78    60    46          -
    fulling stock, from 1480: 70% of them
    flying shuttle, from 1735: 59% of them
    power looms, from 1805: 55% of them
spinner              43    80    45     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 46% of them
iron mine            15     0     0     0        654
bloomery             44    58    18     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 18% of them
coal pit             11     0     0     0       1691
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1385
rock-salt mine        8     0     0     0        541
from over the sea: grain               6.6 a day, listed at most 240.0 a day
from over the sea: salt               60.0 a day, listed at most 250.0 a day
from over the sea: salted fish         2.0 a day, listed at most 120.0 a day
from over the sea: wool                1.1 a day, listed at most 90.0 a day
from over the sea: cloth             208.0 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              1.9 a day, listed at most 270.0 a day
```
