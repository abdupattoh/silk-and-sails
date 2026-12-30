# R-003: 470 years, good by good, with and without the four switches

- Build: v0.30.291
- Command: `diagnose northern_1400.toml continuous_1400_1870.toml [OVERLAY] --years 470 --seeds 2 --window 2 --at 1402,1600,1750,1850,1870`
- 2 worlds each, seeds 1 and 2; no error bars (Q-020).

## Reading

- Tools met rise at every checkpoint (37% to 53% in 1870); cloth does not (38% to 33%).
- Other needs end at 36% against 34%: far under the benchmark of 78% for 1870.
- Population in 1870 about 16,200 against 14,400 (about 4.2 and 3.8 times the start).

## Output

### without

```text
=== 1402 (2 worlds, last 2 years): 3848 people, food 95.2%, other needs 52.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4094.0      -        0        0      0    1.28
bread               0.0   3241.3      -        0        0      0    1.10
fresh fish          0.0   1144.2      -        0        0     26    3.11
salt              413.7    436.6     60       29       12     22    2.66
salted fish      1048.6    612.0     46       50        4      9    2.75
wool                0.0    201.5      -        0        0      2    1.33
cloth             184.7    156.2     76       19        4      9    2.35
yarn                0.0    164.1      -        0        0     22    0.84
iron ore            0.0     34.4      -        0        0      7    0.56
iron                0.0     13.8      -        0        0     44    0.43
tools              24.6     12.4     41       59        1      2    0.98
furs                0.0     35.2      -        0        0     11    0.28
timber              0.0     86.2      -        0        0      0    0.62
workshop           made/d  hands% per head%  input%  idle%
grain farm         4024.6      37         0       0      0
bakery             3267.4      51        48       0      0
fishery            1147.2       0         0       0      0
salt pan            430.9      14         0       0      0
salter              570.5      28        21      43      8
sheep pasture       201.5      81         0       0      1
weaver              132.4      56        40       1      4
spinner             163.0      67         7       2     24
iron mine            34.2      62         0       0     31
bloomery             13.3      63         0       0     37
smithy               11.6      53         1       0     46
trapper              34.8      70         0       0     25
woodcutter           76.3      94         0       0      2

=== 1600 (2 worlds, last 2 years): 7161 people, food 95.9%, other needs 41.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8453.4      -        0        0      0    1.47
bread               0.0   5417.1      -        0        0      0    1.27
fresh fish          0.0   1707.5      -        0        0     19    3.56
salt              769.7    647.4     50       25       25     41    4.33
salted fish      1951.2    852.0     36       48       16     30    4.42
wool                0.0    225.2      -        0        0     40    4.27
cloth             343.7    176.2     49       14       36     41    4.62
yarn                0.0    189.9      -        0        0     55    3.41
iron ore            0.0     26.8      -        0        0      1    0.88
iron                0.0     17.1      -        0        0     17    0.94
tools              45.8     17.6     40       59        1      4    1.24
furs                0.0     20.1      -        0        0     70    0.42
timber              0.0     77.3      -        0        0      0    1.15
workshop           made/d  hands% per head%  input%  idle%
grain farm         8447.3      48         0       0      0
bakery             5394.7      63        19       0     10
fishery            1706.8       2         0       0      0
salt pan            620.2       3         0       0      0
salter              852.4      17        18      53      9
sheep pasture       224.8      51         0       0      0
weaver              154.6      23        27      44      1
spinner             187.5      35        11      41     10
iron mine            26.5      79         0       0     15
bloomery             16.5      57         0       0     42
smithy               17.2      54         0       0     45
trapper              20.1      90         0       0      3
woodcutter           77.3      93         0       0      0

=== 1750 (2 worlds, last 2 years): 10626 people, food 96.0%, other needs 41.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13111.6      -        0        0      0    1.29
bread               0.0   8116.6      -        0        0      0    1.12
fresh fish          0.0   2023.0      -        0        0     27    3.29
salt             1142.2    946.9     50       29       22     29    3.12
salted fish      2895.4   1224.6     34       54       12     19    3.36
wool                0.0    296.8      -        0        0     51    3.93
cloth             510.0    297.8     55       17       28     31    3.61
yarn                0.0    252.9      -        0        0     56    3.41
iron ore            0.0     64.6      -        0        0      1    0.65
iron                0.0     23.5      -        0        0      7    0.44
tools              68.0     24.4     33       67        0      0    0.49
coal                0.0     27.3      -        0        0     15    0.36
furs                0.0     39.2      -        0        0     45    0.30
timber              0.0    197.4      -        0        0      0    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm        13096.4      28         0       0      0
bakery             8079.2      51        30       0     12
fishery            2022.1       1         0       0      0
salt pan            815.5       0         0       0      0
salter             1198.9      20        19      47      9
sheep pasture       294.8      33         0       0      0
weaver              202.4      20        22      48      5
spinner             251.8      27        12      51      6
iron mine            64.5      86         0       0      3
bloomery              0.6      11         0       0     89
smithy               23.9      59         0       0     40
coal pit             26.3      62         0       0     38
coke furnace         22.2      47         1       0     52
trapper              39.1      88         0       0      2
woodcutter          196.1      87         0       0      0

=== 1850 (2 worlds, last 2 years): 13450 people, food 95.2%, other needs 35.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16698.3      -        0        0      1    1.35
bread               0.0   9950.7      -        0        0      1    1.22
fresh fish          0.0   2007.5      -        0        0     28    3.41
salt             1445.8    967.9     41       21       38     49    3.88
salted fish      3664.9   1254.6     30       46       24     34    3.96
wool                0.0    269.2      -        0        0     60    3.97
cloth             645.6    269.7     41       14       45     45    4.00
yarn                0.0    219.8      -        0        0     65    3.57
iron ore            0.0     66.4      -        0        0      0    0.52
iron                0.0     29.2      -        0        0      4    0.36
tools              86.1     28.5     36       64        0      0    0.38
coal                0.0     26.2      -        0        0      9    0.36
furs                0.0     49.5      -        0        0     36    0.28
timber              0.0    232.6      -        0        0      0    0.96
workshop           made/d  hands% per head%  input%  idle%
grain farm        16693.3      17         0       0      0
bakery             9945.3      43        33       1     14
fishery            2005.9       2         0       0      0
salt pan            815.8       0         0       0      0
salter             1244.5      13        13      60      8
sheep pasture       266.7      25         0       0      0
weaver              183.1      10        25      61      2
spinner             215.3      15        16      61      6
iron mine            65.5      78         0       0     11
bloomery              0.6       9         0       0     91
smithy               27.9      55         0       0     45
coal pit             24.9      53         0       0     47
coke furnace         27.4      37         1       0     61
trapper              49.0      83         0       0      5
woodcutter          232.4      87         0       0      0

=== 1870 (2 worlds, last 2 years): 14442 people, food 95.8%, other needs 33.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18095.4      -        0        0      0    1.32
bread               0.0  10695.8      -        0        0      0    1.14
fresh fish          0.0   2016.8      -        0        0     29    3.64
salt             1552.4   1009.5     39       20       41     52    4.39
salted fish      3935.2   1276.0     28       44       28     40    4.40
wool                0.0    275.4      -        0        0     63    4.08
cloth             693.2    279.4     38       13       49     46    4.27
yarn                0.0    226.1      -        0        0     69    3.77
iron ore            0.0     67.0      -        0        0      0    0.53
iron                0.0     41.9      -        0        0      5    0.37
tools              92.4     36.7     37       63        0      1    0.62
coal                0.0     29.7      -        0        0      8    0.35
furs                0.0     41.9      -        0        0     53    0.31
timber              0.0    238.6      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm        18087.3      15         0       0      0
bakery            10618.3      47        30       0     15
fishery            2015.4       4         0       0      0
salt pan            814.9       0         0       0      0
salter             1264.4      14        12      65      5
sheep pasture       276.3      23         0       0      0
weaver              185.7      10        22      65      1
spinner             232.1      14        15      65      5
iron mine            66.9      87         0       0      4
bloomery              0.4       6         0       0     94
smithy               37.0      59         0       0     40
coal pit             28.3      54         0       0     46
coke furnace         40.7      47         1       0     52
trapper              41.8      87         0       0      2
woodcutter          238.0      89         0       0      0
```

### with trials/uncap_crafts.toml

```text
=== 1402 (2 worlds, last 2 years): 3852 people, food 94.3%, other needs 49.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4152.7      -        0        0      0    1.31
bread               0.0   3151.4      -        0        0      0    1.13
fresh fish          0.0   1185.4      -        0        0     33    3.31
salt              414.1    427.4     49       42        8     16    2.35
salted fish      1049.6    650.8     49       44        7     15    2.99
wool                0.0    156.2      -        0        0      1    1.16
cloth             184.9    112.9     55       42        3      7    2.09
yarn                0.0    120.7      -        0        0     17    0.76
iron ore            0.0     35.6      -        0        0      6    0.73
iron                0.0     15.6      -        0        0     43    0.47
tools              24.7     15.6     55       43        1      4    1.14
furs                0.0     32.5      -        0        0     10    0.25
timber              0.0     87.1      -        0        0      0    0.60
workshop           made/d  hands% per head%  input%  idle%
grain farm         4078.7      38         0       0      0
bakery             3170.2      47        51       0      1
fishery            1186.6       0         0       0      0
salt pan            425.0      14         0       0      0
salter              613.3      26        25      45      4
sheep pasture       155.5      78         0       0      4
weaver               96.3      64        26       0     10
spinner             119.9      64         5       1     30
iron mine            35.1      54         0       0     36
bloomery             14.9      59         1       1     39
smithy               14.6      52         2       0     46
trapper              32.1      61         0       0     33
woodcutter           79.2      91         0       0      4

=== 1600 (2 worlds, last 2 years): 7800 people, food 96.8%, other needs 57.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9049.6      -        0        0      1    1.84
bread               0.0   5991.5      -        0        0      1    1.64
fresh fish          0.0   2403.8      -        0        0     20    4.64
salt              838.5    952.4     62       33        5     13    3.38
salted fish      2125.4   1446.6     56       36        8     16    4.49
wool                0.0    248.4      -        0        0     37    4.73
cloth             374.4    191.2     48       29       23     26    4.76
yarn                0.0    201.5      -        0        0     50    3.91
iron ore            0.0     62.1      -        0        0     11    2.17
iron                0.0     30.7      -        0        0     18    1.93
tools              49.9     29.7     59       39        1      5    2.09
furs                0.0     18.6      -        0        0     73    0.34
timber              0.0    113.0      -        0        0      0    1.54
workshop           made/d  hands% per head%  input%  idle%
grain farm         9030.3      53         0       0      0
bakery             5991.2      65        24       1      6
fishery            2403.6       3         0       0      0
salt pan            950.6      34         0       0      0
salter             1435.4      32        29      30      8
sheep pasture       246.4      46         0       0      0
weaver              164.7      36        16      37      5
spinner             203.0      39         9      38     11
iron mine            61.7      77         0       0     11
bloomery             29.8      61         0       7     31
smithy               28.4      54         0       2     44
trapper              18.5      91         0       0      3
woodcutter          112.9      93         0       0      0

=== 1750 (2 worlds, last 2 years): 11764 people, food 96.3%, other needs 45.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14526.7      -        0        0      0    1.53
bread               0.0   8863.5      -        0        0      0    1.36
fresh fish          0.0   2399.2      -        0        0     30    4.39
salt             1264.6   1120.8     49       37       14     21    3.75
salted fish      3205.5   1636.8     44       42       14     20    4.40
wool                0.0    288.5      -        0        0     47    4.51
cloth             564.6    270.0     45       35       20     20    4.05
yarn                0.0    284.1      -        0        0     50    3.88
iron ore            0.0    121.7      -        0        0      4    0.71
iron                0.0     57.0      -        0        0     13    0.45
tools              75.3     42.5     55       45        0      0    0.54
coal                0.0     61.6      -        0        0     15    0.35
furs                0.0     29.3      -        0        0     50    0.31
timber              0.0    184.8      -        0        0      0    1.02
workshop           made/d  hands% per head%  input%  idle%
grain farm        14508.3      21         0       0      0
bakery             8867.2      43        38       0     11
fishery            2399.5       3         0       0      0
salt pan           1050.7       3         0       0      0
salter             1616.4      15        27      45      8
sheep pasture       286.2      35         0       0      0
weaver              203.6      22        21      44      8
spinner             282.6      25        15      50      8
iron mine           121.0      67         0       0     10
bloomery              0.6      10         0       0     90
smithy               42.0      61         0       0     38
coal pit             59.5      66         0       0     32
coke furnace         54.4      53         2       0     44
trapper              29.0      82         0       0     12
woodcutter          183.8      88         0       0      0

=== 1850 (2 worlds, last 2 years): 15166 people, food 94.2%, other needs 34.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18510.8      -        0        0      1    1.41
bread               0.0  11689.5      -        0        0      1    1.24
fresh fish          0.0   2397.7      -        0        0     32    3.92
salt             1630.3   1125.5     37       36       27     33    3.85
salted fish      4132.7   1573.2     33       42       25     32    4.02
wool                0.0    264.6      -        0        0     51    4.37
cloth             728.0    242.1     31       33       35     37    4.29
yarn                0.0    258.9      -        0        0     51    3.75
iron ore            0.0     95.9      -        0        0      1    0.73
iron                0.0     60.8      -        0        0      7    0.42
tools              97.1     52.8     50       49        1      2    0.52
coal                0.0     55.1      -        0        0      9    0.36
furs                0.0     36.9      -        0        0     30    0.35
timber              0.0    273.6      -        0        0      0    0.99
workshop           made/d  hands% per head%  input%  idle%
grain farm        18491.1       7         0       0      0
bakery            11673.6      31        47       1     14
fishery            2397.9       3         0       0      0
salt pan            999.9       0         0       0      0
salter             1552.8      13        21      51     12
sheep pasture       261.8      32         0       0      0
weaver              178.1       9        27      48      8
spinner             247.4      15        18      52     12
iron mine            93.8      65         0       0      5
bloomery              2.9      10         0       0     90
smithy               51.8      46         1       0     51
coal pit             52.4      48         0       0     46
coke furnace         54.7      35         5       0     59
trapper              36.3      58         0       0     32
woodcutter          271.8      78         0       0      3

=== 1870 (2 worlds, last 2 years): 16234 people, food 96.0%, other needs 36.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  20294.0      -        0        0      0    1.34
bread               0.0  12053.5      -        0        0      0    1.18
fresh fish          0.0   2404.4      -        0        0     32    4.25
salt             1745.1   1199.9     39       36       25     32    4.22
salted fish      4423.6   1691.9     34       40       25     33    4.37
wool                0.0    288.7      -        0        0     57    4.51
cloth             779.2    263.1     33       31       36     36    4.37
yarn                0.0    295.3      -        0        0     61    4.03
iron ore            0.0    131.6      -        0        0      2    0.63
iron                0.0     64.0      -        0        0      8    0.40
tools             103.9     56.8     53       47        0      1    0.41
coal                0.0     59.3      -        0        0      9    0.30
furs                0.0     51.9      -        0        0     37    0.25
timber              0.0    208.7      -        0        0      0    0.76
workshop           made/d  hands% per head%  input%  idle%
grain farm        20281.1       5         0       0      0
bakery            11999.1      32        44       0     17
fishery            2404.6       3         0       0      0
salt pan           1037.4       0         0       0      0
salter             1666.0      12        22      51     10
sheep pasture       285.7      24         0       0      0
weaver              207.8       7        28      59      3
spinner             295.3      10        20      60      7
iron mine           131.0      66         0       0      6
bloomery              0.8       5         0       0     95
smithy               55.0      49         0       0     49
coal pit             57.8      54         0       0     43
coke furnace         61.6      48         2       0     50
trapper              51.6      74         0       0     15
woodcutter          206.2      87         0       0      0
```
