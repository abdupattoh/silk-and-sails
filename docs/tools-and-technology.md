# Tools, technology and mines: design sketch

Status: a proposal. Nothing here is built.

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
kit = { good = "tools", need = 1.0, life_days = 200.0, bare = 0.6 }
```
A recipe without `kit` behaves as it does today.

**Rough size, 1850.** About 1,900 workers with one tool each, lasting 200 days, use about 9 tools a
day, on top of about 34 wanted now. A tool costs 60 coin, so about 0.3 coin per worker a day, which
is small against what a worker makes.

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
- Depletion is a setting.

## Stage 4: eras

Each era setting lists the levels and goods that exist in it.

## Questions

1. **Who pays for improvements?** I suggest the trade's own purse first, and lords and merchants as
   investors later. A catch: most earnings (75%) now go round the whole town, so trades may save too
   slowly. That would show up in stage 2.
2. **Is 60% output without tools about right?**
3. **Tools in 1400?** That setting has no tools or iron. I suggest proving stage 1 in 1850, then
   adding a small smithy chain to 1400.
4. **Should mines run out?** I suggest off by default.
