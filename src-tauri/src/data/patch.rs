//! Official patch notes, reduced to plain text with resolved names.
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::DataError;

#[derive(Debug, Serialize, PartialEq)]
pub struct Note {
    pub text: String,
    pub indent: u64,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    pub title: String,
    pub notes: Vec<Note>,
}

#[derive(Debug, Serialize, Default)]
pub struct PatchNotes {
    pub general: Vec<Entry>,
    pub items: Vec<Entry>,
    pub heroes: Vec<Entry>,
}

#[derive(Default)]
pub struct Names {
    pub heroes: HashMap<u64, String>,
    pub items: HashMap<u64, String>,
    pub abilities: HashMap<u64, String>,
}

/// Drops markup; `<br>` alone becomes an empty string and is skipped by the caller.
pub fn strip_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut tag = false;
    for c in text.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

fn notes(value: &Value, key: &str, prefix: &str) -> Vec<Note> {
    list(value, key)
        .filter_map(|n| {
            let text = strip_html(n["note"].as_str()?);
            (!text.is_empty()).then(|| Note {
                text: format!("{prefix}{text}"),
                indent: n["indent_level"].as_u64().unwrap_or(1),
            })
        })
        .collect()
}

fn name(map: &HashMap<u64, String>, value: &Value, key: &str) -> Option<String> {
    map.get(&value[key].as_u64()?).cloned()
}

pub fn parse(body: &str, names: &Names) -> Result<PatchNotes, DataError> {
    let raw: Value = serde_json::from_str(body).map_err(|e| DataError::BadData(e.to_string()))?;
    if raw["success"] != Value::Bool(true) {
        return Err(DataError::BadData("no patch notes".into()));
    }
    let mut out = PatchNotes::default();
    for group in list(&raw, "general_notes") {
        let notes = notes(group, "generic", "");
        if !notes.is_empty() {
            let title = strip_html(group["title"].as_str().unwrap_or_default());
            out.general.push(Entry { title, notes });
        }
    }
    for item in list(&raw, "items").chain(list(&raw, "neutral_items")) {
        let notes = notes(item, "ability_notes", "");
        let title = name(&names.items, item, "ability_id")
            .unwrap_or_else(|| strip_html(item["title"].as_str().unwrap_or_default()));
        if !notes.is_empty() && !title.is_empty() {
            out.items.push(Entry { title, notes });
        }
    }
    for hero in list(&raw, "heroes") {
        let mut all = notes(hero, "hero_notes", "");
        for ability in list(hero, "abilities") {
            let prefix = name(&names.abilities, ability, "ability_id")
                .map(|n| format!("{n}: "))
                .unwrap_or_default();
            all.extend(notes(ability, "ability_notes", &prefix));
        }
        all.extend(notes(hero, "talent_notes", ""));
        if let (false, Some(title)) = (all.is_empty(), name(&names.heroes, hero, "hero_id")) {
            out.heroes.push(Entry { title, notes: all });
        }
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
pub struct Item {
    pub id: u64,
    #[serde(default)]
    pub dname: Option<String>,
    #[serde(default)]
    pub cost: Option<u32>,
    #[serde(default)]
    pub qual: Option<String>,
    #[serde(default)]
    pub components: Option<Vec<String>>,
}

/// The item and everything it is assembled from.
pub fn parts(items: &HashMap<String, Item>, key: &str) -> Vec<String> {
    let mut out = vec![key.to_string()];
    let mut next = 0;
    while next < out.len() {
        let components = items.get(&out[next]).and_then(|i| i.components.as_ref());
        for part in components.into_iter().flatten() {
            if !out.contains(part) {
                out.push(part.clone());
            }
        }
        next += 1;
    }
    out
}

/// Gold still needed for `key`; parts found in `held` are used up, one copy each.
pub fn remaining(items: &HashMap<String, Item>, key: &str, held: &mut Vec<String>) -> u32 {
    fn walk(items: &HashMap<String, Item>, key: &str, held: &mut Vec<String>, depth: u8) -> u32 {
        if let Some(at) = held.iter().position(|h| h == key) {
            held.swap_remove(at);
            return 0;
        }
        let Some(item) = items.get(key) else {
            return 0;
        };
        let cost = item.cost.unwrap_or(0);
        let parts = item.components.as_deref().unwrap_or_default();
        // The depth guard protects against a cycle in downloaded data.
        if parts.is_empty() || depth > 6 {
            return cost;
        }
        let price = |part: &String| items.get(part).and_then(|i| i.cost).unwrap_or(0);
        let mut recipe = cost.saturating_sub(parts.iter().map(price).sum());
        // A recipe bought ahead of its parts is already paid for.
        let scroll = format!("recipe_{key}");
        if let Some(at) = held
            .iter()
            .position(|h| *h == scroll)
            .filter(|_| recipe > 0)
        {
            held.swap_remove(at);
            recipe = 0;
        }
        recipe
            + parts
                .iter()
                .map(|part| walk(items, part, held, depth + 1))
                .sum::<u32>()
    }
    walk(items, key, held, 0)
}

/// `constants/items`: internal key to item.
pub fn items(body: &str) -> Result<HashMap<String, Item>, DataError> {
    serde_json::from_str(body).map_err(|e| DataError::BadData(e.to_string()))
}

/// Ability id to display name, from `constants/ability_ids` and `constants/abilities`.
pub fn ability_names(ids: &str, abilities: &str) -> Result<HashMap<u64, String>, DataError> {
    let bad = |e: serde_json::Error| DataError::BadData(e.to_string());
    let ids: HashMap<String, String> = serde_json::from_str(ids).map_err(bad)?;
    let abilities: Value = serde_json::from_str(abilities).map_err(bad)?;
    Ok(ids
        .into_iter()
        .filter_map(|(id, key)| {
            Some((
                id.parse().ok()?,
                abilities[&key]["dname"].as_str()?.to_string(),
            ))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_parts_lower_the_price() {
        let items = super::items(
            r#"{"boots":{"id":1,"cost":500},"glove":{"id":2,"cost":450},
                "treads":{"id":3,"cost":1400,"components":["boots","glove"]}}"#,
        )
        .expect("items");
        let left = |held: &[&str]| {
            let mut held = held.iter().map(|s| s.to_string()).collect();
            super::remaining(&items, "treads", &mut held)
        };
        assert_eq!(left(&[]), 1400);
        assert_eq!(left(&["boots"]), 900);
        assert_eq!(left(&["treads"]), 0);
        assert_eq!(super::parts(&items, "treads"), ["treads", "boots", "glove"]);
    }

    #[test]
    fn resolves_names_and_strips_markup() {
        let body = r#"{"success":true,
          "general_notes":[{"title":"Map","generic":[{"note":"<br>"},{"note":"<b>Bigger</b>","indent_level":2}]}],
          "items":[{"ability_id":1,"ability_notes":[{"note":"Cheaper"}]}],
          "heroes":[{"hero_id":2,"abilities":[{"ability_id":3,"ability_notes":[{"note":"Stronger"}]}]}]}"#;
        let names = Names {
            heroes: [(2, "Axe".into())].into(),
            items: [(1, "Blink".into())].into(),
            abilities: [(3, "Call".into())].into(),
        };
        let got = parse(body, &names).expect("parse");
        assert_eq!(
            got.general[0].notes,
            [Note {
                text: "Bigger".into(),
                indent: 2
            }]
        );
        assert_eq!(got.items[0].title, "Blink");
        assert_eq!(got.heroes[0].notes[0].text, "Call: Stronger");
        assert!(parse(r#"{"success":false}"#, &names).is_err());
    }
}
