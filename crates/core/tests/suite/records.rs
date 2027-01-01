//! Keeps the records in docs/ in step with what the packs and the engine
//! really say. After an intended change, record the decision, then run
//! `UPDATE_RECORDS=1 cargo test -p sim-core --test suite records::` to
//! rewrite docs/settings.md.

use sim_core::{guide, history, Config};
use std::path::PathBuf;

const PACKS: [&str; 2] = ["northern_1400", "steam_1850"];

/// Structs of config.rs whose optional fields change how the world behaves.
const RULE_STRUCTS: [&str; 18] = ["Houses", "Policies", "Elite", "Recipe", "Transport", "Haulage", "WorkshopWorks", "Market", "Labour", "Dealing", "Provision", "Export", "People", "Tax", "Traders", "Ownership", "MapConfig", "Outside"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn register() -> toml::Table {
    read("docs/settings_register.toml").parse().expect("the register")
}

fn rows<'a>(register: &'a toml::Table, kind: &str) -> Vec<&'a toml::Table> {
    register[kind].as_array().expect("a list").iter().map(|r| r.as_table().expect("a row")).collect()
}

fn text<'a>(row: &'a toml::Table, key: &str) -> &'a str {
    row.get(key).and_then(toml::Value::as_str).unwrap_or_else(|| panic!("a row without `{key}`: {row:?}"))
}

fn value(debug: &str, path: &str) -> String {
    guide::value(debug, path).unwrap_or_else(|| panic!("no single value for `{path}`"))
}

fn told(key: &str) -> &'static guide::Entry {
    guide::guide().entries.get(key).unwrap_or_else(|| panic!("`{key}` is not in docs/settings_guide.toml"))
}

/// The pack with one key taken out, to see what the engine takes in its place.
fn default_of(pack: &str, path: &str) -> String {
    let mut table: toml::Table = pack.parse().expect("a pack");
    let mut names: Vec<&str> = path.split('.').collect();
    let key = names.pop().expect("a key");
    let mut at = &mut table;
    for name in names {
        match at.get_mut(name) {
            Some(toml::Value::Table(t)) => at = t,
            _ => return "-".into(),
        }
    }
    at.remove(key);
    match Config::parse(&toml::to_string(&table).expect("a pack again")) {
        Ok(config) => value(&format!("{config:#?}"), path),
        Err(_) => "required".into(),
    }
}

fn settings_page() -> String {
    let register = register();
    let sources: Vec<String> = PACKS.iter().map(|p| read(&format!("packs/{p}.toml"))).collect();
    let debug: Vec<String> = sources.iter().map(|s| format!("{:#?}", Config::parse(s).expect("a pack"))).collect();
    let mut out = String::from(
        "# Current settings\n\n\
         Status: LIVE, generated; do not edit. Written from the packs, the engine and\n\
         [settings_register.toml](settings_register.toml) by `crates/core/tests/suite/records.rs`.\n\
         It is current at whichever commit you are reading (version in `llm/VERSION.txt`).\n\
         `since` is when the packs' value was last set, or for a setting no pack names, when it appeared.\n\
         `why` points to [decisions.md](decisions.md) (D-) or [open_questions.md](open_questions.md) (Q-).\n\
         What each setting stands for in history, and how well founded it is: [settings_guide.toml](settings_guide.toml).\n\n\
         ## Rules and switches\n\n\
         \"default\" is what the engine takes if a pack says nothing.\n\n\
         | Setting | 1400 | 1850 | default | since | why | What it does |\n| --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in rows(&register, "setting") {
        let key = text(row, "key");
        let (a, b, d) = if key.starts_with("outside.") {
            // The first market beyond the sea stands for all: no pack sets these.
            let at = |i: usize| {
                let c = Config::parse(&sources[i]).expect("a pack");
                value(&format!("{:#?}", c.outside[0]), key.trim_start_matches("outside."))
            };
            (at(0), at(1), at(0))
        } else if let Some(name) = key.strip_prefix("service.houses.") {
            // Of the one service that looks after houses.
            let at = |i: usize| {
                let c = Config::parse(&sources[i]).expect("a pack");
                let houses = c.services.iter().find_map(|x| x.houses.clone()).expect("builders");
                value(&format!("{houses:#?}"), name)
            };
            let none = if name == "own_hands" { "0.0" } else { "none" };
            (at(0), at(1), none.to_string())
        } else {
            (value(&debug[0], key), value(&debug[1], key), default_of(&sources[0], key))
        };
        out += &format!("| `{key}` | {a} | {b} | {d} | {} | {} | {} |\n", text(row, "since"), text(row, "why"), told(key).what.trim_end_matches('.'));
    }
    out += "\n## Parts of the model a pack may leave out\n\n| Section | 1400 | 1850 | since | why |\n| --- | --- | --- | --- | --- |\n";
    for row in rows(&register, "section") {
        let key = text(row, "key");
        let on = |s: &str| {
            let table: toml::Table = s.parse().expect("a pack");
            let mut at = Some(&table);
            for name in key.split('.') {
                at = at.and_then(|t| t.get(name)).and_then(toml::Value::as_table);
            }
            if at.is_some() { "on" } else { "absent" }
        };
        out += &format!("| `[{key}]` | {} | {} | {} | {} |\n", on(&sources[0]), on(&sources[1]), text(row, "since"), text(row, "why"));
    }
    out += "\n## Trial files\n\nLaid over a pack; none is part of one. `adopted` means its settings are now in the packs.\n\n| File in `trials/` | Status | why | Note | Sets |\n| --- | --- | --- | --- | --- |\n";
    for row in rows(&register, "trial") {
        let file = text(row, "file");
        let sets = if file.ends_with('/') { "several".to_string() } else { sets_of(&read(&format!("trials/{file}"))) };
        out += &format!("| `{file}` | {} | {} | {} | {sets} |\n", text(row, "status"), text(row, "why"), text(row, "note"));
    }
    out
}

/// The tables a trial file changes, in brief.
fn sets_of(file: &str) -> String {
    let table: toml::Table = file.parse().expect("a trial file");
    let mut parts: Vec<String> = table
        .iter()
        .map(|(name, v)| match v {
            toml::Value::Table(t) if t.len() <= 4 => format!("{name}: {}", t.keys().cloned().collect::<Vec<_>>().join(", ")),
            toml::Value::Array(a) => format!("{name} ×{}", a.len()),
            _ => name.clone(),
        })
        .collect();
    parts.sort();
    parts.join("; ")
}

#[test]
fn the_settings_page_matches_the_packs() {
    let page = settings_page();
    if std::env::var_os("UPDATE_RECORDS").is_some() {
        std::fs::write(root().join("docs/settings.md"), &page).expect("written");
    }
    assert!(page == read("docs/settings.md"), "docs/settings.md is out of step: record the change in docs/decisions.md and the register, then run with UPDATE_RECORDS=1");
}

#[test]
fn every_optional_setting_is_in_the_register() {
    let register = register();
    let known: Vec<&str> = rows(&register, "setting").iter().map(|r| text(r, "key").rsplit('.').next().expect("a name")).collect();
    let excused: Vec<&str> = register["not_rules"].as_array().expect("a list").iter().filter_map(toml::Value::as_str).collect();
    let (mut structure, mut optional, mut missing) = (String::new(), false, Vec::new());
    for line in read("crates/core/src/config.rs").lines() {
        if let Some(rest) = line.strip_prefix("pub struct ") {
            structure = rest.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string();
        }
        if line.trim_start().starts_with("#[serde(default") {
            optional = true;
        } else if let Some((name, _)) = line.trim_start().strip_prefix("pub ").and_then(|l| l.split_once(':')) {
            let name_of = format!("{structure}.{name}");
            if optional && RULE_STRUCTS.contains(&structure.as_str()) && !known.contains(&name) && !excused.contains(&name_of.as_str()) {
                missing.push(name_of);
            }
            optional = false;
        }
    }
    assert!(missing.is_empty(), "add to docs/settings_register.toml (a setting, or not_rules): {missing:?}");
}

#[test]
fn every_reference_in_the_records_leads_somewhere() {
    let register = register();
    let decisions = read("docs/decisions.md");
    // Questions that were answered are in the history.
    let questions = read("docs/open_questions.md") + &read("docs/open_questions_history.md");
    let results = read("docs/results/README.md");
    for kind in ["setting", "section", "trial"] {
        for row in rows(&register, kind) {
            let why = text(row, "why");
            let page = if why.starts_with('D') { &decisions } else { &questions };
            assert!(page.contains(&format!("| {why} |")), "{why} is cited by the register and written nowhere");
        }
    }
    for entry in std::fs::read_dir(root().join("docs/results")).expect("results") {
        let name = entry.expect("a file").file_name().to_string_lossy().into_owned();
        assert!(!name.starts_with("R-") || results.contains(&name), "{name} is not in docs/results/README.md");
    }
    let listed: Vec<String> = rows(&register, "trial").iter().map(|r| text(r, "file").to_string()).collect();
    for entry in std::fs::read_dir(root().join("trials")).expect("trials") {
        let entry = entry.expect("a file");
        let mut name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            name.push('/');
        }
        assert!(listed.contains(&name), "trials/{name} has no row in the register");
    }
}

/// The rows of a table whose first cell is a code such as D-060, or of the runs, `[R-`.
fn coded(page: &str, letter: &str) -> Vec<(u32, Vec<String>)> {
    let rows = page.lines().filter(|l| l.starts_with(&format!("| {letter}-")));
    rows.map(|l| {
        let cells: Vec<String> = l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        let digits: String = cells[0].chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
        (digits.parse().expect("a number"), cells)
    })
    .collect()
}

/// The codes that have a heading of their own, `### D-060 (Title)`, with the title.
fn headed(page: &str) -> Vec<(String, String)> {
    let heads = page.lines().filter_map(|l| l.strip_prefix("### ")).filter_map(|l| l.split_once(" ("));
    heads.map(|(code, title)| (code.to_string(), title.trim_end_matches(')').to_string())).collect()
}

#[test]
fn the_live_records_stay_short_and_in_order() {
    let mut wrong = Vec::new();
    let (live, closed) = (read("docs/open_questions.md"), read("docs/open_questions_history.md"));
    let (decisions, questions) = (coded(&read("docs/decisions.md"), "D"), [coded(&live, "Q"), coded(&closed, "Q")].concat());
    for (kind, table) in [("decisions.md", &decisions), ("the open questions", &questions)] {
        let mut seen = std::collections::BTreeSet::new();
        for (number, cells) in table {
            if !seen.insert(number) {
                wrong.push(format!("{}: twice in {kind}", cells[0]));
            }
            if cells[1].is_empty() || cells[1].split_whitespace().count() > 6 {
                wrong.push(format!("{}: a title of one to six words", cells[0]));
            }
            if cells.iter().map(|c| c.chars().count()).sum::<usize>() > 650 {
                wrong.push(format!("{}: too long for a live row; the story goes under its heading in the history", cells[0]));
            }
        }
        if seen.len() != seen.last().map_or(0, |n| **n as usize) {
            wrong.push(format!("{kind}: a code is missing"));
        }
    }
    for (_, cells) in &decisions {
        let replaced = cells[4].strip_prefix("superseded by D-").is_some_and(|n| n.len() == 3 && n.parse::<u32>().is_ok());
        if !replaced && !["in force", "trial, off", "rejected"].contains(&cells[4].as_str()) {
            wrong.push(format!("{}: the status `{}`", cells[0], cells[4]));
        }
    }
    if decisions.windows(2).any(|d| d[0].0 <= d[1].0) {
        wrong.push("decisions.md: newest first".into());
    }
    if coded(&read("docs/results/README.md"), "[R").windows(2).any(|r| r[0].0 <= r[1].0) {
        wrong.push("results/README.md: newest first".into());
    }
    let titled: std::collections::BTreeMap<&String, &String> = decisions.iter().chain(&questions).map(|(_, c)| (&c[0], &c[1])).collect();
    let told = [headed(&read("docs/decisions_history.md")), headed(&closed)].concat();
    for (code, title) in &told {
        if titled.get(code) != Some(&title) {
            wrong.push(format!("{code}: called `{title}` in the history and {:?} in its table", titled.get(code)));
        }
    }
    for (_, cells) in &decisions {
        if !told.iter().any(|(code, _)| *code == cells[0]) {
            wrong.push(format!("{}: no full text in decisions_history.md", cells[0]));
        }
    }
    if read("docs/roadmap.md").lines().count() > 80 {
        wrong.push("roadmap.md: over 80 lines; move what is finished to the archive".into());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every page says at its head what it is, and its links lead to files.
#[test]
fn every_page_says_what_it_is_and_links_to_files() {
    let mut wrong = Vec::new();
    for folder in ["docs", "docs/primers"] {
        for entry in std::fs::read_dir(root().join(folder)).expect("a folder") {
            let path = entry.expect("a file").path();
            if path.extension().is_some_and(|e| e == "md") {
                let text = std::fs::read_to_string(&path).expect("a page");
                if !text.lines().take(4).any(|l| l.starts_with("Status: ")) {
                    wrong.push(format!("{}: no `Status:` line under its title", path.display()));
                }
            }
        }
    }
    let pages = citing().into_iter().filter(|(name, _)| name.ends_with(".md"));
    for (name, text) in pages.chain(["README.md", "CLAUDE.md"].map(|p| (p.to_string(), read(p)))) {
        for part in text.split("](").skip(1) {
            let target = part.split([')', '#']).next().expect("a link");
            if !target.is_empty() && !target.contains("://") && !target.contains(' ') && !root().join(&name).parent().expect("a folder").join(target).exists() {
                wrong.push(format!("{name}: a link to {target}, which is not there"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Structs of config.rs, by where a pack writes them.
const PLACES: [(&str, &str); 42] = [
    ("Scenery", "scenery"), ("Config", ""), ("Outside", "outside"), ("Offer", "outside.goods"), ("MapConfig", "map"),
    ("Land", "map.terrain"), ("Rank", "map.rank"), ("Scale", "scale"), ("Good", "good"), ("Measure", "good.measure"),
    ("Recipe", "recipe"), ("Upgrade", "recipe.upgrade"), ("Kit", "recipe.kit"), ("Tier", "tier"), ("Transport", "transport"),
    ("Traders", "traders"), ("Grow", "traders.grow"), ("Roads", "roads"), ("People", "people"), ("Founding", "founding"),
    ("Tax", "tax"), ("Work", "work"), ("Elite", "elite"), ("Mint", "mint"), ("Haulage", "haulage"), ("Dealing", "merchants"),
    ("Export", "provision.export"), ("Provision", "provision"), ("Seasons", "seasons"), ("Bandits", "bandits"),
    ("Labour", "labour"), ("Ownership", "ownership"), ("Investment", "investment"), ("WorkshopWorks", "investment.workshops"),
    ("StoreWorks", "investment.stores"), ("RoomWorks", "investment.room"), ("Houses", "service.houses"), ("Service", "service"),
    ("Post", "service.post"), ("Store", "store"), ("Policies", "policies"), ("Market", "market"),
];
const MORE_PLACES: [(&str, &str); 6] = [("Dealers", "service.dealers"), ("Moving", "moving"), ("Bond", "policies.bonds"), ("Event", "event"), ("Crown", "crown"), ("Countryside", "countryside")];

/// Every setting there is, as a pack writes it. Names, pictures and parts that
/// only hold others are left out.
fn all_settings() -> Vec<String> {
    let looks = ["name", "names", "color", "icon", "look", "drawn", "drawn_size", "assets", "style", "one", "many", "output", "workers", "measure", "kit", "upgrades", "notes"];
    let (mut place, mut hidden, mut found, mut unknown) = (None, false, Vec::new(), Vec::new());
    for line in read("crates/core/src/config.rs").lines() {
        if let Some(rest) = line.strip_prefix("pub struct ") {
            let name = rest.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
            place = PLACES.iter().chain(&MORE_PLACES).find(|p| p.0 == name).map(|p| p.1);
            if place.is_none() {
                unknown.push(name.to_string());
            }
        } else if line.starts_with('}') {
            place = Some("-");
        } else if line.trim_start().starts_with("#[serde(skip") {
            hidden = true;
        } else if line.starts_with("    pub(crate) ") {
            hidden = false;
        } else if let Some((name, kind)) = line.strip_prefix("    pub ").and_then(|l| l.split_once(": ")) {
            let holds = |kind: &str| PLACES.iter().chain(&MORE_PLACES).any(|p| kind.contains(&format!("<{}>", p.0)) || kind.contains(&format!(", {}>", p.0)) || kind == format!("{},", p.0));
            let output_that_counts = place == Some("event") && name == "output";
            if let Some(place) = place.filter(|p| *p != "-" && !hidden && (!looks.contains(&name) || output_that_counts)) {
                if place.is_empty() && !["seed", "luck_seed"].contains(&name) {
                    assert!(holds(kind) || name == "style", "Config.{name}: is it a setting?");
                } else if !holds(kind) {
                    found.push(if place.is_empty() { name.to_string() } else { format!("{place}.{name}") });
                }
            }
            hidden = false;
        }
    }
    assert!(unknown.is_empty(), "say where a pack writes {unknown:?}, in PLACES");
    found
}

#[test]
fn every_setting_is_explained() {
    let guide = guide::read(&read("docs/settings_guide.toml")).expect("the guide");
    let all = all_settings();
    let missing: Vec<&String> = all.iter().filter(|k| !guide.entries.contains_key(*k)).collect();
    assert!(missing.is_empty(), "say what these do and what history they stand for, in docs/settings_guide.toml: {missing:?}");
    let gone: Vec<&String> = guide.entries.keys().filter(|k| !all.contains(k)).collect();
    assert!(gone.is_empty(), "docs/settings_guide.toml explains settings there are not: {gone:?}");
    let silent: Vec<&String> = guide.entries.iter().filter(|(_, e)| e.what.is_empty() || e.stands_for.is_empty() && e.higher.is_empty() && e.basis != guide::Basis::Broad && e.basis != guide::Basis::Guess).map(|(k, _)| k).collect();
    assert!(silent.is_empty(), "too little said of {silent:?}");
}

#[test]
fn notes_are_on_real_settings_and_regions_explain_theirs() {
    let files = |folder: &str| -> Vec<PathBuf> {
        let mut open = vec![root().join(folder)];
        let mut found = Vec::new();
        while let Some(at) = open.pop() {
            for entry in std::fs::read_dir(at).expect("a folder") {
                let path = entry.expect("a file").path();
                if path.is_dir() {
                    open.push(path);
                } else if path.extension().is_some_and(|e| e == "toml") {
                    found.push(path);
                }
            }
        }
        found
    };
    for folder in ["packs", "regions", "trials"] {
        for path in files(folder) {
            let table: toml::Table = std::fs::read_to_string(&path).expect("read").parse().expect("toml");
            let notes = table.get("notes").and_then(toml::Value::as_table).cloned().unwrap_or_default();
            for key in notes.keys() {
                assert!(guide::guide().entries.contains_key(guide::noted(key)), "{}: a note on `{key}`, which is no setting", path.display());
            }
            if folder == "regions" {
                // Goods, crafts and names say themselves; numbers of the whole land do not.
                let mut open: Vec<(String, &toml::Value)> = table.iter().filter(|(k, _)| *k != "notes").map(|(k, v)| (k.clone(), v)).collect();
                while let Some((key, value)) = open.pop() {
                    if let toml::Value::Table(t) = value {
                        open.extend(t.iter().map(|(k, v)| (format!("{key}.{k}"), v)));
                    } else if guide::guide().entries.contains_key(&key) {
                        assert!(notes.contains_key(&key), "{}: say why this region has its own `{key}`, in [notes]", path.display());
                    }
                }
            }
        }
    }
}

/// Every file that may cite a study, with its path from the root.
fn citing() -> Vec<(String, String)> {
    let mut open: Vec<PathBuf> = ["packs", "regions", "trials", "docs", "crates/core/src", "crates/core/examples", "crates/app/src"].map(|f| root().join(f)).into();
    let mut found = Vec::new();
    while let Some(at) = open.pop() {
        for entry in std::fs::read_dir(at).expect("a folder") {
            let path = entry.expect("a file").path();
            let name = path.strip_prefix(root()).expect("inside").display().to_string();
            // References.md is made from the rest, and references.toml says how to cite.
            if path.is_dir() {
                if !name.ends_with("archive") {
                    open.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "toml" || e == "md" || e == "rs") && !name.starts_with("docs/references.") {
                found.push((name.clone(), std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))));
            }
        }
    }
    found.sort();
    found
}

/// Where each study is cited: settings first, then files.
fn uses() -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut found: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = Default::default();
    for (key, entry) in &guide::guide().entries {
        for citation in &entry.refs {
            found.entry(guide::cited(citation).into()).or_default().insert(format!("setting `{key}`"));
        }
    }
    for set in history::benchmarks().iter().flat_map(|b| b.sets.values()) {
        for citation in &set.refs {
            found.entry(guide::cited(citation).into()).or_default().insert("[historical_benchmarks.toml](historical_benchmarks.toml)".into());
        }
    }
    for (name, text) in citing() {
        for part in text.split("[ref: ").skip(1) {
            let citation = part.split(']').next().expect("the citation");
            found.entry(guide::cited(citation).into()).or_default().insert(format!("[{}](../{name})", name.trim_start_matches("docs/")));
        }
    }
    found
}

fn references_page() -> String {
    let mut out = String::from(
        "# References\n\nStatus: LIVE, generated; do not edit. Made from [references.toml](references.toml) by a test. Each study, how far we have \
         really read it, what we take from it, and every setting, trial, rule and record that rests on it. \
         From a number to its study: look the setting up in [settings_guide.toml](settings_guide.toml) (`refs`), \
         the shape of a rule in [formulas.md](formulas.md), or read `[ref: ...]` beside the value in a trial or the engine.\n",
    );
    let uses = uses();
    for seen in [guide::Seen::Full, guide::Seen::Secondhand, guide::Seen::Summary, guide::Seen::Owner, guide::Seen::Memory] {
        out += &format!("\n## Seen: {}\n\n| Id | Study | What we take from it | Used by |\n| --- | --- | --- | --- |\n", seen.text());
        for (id, study) in guide::references().iter().filter(|(_, r)| r.read == seen) {
            let link = if study.url.is_empty() { String::new() } else { format!(" [Link]({})", study.url) };
            let used = uses.get(id).map_or("nothing yet".into(), |u| u.iter().cloned().collect::<Vec<_>>().join("; "));
            out += &format!("| `{id}` | {}.{link} | {} | {used} |\n", study.cite, study.gives);
        }
    }
    out += "\n## Wanted\n\nStudies we need and cannot open from here, or have not opened. A copy, or something that can stand in for one, is \
            welcome. Nothing may rest on one marked \"not seen\".\n\n| Id | Study | Seen | What we need, and where we looked |\n| --- | --- | --- | --- |\n";
    for (id, study) in guide::references().iter().filter(|(_, r)| !r.wanted.is_empty()) {
        let link = if study.url.is_empty() { String::new() } else { format!(" [Link]({})", study.url) };
        out += &format!("| `{id}` | {}.{link} | {} | {} |\n", study.cite, study.read.text(), study.wanted);
    }
    let count = |basis| guide::guide().entries.values().filter(|e| e.basis == basis).count();
    out += &format!(
        "\n## How much has a source\n\nOf {} settings, {} are from sources, {} have a source they do not fit yet, {} rest on general \
         knowledge, {} are guesses, and {} are devices of the model.\n",
        guide::guide().entries.len(),
        count(guide::Basis::Sourced),
        count(guide::Basis::Misfit),
        count(guide::Basis::Broad),
        count(guide::Basis::Guess),
        count(guide::Basis::Engine)
    );
    out
}

#[test]
fn historys_figures_are_in_order_and_say_what_they_rest_on() {
    use history::Mark;
    let mut ids = std::collections::BTreeSet::new();
    for b in history::benchmarks() {
        assert!(ids.insert(&b.id), "twice: {}", b.id);
        for (region, set) in &b.sets {
            let at = format!("{} for {region}", b.id);
            assert!(set.bands.windows(2).all(|x| x[0].0 < x[1].0) && set.readings.windows(2).all(|x| x[0].0 < x[1].0), "{at}: years out of order");
            assert!(set.bands.iter().all(|x| x.1 <= x.2), "{at}: a band upside down");
            assert!(set.silent.is_empty() == !set.bands.is_empty(), "{at}: has bands, or says why not");
            assert!(!set.refs.is_empty() || matches!(set.sure, Mark::P | Mark::J), "{at}: called sourced with no `refs`");
            for citation in &set.refs {
                let study = guide::references().get(guide::cited(citation)).unwrap_or_else(|| panic!("{at}: no study {citation}"));
                assert!(study.read != guide::Seen::Unseen, "{at}: rests on {citation}, which nobody has seen");
            }
        }
    }
}

#[test]
fn every_citation_leads_to_a_study() {
    let known = guide::references();
    let astray: Vec<_> = uses().into_iter().filter(|(id, _)| !known.contains_key(id)).collect();
    assert!(astray.is_empty(), "cited, but not in docs/references.toml: {astray:?}");
    let bare: Vec<&String> = guide::guide().entries.iter().filter(|(_, e)| matches!(e.basis, guide::Basis::Sourced | guide::Basis::Misfit) && e.refs.is_empty()).map(|(k, _)| k).collect();
    assert!(bare.is_empty(), "called sourced in docs/settings_guide.toml, with no `refs`: {bare:?}");
    let resting: Vec<_> = guide::guide().entries.iter().filter(|(_, e)| e.refs.iter().any(|r| known[guide::cited(r)].read == guide::Seen::Unseen)).map(|(k, _)| k).collect();
    assert!(resting.is_empty(), "settings resting on a study nobody has seen: {resting:?}");
    let aimless: Vec<_> = known.iter().filter(|(_, r)| r.read == guide::Seen::Unseen && r.wanted.is_empty()).map(|(id, _)| id).collect();
    assert!(aimless.is_empty(), "not seen, and `wanted` does not say what for: {aimless:?}");
    let page = references_page();
    if std::env::var_os("UPDATE_RECORDS").is_some() {
        std::fs::write(root().join("docs/references.md"), &page).expect("write docs/references.md");
    }
    assert!(read("docs/references.md") == page, "docs/references.md is out of step: run with UPDATE_RECORDS=1");
}

#[test]
fn numbers_fixed_in_the_engine_are_listed() {
    let listed = read("docs/formulas.md");
    let mut silent = Vec::new();
    for (name, text) in citing().into_iter().filter(|(n, _)| n.starts_with("crates/core/src")) {
        for line in text.lines() {
            let line = line.trim_start_matches("pub(crate) ").trim_start_matches("pub ");
            let Some((constant, _)) = line.strip_prefix("const ").and_then(|l| l.split_once(": f64 =")) else { continue };
            if !listed.contains(&format!("`{constant}`")) {
                silent.push(format!("{name}: {constant}"));
            }
        }
    }
    assert!(silent.is_empty(), "say in docs/formulas.md what these rest on: {silent:?}");
}
