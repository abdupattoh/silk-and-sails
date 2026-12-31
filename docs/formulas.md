# Formulas, and what each rests on

Settings are explained in [settings_guide.toml](settings_guide.toml). This is the same for the
**shape** of a rule: why a square and not a straight line (D-064). `basis` as in the guide:
**sourced**, **broad** (sources agree on the shape, not on this form), **guess**, or **engine** (book-keeping).
A new rule needs a row here before it is committed. Older ones are added as they are looked at: a
rule that is missing has not been checked, so take its shape for a guess.

| Rule | Form | Reference for the shape | Basis |
| --- | --- | --- | --- |
| Deaths from hunger (`people.hunger_curve`), people.rs | `rate x share of meals missed ^ curve`, by trade. 1 in the packs, 2 in the trial | That it bends: Mokyr and O Grada 2002 (a threshold between want and famine); Lee 1981 in Wrigley and Schofield (deaths followed the price of wheat weakly, but sharply in the dearest years); Kasahara and Li 2020, *J. Development Economics* 146 (Chinese counties 1955 to 1963: deaths rise far more steeply where food is least). **That it is a square is a guess;** the curve in Kasahara and Li could set it (Q-072). Read in search summaries only | broad |
| Plague by load (`event.spread_load`), hazard.rs | `1 - exp(-spreads x load / spread_load)` for each arrival | Poisson law of independent chances, as in the infection models of Wells (1955) and Riley (1978). Splitting a load changes nothing, which is why it was chosen. From general knowledge, not looked up | broad |
| Plague by vehicle (the packs), hazard.rs | the same chance for each vehicle | None. It makes four carts four times as dangerous as one wagon with their load (Q-069) | guess |
| Deaths in crowded towns (`people.crowding_deaths`), people.rs | a straight line from `crowding_from` to three times that, then level | That great towns lost 5 to 15 in 1,000 a year: benchmarks, section 2.2. The line and its end: none | guess |
| Price by scarcity (`market.price_elasticity`), lib.rs | `(wanted stock / stock) ^ elasticity` | King's law has prices rise faster than the harvest falls. It is about harvests, and ours is about stocks, so the two are not the same measure (Q-071) | guess |
| Births (`people.births_per_year`), people.rs | in step with the share of meals had of late | That births fall in dear years: Lee 1981, Galloway 1988. The straight line: none | broad |
