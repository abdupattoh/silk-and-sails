//! The card about the picked town, or the market over the sea.

use crate::*;

impl App {
    /// What a market over the sea wants and offers, and what it has left.
    pub fn outside_panel(&mut self, ui: &mut egui::Ui, k: usize) {
        let w = &self.world;
        let town = &w.settlements[self.town];
        let market = &w.config.outside[k];
        ui.heading(&town.name);
        ui.label("A market over the sea, which only ships reach.");
        ui.label(market_purse(&w.config, town.market_cash));
        ui.separator();
        egui::Grid::new("offers").striped(true).show(ui, |ui| {
            for heading in ["good", "price", "held", "a day"] {
                ui.small(heading);
            }
            ui.end_row();
            for (g, good) in w.config.goods.iter().enumerate() {
                if let Some(offer) = market.goods.get(&good.name) {
                    ui.small(real::unit(&w.config, g));
                    ui.small(real::asked(&w.config, g, w.price(self.town, g)));
                    ui.small(real::goods(&w.config, g, town.stock[g]));
                    ui.small(real::goods(&w.config, g, offer.a_day(w.year(), 1.0)));
                    ui.end_row();
                }
            }
        });
    }

    pub fn inspector(&mut self, ui: &mut egui::Ui) {
        if let Some(k) = self.world.settlements[self.town].outside {
            self.outside_panel(ui, k);
            return;
        }
        // As counted for the map, once a month: counting afresh each frame is
        // dear.
        self.towns_on_map.follow(&self.world, self.pack);
        let out = self.towns_on_map.afield(self.town);
        let past = Past::of(&self.world, self.town);
        let w = &mut self.world;
        let next = w.next_work(self.town);
        let town = &mut w.settlements[self.town];
        ui.horizontal(|ui| {
            ui.heading(&town.name);
            ui.toggle_value(&mut self.edit_town, "Edit").on_hover_text("Set stalls, berths and workshop capacities by hand.");
        });
        if ui.button("Look inside").on_hover_text("Or double-click the town on the map.").clicked() {
            self.fly = Some(self.town);
        }
        heading(ui, &mut self.rules, "People", Topic::Households);
        let c = &w.config;
        let many = |n: f64| real::people(c, n);
        if c.scale.is_some() {
            spark::row(ui, format!("Town and district: {} people, {} households", many(town.population.into()), many(town.houses)), false, &past.line(|t| t.people * real::each(&w.config)));
            ui.small("A house is drawn for each household in town, until a town is so large that they crowd.");
        } else {
            spark::row(ui, format!("{} people, {:.0} houses", town.population, town.houses), false, &past.line(|t| t.people * real::each(&w.config)));
        }
        if w.config.investment.is_some() {
            let workshops: f64 = town.sites.iter().map(|x| x.added).sum();
            let stores: f64 = town.added_space.iter().sum();
            let (stores, workshops) = (real::load(&w.config, stores), real::load(&w.config, workshops));
            ui.small(format!("owners built: {} stalls, {} berths, +{stores} of store room, +{workshops} a day in workshops", town.added_stalls, town.added_berths));
        }
        if w.config.services.iter().any(|x| x.houses.is_some()) {
            ui.small(format!("upkeep met {:.0}%", town.upkept * 100.0));
        }
        heading(ui, &mut self.rules, "Moving and founding", Topic::Moving);
        if town.founded > 0 {
            ui.small(format!("founded on day {}", town.founded));
        } else {
            ui.small(format!("started with {}", many(town.founders.into())));
        }
        // The lines show how many a day, so that a bad year stands out.
        spark::row(ui, format!("born {}", many(town.born.into())), true, &past.rate(Kept::Born, real::each(&w.config)));
        spark::row(ui, format!("died {}", many(town.died.into())), true, &past.rate(Kept::Died, real::each(&w.config)));
        spark::row(ui, format!("moved in {}", many(town.moved_in.into())), true, &past.rate(Kept::MovedIn, real::each(&w.config)));
        spark::row(ui, format!("moved out {}", many(town.moved_out.into())), true, &past.rate(Kept::MovedOut, real::each(&w.config)));
        if out >= 1.0 {
            ui.small(format!("{} live on farmsteads, {} in the town", many(out), many(f64::from(town.population) - out)));
        }
        if town.population == 0 {
            ui.label("Deserted");
        } else {
            spark::row(ui, format!("Food needs met {:.0}%", town.fed * 100.0), false, &past.line(|t| t.fed() * 100.0));
            let meals: f64 = w.shipments.iter().filter(|x| x.to == self.town).map(|x| x.amount * w.config.goods[x.good].food).sum();
            if w.config.provision.is_some() {
                ui.label(format!("Food ordered and on its way: {} meals", many(meals)));
            }
            spark::row(ui, format!("Other needs {:.0}%", town.supplied * 100.0), false, &past.line(|t| t.supplied() * 100.0));
        }
        let warehoused: Vec<String> = town.merchants.stock.iter().enumerate().filter(|x| *x.1 >= 1.0).map(|(g, &n)| real::named(&w.config, g, n)).collect();
        if w.config.merchants.is_some() {
            let held = if warehoused.is_empty() { "empty".to_string() } else { warehoused.join(", ") };
            ui.add(egui::Label::new(egui::RichText::new(format!("merchants warehouse: {held}")).small()).truncate());
        }
        spark::row(ui, format!("Household coin {}", real::sum(&w.config, town.household_cash)), false, &past.seen(Kept::Coin as usize));
        let built: Vec<String> = w.config.works.iter().zip(&town.works).filter(|x| *x.1 >= 1.0).map(|x| x.0.name.clone()).collect();
        let building = next.map(|k| format!("building its {}: {:.0}%", w.config.works[k].name, town.works[k] * 100.0));
        if !built.is_empty() {
            ui.small(format!("built: {}", built.join(", ")));
        }
        if let Some(text) = building {
            ui.small(text);
        }
        let [to_town, to_lord, to_realm] = town.levies;
        spark::row(ui, format!("tax paid: town {}, lord {}, realm {}", real::sum(&w.config, to_town), real::sum(&w.config, to_lord), real::sum(&w.config, to_realm)), true, &past.rate(Kept::Tax, 1.0));
        if town.relief_got >= 0.5 {
            ui.small(format!("relief received {}", real::sum(&w.config, town.relief_got)));
        }
        for lord in w.lords.iter().filter(|l| l.seat == self.town) {
            let craves = &w.config.goods[lord.favourite].name;
            ui.label(format!("A lord sits here, with {}, keen on {craves}", real::money(&w.config, lord.purse.max(0.0))));
        }
        for trouble in &w.troubles {
            // The heart of it; neighbours may suffer too.
            if trouble.town == self.town {
                let name = &w.config.events[trouble.kind].name;
                ui.colored_label(Color32::from_rgb(170, 30, 30), format!("{name} until day {}", trouble.until));
            }
        }
        ui.separator();
        heading(ui, &mut self.rules, "Room", Topic::Crowding);
        if self.edit_town {
        ui.add(Slider::new(&mut town.stalls, 0..=500).logarithmic(true).text("market stalls"));
        ui.small(format!("{} in use", town.stalls_used));
        if town.harbour {
            ui.add(Slider::new(&mut town.berths, 0..=200).logarithmic(true).text("harbour berths"));
            ui.small(format!("{} in use", town.berths_used));
        }
            ui.small(format!("{} turned away today", town.queued));
        } else {
            spark::row(ui, format!("Stalls: {} of {} in use", town.stalls_used, town.stalls), true, &past.seen(Kept::Stalls as usize));
            if town.harbour {
                spark::row(ui, format!("Berths: {} of {} in use", town.berths_used, town.berths), true, &past.seen(Kept::Berths as usize));
            }
            ui.small(format!("{} turned away today", town.queued));
        }
        ui.separator();
        heading(ui, &mut self.rules, "Industries (daily capacity)", Topic::Industries);
        if self.edit_town {
        let shops = w.settlements[self.town].sites.len();
        let names: Vec<String> = (0..shops).map(|k| w.shop_name(self.town, k)).collect();
        let left: Vec<Option<f64>> = (0..shops).map(|k| w.deposit_left(self.town, w.settlements[self.town].sites[k].recipe)).collect();
        let town = &mut w.settlements[self.town];
        for ((site, name), left) in town.sites.iter_mut().zip(names).zip(left) {
            let kg = w.config.scale.map(|s| s.bulk_kg * w.config.good_index(&w.config.recipes[site.recipe].output).map_or(1.0, |g| w.config.goods[g].bulk));
            ui.add(real::in_tonnes(Slider::new(&mut site.capacity, 0.0..=1200.0).logarithmic(true).text(name), kg));
            let had: Vec<&str> = site.improvements(&w.config.recipes[site.recipe]).map(|u| u.name.as_str()).collect();
            let with = if had.is_empty() { String::new() } else { format!(", with {}", had.join(", ")) };
            let with = match left {
                Some(x) => format!("{with}; {:.0}% of the deposit left", x * 100.0),
                None => with,
            };
            ui.small(format!("working at {:.0}%{with}", site.level * 100.0));
        }
        } else {
            let town = &w.settlements[self.town];
            // The workshops of one kind in a line.
            let mut kinds: Vec<usize> = town.sites.iter().map(|x| x.recipe).collect();
            kinds.sort_unstable();
            kinds.dedup();
            for kind in kinds {
                let alike = || town.sites.iter().filter(move |x| x.recipe == kind);
                let count = alike().count();
                let capacity: f64 = alike().map(|x| x.capacity).sum();
                let busy = alike().map(|x| x.level * x.capacity).sum::<f64>() / capacity.max(1e-9);
                let recipe = &w.config.recipes[kind];
                let had: Vec<&str> = recipe.upgrades.iter().enumerate().filter(|(i, _)| alike().any(|x| x.has(*i))).map(|(_, u)| u.name.as_str()).collect();
                let many = if count > 1 { format!(" ({count})") } else { String::new() };
                spark::row(ui, format!("{}{many}: {:.0}% busy", recipe.name, busy * 100.0), true, &past.seen(KEPT + kind));
                if !had.is_empty() {
                    ui.small(format!("    with {}", had.join(", ")));
                }
            }
        }
        ui.separator();
        heading(ui, &mut self.rules, "Households by trade", Topic::Households);
        let town = &w.settlements[self.town];
        egui::Grid::new("trades").striped(true).show(ui, |ui| {
            let (_, per) = real::coin_head(&w.config);
            for h in ["trade".into(), "people".into(), format!("coin{per}"), format!("earns/day{per}"), "fed".into()] {
                ui.small(h);
            }
            ui.end_row();
            // A trade's workshops are one line: people, coin, pay and meals.
            let mut trades: Vec<(&str, &str, [f64; 4])> = Vec::new();
            for (k, group) in town.groups.iter().enumerate() {
                let (called, color) = w.trade(self.town, k);
                let sums = [group.people, group.purse, group.earns * group.people, group.fed * group.people];
                match trades.iter_mut().find(|t| t.0 == called) {
                    Some(t) => t.2.iter_mut().zip(sums).for_each(|(a, b)| *a += b),
                    None => trades.push((called, color, sums)),
                }
            }
            for (called, color, [people, purse, earned, fed]) in trades {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, hex(color));
                    ui.small(called);
                });
                ui.small(real::people(&w.config, people));
                ui.small(real::head(&w.config, purse / people.max(1.0), 0));
                ui.small(real::head(&w.config, earned / people.max(1e-9), 1));
                ui.small(format!("{:.0}%", fed / people.max(1e-9) * 100.0));
                ui.end_row();
            }
        });
        ui.separator();
        heading(ui, &mut self.rules, "Stores", Topic::Stores);
        for (kind, store) in w.config.stores.iter().enumerate() {
            let (held, room) = (w.stored(self.town, kind), w.settlements[self.town].space[kind]);
            let full = (held / room.max(1.0)) as f32;
            ui.add(egui::ProgressBar::new(full).text(format!("{} {} of {}", store.name, real::load(&w.config, held), real::load(&w.config, room))));
        }
        ui.separator();
        heading(ui, &mut self.rules, "Market", Topic::Prices);
        egui::Grid::new("market").striped(true).show(ui, |ui| {
            for h in ["good", "price", "", "stock", "", "moves/day"] {
                ui.small(h);
            }
            ui.end_row();
            for (g, good) in w.config.goods.iter().enumerate().filter(|x| w.good_is_known(x.0)) {
                about(ui.selectable_value(&mut self.good, g, real::unit(&w.config, g)), good);
                ui.label(real::asked(&w.config, g, w.price(self.town, g)));
                // The market's daily book of prices, over the last year.
                let prices: Vec<f64> = w.history.iter().skip(w.history.len().saturating_sub(365)).filter_map(|d| d.price.get(self.town).map(|p| real::price(&w.config, g, p[g]))).collect();
                spark::line(ui, 36.0, &prices);
                ui.label(real::goods(&w.config, g, w.settlements[self.town].stock[g]));
                spark::line(ui, 36.0, &past.seen(KEPT + w.config.recipes.len() + g));
                ui.label(format!("{:.0}%", w.volatility(self.town, g, 30) * 100.0))
                    .on_hover_text("How much the price moved from one day to the next, over the last 30 days.");
                ui.end_row();
            }
        });
    }
}

/// Says what a good stands for when it is pointed at.
pub fn about(shown: egui::Response, good: &sim_core::config::Good) -> egui::Response {
    if good.about.is_empty() { shown } else { shown.on_hover_text(&good.about) }
}
