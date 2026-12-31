//! What every setting means and what history it stands for, as told in
//! docs/settings_guide.toml, for the screen and the records alike.

use crate::Config;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const TEXT: &str = include_str!("../../../docs/settings_guide.toml");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Basis {
    Sourced,
    Misfit,
    Broad,
    Guess,
    Engine,
}

impl Basis {
    pub fn text(self) -> &'static str {
        match self {
            Basis::Sourced => "From sources",
            Basis::Misfit => "Sources give a figure, and the value here does not fit it yet",
            Basis::Broad => "General historical knowledge; no source noted yet",
            Basis::Guess => "An estimate, or tuned until the outcome looked right",
            Basis::Engine => "A device of the model, with no counterpart in history",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub what: String,
    #[serde(default)]
    pub stands_for: String,
    #[serde(default)]
    pub higher: String,
    /// What the sources say, and how the packs' values compare.
    #[serde(default)]
    pub source: String,
    /// The studies it is from, by their id in docs/references.toml, with the
    /// place in them after a comma.
    #[serde(default)]
    pub refs: Vec<String>,
    pub basis: Basis,
}

/// A study, as listed in docs/references.toml.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub cite: String,
    #[serde(default)]
    pub url: String,
    pub read: Seen,
    /// What we take from it.
    pub gives: String,
    /// What we still need from it, where it was tried, and what might stand in.
    #[serde(default)]
    pub wanted: String,
}

/// How far a study has really been read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seen {
    Full,
    Secondhand,
    Summary,
    Owner,
    Memory,
    /// Not seen at all: wanted, and nothing may rest on it.
    Unseen,
}

impl Seen {
    pub fn text(self) -> &'static str {
        match self {
            Seen::Full => "read",
            Seen::Secondhand => "as another study gives it",
            Seen::Summary => "from a search summary only",
            Seen::Owner => "as the owner's notes give it",
            Seen::Memory => "from memory, to be checked",
            Seen::Unseen => "not seen",
        }
    }
}

/// The studies, by id.
pub fn references() -> &'static BTreeMap<String, Reference> {
    static LIST: LazyLock<BTreeMap<String, Reference>> = LazyLock::new(|| toml::from_str(include_str!("../../../docs/references.toml")).expect("docs/references.toml"));
    &LIST
}

/// The id in a citation such as `"kasahara-li-2020, Table A.10"`.
pub fn cited(citation: &str) -> &str {
    citation.split_once(',').map_or(citation, |(id, _)| id).trim()
}

pub struct Guide {
    /// The parts of the file, each with its settings, in the order written.
    pub parts: Vec<(String, Vec<String>)>,
    pub entries: BTreeMap<String, Entry>,
}

pub fn read(text: &str) -> Result<Guide, String> {
    let entries: BTreeMap<String, Entry> = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("# ---- ").and_then(|l| l.strip_suffix(" ----")) {
            parts.push((title.into(), Vec::new()));
        } else if let Some(key) = line.strip_prefix("[\"").and_then(|l| l.strip_suffix("\"]")) {
            parts.last_mut().ok_or("a setting before the first part")?.1.push(key.into());
        }
    }
    let listed: usize = parts.iter().map(|p| p.1.len()).sum();
    if listed != entries.len() {
        return Err(format!("{listed} settings are listed as [\"key\"], but there are {}", entries.len()));
    }
    Ok(Guide { parts, entries })
}

/// The guide this program was built with.
pub fn guide() -> &'static Guide {
    static GUIDE: LazyLock<Guide> = LazyLock::new(|| read(TEXT).expect("docs/settings_guide.toml"));
    &GUIDE
}

/// The setting a note is about. A note may single out one of a list, as in
/// `"good.spoil (salted fish)"`.
pub fn noted(key: &str) -> &str {
    key.split_once(" (").map_or(key, |(k, _)| k)
}

impl Config {
    /// What the pack, the region and any trial say of their own value for `key`.
    pub fn notes_on<'a>(&'a self, key: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.notes.iter().filter(move |(k, _)| noted(k) == key).map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

/// The value at `path` in a config's pretty debug form. None for one that each
/// thing in a list has for itself.
pub fn value(debug: &str, path: &str) -> Option<String> {
    let lines: Vec<&str> = debug.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let (mut from, mut to) = (0, lines.len());
    let mut names = path.split('.').peekable();
    while let Some(name) = names.next() {
        let field = |l: &str| l.trim_start().split_once(':').is_some_and(|(n, _)| n.chars().all(|c| c.is_alphanumeric() || c == '_'));
        let Some(depth) = lines[from..to].iter().filter(|l| field(l)).map(|l| indent(l)).min() else {
            return Some("section absent".into());
        };
        let at = (from..to).find(|&i| indent(lines[i]) == depth && lines[i].trim_start().starts_with(&format!("{name}:")))?;
        let end = (at + 1..to).find(|&i| indent(lines[i]) <= depth).unwrap_or(to);
        let said = lines[at].split_once(':')?.1.trim().trim_end_matches(',');
        if names.peek().is_none() {
            return Some(match said {
                "None" => "none".into(),
                "Some(" => lines[at + 1].trim().trim_end_matches(',').into(),
                "[" | "{" => lines[at + 1..end].iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ").trim_end_matches(',').into(),
                other => other.into(),
            });
        }
        if said == "None" {
            return Some("section absent".into());
        }
        if said.starts_with('[') {
            return None;
        }
        (from, to) = (at + 1, end);
    }
    None
}
