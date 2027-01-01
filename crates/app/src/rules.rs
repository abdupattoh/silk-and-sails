//! "How it works": what each rule does, the numbers behind it right now, and
//! the settings that drive it. Numbers fixed in the code are read from the code,
//! so the text cannot drift from them, and are marked as fixed.

use crate::real;
use crate::theme;
use eframe::egui::{self, DragValue, Ui};
use sim_core::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Prices,
    Goods,
    Industries,
    Households,
    Moving,
    Founding,
    Traders,
    Transport,
    Roads,
    Crowding,
    Crown,
    Hazards,
    Stores,
    Decrees,
    Settings,
    History,
}

impl Topic {
    const ALL: [Topic; 16] = [
        Topic::Prices,
        Topic::Goods,
        Topic::Industries,
        Topic::Households,
        Topic::Moving,
        Topic::Founding,
        Topic::Traders,
        Topic::Transport,
        Topic::Roads,
        Topic::Crowding,
        Topic::Crown,
        Topic::Hazards,
        Topic::Stores,
        Topic::Decrees,
        Topic::Settings,
        Topic::History,
    ];

    fn title(self) -> &'static str {
        match self {
            Topic::Prices => "Prices and money",
            Topic::Goods => "Goods and spoiling",
            Topic::Industries => "Workshops and farms",
            Topic::Households => "Households, births and deaths",
            Topic::Moving => "Moving and houses",
            Topic::Founding => "New settlements",
            Topic::Traders => "Traders",
            Topic::Transport => "Transport",
            Topic::Roads => "Tracks and roads",
            Topic::Crowding => "Room in markets and harbours",
            Topic::Crown => "Taxes and lords",
            Topic::Hazards => "Seasons, troubles and bandits",
            Topic::Stores => "Granaries and warehouses",
            Topic::Decrees => "Decrees and crises",
            Topic::Settings => "Every setting, explained",
            Topic::History => "History's figures and sources",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Topic::Prices => "Prices rise as a market's stock falls and as its town holds more coin.",
            Topic::Goods => "Each good has a base price and loses a share of itself every day.",
            Topic::Industries => "They work when it pays, limited by land, people, inputs and cash.",
            Topic::Households => "They eat first, then buy other things. Food decides births and deaths.",
            Topic::Moving => "Hungry households move to better fed towns if they can pay.",
            Topic::Founding => "Now and then a party with coin enough settles new land.",
            Topic::Traders => "Each buys where goods seem cheap and carries them where they seem expensive.",
            Topic::Transport => "Vehicles differ in load, speed, cost and where they can go.",
            Topic::Roads => "Much travel wears in ways that make journeys quicker.",
            Topic::Crowding => "Only so many loads can be handled each day.",
            Topic::Crown => "The town, its lord and the realm each tax spare coin.",
            Topic::Hazards => "Winter, sudden misfortunes and robbers on the road.",
            Topic::Stores => "A market holds only what there is room for.",
            Topic::Decrees => "Laws, customs and wars that override the market.",
            Topic::Settings => "What each number does, and the history it stands for.",
            Topic::History => "What studies found, and how this world is held against it.",
        }
    }
}

/// A heading that opens its rules when clicked, with a short account on hover.
pub fn heading(ui: &mut Ui, open: &mut Option<Topic>, text: &str, topic: Topic) {
    let hover = format!("{}\nClick for how it works.", topic.summary());
    // In the period's script, and underlined under the pointer.
    let style = theme::style(ui.ctx());
    let label = theme::title(&style, text, 16.0);
    if ui.add(egui::Link::new(label)).on_hover_text(hover).clicked() {
        *open = Some(topic);
    }
}

/// The packs', region's and trial's own notes, for this frame's explanations.
type Notes = std::sync::Arc<std::collections::BTreeMap<String, String>>;

fn notes_id() -> egui::Id {
    egui::Id::unique("notes on settings")
}

/// Keeps the notes at hand for `about`, if they have changed.
pub fn keep_notes(ctx: &egui::Context, config: &Config) {
    let held = ctx.data(|d| d.get_temp::<Notes>(notes_id()));
    if held.is_none_or(|n| *n != config.notes) {
        ctx.data_mut(|d| d.insert_temp(notes_id(), Notes::new(config.notes.clone())));
    }
}

/// What a setting does and the history it stands for, as told in
/// docs/settings_guide.toml and in the notes of the pack and region.
pub fn about(ui: &mut Ui, key: &str) {
    let Some(entry) = guide::guide().entries.get(key) else { return };
    ui.label(&entry.what);
    if !entry.stands_for.is_empty() {
        ui.label(format!("In history: {}", entry.stands_for));
    }
    if !entry.higher.is_empty() {
        ui.label(format!("Higher: {}", entry.higher));
    }
    if !entry.source.is_empty() {
        ui.label(format!("Sources: {}", entry.source));
    }
    for citation in &entry.refs {
        if let Some(study) = guide::references().get(guide::cited(citation)) {
            let place = citation.split_once(',').map_or(String::new(), |(_, at)| format!(",{at}"));
            ui.weak(format!("{}{place} ({})", study.cite, study.read.text()));
        }
    }
    if let Some(notes) = ui.data(|d| d.get_temp::<Notes>(notes_id())) {
        for (k, note) in notes.iter().filter(|(k, _)| guide::noted(k) == key) {
            let which = k.strip_prefix(key).unwrap_or("");
            ui.label(format!("The value here{which}: {note}"));
        }
    }
    ui.weak(format!("{}. {key}", entry.basis.text()));
}

/// Explains a control when it is pointed at.
pub fn explained(response: egui::Response, key: &str) -> egui::Response {
    response.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        about(ui, key);
    })
}

fn setting<N: egui::emath::Numeric>(ui: &mut Ui, key: &str, label: &str, value: &mut N, range: std::ops::RangeInclusive<f64>, speed: f64) {
    explained(ui.label(label), key);
    let range = N::from_f64(*range.start())..=N::from_f64(*range.end());
    explained(ui.add(DragValue::new(value).range(range).speed(speed).clamp_existing_to_range(false)), key);
    ui.end_row();
}

/// A number of one town's, which is no setting of the pack's.
fn by_hand(ui: &mut Ui, label: &str, value: &mut u32, about: &str) {
    ui.label(label).on_hover_text(about);
    ui.add(DragValue::new(value).range(0..=100_000)).on_hover_text(about);
    ui.end_row();
}

fn settings(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);
    ui.strong("Settings (drag or click to change; point at one for its history)");
    egui::Grid::new("settings").striped(true).show(ui, add);
}

fn now(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.strong(title);
}

fn fixed(ui: &mut Ui, text: String) {
    ui.add_space(6.0);
    ui.weak(format!("Fixed in the code for now: {text}"));
}

/// The window. `town` and `good` are what is selected on the page.
pub fn show(ctx: &egui::Context, open: &mut Option<Topic>, world: &mut World, town: usize, good: usize) {
    let Some(mut topic) = *open else { return };
    keep_notes(ctx, &world.config);
    let mut stays = true;
    let screen = ctx.content_rect().size();
    // On a narrow screen the pages are picked from a list above the text.
    let narrow = screen.x < 700.0;
    let width = if narrow { screen.x - 40.0 } else { 410.0 };
    let height = (screen.y - 160.0).clamp(200.0, 460.0);
    egui::Window::new("How it works")
        .open(&mut stays)
        .default_width(if narrow { width } else { 640.0 })
        .max_width(screen.x - 16.0)
        .show(ctx, |ui| {
            let pages = |ui: &mut Ui, topic: &mut Topic| {
                for t in Topic::ALL {
                    ui.selectable_value(topic, t, t.title());
                }
            };
            let text = |ui: &mut Ui, topic: Topic, world: &mut World| {
                egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.heading(topic.title());
                        explain(ui, topic, world, town, good);
                    });
                });
            };
            if narrow {
                egui::ComboBox::from_id_salt("topic").selected_text(topic.title()).show_ui(ui, |ui| pages(ui, &mut topic));
                text(ui, topic, world);
            } else {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(190.0);
                        pages(ui, &mut topic);
                    });
                    ui.separator();
                    text(ui, topic, world);
                });
            }
        });
    *open = stays.then_some(topic);
}

fn explain(ui: &mut Ui, topic: Topic, w: &mut World, town: usize, good: usize) {
    let s = &w.settlements[town];
    let name = s.name.clone();
    let people = f64::from(s.population);
    match topic {
        Topic::Prices => {
            ui.label("A market is a dealer with its own stock and coin. It aims to hold some days of local demand; the deeper it is, the less one load moves its price. Its price is the base price, raised when stock is below that aim and lowered when above, then scaled by how much coin the town holds compared with the start.");
            ui.label("Demand is what households, workshops and lords there use. A town that only makes a good pays no more than a dealer's share of the base price, whatever its wealth. A market pays next to nothing for a great glut, or for a good nobody there uses or makes, but never sells to a trader below its reserve price.");
            ui.label(format!("Coin only changes hands, save what a pack strikes new as its people increase. A market may buy on credit. Each day households get {:.0}% of its spare coin, or help to clear its debts.", w.config.market.sweep * 100.0));
            let g = &w.config.goods[good];
            now(ui, &format!("{} in {name} now", g.name));
            let scarcity = w.scarcity(town, good);
            if !s.used[good] {
                ui.label(if s.made_here[good] { "Made here but not used here." } else { "Nobody here wants it." });
            }
            ui.label(format!(
                "base {} x scarcity {scarcity:.2} (stock {}, aim {}) x wealth {:.2} = {:.1}, or {:.1} a {}",
                g.base_price,
                real::goods(&w.config, good, s.stock[good]),
                real::goods(&w.config, good, s.target[good]),
                w.wealth(town, good),
                w.price(town, good),
                real::price(&w.config, good, w.price(town, good)),
                real::priced(&w.config, good)
            ));
            ui.label(format!("{}; household coin {}", crate::market_purse(s.market_cash), crate::real::coin(s.household_cash)));
            fixed(ui, "A market short of coin buys on its merchants' book credit, and pays less for what it is offered the deeper it is in.".to_string());
            fixed(ui, format!("households start with {HOUSEHOLD_CASH_PER_HEAD} coin a head."));
            ui.weak("All of these are set in the pack, and apply at once. Aims are worked out again as towns are reviewed.");
            let m = &mut w.config.market;
            settings(ui, |ui| {
                setting(ui, "market.price_elasticity", "price sensitivity", &mut m.price_elasticity, 0.1..=3.0, 0.01);
                setting(ui, "market.toll", "toll per unit sold", &mut m.toll, 0.0..=100.0, 0.1);
                setting(ui, "market.margin", "dealer's margin (ask over pay)", &mut m.margin, 0.0..=0.9, 0.005);
                setting(ui, "market.demand_days", "days of eating that shape demand", &mut m.demand_days, 1.0..=1000.0, 1.0);
                setting(ui, "market.novelty_share", "least stocked of each food (1: alike)", &mut m.novelty_share, 0.0..=1.0, 0.01);
                setting(ui, "market.stock_days", "days of use a market aims to hold", &mut m.stock_days, 1.0..=365.0, 0.5);
                setting(ui, "market.shelf_lives", "but at most x days to spoil", &mut m.shelf_lives, 0.1..=10.0, 0.1);
                setting(ui, "market.reserve_output", "workshops keep input cash for x output", &mut m.reserve_output, 1.0..=1000.0, 0.05);
                setting(ui, "market.min_stock", "least aim, units", &mut m.min_stock, 0.1..=10000.0, 1.0);
                setting(ui, "market.scarcity_min", "least scarcity factor", &mut m.scarcity_min, 0.001..=1.0, 0.01);
                setting(ui, "market.scarcity_max", "most scarcity factor", &mut m.scarcity_max, 1.0..=100.0, 0.1);
                setting(ui, "market.glut_from", "glut starts at, x aim", &mut m.glut_from, 1.0..=100.0, 0.1);
                setting(ui, "market.glut_full", "glut worthless at, x aim", &mut m.glut_full, 1.1..=200.0, 0.1);
                setting(ui, "market.worthless_price", "price of the unusable, x base", &mut m.worthless_price, 0.0001..=1.0, 0.001);
                setting(ui, "market.makers_price", "most paid by makers, x base", &mut m.makers_price, 0.0..=2.0, 0.01);
                setting(ui, "market.reserve_price", "reserve price, x base", &mut m.reserve_price, 0.0..=2.0, 0.01);
                setting(ui, "market.work_floor", "makers stop under, x base", &mut m.work_floor, 0.0..=2.0, 0.01);
                setting(ui, "market.work_margin", "inputs may cost, x price", &mut m.work_margin, 0.1..=2.0, 0.01);
                setting(ui, "market.coin_factor_min", "least wealth factor", &mut m.coin_factor_min, 0.01..=1.0, 0.01);
                setting(ui, "market.coin_factor_max", "most wealth factor", &mut m.coin_factor_max, 1.0..=100.0, 0.1);
            });
        }
        Topic::Goods => {
            ui.label("Goods lie in markets or travel with traders. Each day a share of every good spoils, wherever it is. A bulky good takes more room in a load.");
            now(ui, &format!("{} (choose another in the list on the left)", w.config.goods[good].name));
            let t = &w.totals;
            let of = |x: f64| real::goods(&w.config, good, x);
            ui.label(format!(
                "Since the start: made {}, eaten {}, used in workshops {}, in building, tools and by markets abroad {}, spoiled {}, carried between towns {}",
                of(t.made[good]), of(t.eaten[good]), of(t.worked_up[good]), of((t.used[good] - t.worked_up[good]).max(0.0)), of(t.spoiled[good]), of(t.shipped[good])
            ));
            let g = &mut w.config.goods[good];
            settings(ui, |ui| {
                setting(ui, "good.base_price", "base price", &mut g.base_price, 0.1..=1000.0, 0.1);
                setting(ui, "good.spoil", "share spoiling a day", &mut g.spoil, 0.0..=1.0, 0.001);
                setting(ui, "good.bulk", "room per unit", &mut g.bulk, 0.05..=20.0, 0.05);
            });
        }
        Topic::Industries => {
            ui.label("Each settlement works the land within its reach, losing a share of bulky or perishable harvests on the way in, and runs workshops for crafts. A workshop works when its price, times the work margin, beats the cost of its inputs (using a substitute when the main one is short), and the price is above the work floor, which moves with the town's coin. Farms also go on filling granaries ahead of winter. Daily output is limited by land or what is left in a mine or wood, the hands at work (better gear counts), inputs in stock, store room and coin.");
            ui.label("Where a trade uses tools, they wear out as it makes things and are replaced from earnings above the coin it keeps back; without them it makes less. A town that grows large enough opens crafts it lacked, a busy workshop splits in two, and dwindling ones merge again.");
            now(ui, &format!("In {name} now"));
            egui::ScrollArea::horizontal().id_salt("sites").show(ui, |ui| {
                egui::Grid::new("sites").striped(true).show(ui, |ui| {
                    for h in ["", "made / capacity", "price", "input cost", "coin", "tools", "left"] {
                        ui.small(h);
                    }
                    ui.end_row();
                    for (k, site) in s.sites.iter().enumerate() {
                        let r = &w.config.recipes[site.recipe];
                        let price = |n: &str| w.config.good_index(n).map_or(0.0, |g| w.price(town, g));
                        let cost: f64 = r.inputs.iter().map(|(n, a)| price(n) * a).sum::<f64>() + 0.0;
                        let had: String = site.improvements(r).map(|u| format!(", {}", u.name)).collect();
                        let next = r.upgrades.iter().enumerate().find(|(i, _)| !site.has(*i)).map(|x| x.1).filter(|u| u.from_year > w.year());
                        let shop = ui.label(format!("{}{had}", w.shop_name(town, k)));
                        if let Some(next) = next {
                            shop.on_hover_text(format!("Next: {}, from {}", next.name, next.from_year));
                        }
                        let output = w.config.good_index(&r.output).unwrap_or(0);
                        ui.label(format!("{} / {}", real::goods(&w.config, output, site.made), real::goods(&w.config, output, site.capacity)));
                        ui.label(format!("{:.1} a {}", real::price(&w.config, output, price(&r.output)), real::priced(&w.config, output)));
                        ui.label(format!("{cost:.1}"));
                        ui.label(crate::real::coin(site.cash));
                        ui.label(r.kit.as_ref().map_or_else(String::new, |_| format!("{:.0}%", w.equipped(town, k) * 100.0)));
                        ui.label(w.deposit_left(town, site.recipe).map_or_else(String::new, |x| format!("{:.0}%", x * 100.0)));
                        ui.end_row();
                    }
                });
            });
            fixed(ui, format!("a workshop holds back {WORKSHOP_CASH} coin plus {INPUT_DAYS} days of inputs; households put in at most {:.0}% of their coin a day.", INVESTMENT * 100.0));
            let m = &mut w.config.market;
            let l = &mut w.config.labour;
            let haulage = &mut w.config.haulage;
            settings(ui, |ui| {
                setting(ui, "market.work_margin", "work margin (price x this beats inputs)", &mut m.work_margin, 0.1..=2.0, 0.01);
                setting(ui, "market.work_floor", "work floor, x base price", &mut m.work_floor, 0.0..=2.0, 0.01);
                setting(ui, "market.reserve_output", "input cash kept, x inputs of output", &mut m.reserve_output, 1.0..=1000.0, 0.05);
                setting(ui, "labour.shop_hands", "hands at which a workshop splits", &mut l.shop_hands, 0.0..=10000.0, 1.0);
                if let Some(h) = haulage {
                    setting(ui, "haulage.haul", "cost of hauling from the land", &mut h.haul, 0.0..=10.0, 0.01);
                }
            });
        }
        Topic::Households => {
            ui.label("A town's people are divided by trade, one for each of its industries. A share of each trade's people work, and it makes only as much as they can. It earns what its industry sells beyond the cost of inputs; part of that goes round the whole town, as lodging and odd jobs do, and the rest is the trade's own.");
            ui.label("Each trade buys from its own purse: food first, whichever is cheapest for what it feeds (grain can be boiled as porridge when bread is expensive), then other goods, in tiers of richer and poorer households. Those with coin to spare buy more of them than usual. Every few weeks some leave poorly paid trades for those that could pay them more, judged after the lords' rent and tithe.");
            ui.label("Services, such as servants and inns, are bought with coin left after goods, and cannot be stored or carried. A serving costs so many meals. People take up the work as it is wanted, first those with no room to work in their own trade.");
            ui.label("In each town the owners are one household of their own. They take dealers' profits, what traders spend and pay for vehicles, and a share of what workshops and land earn; they stake new traders. Lords take rent from what the land yields.");
            ui.label("Owners put spare coin into what the town is short of: stalls and berths where traders are turned away, store room where stores are full, and larger workshops where one is full of hands and would repay them. What they add to stores and workshops wears away. They also pay for better gear, one upgrade at a time, where it would repay them; that lasts.");
            ui.label("Porters are called for by the loads taken in and out of a town, and are paid the toll. Where an era has builders, households with coin beyond what is never taxed pay them, and buy their materials, to keep houses sound and put up more. Houses that go without slowly decay.");
            ui.label("Public posts, such as a watch or health officers, are paid from each town's own rate, so a town with little spare coin may not fill them. A full set of them takes a share off robberies on roads to and from the town, stores lost to fire, or deaths from disease.");
            ui.label("A town's comfort is how far its food needs were met over recent weeks. Births fall as comfort falls, and deaths rise. Nobody is born or dies singly here: rates add up until a whole person is due.");
            let p = &w.config.people;
            now(ui, &format!("In {name} now"));
            let births = p.births_per_year * s.comfort;
            let deaths = p.deaths_per_year + p.hunger_deaths_per_year * s.hunger(p);
            ui.label(format!("{} people, comfort {:.0}%", real::people(&w.config, people), s.comfort * 100.0));
            ui.label(format!("About {} births and {} deaths a year at this rate", real::people(&w.config, births * people), real::people(&w.config, deaths * people)));
            ui.label(format!("Food short yesterday, in meals: {:.0} for lack of food on sale, {:.0} for lack of coin", s.missed_no_food, s.missed_no_money));
            for tier in &w.config.tiers {
                ui.label(format!("{}: {:.0}% of people, {} x the means", tier.name, tier.share * 100.0, tier.means));
            }
            let (coin, per) = real::coin_head(&w.config);
            let per = if per.is_empty() { " a head" } else { per };
            let many = |n: f64| real::people(&w.config, n);
            for (k, group) in s.groups.iter().enumerate() {
                let (called, _) = w.trade(town, k);
                if w.owners(town) == Some(k) {
                    ui.label(format!("{called}, who own: {} people, {:.0} coin{per}", many(group.people), coin * group.purse / group.people.max(1.0)));
                } else if k < s.sites.len() {
                    ui.label(format!("{called}: {} people, room for {}, earning {:.1} a day{per}", many(group.people), many(w.places(town, k)), coin * group.earns));
                } else {
                    let i = k - s.sites.len();
                    ui.label(format!("{called}: {} people, {} busy, earning {:.1} a day{per}", many(group.people), many(w.serving(town, i)), coin * group.earns));
                }
            }
            let l = &mut w.config.labour;
            settings(ui, |ui| {
                setting(ui, "labour.workforce", "share of people who work", &mut l.workforce, 0.05..=1.0, 0.01);
                setting(ui, "labour.change_share", "most leaving a poor trade", &mut l.change_share, 0.0..=1.0, 0.01);
                setting(ui, "labour.shared_income", "share of earnings that goes round", &mut l.shared_income, 0.0..=1.0, 0.01);
                setting(ui, "labour.service_budget", "spare coin spent on services", &mut l.service_budget, 0.0..=1.0, 0.01);
                if let Some(o) = &mut w.config.ownership {
                    setting(ui, "ownership.capital_share", "owners' share of earnings", &mut o.capital_share, 0.0..=1.0, 0.01);
                    setting(ui, "ownership.land_rent", "lords' rent from the land", &mut o.land_rent, 0.0..=1.0, 0.01);
                setting(ui, "ownership.tithe", "tithes to the lord's seat", &mut o.tithe, 0.0..=0.5, 0.01);
                }
            });
            let p = &mut w.config.people;
            settings(ui, |ui| {
                setting(ui, "people.births_per_year", "births a year (share)", &mut p.births_per_year, 0.0..=1.0, 0.001);
                setting(ui, "people.deaths_per_year", "deaths a year (share)", &mut p.deaths_per_year, 0.0..=1.0, 0.001);
                setting(ui, "people.hunger_deaths_per_year", "extra deaths with no food", &mut p.hunger_deaths_per_year, 0.0..=5.0, 0.005);
                setting(ui, "people.hunger_from", "meals missed before any die of it (share)", &mut p.hunger_from, 0.0..=0.9, 0.01);
                setting(ui, "people.garden_share", "meals from a garden (share)", &mut p.garden_share, 0.0..=0.5, 0.01);
                setting(ui, "people.memory_days", "days of memory", &mut p.memory_days, 1.0..=1000.0, 1.0);
                setting(ui, "people.comfort_most", "most goods the well-off buy (x usual)", &mut p.comfort_most, 1.0..=10.0, 0.1);
                setting(ui, "people.comfort_plenty", "budget over usual cost before more", &mut p.comfort_plenty, 0.1..=100.0, 0.1);
            });
        }
        Topic::Moving => {
            ui.label("Every few weeks, part of a town whose comfort is low weighs up leaving, in groups. They choose among better fed towns they have heard of, favouring the much better and the near.");
            ui.label("A group pays for provisions and for houses (empty ones are cheaper) from its share of household coin, and takes the rest along. One that cannot pay usually stays; a few walk anyway and find no roof. A move happens at once.");
            let p = &w.config.people;
            now(ui, &format!("From {name} now"));
            let each = s.household_cash / people.max(1.0);
            let (coin, per) = real::coin_head(&w.config);
            let per = if per.is_empty() { " a head" } else { per };
            ui.label(format!("Comfort {:.0}%; households have about {:.0} coin{per}", s.comfort * 100.0, coin * each));
            if s.population == 0 {
                ui.label("Nobody lives here.");
            } else if s.comfort >= p.content {
                ui.label("Content: nobody is thinking of leaving.");
            } else {
                let mut found = false;
                for (to, there) in w.settlements.iter().enumerate() {
                    let Some(route) = w.routes[0].get(town, to) else { continue };
                    let gain = there.comfort - s.comfort;
                    if to == town || there.population == 0 || gain < p.better_by || route.days > p.hear_days {
                        continue;
                    }
                    let house = if there.houses * p.house_size - f64::from(there.population) >= f64::from(p.group) {
                        p.empty_house_cost
                    } else {
                        p.house_cost
                    };
                    let need = f64::from(route.days) * p.travel_cost_per_day + house / p.house_size;
                    ui.label(format!("{}: {} days, {:.0}% better fed, needs {:.0} coin{per}", there.name, route.days, gain * 100.0, coin * need));
                    found = true;
                }
                if !found {
                    ui.label("Nowhere within reach is enough better.");
                }
            }
            let p = &mut w.config.people;
            settings(ui, |ui| {
                setting(ui, "people.review_days", "days between weighing up", &mut p.review_days, 1.0..=365.0, 1.0);
                setting(ui, "people.move_share", "share weighing it up", &mut p.move_share, 0.0..=1.0, 0.005);
                setting(ui, "people.group", "people in a group", &mut p.group, 1.0..=100.0, 1.0);
                setting(ui, "people.content", "content above (share fed)", &mut p.content, 0.0..=1.0, 0.01);
                setting(ui, "people.better_by", "must be better fed by", &mut p.better_by, 0.0..=1.0, 0.01);
                setting(ui, "people.hear_days", "hear of towns within (days)", &mut p.hear_days, 1.0..=365.0, 1.0);
                setting(ui, "people.travel_cost_per_day", "travel, coin a day", &mut p.travel_cost_per_day, 0.0..=100.0, 0.1);
                setting(ui, "people.house_size", "people to a house", &mut p.house_size, 1.0..=50.0, 0.1);
                setting(ui, "people.house_cost", "new house, coin", &mut p.house_cost, 0.0..=10000.0, 1.0);
                setting(ui, "people.empty_house_cost", "empty house, coin", &mut p.empty_house_cost, 0.0..=10000.0, 1.0);
                setting(ui, "people.house_decay_per_day", "empty houses lost a day", &mut p.house_decay_per_day, 0.0..=1.0, 0.0001);
                setting(ui, "people.destitute_share", "chance of leaving with nothing", &mut p.destitute_share, 0.0..=1.0, 0.01);
            });
        }
        Topic::Founding => {
            ui.label("When households weigh moving, a large enough town may also send a party to settle new ground; a hungry town sooner. The party picks land with water and good soil, far enough from other towns, that could feed them.");
            ui.label("They need coin for the journey, their workshops and a little over, so mostly rich towns manage it. They build their own houses. Traders then add the new town to their rounds.");
            let f = &w.config.founding;
            now(ui, &format!("{name} now"));
            if s.population < f.min_town {
                ui.label(format!("Too small to send a party ({} people needed).", real::people(&w.config, f.min_town.into())));
            } else {
                let hungry = s.comfort < w.config.people.content;
                let chance = f.chance * if hungry { f.hungry_times } else { 1.0 };
                let tries = 365.0 / w.config.people.review_days as f64;
                ui.label(format!("About {:.0}% chance a year of trying.", 100.0 * (1.0 - (1.0 - chance.min(1.0)).powf(tries))));
                ui.label(format!("A party would take about {} coin with it.", crate::real::coin(s.household_cash / people * f64::from(f.party))));
            }
            ui.label(format!("{} settlements, at most {}", w.settlements.iter().filter(|t| t.outside.is_none()).count(), f.max_towns));
            let f = &mut w.config.founding;
            settings(ui, |ui| {
                setting(ui, "founding.chance", "chance each time", &mut f.chance, 0.0..=1.0, 0.0005);
                setting(ui, "founding.hungry_times", "times likelier if hungry", &mut f.hungry_times, 0.0..=100.0, 0.1);
                setting(ui, "founding.min_town", "smallest town to send one", &mut f.min_town, 1.0..=10000.0, 1.0);
                setting(ui, "founding.party", "people in a party", &mut f.party, 1.0..=1000.0, 1.0);
                setting(ui, "founding.range_tiles", "how far, tiles", &mut f.range_tiles, 1.0..=500.0, 0.5);
                setting(ui, "founding.spacing_tiles", "apart from others, tiles", &mut f.spacing_tiles, 1.0..=100.0, 0.5);
                setting(ui, "founding.food_margin", "food land must give, x need", &mut f.food_margin, 0.0..=20.0, 0.1);
                setting(ui, "founding.coin_per_head", "spare coin needed a head", &mut f.coin_per_head, 0.0..=10000.0, 1.0);
                setting(ui, "founding.max_towns", "most settlements", &mut f.max_towns, 1.0..=200.0, 1.0);
            });
        }
        Topic::Traders => {
            ui.label("Each carrier owns one vehicle and trades among a round of nearby markets, and ships also overseas ports. It judges trips by profit a day, on prices and stocks it has seen or heard in market gossip, allowing for tolls, running cost, spoiling and a big load lowering the price, and now and then swaps in a fresh town. Boats may fill spare room in the hold with other goods for the same port. With nothing worth buying, it may go empty to fetch, or drift home.");
            ui.label("Heavy cargoes take time to work across a berth or stall. A load is not sold far below what it cost until patience runs out. Coin above a comfortable float is spent in town. A ruined carrier may be replaced by a newcomer staked by the town's owners; where the pack lets carriers grow with trade, owners stake new ones where a living is being made and idle ones give up.");
            let based = w.traders.iter().filter(|t| !t.retired && t.home == town).count();
            let here = w.traders.iter().filter(|t| !t.retired && matches!(t.place, Place::At(x) if x == town)).count();
            let broke = w.traders.iter().filter(|t| !t.retired && t.cash < w.config.traders.starting_cash * 0.2 && t.cargo.is_none()).count();
            now(ui, "Now");
            ui.label(format!("{} traders; {based} call {name} home, {here} are in it; {broke} are ruined", w.carriers()));
            fixed(ui, format!(
                "traders count on {:.0}% of a remembered price; {:.0}% a day think of another vehicle and change if it looks {SWITCH_GAIN} x better, getting back {:.0}% for the old one; after {PATIENCE} idle days any better one will do; {:.0}% a day act on a reason to travel empty; {:.0}% go to look anyway; a ruined trader is replaced with {:.0}% chance a day.",
                CAUTION * 100.0, RETHINK * 100.0, RESALE * 100.0, EAGERNESS * 100.0, CURIOSITY * 100.0, NEWCOMER * 100.0
            ));
            let t = &mut w.config.traders;
            let m = &mut w.config.market;
            let kg = w.config.scale.map(|s| s.bulk_kg);
            settings(ui, |ui| {
                setting(ui, "traders.count", "traders (on Restart)", &mut t.count, 0.0..=100000.0, 5.0);
                setting(ui, "traders.starting_cash", "starting coin (on Restart)", &mut t.starting_cash, 1.0..=100000.0, 1.0);
                setting(ui, "traders.markets_known", "towns on a round", &mut t.markets_known, 1.0..=200.0, 0.2);
                setting(ui, "traders.wander", "chance of swapping in a fresh town", &mut t.wander, 0.0..=1.0, 0.001);
                setting(ui, "traders.sell_floor", "sell at no less than this times cost", &mut t.sell_floor, 0.0..=3.0, 0.01);
                setting(ui, "traders.patience_days", "days before selling at any price", &mut t.patience_days, 0.0..=1000.0, 1.0);
                setting(ui, "traders.capital_per_load", "coin kept per unit of hold", &mut t.capital_per_load, 0.0..=10000.0, 1.0);
                for (key, label, value) in [("market.berth_bulk_per_day", "a berth works a day", &mut m.berth_bulk_per_day), ("market.stall_bulk_per_day", "a stall works a day", &mut m.stall_bulk_per_day)] {
                    explained(ui.label(label), key);
                    let drag = DragValue::new(value).speed(1.0).range(0.0..=100000.0).clamp_existing_to_range(false);
                    ui.add(real::drag_in_tonnes(drag, kg));
                    ui.end_row();
                }
                if let Some(g) = &mut t.grow {
                    setting(ui, "traders.grow.living_meals", "a living, meals a day", &mut g.living_meals, 0.0..=1000.0, 0.5);
                    setting(ui, "traders.grow.payback_days", "days to repay a new carrier", &mut g.payback_days, 1.0..=10000.0, 5.0);
                    setting(ui, "traders.grow.judged_days", "days a carrier is judged over", &mut g.judged_days, 1.0..=10000.0, 5.0);
                }
                explained(ui.label("instant news of all markets"), "market.instant_news");
                ui.checkbox(&mut m.instant_news, "");
                ui.end_row();
            });
            ui.weak("Towns on a round takes effect when a new town is founded, or on Restart.");
        }
        Topic::Transport => {
            ui.label("Each trader owns one vehicle. Land vehicles go overland, faster on easy ground and on worn ways. Boats sail only rivers or sea, between towns on the water. Running cost is paid each day on the road.");
            now(ui, "Owners now");
            let fleet = w.history.back().map(|d| d.fleet.clone()).unwrap_or_default();
            egui::Grid::new("fleet").striped(true).show(ui, |ui| {
                let kg = w.config.scale.map(|s| s.bulk_kg);
                for (h, key) in [("", ""), ("owners", "transport.share"), ("load", "transport.capacity"), ("km a day", "transport.km_per_day"), ("coin a day", "transport.cost_per_day"), ("price", "transport.price")] {
                    explained(ui.small(h), key);
                }
                ui.end_row();
                for (m, t) in w.config.transports.iter_mut().enumerate() {
                    ui.label(&t.name);
                    ui.label(fleet.get(m).copied().unwrap_or(0).to_string());
                    let drag = DragValue::new(&mut t.capacity).speed(0.5).range(0.1..=10000.0).clamp_existing_to_range(false);
                    ui.add(real::drag_in_tonnes(drag, kg));
                    ui.label(format!("{:.0}", t.km_per_day));
                    ui.add(DragValue::new(&mut t.cost_per_day).speed(0.1).range(0.0..=1000.0).clamp_existing_to_range(false));
                    ui.add(DragValue::new(&mut t.price).speed(5.0).range(0.0..=100000.0).clamp_existing_to_range(false));
                    ui.end_row();
                }
            });
        }
        Topic::Roads => {
            ui.label("Every land journey adds traffic to the tiles it crosses, and traffic fades each day. Now and then, tiles with enough become tracks or roads, which make the ground easier. A way is kept until traffic falls below half of what made it. Routes are then worked out again.");
            let r = &mut w.config.roads;
            settings(ui, |ui| {
                setting(ui, "roads.fade_per_day", "share of traffic fading a day", &mut r.fade_per_day, 0.0..=0.99, 0.002);
                setting(ui, "roads.review_days", "days between reviews", &mut r.review_days, 1.0..=365.0, 1.0);
                setting(ui, "roads.track_traffic", "traffic to make a track", &mut r.track_traffic, 1.0..=100000.0, 5.0);
                setting(ui, "roads.road_traffic", "traffic to make a road", &mut r.road_traffic, 1.0..=100000.0, 5.0);
                setting(ui, "roads.track_cost", "difficulty on a track", &mut r.track_cost, 0.05..=1.0, 0.01);
                setting(ui, "roads.road_cost", "difficulty on a road", &mut r.road_cost, 0.05..=1.0, 0.01);
            });
        }
        Topic::Crowding => {
            ui.label("Buying a load or selling one takes a market stall, or a harbour berth for a boat, for that day, and longer for a large cargo. Finished quays and harbour works speed up a berth. A carrier turned away waits, paying running cost while goods spoil.");
            ui.label(if w.config.market.room_grows {
                "In this pack, stalls and berths also grow with the population."
            } else {
                "Stalls and berths do not grow by themselves: owners build more where carriers are turned away, and public works such as a market hall or harbour works add some."
            });
            now(ui, &format!("{name} now"));
            ui.label(format!("Stalls {} of {} used, berths {} of {}, {} turned away", s.stalls_used, s.stalls, s.berths_used, s.berths, s.queued));
            let speed = w.config.works.iter().zip(&s.works).filter(|(_, done)| **done >= 1.0).map(|(work, _)| work.handling).fold(1.0, f64::max);
            ui.label(format!("A berth here works {} a day", real::load(&w.config, w.config.market.berth_bulk_per_day * speed)));
            let s = &mut w.settlements[town];
            settings(ui, |ui| {
                by_hand(ui, "market stalls here", &mut s.stalls, "Places for carts and mules in this town. More: fewer wait to sell and load. The pack lays them out by the number of people.");
                by_hand(ui, "harbour berths here", &mut s.berths, "Places for boats and ships in this town. More: fewer wait at the quay. The pack lays them out by the number of people.");
            });
            let toll = &mut w.config.market.toll;
            let investment = &mut w.config.investment;
            settings(ui, |ui| {
                setting(ui, "market.toll", "toll per unit sold", toll, 0.0..=100.0, 0.1);
                if let Some(i) = investment {
                    setting(ui, "investment.room.turned_a_day", "turned away a day before owners build", &mut i.room.turned_a_day, 0.0..=100.0, 0.05);
                }
            });
        }
        Topic::Crown => {
            ui.label("Each day coin households hold above a free amount is taxed three times over. The town takes what its public posts and works need, up to its rate, into its own purse. Its lord takes a levy, besides the rent and tithe from the land. The realm's tax returns to towns that are short of food, by the number of mouths unfed; what no town needs goes to the lords. A town may also take a duty on what loads fetch, and the realm a poll tax on every head.");
            ui.label("A lord sits in one of the towns that were largest at the start, pays a household there and buys luxuries from its market. One good is in fashion at a time, and wanted more.");
            now(ui, "Lords now");
            for l in &w.lords {
                ui.label(format!(
                    "{}: {} coin, keen on {}",
                    w.settlements[l.seat].name, crate::real::coin(l.purse), w.config.goods[l.favourite].name
                ));
            }
            let paid: f64 = w.settlements.iter().map(|s| s.tax_paid).sum();
            let relief: f64 = w.settlements.iter().map(|s| s.relief_got).sum();
            let here = &w.settlements[town];
            ui.label(format!("Since the start: {} taxed, {} given as relief", crate::real::coin(paid), crate::real::coin(relief)));
            let [to_town, to_lord, to_realm] = here.levies;
            ui.label(format!("{name}: {} to the town, {} to its lord, {} to the realm, {} received", crate::real::coin(to_town), crate::real::coin(to_lord), crate::real::coin(to_realm), crate::real::coin(here.relief_got)));
            let wants: Vec<String> = w.config.elite.goods.iter().filter_map(|(g, &n)| w.config.good_index(g).map(|g| real::named(&w.config, g, n))).collect();
            ui.label(format!("Each lord wants daily: {}", wants.join(", ")));
            let (tax, elite) = (&mut w.config.tax, &mut w.config.elite);
            settings(ui, |ui| {
                setting(ui, "tax.town_rate", "town rate a day, at most", &mut tax.town_rate, 0.0..=0.3, 0.0005);
                setting(ui, "tax.lord_rate", "lord's levy a day", &mut tax.lord_rate, 0.0..=0.3, 0.0005);
                setting(ui, "tax.realm_rate", "realm's tax a day", &mut tax.realm_rate, 0.0..=0.3, 0.0005);
                setting(ui, "tax.free_per_head", "coin a head never taxed", &mut tax.free_per_head, 0.0..=100000.0, 1.0);
                setting(ui, "tax.duty", "town's duty on what a load fetches", &mut tax.duty, 0.0..=0.5, 0.005);
                setting(ui, "tax.poll", "realm's poll tax, coin a head a day", &mut tax.poll, 0.0..=5.0, 0.01);
                setting(ui, "tax.works_per_head", "coin a head a day set aside for works", &mut tax.works_per_head, 0.0..=5.0, 0.01);
                setting(ui, "tax.relief_share", "share of realm tax kept for relief", &mut tax.relief_share, 0.0..=1.0, 0.01);
                setting(ui, "elite.fashion_days", "days a fashion lasts", &mut elite.fashion_days, 1.0..=10000.0, 1.0);
                setting(ui, "elite.favourite_times", "times more of it wanted", &mut elite.favourite_times, 0.0..=20.0, 0.1);
                setting(ui, "elite.household_share", "share of purse paid to servants", &mut elite.household_share, 0.0..=1.0, 0.001);
                setting(ui, "elite.at_seat", "of that, spent at the lord's seat", &mut elite.at_seat, 0.0..=1.0, 0.05);
            });
        }
        Topic::Hazards => {
            ui.label("Winter lowers the yield of farms, pastures and fisheries by each trade's own measure. On the road, bandits rob land carriers, less on worn ways, and pirates take boats at sea. The town watch and the lord's patrols make both rarer, and carriers allow for the risk.");
            ui.label("Harvest failures, fires, floods, sickness and wars strike a town and the country round it. Sickness can travel with arriving carriers, and a town that has had it is spared for a while. War takes men from their work, levies households and town chests, and makes the roads more dangerous.");
            now(ui, "Now");
            ui.label(format!("Depth of winter: {:.0}%", w.winter() * 100.0));
            for r in w.config.recipes.iter().filter(|r| r.winter < 1.0) {
                ui.label(format!("{}: {:.0}% of summer output in midwinter", r.name, r.winter * 100.0));
            }
            if w.troubles.is_empty() {
                ui.label("No troubles just now.");
            }
            for t in &w.troubles {
                ui.label(format!("{} at {}, until day {}", w.config.events[t.kind].name, w.settlements[t.town].name, t.until));
            }
            let (b, events, elite) = (&mut w.config.bandits, &mut w.config.events, &mut w.config.elite);
            let seasons = &mut w.config.seasons;
            settings(ui, |ui| {
                setting(ui, "seasons.year_days", "days in a year (0: no seasons)", &mut seasons.year_days, 0.0..=10000.0, 1.0);
                setting(ui, "seasons.depth", "how deep winter is", &mut seasons.depth, 0.0..=2.0, 0.01);
                setting(ui, "seasons.length", "how long winter is", &mut seasons.length, 0.0..=2.0, 0.01);
                setting(ui, "bandits.chance_per_day", "chance of robbery a day", &mut b.chance_per_day, 0.0..=1.0, 0.0002);
                setting(ui, "bandits.road_safety", "share of it a road removes", &mut b.road_safety, 0.0..=1.0, 0.01);
                setting(ui, "bandits.coin_taken", "share of coin taken", &mut b.coin_taken, 0.0..=1.0, 0.01);
                setting(ui, "bandits.sea_chance", "chance of piracy a day", &mut b.sea_chance, 0.0..=1.0, 0.0002);
                setting(ui, "elite.patrol_share", "lord's purse spent on patrols", &mut elite.patrol_share, 0.0..=1.0, 0.001);
                setting(ui, "elite.patrol_cut", "share of robberies patrols stop", &mut elite.patrol_cut, 0.0..=1.0, 0.01);
                for e in events.iter_mut() {
                    setting(ui, "event.per_year", &format!("{} a year", e.name), &mut e.per_year, 0.0..=100.0, 0.05);
                }
            });
        }
        Topic::Decrees => {
            ui.label("None of these comes of buying and selling. In Lent no meat is eaten, and households turn to fish. Guild privilege bars crafts from small places. Serfdom holds people on a lord's land. A price ceiling keeps food cheap here and sends the grain ships elsewhere. An embargo shuts a port over the sea. War takes men from their work, an army takes what it finds in the town's chest, and the roads grow dangerous; in a great war, wars and camp sickness come four times as often.");
        }
        Topic::Settings => every_setting(ui, &w.config),
        Topic::History => crate::past::page(ui, w),
        Topic::Stores => {
            ui.label("Each market has a few kinds of store with limited room. It buys only what fits: workshops stop, and a trader keeps the rest and takes it elsewhere. Some stores keep goods better. Makers go on filling a granary for winter even when the price is poor.");
            now(ui, &format!("{name} now"));
            for (kind, store) in w.config.stores.iter().enumerate() {
                let goods = if store.goods.is_empty() { "everything else".to_string() } else { store.goods.join(", ") };
                ui.label(format!("{}: {} of {} ({goods})", store.name, real::load(&w.config, w.stored(town, kind)), real::load(&w.config, w.settlements[town].space[kind])));
            }
            let stores = &mut w.config.stores;
            settings(ui, |ui| {
                for k in stores.iter_mut() {
                    let name = k.name.clone();
                    setting(ui, "store.space_per_head", &format!("{name}: room a head"), &mut k.space_per_head, 0.0..=10000.0, 0.5);
                    setting(ui, "store.spoil_factor", &format!("{name}: share of spoiling"), &mut k.spoil_factor, 0.0..=10.0, 0.01);
                    setting(ui, "store.keep_days", &format!("{name}: days laid by"), &mut k.keep_days, 0.0..=1000.0, 1.0);
                }
            });
            ui.weak("Room a head takes effect as towns are resized.");
        }
    }
}

/// Every setting there is, by part, with its value now.
fn every_setting(ui: &mut Ui, config: &Config) {
    ui.label("One number often stands for many causes at once. Each is told here, with how well founded it is, so that guesses can be told from facts.");
    ui.hyperlink_to("Change these texts on GitHub", "https://github.com/abdupattoh/silk-and-sails/blob/main/docs/settings_guide.toml");
    let id = egui::Id::unique("find a setting");
    let mut find: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label("Find");
        if ui.add(egui::TextEdit::singleline(&mut find).hint_text("plague, toll, guild ...")).changed() {
            ui.data_mut(|d| d.insert_temp(id, find.clone()));
        }
    });
    let sought = find.trim().to_lowercase();
    let guide = guide::guide();
    // The config is written out in full to read values from it, so only now and then.
    let debug = || -> std::sync::Arc<String> {
        let id = egui::Id::unique("settings written out");
        let now = ui.input(|i| i.time);
        if let Some((at, text)) = ui.data(|d| d.get_temp::<(f64, std::sync::Arc<String>)>(id)) {
            if now - at < 2.0 {
                return text;
            }
        }
        let text = std::sync::Arc::new(format!("{config:#?}"));
        ui.data_mut(|d| d.insert_temp(id, (now, text.clone())));
        text
    };
    let mut any = false;
    let debug = debug();
    for (part, keys) in &guide.parts {
        let keys: Vec<&String> = keys
            .iter()
            .filter(|k| {
                let e = &guide.entries[*k];
                sought.is_empty() || [k.as_str(), &e.what, &e.stands_for, &e.higher].iter().any(|t| t.to_lowercase().contains(&sought))
            })
            .collect();
        if keys.is_empty() {
            continue;
        }
        any = true;
        let title = format!("{part} ({})", keys.len());
        egui::CollapsingHeader::new(title).id_salt(part).open((!sought.is_empty()).then_some(true)).show(ui, |ui| {
            for key in keys {
                let value = match guide::value(&debug, key).as_deref() {
                    None => "one for each".to_string(),
                    Some("section absent" | "none") => "not in this world".into(),
                    Some("true") => "on".into(),
                    Some("false") => "off".into(),
                    Some(v) if v.chars().count() > 60 => v.chars().take(57).chain("...".chars()).collect(),
                    Some(v) => v.trim_end_matches(".0").into(),
                };
                ui.add_space(4.0);
                ui.strong(format!("{key}: {value}"));
                about(ui, key);
            }
        });
    }
    if !any {
        ui.label("Nothing by that name.");
    }
}
