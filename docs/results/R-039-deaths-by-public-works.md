# R-039: Deaths that fall by public works, alone and with the salt works, over the 1400 candidate, 1400 to 1870; compare R-037

- Build: v0.30.349, commit db561f3
- Command: `tools/try-each.sh trials/deaths/a_public_works.toml trials/deaths/b_with_salt.toml target/abl/diagnose.s11 --years 470 --window 10 --at 1700,1750,1800,1850,1870 --seeds 4 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml`

```text
== trials/deaths/a_public_works.toml

=== 1700 (4 worlds, last 10 years): 7405 people, food 96.1%, other needs 65.9%
each world, people (food met): 7128 (95.4%), 7866 (96.6%), 7186 (96.2%), 7442 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 7.8, otherwise 25.5
people living where it stands: wells 99%, chapel 99%, quay 96%, market hall 90%, inn 94%, warehouses 85%, flood banks 96%, harbour works 46%, paving 47%, monastery 47%, cathedral 73%, canal cut 85%, station 0%, quarantine and dispensary 0%, piped water and sewers 0%
food met by living: land 99.6%, crafts 89.6%, services 97.5%, owners 98.6%
meals missed, points of all meals, of each one's share of people: bakery 0.66 of 7, smithy 0.66 of 5, bloomery 0.65 of 5, salter 0.38 of 4, weaver 0.36 of 4, spinner 0.35 of 5, owners 0.21 of 15, domestic service 0.15 of 7, porterage 0.09 of 2
owners in towns under 100: 2.0% of all people, fed 99.9%, takings buy 4.0 days' food, purse 24 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 3.3 days' food, purse 14 days'
owners in towns 300 to 1,000: 2.4% of all people, fed 97.9%, takings buy 1.6 days' food, purse 9 days'
owners in towns over 1,000: 4.6% of all people, fed 96.8%, takings buy 1.1 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8066.4      -        0        0      0    1.16
bread               0.0   5775.7      -        0        0      0    0.94
fresh fish          0.0   2257.6      -        0        0      6    2.45
salt              796.1    847.7     66       32        2      4    1.94
salted fish         0.0    776.7      -        0        0      1    1.75
wool                0.0    236.0      -        0        0     14    3.22
cloth             355.5    257.8     63       26       11      5    2.73
yarn                0.0    226.4      -        0        0     38    1.97
iron ore            0.0     79.4      -        0        0      2    1.49
iron                0.0     39.7      -        0        0     18    1.29
tools              47.4     39.7     77       22        0      2    1.46
furs                0.0     36.1      -        0        0     77    0.37
timber              0.0    142.6      -        0        0      0    1.42
workshop           made/d  hands% per head%  input%  idle%
grain farm         8060.1      58         0       0      0
bakery             5763.5      69        15       0     10
fishery            2258.3       3         0       0      0
salt pan            845.1      40         0       0      1
salter              771.6      52        12      10     25
sheep pasture       230.8      47         0       0      0
weaver              166.2      54        16      14     12
spinner             227.1      45         6      16     30
iron mine            79.2      79         0       0      5
bloomery             39.4      56         0       2     40
smithy               38.9      64         0       1     33
trapper              36.1      92         0       0      2
woodcutter          142.3      93         0       0      0
basket met by value, food left out: 65.6%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 30%
spending of those who work: food 71%, salt 7.0%, cloth 13.9%, tools 2.0%, services 6.1%
spending of owners: food 37%, salt 5.1%, cloth 30.2%, tools 4.7%, services 22.6%
coin Gini: everyone 0.75, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    93     0      33680
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2598
salt pan             14     0     0     0       1428
sheep pasture        16     0     0     0        484
    clover and winter roots, from 1705: 0% of them
weaver               26    82     0     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        831
bloomery             43    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        379
woodcutter           31     0     0     0       1411
from over the sea: grain               4.8 a day, listed at most 240.0 a day
from over the sea: salt                2.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              91.5 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8439 people, food 95.4%, other needs 62.0%
each world, people (food met): 8343 (95.0%), 9176 (95.4%), 8223 (95.6%), 8013 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.1, otherwise 23.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 93%, inn 96%, warehouses 89%, flood banks 97%, harbour works 54%, paving 55%, monastery 54%, cathedral 78%, canal cut 91%, station 0%, quarantine and dispensary 97%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.2%, services 98.2%, owners 95.6%
meals missed, points of all meals, of each one's share of people: smithy 0.71 of 7, owners 0.66 of 15, bakery 0.66 of 8, weaver 0.62 of 6, bloomery 0.54 of 5, salter 0.44 of 5, spinner 0.44 of 5, coke furnace 0.21 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.7% of all people, fed 99.9%, takings buy 4.1 days' food, purse 16 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 4.4 days' food, purse 20 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 99.9%, takings buy 2.4 days' food, purse 14 days'
owners in towns over 1,000: 6.7% of all people, fed 90.3%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10100.5      -        0        0      0    1.16
bread               0.0   6172.5      -        0        0      0    0.94
fresh fish          0.0   2163.6      -        0        0      2    2.88
salt              907.1    919.1     61       38        1      3    2.55
salted fish         0.0    757.7      -        0        0      0    2.10
wool                0.0    344.3      -        0        0      1    2.29
cloth             405.0    301.8     61       39        0      1    1.98
yarn                0.0    317.2      -        0        0     32    1.60
iron ore            0.0     84.1      -        0        0      2    1.50
iron                0.0     41.5      -        0        0     17    1.09
tools              54.0     41.2     66       33        0      1    1.31
coal                0.0     33.8      -        0        0     39    0.69
furs                0.0     18.1      -        0        0     89    0.37
timber              0.0     97.9      -        0        0      0    1.75
workshop           made/d  hands% per head%  input%  idle%
grain farm        10091.6      52         0       0      0
bakery             6174.4      64        17       0     13
fishery            2162.2      10         0       0      0
salt pan            882.8      31         0       0      0
salter              748.0      47        14       5     32
sheep pasture       342.3      43         0       0      0
weaver              236.6      63        12       1     17
spinner             316.9      57         6       2     31
iron mine            83.4      79         0       0      1
bloomery              8.3      22         0       0     78
smithy               40.4      72         0       0     27
coal pit             32.9      94         0       0      5
coke furnace         32.5      66         3       0     31
trapper              17.9      94         0       0      0
woodcutter           97.5      94         0       0      0
basket met by value, food left out: 61.6%
work: farming and fishing 33%, industry mining and forestry 41%, services and carrying 26%
spending of those who work: food 70%, salt 10.2%, cloth 12.0%, tools 1.9%, services 6.0%
spending of owners: food 44%, salt 7.1%, cloth 25.5%, tools 4.4%, services 18.8%
coin Gini: everyone 0.73, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    96    87      35613
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2598
salt pan             14     0     0     0       1428
sheep pasture        16    90     0     0        469
    clover and winter roots, from 1705: 90% of them
weaver               29    82    51     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 51% of them
    power looms, from 1805: 0% of them
spinner              42    65     0     0          -
    treadle spinning wheel, from 1535: 65% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        793
bloomery             44    49     1     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 1% of them
coal pit              9     0     0     0       1158
trapper              31     0     0     0        383
woodcutter           30     0     0     0       1403
from over the sea: grain               2.7 a day, listed at most 240.0 a day
from over the sea: salt               34.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              62.1 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 10174 people, food 95.0%, other needs 58.5%
each world, people (food met): 9550 (94.4%), 11450 (95.4%), 10257 (95.2%), 9441 (95.0%)
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 1.3, otherwise 23.5
people living where it stands: wells 99%, chapel 99%, quay 98%, market hall 96%, inn 97%, warehouses 93%, flood banks 98%, harbour works 61%, paving 58%, monastery 56%, cathedral 85%, canal cut 95%, station 0%, quarantine and dispensary 98%, piped water and sewers 0%
food met by living: land 99.7%, crafts 90.5%, services 98.0%, owners 94.2%
meals missed, points of all meals, of each one's share of people: owners 0.86 of 15, smithy 0.83 of 7, bloomery 0.74 of 7, bakery 0.55 of 8, salter 0.49 of 5, weaver 0.47 of 5, spinner 0.42 of 5, coke furnace 0.25 of 2, domestic service 0.07 of 5
owners in towns under 100: 1.0% of all people, fed 99.8%, takings buy 5.1 days' food, purse 20 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.9%, takings buy 4.9 days' food, purse 23 days'
owners in towns 300 to 1,000: 1.2% of all people, fed 99.5%, takings buy 2.4 days' food, purse 14 days'
owners in towns over 1,000: 7.0% of all people, fed 88.0%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12995.3      -        0        0      0    1.08
bread               0.0   7623.8      -        0        0      0    0.87
fresh fish          0.0   2158.5      -        0        0      3    3.29
salt             1093.7   1049.5     58       42        1      2    2.41
salted fish         0.0    806.9      -        0        0      0    2.23
wool                0.0    346.1      -        0        0      2    2.45
cloth             488.3    349.9     58       42        0      0    1.79
yarn                0.0    387.2      -        0        0     24    1.63
iron ore            0.0     99.5      -        0        0      2    1.63
iron                0.0     49.0      -        0        0     14    1.12
tools              65.1     48.3     63       37        0      0    1.30
coal                0.0     44.8      -        0        0     25    0.76
furs                0.0     18.8      -        0        0     84    0.36
timber              0.0     99.7      -        0        0      0    1.70
workshop           made/d  hands% per head%  input%  idle%
grain farm        12992.1      43         0       0      0
bakery             7611.6      55        25       0     14
fishery            2155.4       8         0       0      0
salt pan            970.2      14         0       0      0
salter              796.3      40        15       4     39
sheep pasture       343.0      35         0       0      0
weaver              252.0      60         9       1     25
spinner             381.6      52         5       5     36
iron mine            98.7      71         0       0      2
bloomery              4.7      16         0       0     83
smithy               47.5      71         0       0     27
coal pit             43.6      92         0       0      7
coke furnace         43.2      64         3       1     32
trapper              18.6      93         0       0      1
woodcutter           99.3      93         0       0      0
basket met by value, food left out: 58.3%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 24%
spending of those who work: food 70%, salt 10.7%, cloth 11.8%, tools 2.0%, services 5.5%
spending of owners: food 46%, salt 7.4%, cloth 24.7%, tools 4.5%, services 17.6%
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    97    94      38983
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 90% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2557
salt pan             14     0     0     0       1428
sheep pasture        15    93     0     0        432
    clover and winter roots, from 1705: 93% of them
weaver               33    80    64     0          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 66% of them
    power looms, from 1805: 0% of them
spinner              43    72    34     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 35% of them
iron mine            15     0     0     0        691
bloomery             44    49     3     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 3% of them
coal pit             10     0     0     0       1344
trapper              30     0     0     0        382
woodcutter           30     0     0     0       1374
from over the sea: grain               2.2 a day, listed at most 240.0 a day
from over the sea: salt               80.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth              95.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 13624 people, food 94.9%, other needs 57.5%
each world, people (food met): 12543 (94.3%), 15827 (95.1%), 13704 (95.0%), 12420 (95.1%)
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.1, otherwise 20.2
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 96%, flood banks 98%, harbour works 71%, paving 63%, monastery 57%, cathedral 91%, canal cut 98%, station 99%, quarantine and dispensary 99%, piped water and sewers 98%
food met by living: land 99.6%, crafts 90.2%, services 97.9%, owners 95.0%
meals missed, points of all meals, of each one's share of people: smithy 0.88 of 7, owners 0.74 of 15, bloomery 0.74 of 7, bakery 0.61 of 8, salter 0.51 of 5, weaver 0.49 of 5, spinner 0.43 of 5, coke furnace 0.28 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.3% of all people, fed 99.5%, takings buy 3.8 days' food, purse 15 days'
owners in towns 100 to 300: 5.3% of all people, fed 99.9%, takings buy 4.8 days' food, purse 27 days'
owners in towns 300 to 1,000: 2.4% of all people, fed 99.7%, takings buy 2.4 days' food, purse 12 days'
owners in towns over 1,000: 6.9% of all people, fed 89.5%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17562.1      -        0        0      0    1.13
bread               0.0  10315.9      -        0        0      0    0.89
fresh fish          0.0   2238.9      -        0        0      4    3.97
salt             1464.4   1378.1     57       43        0      1    1.73
salted fish         0.0    996.7      -        0        0      0    2.22
wool                0.0    382.7      -        0        0      3    2.69
cloth             653.9    480.2     57       43        0      0    1.52
yarn                0.0    436.3      -        0        0     14    1.77
iron ore            0.0    133.5      -        0        0      0    1.46
iron                0.0     66.4      -        0        0     10    0.98
tools              87.2     65.8     64       36        0      0    1.03
coal                0.0     64.8      -        0        0      9    0.81
furs                0.0     27.6      -        0        0     62    0.31
timber              0.0    212.4      -        0        0      0    1.46
workshop           made/d  hands% per head%  input%  idle%
grain farm        17541.7      20         0       0      0
bakery            10318.0      44        33       0     16
fishery            2237.9       1         0       0      0
salt pan           1041.3       2         0       0      0
salter              986.0      35        13       5     46
sheep pasture       377.9      22         0       0      0
weaver              272.9      42         7       0     47
spinner             430.0      42         5       9     41
iron mine           132.4      63         0       0      3
bloomery              2.8      11         0       0     89
smithy               63.9      67         0       0     32
coal pit             62.9      76         0       0     22
coke furnace         62.2      57         3       0     40
trapper              26.7      86         0       0      7
woodcutter          180.3      90         0       0      0
basket met by value, food left out: 57.4%
work: farming and fishing 32%, industry mining and forestry 47%, services and carrying 21%
spending of those who work: food 72%, salt 9.3%, cloth 10.8%, tools 1.7%, services 5.9%
spending of owners: food 50%, salt 5.9%, cloth 22.3%, tools 4.0%, services 18.1%
coin Gini: everyone 0.77, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           89   100    98    95      43646
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 93% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2538
salt pan             14     0     0     0       1428
sheep pasture        15    94     0     0        411
    clover and winter roots, from 1705: 94% of them
weaver               36    77    64    50          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 65% of them
    power looms, from 1805: 51% of them
spinner              43    80    46     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 50% of them
iron mine            15     0     0     0        635
bloomery             44    49     4     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1838
trapper              30     0     0     0        379
woodcutter           29     0     0     0       1363
from over the sea: grain               6.4 a day, listed at most 240.0 a day
from over the sea: salt              336.5 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth             198.2 a day, listed at most 180.0 a day
from over the sea: furs                1.0 a day, listed at most 45.0 a day
from over the sea: timber             31.2 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 15930 people, food 94.9%, other needs 55.6%
each world, people (food met): 14544 (94.7%), 18547 (94.9%), 16151 (94.8%), 14480 (95.3%)
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 0.5, otherwise 20.3
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 97%, flood banks 99%, harbour works 78%, paving 73%, monastery 66%, cathedral 95%, canal cut 98%, station 99%, quarantine and dispensary 100%, piped water and sewers 98%
food met by living: land 99.6%, crafts 90.7%, services 98.0%, owners 95.0%
meals missed, points of all meals, of each one's share of people: smithy 0.88 of 8, bloomery 0.78 of 7, owners 0.74 of 15, bakery 0.62 of 8, salter 0.50 of 5, weaver 0.48 of 5, spinner 0.38 of 5, coke furnace 0.27 of 3, domestic service 0.09 of 6
owners in towns under 100: 0.3% of all people, fed 99.7%, takings buy 4.1 days' food, purse 18 days'
owners in towns 100 to 300: 3.9% of all people, fed 99.9%, takings buy 5.6 days' food, purse 31 days'
owners in towns 300 to 1,000: 3.1% of all people, fed 99.8%, takings buy 3.6 days' food, purse 18 days'
owners in towns over 1,000: 7.7% of all people, fed 90.5%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  21227.0      -        0        0      0    1.04
bread               0.0  12433.6      -        0        0      0    0.80
fresh fish          0.0   2234.6      -        0        0      4    4.38
salt             1712.3   1512.9     55       45        0      0    1.70
salted fish         0.0   1010.2      -        0        0      0    2.32
wool                0.0    394.4      -        0        0      4    2.84
cloth             764.6    541.0     55       45        0      0    1.51
yarn                0.0    460.1      -        0        0     11    1.86
iron ore            0.0    160.0      -        0        0      0    1.32
iron                0.0     78.5      -        0        0     10    0.89
tools             101.9     76.3     63       37        0      0    0.91
coal                0.0     79.9      -        0        0      9    0.72
furs                0.0     31.5      -        0        0     53    0.29
timber              0.0    298.0      -        0        0      0    1.44
workshop           made/d  hands% per head%  input%  idle%
grain farm        21200.4      15         0       0      0
bakery            12459.3      35        42       0     16
fishery            2232.4       1         0       0      0
salt pan           1019.8       1         0       0      0
salter              990.0      29        12       4     52
sheep pasture       389.5      21         0       0      0
weaver              283.4      34         8       0     54
spinner             454.6      36         7      12     43
iron mine           158.5      57         0       0      3
bloomery              1.5       8         0       0     92
smithy               74.4      62         0       0     37
coal pit             77.4      69         0       0     28
coke furnace         74.7      53         3       0     44
trapper              30.9      79         0       0     12
woodcutter          268.2      84         0       0      0
basket met by value, food left out: 55.6%
work: farming and fishing 30%, industry mining and forestry 49%, services and carrying 21%
spending of those who work: food 72%, salt 9.8%, cloth 11.3%, tools 1.6%, services 5.8%
spending of owners: food 49%, salt 6.0%, cloth 23.2%, tools 3.7%, services 17.6%
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    98    95      46098
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 94% of them
    reapers, from 1855: 78% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2538
salt pan             14     0     0     0       1428
sheep pasture        15    96     0     0        411
    clover and winter roots, from 1705: 96% of them
weaver               37    78    64    49          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 52% of them
spinner              44    81    49     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            15     0     0     0        635
bloomery             45    49     3     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1944
trapper              30     0     0     0        379
woodcutter           29     0     0     0       1363
from over the sea: grain              16.4 a day, listed at most 240.0 a day
from over the sea: salt              490.7 a day, listed at most 250.0 a day
from over the sea: salted fish         3.7 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth             247.7 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber             27.9 a day, listed at most 270.0 a day
== trials/deaths/b_with_salt.toml

=== 1700 (4 worlds, last 10 years): 7491 people, food 96.0%, other needs 69.5%
each world, people (food met): 7207 (95.3%), 8525 (96.5%), 7135 (95.9%), 7097 (96.3%)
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

=== 1750 (4 worlds, last 10 years): 8608 people, food 95.8%, other needs 67.3%
each world, people (food met): 7801 (95.0%), 9890 (96.6%), 8317 (96.0%), 8422 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.1, otherwise 23.5
people living where it stands: wells 99%, chapel 99%, quay 97%, market hall 94%, inn 96%, warehouses 90%, flood banks 97%, harbour works 50%, paving 50%, monastery 50%, cathedral 81%, canal cut 92%, station 0%, quarantine and dispensary 96%, piped water and sewers 0%
food met by living: land 99.6%, crafts 89.6%, services 98.0%, owners 97.7%
meals missed, points of all meals, of each one's share of people: smithy 0.70 of 6, bakery 0.64 of 8, bloomery 0.47 of 4, weaver 0.47 of 5, spinner 0.44 of 4, salter 0.43 of 4, owners 0.32 of 15, coke furnace 0.18 of 2, domestic service 0.10 of 7
owners in towns under 100: 1.5% of all people, fed 99.8%, takings buy 3.4 days' food, purse 11 days'
owners in towns 100 to 300: 6.1% of all people, fed 99.9%, takings buy 3.5 days' food, purse 16 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.0%, takings buy 1.7 days' food, purse 9 days'
owners in towns over 1,000: 5.7% of all people, fed 94.9%, takings buy 0.7 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10534.5      -        0        0      0    1.06
bread               0.0   6936.2      -        0        0      0    0.87
fresh fish          0.0   2172.3      -        0        0      7    2.84
salt              925.2   1178.3     68       32        0      1    0.99
salted fish         0.0    862.4      -        0        0      0    1.77
wool                0.0    271.9      -        0        0      2    2.41
cloth             413.1    338.8     65       34        1      1    2.10
yarn                0.0    256.4      -        0        0     27    1.55
iron ore            0.0     93.0      -        0        0      4    1.90
iron                0.0     46.2      -        0        0     16    1.22
tools              55.1     46.2     72       28        0      1    1.40
coal                0.0     39.6      -        0        0     35    0.71
furs                0.0     40.8      -        0        0     74    0.36
timber              0.0    125.1      -        0        0      0    1.46
workshop           made/d  hands% per head%  input%  idle%
grain farm        10520.1      48         0       0      0
bakery             6927.0      60        22       0     12
fishery            2169.1       8         0       0      0
salt pan           1063.8      44         0       0      3
salter              851.1      47        14       7     29
sheep pasture       267.3      47         0       0      1
weaver              187.4      59        12       2     22
spinner             253.7      56         5       3     33
iron mine            92.2      70         0       0      1
bloomery              6.8      29         0       3     68
smithy               45.6      67         0       0     32
coal pit             38.2      76         0       0     23
coke furnace         38.0      50         3       2     45
trapper              40.7      90         0       0      1
woodcutter          117.5      93         0       0      0
rock-salt mine      107.0      73         0       0      1
basket met by value, food left out: 66.5%
work: farming and fishing 36%, industry mining and forestry 37%, services and carrying 27%
spending of those who work: food 73%, salt 4.5%, cloth 13.0%, tools 2.4%, services 6.9%
spending of owners: food 44%, salt 3.0%, cloth 25.7%, tools 5.2%, services 22.0%
coin Gini: everyone 0.73, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    95    72      37614
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 72% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    83     0     0       1427
    iron evaporation pans, from 1580: 83% of them
sheep pasture        16    86     0     0        471
    clover and winter roots, from 1705: 86% of them
weaver               30    82    35     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 36% of them
    power looms, from 1805: 0% of them
spinner              42    67     0     0          -
    treadle spinning wheel, from 1535: 67% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    48     0     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 0% of them
coal pit              9     0     0     0       1180
trapper              30     0     0     0        381
woodcutter           30     0     0     0       1421
rock-salt mine        6     0     0     0        481
from over the sea: grain              13.7 a day, listed at most 240.0 a day
from over the sea: salt                5.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                4.1 a day, listed at most 90.0 a day
from over the sea: cloth             149.6 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              7.2 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 10423 people, food 95.1%, other needs 62.6%
each world, people (food met): 9267 (95.0%), 12800 (95.3%), 10111 (95.1%), 9514 (95.1%)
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

=== 1850 (4 worlds, last 10 years): 13941 people, food 94.9%, other needs 61.0%
each world, people (food met): 12316 (94.6%), 17250 (95.3%), 13738 (94.8%), 12459 (94.7%)
meals missed: 0.0% for lack of food on sale, 5.1% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.7, of sickness and calamity 0.1, otherwise 20.3
people living where it stands: wells 100%, chapel 100%, quay 99%, market hall 98%, inn 98%, warehouses 96%, flood banks 99%, harbour works 72%, paving 68%, monastery 62%, cathedral 92%, canal cut 97%, station 99%, quarantine and dispensary 99%, piped water and sewers 98%
food met by living: land 99.5%, crafts 90.1%, services 97.8%, owners 94.8%
meals missed, points of all meals, of each one's share of people: smithy 0.87 of 7, owners 0.75 of 15, bakery 0.71 of 8, bloomery 0.60 of 6, weaver 0.51 of 5, salter 0.51 of 5, spinner 0.42 of 5, coke furnace 0.23 of 3, domestic service 0.11 of 6
owners in towns under 100: 0.4% of all people, fed 99.5%, takings buy 3.6 days' food, purse 13 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.8%, takings buy 4.6 days' food, purse 28 days'
owners in towns 300 to 1,000: 3.3% of all people, fed 99.5%, takings buy 2.4 days' food, purse 11 days'
owners in towns over 1,000: 6.8% of all people, fed 89.3%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17634.9      -        0        0      0    1.25
bread               0.0  10822.1      -        0        0      0    1.00
fresh fish          0.0   2244.2      -        0        0      4    4.17
salt             1498.5   1609.4     62       38        0      0    0.99
salted fish         0.0   1063.3      -        0        0      0    2.28
wool                0.0    343.0      -        0        0      3    2.77
cloth             669.1    510.3     59       41        0      0    1.66
yarn                0.0    388.4      -        0        0     16    1.81
iron ore            0.0    148.0      -        0        0      3    2.11
iron                0.0     72.9      -        0        0     12    1.33
tools              89.2     70.3     65       35        0      0    1.38
coal                0.0     73.1      -        0        0     15    0.83
furs                0.0     42.8      -        0        0     67    0.34
timber              0.0    228.9      -        0        0      0    1.59
workshop           made/d  hands% per head%  input%  idle%
grain farm        17583.1      21         0       0      0
bakery            10831.8      44        33       0     15
fishery            2242.3       6         0       0      0
salt pan           1402.3      12         0       0      1
salter             1031.2      37        12       4     44
sheep pasture       336.0      34         0       0      0
weaver              244.6      40         7       0     48
spinner             378.3      41         4       9     43
iron mine           145.9      56         0       0      2
bloomery              3.1      15         0       2     83
smithy               68.5      59         0       0     39
coal pit             71.0      73         0       0     25
coke furnace         67.4      50         4       3     42
trapper              42.2      86         0       0      2
woodcutter          218.7      86         0       0      0
rock-salt mine      176.4      64         0       0      1
basket met by value, food left out: 60.0%
work: farming and fishing 32%, industry mining and forestry 46%, services and carrying 22%
spending of those who work: food 74%, salt 5.6%, cloth 11.9%, tools 2.3%, services 6.7%
spending of owners: food 50%, salt 3.4%, cloth 22.8%, tools 4.9%, services 18.8%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    99    94      45621
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 95% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    92     0     0       1427
    iron evaporation pans, from 1580: 92% of them
sheep pasture        15    96     0     0        441
    clover and winter roots, from 1705: 96% of them
weaver               36    79    61    41          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 61% of them
    power looms, from 1805: 46% of them
spinner              44    79    44     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 47% of them
iron mine            15     0     0     0        734
bloomery             45    47     4     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 4% of them
coal pit             11     0     0     0       1687
trapper              30     0     0     0        383
woodcutter           30     0     0     0       1405
rock-salt mine        7     0     0     0        537
from over the sea: grain              32.2 a day, listed at most 240.0 a day
from over the sea: salt               27.8 a day, listed at most 250.0 a day
from over the sea: salted fish         2.9 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth             257.9 a day, listed at most 180.0 a day
from over the sea: furs                1.3 a day, listed at most 45.0 a day
from over the sea: timber              9.5 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 16346 people, food 94.6%, other needs 57.6%
each world, people (food met): 14439 (94.5%), 20048 (94.1%), 16213 (94.7%), 14685 (95.0%)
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
