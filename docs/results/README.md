# Results

One file per experiment, never edited afterwards; a rerun gets a new number.
Make one with `tools/record-run.sh`. Results from before v0.30.296 are only in the
[archive](../archive/research_record.md) and do not keep their commands (Q-023).

## Where the shipped packs stand (30 years, 8 maps, 3 histories, v0.30.294)

Baselines from R-005 and R-006 against the 30-year bands of the
[benchmarks](../historical_benchmarks.md), section 7.

| Measure | 1400 now | 1400 band | | 1850 now | 1850 band | |
| --- | --- | --- | --- | --- | --- | --- |
| People, times the start | 1.09 | 1.02–1.15 | in | 1.26 | 1.28–1.48 | **low** |
| Food needs met | 96.4% | 95–98% | in | 94.8% | 97–99.5% | **low** |
| Other needs met | 52.9% | 55–75% | **low** | 54.5% | 78–92% | **low** |
| First towns deserted | 1.2% | at most 3% | in | 0.0% | at most 1.5% | in |
| Poorest tenth of towns, food | 89.5% | at least 88% | in | 88.2% | at least 93% | **low** |
| Grain price, dearest / cheapest month | 1.99× | 1.55–2.15× | in | 1.50× | 1.15–1.50× | at the edge |
| Coin inequality (Gini) | 0.79 | 0.35–0.55 | **high** | not listed here | 0.50–0.68 | see R-006 |

Not reported by the scorecard: cloth and tools met, work by sector, hold fill (Q-019).

## Experiments

| ID | Build | Question | Outcome | Decision |
| --- | --- | --- | --- | --- |
| [R-001](R-001-speed-fingerprints.md) | v0.30.296 | Do switched-off rules change nothing? | Yes, identical | D-025 |
| [R-002](R-002-canary-uncap.md) | v0.30.290 | Four switches, 5 years | Stable | — |
| [R-003](R-003-diagnose-470y.md) | v0.30.291 | Four switches over 470 years | Tools up, cloth not | D-026 |
| [R-004](R-004-textile-470y.md) | v0.30.296 | Textile machines and sewers over 470 years | Population collapses | D-027 |
| [R-005](R-005-scorecard-1400.md) | v0.30.294 | Four switches; hired carriers (1400) | Both fail | D-026, D-027 |
| [R-006](R-006-scorecard-1850-and-splits.md) | v0.30.294 | The same on 1850; carriers split | All fail | D-026, D-027 |
| [R-007](R-007-switches-alone-1400.md) | v0.30.300 | Each of the four switches alone (1400) | `stock_for_hands` widens the grain swing (+0.42) and costs the poorest tenth (−1.0); `share_goods_budget` moves 16 points to tools and 10 from cloth; the other two are noise | waits for 1850 and gate M |
