# References

Made from [references.toml](references.toml) by a test; do not edit. Each study, how far we have really read it, what we take from it, and every setting, trial, rule and record that rests on it. From a number to its study: look the setting up in [settings_guide.toml](settings_guide.toml) (`refs`), the shape of a rule in [formulas.md](formulas.md), or read `[ref: ...]` beside the value in a trial or the engine.

## Seen: read

| Id | Study | What we take from it | Used by |
| --- | --- | --- | --- |
| `davenport-2024` | Romola Davenport, 'Why were Hansel and Gretel not English?', Cambridge Group for the History of Population and Social Structure, 29 August 2024. [Link](https://www.campop.geog.cam.ac.uk/blog/2024/08/29/hansel-and-gretel/) | About 10% of the English died in 1315-22; about 1% in 1597; perhaps 10% in France and Scotland in the 1690s. At least two failed harvests in a row for a famine. | [crates/core/examples/famine.rs](../crates/core/examples/famine.rs); [open_questions.md](../docs/open_questions.md); [reviews/2026-12-31-famine-sources-397.md](../docs/reviews/2026-12-31-famine-sources-397.md); [trials/deaths/h_small_wants_kill_few.toml](../trials/deaths/h_small_wants_kill_few.toml); [trials/deaths/j_deaths_by_calories.toml](../trials/deaths/j_deaths_by_calories.toml) |
| `kasahara-li-2020` | Hiroyuki Kasahara and Bingjing Li, 'Grain exports and the causes of China's Great Famine, 1959-1961: County-level evidence', Journal of Development Economics 146 (2020); working paper of 20 March 2019. [Link](https://www.asiaglobalinstitute.hku.hk/storage/app/media/APAC%20Study%20Center/pdf/20Mar2019.pdf) | Deaths in 805 counties in 1960 against calories the year before. Table A.10, column 4: 124.3 (s.e. 35.3) in 1,000 a year x ln(1500 / calories) below 1,500 a day, none above. Column 2: 70.1 below and 26.1 above. Figure 7: births rise nearly straight with ln(calories). | [crates/core/src/people.rs](../crates/core/src/people.rs); [decisions.md](../docs/decisions.md); [formulas.md](../docs/formulas.md); [trials/deaths/j_deaths_by_calories.toml](../trials/deaths/j_deaths_by_calories.toml); setting `people.hunger_from` |

## Seen: as another study gives it

| Id | Study | What we take from it | Used by |
| --- | --- | --- | --- |
| `meng-qian-yared-2015` | Xin Meng, Nancy Qian and Pierre Yared, 'The Institutional Causes of China's Great Famine, 1959-1961', Review of Economic Studies 82 (2015), 1568-1611. | Average need of 1,871 calories a head a day for heavy work and children's growth, and 804 to stay alive (Kasahara and Li, page 9 and note 7). | [formulas.md](../docs/formulas.md); [trials/deaths/j_deaths_by_calories.toml](../trials/deaths/j_deaths_by_calories.toml); setting `people.hunger_from` |
| `wrigley-1967` | E. A. Wrigley, 'A simple model of London's importance in changing English society and economy 1650-1750', Past and Present 37 (1967). [Link](https://uhra.herts.ac.uk/id/eprint/6234/1/Accepted_Manuscript.pdf) | Some 8,000 a year moved to London for good. The link is a later paper that cites it. | [trials/settlement/j_drift_as_in_history.toml](../trials/settlement/j_drift_as_in_history.toml) |

## Seen: from a search summary only

| Id | Study | What we take from it | Used by |
| --- | --- | --- | --- |
| `galloway-1988` | Patrick Galloway, 'Basic patterns in annual variations in fertility, nuptiality, mortality, and prices in pre-industrial Europe', Population Studies 42 (1988). | Births fall when grain is dear, by 0.1 to 0.3% for each 1%. The title is from memory. | [formulas.md](../docs/formulas.md) |
| `holm-2024` | Poul Holm, Patrick Hayes and John Nicholls on marine catches 1500-1899, Ambio (2024). [Link](https://link.springer.com/article/10.1007/s13280-023-01939-9) | Atlantic Europe ate a steady 10 to 15 kg of sea fish a head a year from 1500 to 1899. | [trials/fish/a_catch_as_in_history.toml](../trials/fish/a_catch_as_in_history.toml) |
| `lee-1981` | Ronald Lee, 'Short-term variation: vital rates, prices and weather', in Wrigley and Schofield, The Population History of England 1541-1871 (1981). | Deaths followed the price of wheat weakly, but sharply in the dearest years; births fell in dear years. | [formulas.md](../docs/formulas.md); setting `people.hunger_curve` |
| `mokyr-ograda-2002` | Joel Mokyr and Cormac O Grada, 'What do people die of during famines: the Great Irish Famine in comparative perspective', European Review of Economic History 6 (2002), 339-363. [Link](https://faculty.wcas.northwestern.edu/jmokyr/mogbeag.pdf) | A threshold between want and famine; most famine dead die of its fevers. | [formulas.md](../docs/formulas.md); [trials/deaths/h_small_wants_kill_few.toml](../trials/deaths/h_small_wants_kill_few.toml); setting `people.hunger_curve` |
| `slavin-great-famine` | Philip Slavin on the crops of 1315-17, as given in 'Great Famine of 1315-1317', Wikipedia. [Link](https://en.wikipedia.org/wiki/Great_Famine_of_1315%E2%80%931317) | English crops some 40, 60 and 10% short in 1315, 1316 and 1317. | [crates/core/examples/famine.rs](../crates/core/examples/famine.rs); [trials/deaths/h_small_wants_kill_few.toml](../trials/deaths/h_small_wants_kill_few.toml); [trials/deaths/j_deaths_by_calories.toml](../trials/deaths/j_deaths_by_calories.toml) |

## Seen: as the owner's notes give it

| Id | Study | What we take from it | Used by |
| --- | --- | --- | --- |
| `benchmarks-1` | historical_benchmarks.md, section 1: scale and geography. | Areas, distances and units. Names no study. | nothing yet |
| `benchmarks-2` | historical_benchmarks.md, section 2: people and towns. Rests on: Wrigley and Schofield, The Population History of England 1541-1871 (1981); de Vries, European Urbanization 1500-1800 (1984); Bairoch, Batou and Chevre, La population des villes europeennes de 800 a 1850 (1988); McEvedy and Jones, Atlas of World Population History (1978); Livi-Bacci, The Population of Europe (2000). | Numbers of people, births, deaths, crises and shares in towns. | [formulas.md](../docs/formulas.md); [trials/deaths/e_plague_as_in_history.toml](../trials/deaths/e_plague_as_in_history.toml); [trials/deaths/f_great_towns.toml](../trials/deaths/f_great_towns.toml); [trials/deaths/g_plague_past_care.toml](../trials/deaths/g_plague_past_care.toml); setting `event.extra_deaths`; setting `map.rank.population`; setting `people.births_per_year`; setting `people.crowding_deaths`; setting `people.deaths_per_year`; setting `work.base_deaths`; setting `work.crowding_deaths` |
| `benchmarks-3` | historical_benchmarks.md, section 3: work and output. Rests on: Broadberry, Campbell, Klein, Overton and van Leeuwen, British Economic Growth 1270-1870 (2015); Pfister, 'Economic Growth in Germany, 1500-1850' (2022); Allen, 'Economic Structure and Agricultural Productivity in Europe, 1300-1800' (2000); Sim and Ridge, Iron for the Eagles (2002); Munro, 'Medieval Woollens' (2003). | Shares of work, mouths fed by a farmer, and output in cloth, iron and bread. | [trials/farming/a_mouths_fed.toml](../trials/farming/a_mouths_fed.toml); setting `recipe.inputs`; setting `recipe.per_worker`; setting `recipe.upgrade.from_year`; setting `recipe.upgrade.gain` |
| `benchmarks-4` | historical_benchmarks.md, section 4: budgets and inequality. Rests on: Allen, 'The Great Divergence in European Wages and Prices' (2001) and The British Industrial Revolution in Global Perspective (2009); Alfani, 'Economic Inequality in Preindustrial Times' (2021). | What households spent on what; shares of rent, tithe, tax and owners. | setting `elite.household_share`; setting `ownership.capital_share`; setting `ownership.land_rent`; setting `ownership.tithe`; setting `tier.spend` |
| `benchmarks-5` | historical_benchmarks.md, section 5: transport and markets. Rests on: Unger, The Ship in the Medieval Economy 600-1600 (1980); Dollinger, The German Hansa (1970); Bogart, 'Turnpike Trusts and the Transport Revolution' (2005); Jacks, 'Intra- and International Market Integration in the Atlantic Economy' (2005); Abel, Agricultural Fluctuations in Europe (1980). | Loads, speeds and costs of carriage; how far grain prices moved over a year and between towns. | setting `transport.capacity`; setting `transport.cost_per_day`; setting `transport.km_per_day` |
| `benchmarks-6` | historical_benchmarks.md, section 6: Finland and Spain. | Season and trades of the regions. Names no study. | setting `seasons.length` |
| `devereaux-bread` | Bret Devereaux, 'Bread, How Did They Make It?', parts II and IV, A Collection of Unmitigated Pedantry (acoup.blog). | Rents and dues on peasant harvests, and sharecropping. | setting `ownership.tithe_in_kind` |
| `dyer-1989` | Christopher Dyer, Standards of Living in the Later Middle Ages (Cambridge, 1989), chapter 6. | Cottage gardens and a pig gave 10 to 20% of a labouring family's calories. | [reviews/2026-12-31-famine-sources-397.md](../docs/reviews/2026-12-31-famine-sources-397.md) |
| `humphries-1990` | Jane Humphries, 'Enclosures, Common Rights, and Women', Journal of Economic History 50 (1990), 17-42. | Gleaning gave 5 to 15% of a labouring family's grain a year; commons 15 to 35% of its income. | [reviews/2026-12-31-famine-sources-397.md](../docs/reviews/2026-12-31-famine-sources-397.md) |
| `muldrew-2011` | Craig Muldrew, Food, Energy and the Creation of Industriousness (Cambridge, 2011), chapters 3 and 4. | As Dyer, for England from 1550 to 1780. | [reviews/2026-12-31-famine-sources-397.md](../docs/reviews/2026-12-31-famine-sources-397.md) |

## Seen: from memory, to be checked

| Id | Study | What we take from it | Used by |
| --- | --- | --- | --- |
| `wells-riley` | William Wells, Airborne Contagion and Air Hygiene (1955); Edward Riley and others, 'Airborne spread of measles in a suburban elementary school', American Journal of Epidemiology 107 (1978). | Chance of catching = 1 - exp(-exposure). Made for air and not for fleas: only the form is used. | [crates/core/src/hazard.rs](../crates/core/src/hazard.rs); [formulas.md](../docs/formulas.md); [trials/deaths/i_plague_by_load.toml](../trials/deaths/i_plague_by_load.toml) |

## How much has a source

Of 361 settings, 11 are from sources, 5 have a source they do not fit yet, 71 rest on general knowledge, 240 are guesses, and 34 are devices of the model.
