# Tools, technology and mines: design sketch

Status: PRIMER. Background, as intended when written; some figures are old. What is on now: [settings.md](../settings.md).

## Status at v0.30.314

| Part | State | since |
| --- | --- | --- |
| 1: tools wear out (`kit`) | built, in the 1850 pack | v0.22 |
| 2: workshop upgrades, some dated (`from_year`) | built; owners pay in parts; payback and order are to be reworked (roadmap step 4) | v0.29.49; dates v0.30.145 |
| 3: deposits that run out | built; no shipped pack sets a deposit above 0 | v0.30.70 |
| 3: woods that regrow (`regrow`) | built, off | v0.30.276 |


The text below is the design as written, with its measurements of that time.
What is switched on now is in [settings.md](../settings.md).

Settings for detail like this live in the TOML files; only the main ones are on screen.

**Aim.** Higher output should be bought, with goods made through longer chains, instead of being a
number typed into a settings file.

## Stage 1: tools wear out

**Rules**
- A workshop keeps its own tools (its "kit"). This is the first piece of producer storage.
- A fully equipped worker holds `need` tools. Tools wear out over `life_days`.
- A workshop with no tools still works, at `bare` of full output. With a partial kit it is in between:
  `output = full × (bare + (1 − bare) × min(1, kit / (workers × need)))`
- When the kit is short, the workshop buys from the town market with its own coin.
- The market's demand for tools includes this wear, so traders have a reason to bring them.

**Why a floor and not zero.** Toolmakers and miners need tools too. At zero, one shortage could stop
the whole chain for good.

**In the settings files**
```toml
[[recipe]]
name = "grain farm"
kit = { good = "tools", need = 8.0, life_days = 200.0, bare = 0.6 }
```
A recipe without `kit` behaves as it does today.

**Size, 1850, as built.** Only about 250 of 1,900 people have work there, far fewer than first
assumed, so `need` is 8 to give about 9 tools worn a day, on top of about 34 wanted by households
and lords. Over two sets of 12 maps: toolworks make 32 to 35 a day (28 to 30 before), workshops are
about 90% equipped, and food needs met stays within chance (94 to 95%).

**Start.** Workshops begin with full kits, so that output matches today's and then has to be kept up.
A new settlement begins with none.

**Accounting.** Tools in kits are goods held outside the market. They join the goods balance, and
worn tools count as used.

**Done when,** over 12 maps: the goods and coin balances hold; cutting off tools lowers output to
`bare`; food needs met stays within chance of today's (about 6 points); toolworks make more.

## Stage 2: workshop technology

- Each workshop has a level. A level is defined in the settings: output multiplier, the goods and
  coin to build it, the trades whose work it takes, and the extra wear it causes.
- Building happens over days. Materials are bought from the market, so a shortage delays it.
- A workshop upgrades when the extra earnings would repay the cost within a set time.
- New goods will be needed, such as timber and brick.

## Stage 3: deposits and mines

- The map places deposits of coal and ore, each with a richness.
- A mine is built on a deposit within reach of a town, at a cost, like a level above.
- Output depends on workers, richness and technology, in place of today's "every hill yields coal".
- Depletion (mine exhaustion) is a TOML setting, off unless a pack turns it on.

## Stage 4: eras

Each era setting lists the levels and goods that exist in it.

## Questions

1. **Who pays for improvements?** I suggest the trade's own purse first, and lords and merchants as
   investors later. A catch: most earnings (75%) now go round the whole town, so trades may save too
   slowly. That would show up in stage 2.
2. **Is 60% output without tools about right?**
3. **Tools in 1400?** (Agreed: later.) That setting has no tools or iron. I suggest proving stage 1 in 1850, then
   adding a small smithy chain to 1400.
4. **Should mines run out?** Agreed: a setting, off by default.
