# R-013: Fingerprints and two tests after the tithe fix

- Build: the commit that made the fix (v0.30.309)
- Figures copied by hand from the runs' output; the old code is v0.30.308

## Speed fingerprints (`cargo run --release -p sim-core --example speed`)

| Pack | Before | After |
| --- | --- | --- |
| 1400 | a5f3d314b8b41bbf | d57c9d15721b293e |
| 1850 | ec1837d34ec5e8cd | 448351edc460b112 |

## Largest town after ten years, without and with food orders, seeds 1 to 8

| Build | Without | With |
| --- | --- | --- |
| old | 1121 1027 746 1061 976 892 986 1103 | 1362 1395 1257 1313 1020 1079 1538 1274 |
| new | 1232 999 661 1014 833 809 914 1041 | 1462 1329 1476 1208 1410 1065 1399 1250 |

## Robberies in 1440 days, with and without a watch, seeds 0 to 15 (totals)

| Build | With | Without |
| --- | --- | --- |
| old | 2419 | 2750 |
| new | 2489 | 2685 |
