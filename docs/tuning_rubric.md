# Tuning rubric

How a change is judged. **Change only with the owner's approval**, noted in
[decisions.md](decisions.md). This version is D-031.

Layers, each resting on the one below: [settings](settings.md) →
[decisions](decisions.md) → [results](results/README.md) → this rubric →
[historical benchmarks](historical_benchmarks.md).

## Aim

A strong engine that works for centuries, matching history (hunger, growth,
shocks, communities lost and regrown) with knobs to fit it, and stable (D-010).
**Do not tune to a local optimum.** A 30-year snapshot, or a narrow band, is not
the goal; the long trajectory is (D-031).

## Floors come from history

A floor or ceiling may **veto** a change only if the benchmarks give a
historical source for it. Do not add floors out of modern ideas of what people
ought to have: hunger and poverty happened.

| Measure | Sourced? | So it |
| --- | --- | --- |
| Population path, deserted settlements, urban share | yes (section 2) | can veto |
| Work by sector | yes (section 3) | can veto |
| Inequality (Gini) | yes (section 4.2) | can veto |
| Grain price swing and spread between towns | yes (section 5) | can veto, on the guard bands below |
| Food met, poorest tenth's food, other needs, cloth and tools met, hold fill | **no**: modelling aims (Q-034) | shows direction and is flagged; does not veto alone |

A flagged fall (more than 1.5 points in food met or the poorest tenth's food)
goes to the owner with the result.

**Guard bands for the grain price swing** (dearest over cheapest month):
1.55–2.25× in 1400, 1.15–1.55× in 1850. They are a little wider than the
benchmarks on purpose.

## Priority when measures disagree

| Tier | What | Passes when |
| --- | --- | --- |
| 0 | Coin and goods add up; same inputs give the same run; no collapse of the world | always |
| 1 | Survival: population, deserted settlements (and, flagged only, food met and the poorest tenth) | stays inside its sourced band, or moves toward it if outside |
| 2 | Living standards and structure over time: population path, work by sector, other needs, cloth, tools | the reason to make a change: it moves toward the benchmarks |
| 3 | Market detail: grain swing, spread between towns, hold fill, Gini | stays inside a plausible historical band |

**The rule:** a change passes if it moves measures that are outside their bands
toward them, without pushing a sourced measure that is inside its band out of it.

**Give and take:** a guard still inside its band may lose up to 1.5 points when a
tier 2 measure that was outside improves by at least 2 points and more than 2
standard errors. At or outside its edge, it may not get worse beyond 2 standard
errors.

## Which run decides

| Run | Settings | Decides |
| --- | --- | --- |
| Canary | several seeds, 5 years | nothing; catches breakage |
| 30-year scorecard | 8 maps × 3 histories, each era pack | screens. It rejects only a tier 0 failure or harm with no long-run case |
| **Multi-century (gate M)** | 8 maps, 1400–1870 (later 2000), paired, checkpoints 1430, 1600, 1750, 1850, 1870 | **any rule meant to hold across time**, judged on the trajectory, not one year |

Gate M is run with `scorecard --at 1430,1600,... --base-layer FILE`, which gives
error bars at every checkpoint. Until it has been run, such a rule is left
undecided, not rejected.

- "Noise" means a difference under twice its standard error.
- A new feature must show its effect above noise. Removing an artificial clamp
  only has to do no harm (D-022).
- **Never reject a bundle of several changes without trying each alone.**
- With many measures one may pass by chance; look for the effect expected.
- A year may unlock only inventions or outside shocks (D-025).
- A new rule starts behind a default-off switch, and switched off must leave the
  speed fingerprints identical (D-025). No sizes or places hard-coded (D-002).

## Switches do not pile up

- **Lab knobs** stay: real historical or institutional levers (policies, taxes,
  `from_year`, rents, transport and recipe figures).
- **Trial switches** end. Once a decision promotes one, the old branch is removed
  and the rule is unconditional. Once a decision rejects one after trying it
  alone, it is deleted from the engine; its code and results stay in git and
  [results](results/README.md), with the commit named in the decision.

## Recording a change

1. Write what differs as a file in `trials/`, with a row in `settings_register.toml`.
2. Run it with `tools/record-run.sh`, so the command and output are kept.
3. Add the result to `results/README.md`.
4. Decide by the above; add a row to `decisions.md`, naming the run that decided.
5. If a pack changes, set `since` and `why` in the register and regenerate `settings.md`.
