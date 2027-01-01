# Tuning rubric

Status: LIVE. Changed only with the owner's approval.

How a change is judged. **Change only with the owner's approval**, noted in
[decisions.md](decisions.md). This version is D-031, with D-060 against fitting too closely.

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

Runs over `regions/britain.toml` are judged by section 8 of the benchmarks, which marks
row by row what can veto (D-079). There the grain rows are not judged, and the guard bands
below do not hold, until they are measured as their source does (Q-081, Q-066).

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

## Calibrate, do not fit

A model with enough free numbers can be bent to any curve and still be wrong (D-060).

- **Set an input by its own source, never by the outcome.** What a farmer brings in, what
  freight costs and how many plague kills may be set to what history gives for *that*
  figure. A number with no source may not be moved to bring people, towns or prices into
  their bands. If sourced inputs still miss a band, a mechanism is missing or wrong: look
  for it.
- **Set it once.** A figure anchored to its source is not nudged again because an outcome
  is a little off.
- **No dated steps to fit dated checkpoints.** A run of dated gains or shares can trace any
  path. Each needs a source for its own size and date.
- **Say first what a change should do,** in the trial's file, and compare after.
- **Count the guesses.** `tools/guesses.py PACK TRIAL...` lists what a bundle adds by how well
  founded it is. A bundle that goes into a pack should not leave it with more guesses than
  before; if it must, the decision says why. A guess that does little over centuries goes.
- **Keep maps back.** Maps 1 to 8 are what everything is tried on. Before a pack changes, the
  bundle is run **once** on maps it has never seen (`scorecard --first-map 101 --maps 16`), and
  must keep to its bands there. Maps that have been looked at are no longer unseen: after a
  failure the next try takes the next sixteen (201 to 216).
- **Keep dates back.** In worlds that open from 1700 on, 1800 and 1850 are a test (D-135): they are
  looked at, and no number is set by them. Neither the mean nor the root mean square of the distance
  from history is ever a thing to tune for; they say whether a rule brought the world nearer.
- **Try to break it.** Before a pack changes, the bundle is also run
  - over `regions/finland.toml` and `regions/spain.toml`, with nothing in them changed: Finland
    should come out sparser, less urban and woodier, Spain with wider grain gaps overland;
  - without what is meant to drive history (`trials/checks/`: no public works, no new farming,
    no coal). If people boom all the same, dates drive the model and not causes.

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
