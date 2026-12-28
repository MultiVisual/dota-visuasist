use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::error::DataError;
use crate::core::hero::{BracketStat, Hero, BRACKET_COUNT};

#[derive(Deserialize)]
struct RawHero {
    id: u32,
    name: String,
    localized_name: String,
    primary_attr: String,
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    attack_type: String,
    #[serde(default)]
    pub_pick_trend: Vec<u64>,
    #[serde(default)]
    pub_win_trend: Vec<u64>,
    /// Holds the `1_pick` .. `8_win` counters.
    #[serde(flatten)]
    rest: Map<String, Value>,
}

fn bad(e: impl std::fmt::Display) -> DataError {
    DataError::BadData(e.to_string())
}

pub fn heroes(body: &str) -> Result<Vec<Hero>, DataError> {
    let raw: Vec<RawHero> = serde_json::from_str(body).map_err(bad)?;
    if raw.is_empty() {
        return Err(bad("empty hero list"));
    }
    Ok(raw
        .into_iter()
        .map(|r| {
            let count = |key: String| r.rest.get(&key).and_then(Value::as_u64).unwrap_or(0);
            let brackets: [BracketStat; BRACKET_COUNT] = std::array::from_fn(|i| BracketStat {
                picks: count(format!("{}_pick", i + 1)),
                wins: count(format!("{}_win", i + 1)),
            });
            Hero {
                id: r.id,
                slug: r.name.trim_start_matches("npc_dota_hero_").to_string(),
                name: r.localized_name,
                primary_attr: r.primary_attr,
                roles: r.roles,
                melee: r.attack_type == "Melee",
                pick_trend: r.pub_pick_trend,
                win_trend: r.pub_win_trend,
                pro: BracketStat {
                    picks: count("pro_pick".into()),
                    wins: count("pro_win".into()),
                },
                brackets,
            }
        })
        .collect())
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Patch {
    #[serde(rename(deserialize = "patch_number"))]
    pub version: String,
    #[serde(rename(deserialize = "patch_timestamp"))]
    pub released_at: u64,
}

/// Version names, newest first.
pub fn patch_versions(body: &str) -> Result<Vec<String>, DataError> {
    let mut list: PatchList = serde_json::from_str(body).map_err(bad)?;
    if list.patches.is_empty() {
        return Err(bad("empty patch list"));
    }
    list.patches
        .sort_by_key(|p| std::cmp::Reverse(p.released_at));
    Ok(list.patches.into_iter().map(|p| p.version).collect())
}

#[derive(Debug, Deserialize)]
pub struct Played {
    pub hero_id: u32,
    pub games: u64,
}

pub fn player_heroes(body: &str) -> Result<Vec<Played>, DataError> {
    serde_json::from_str(body).map_err(bad)
}

/// Item counts per game stage, from `heroes/{id}/itemPopularity`.
#[derive(Debug, Deserialize)]
pub struct Popularity {
    pub start_game_items: std::collections::HashMap<String, u64>,
    pub early_game_items: std::collections::HashMap<String, u64>,
    pub mid_game_items: std::collections::HashMap<String, u64>,
    pub late_game_items: std::collections::HashMap<String, u64>,
}

pub fn popularity(body: &str) -> Result<Popularity, DataError> {
    serde_json::from_str(body).map_err(bad)
}

#[derive(Deserialize)]
struct PatchList {
    patches: Vec<Patch>,
}

pub fn latest_patch(body: &str) -> Result<Patch, DataError> {
    let list: PatchList = serde_json::from_str(body).map_err(bad)?;
    list.patches
        .into_iter()
        .max_by_key(|p| p.released_at)
        .ok_or_else(|| bad("empty patch list"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bracket_counters() {
        let body = r#"[{"id":1,"name":"npc_dota_hero_antimage","localized_name":"Anti-Mage",
            "primary_attr":"agi","roles":["Carry"],"1_pick":10,"1_win":4,"8_pick":7,"8_win":3}]"#;
        let hero = &heroes(body).expect("parse")[0];
        assert_eq!(hero.slug, "antimage");
        assert_eq!(hero.brackets[0], BracketStat { picks: 10, wins: 4 });
        assert_eq!(hero.brackets[7], BracketStat { picks: 7, wins: 3 });
        assert_eq!(hero.brackets[3], BracketStat::default());
    }

    #[test]
    fn rejects_error_payloads() {
        assert!(heroes(r#"{"error":"rate limit exceeded"}"#).is_err());
        assert!(heroes("[]").is_err());
        assert!(latest_patch(r#"{"patches":[]}"#).is_err());
    }

    #[test]
    fn picks_newest_patch() {
        let body = r#"{"patches":[{"patch_number":"7.42a","patch_timestamp":20},
            {"patch_number":"7.42","patch_timestamp":10}]}"#;
        assert_eq!(latest_patch(body).expect("parse").version, "7.42a");
    }
}
