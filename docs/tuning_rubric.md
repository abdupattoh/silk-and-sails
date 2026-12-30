# Tuning rubric

How a change is judged. **Change only with the owner's approval**, noted in
[decisions.md](decisions.md). What the owner has not set is marked **not set**.

Layers, each resting on the one below: [settings](settings.md) →
[decisions](decisions.md) → [results](results/README.md) → this rubric →
[historical benchmarks](historical_benchmarks.md).

## Aim

"Matching historical reality (including hunger, pop growth, shocks, loss and
regrowth of communities, etc.), with enough knobs to match it, but also of course
stability." (D-010)

## Must always hold

| Rule | Checked by |
| --- | --- |
| Coin and goods add up | tests (`hard.rs`, `economy.rs`) |
| All tests pass | `cargo test --profile fast-test --features sim-core/slow-tests` |
| A new rule, switched off, changes nothing: speed fingerprints identical (D-025) | `examples/speed.rs` |
| A year unlocks only inventions or outside shocks, never death rates, town pull, owners' share, shared income or enclosure (D-025) | review |
| No rule about sizes or places hard-coded where the packs should say it (D-002) | review |

## Which gate applies

| Gate | For | Passes when | Source |
| --- | --- | --- | --- |
| A | A new rule or feature | The effect looked for is more than 2 standard errors, paired map by map | CLAUDE.md, D-022 |
| B | Removing an artificial clamp | Nothing gets worse beyond noise | D-022 |
| C | The four PR 2 switches (shared budget, stand-ins, stock for hands, free crafts) | Other needs improves, and poorest tenth and deserted towns hold or improve, in both eras | D-025 |

- "Noise" means a difference under twice its standard error.
- Standard run: `scorecard` with `--maps 8 --lucks 3`, 30 years, both packs.
- Quick check first: `canary`, several seeds, 5 years. It cannot promote anything.
- "Hold" in gate C is read as "not worse beyond noise": the agent's reading, [Q-001](open_questions.md).
- With ten measures, one may clear the bar by chance. Look for the effect expected.
- **Not set:** which measure wins when they disagree (Q-013); whether grain swing guards gate C (Q-014); what gate applies to a change that is both new and removes a clamp.
- Export famines may happen, but not as the normal state of a healthy community (D-015). **Not set** as a number.
- Tuning time is limited; long runs go in the background (D-006).

## Target bands

Full tables and sources: [historical benchmarks](historical_benchmarks.md),
section 7 for the scorecard. Whether these are gates or aims is **not set**
(Q-015). Where the shipped packs stand against them is in
[results](results/README.md).

## Recording a change

1. Write what differs as a file in `trials/`, with a row in `settings_register.toml`.
2. Run it with `tools/record-run.sh`, so the command and output are kept.
3. Add the result to `results/README.md`.
4. Decide by the gate above; add a row to `decisions.md`, naming the gate.
5. If a pack changes, set `since` and `why` in the register and regenerate `settings.md`.
