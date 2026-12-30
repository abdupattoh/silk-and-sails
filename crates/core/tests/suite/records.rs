//! Keeps the records in docs/ in step with what the packs and the engine
//! really say. After an intended change, record the decision, then run
//! `UPDATE_RECORDS=1 cargo test -p sim-core --test suite records::` to
//! rewrite docs/settings.md.

use sim_core::Config;
use std::path::PathBuf;

const PACKS: [&str; 2] = ["northern_1400", "steam_1850"];

/// Structs of config.rs whose optional fields change how the world behaves.
const RULE_STRUCTS: [&str; 12] = ["WorkshopWorks", "Market", "Labour", "Dealing", "Provision", "Export", "People", "Tax", "Traders", "Ownership", "MapConfig", "Outside"];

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

/// The value at `path` in a config's pretty debug form.
fn value(debug: &str, path: &str) -> String {
    let lines: Vec<&str> = debug.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let (mut from, mut to) = (0, lines.len());
    let mut names = path.split('.').peekable();
    while let Some(name) = names.next() {
        let field = |l: &str| l.trim_start().split_once(':').is_some_and(|(n, _)| n.chars().all(|c| c.is_alphanumeric() || c == '_'));
        let Some(depth) = lines[from..to].iter().filter(|l| field(l)).map(|l| indent(l)).min() else {
            return "section absent".into();
        };
        let at = (from..to).find(|&i| indent(lines[i]) == depth && lines[i].trim_start().starts_with(&format!("{name}:"))).unwrap_or_else(|| panic!("no field `{name}` in `{path}`"));
        let end = (at + 1..to).find(|&i| indent(lines[i]) <= depth).unwrap_or(to);
        let said = lines[at].split_once(':').expect("a field").1.trim().trim_end_matches(',');
        if names.peek().is_none() {
            return match said {
                "None" => "none".into(),
                "Some(" => lines[at + 1].trim().trim_end_matches(',').into(),
                other => other.into(),
            };
        }
        if said == "None" {
            return "section absent".into();
        }
        (from, to) = (at + 1, end);
    }
    unreachable!("an empty path")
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
         **Generated; do not edit.** Written from the packs, the engine and\n\
         [settings_register.toml](settings_register.toml) by `crates/core/tests/suite/records.rs`.\n\
         It is current at whichever commit you are reading (version in `llm/VERSION.txt`).\n\
         `since` is when the packs' value was last set, or for a setting no pack names, when it appeared.\n\
         `why` points to [decisions.md](decisions.md) (D-) or [open_questions.md](open_questions.md) (Q-).\n\n\
         ## Rules and switches\n\n\
         Outside-market settings show only in trial files. \"default\" is what the engine takes if a pack says nothing.\n\n\
         | Setting | 1400 | 1850 | default | since | why | What it does |\n| --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in rows(&register, "setting") {
        let key = text(row, "key");
        let (a, b, d) = if key.starts_with("outside.") {
            ("false".into(), "false".into(), "false".into())
        } else {
            (value(&debug[0], key), value(&debug[1], key), default_of(&sources[0], key))
        };
        out += &format!("| `{key}` | {a} | {b} | {d} | {} | {} | {} |\n", text(row, "since"), text(row, "why"), text(row, "what"));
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
    let (decisions, questions, results) = (read("docs/decisions.md"), read("docs/open_questions.md"), read("docs/results/README.md"));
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
