//! Public statistics the in-game panel compares the player with. All of it is about the
//! player's own hero: skill order, talents, farm and item timings of parsed matches.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::core::hero::Bracket;
use crate::data::api::{benchmarks_url, explorer_url, item_timings_url, CONSTANTS_URL};
use crate::data::error::DataError;
use crate::data::patch;
use crate::data::repository::load;
use crate::AppState;

const DAY: Duration = Duration::from_secs(24 * 3600);
/// Matches of the last 90 days; parsed ones are mostly professional.
const RECENT: &str = "AND m.start_time > extract(epoch from now()) - 7776000";

async fn fetch(state: &AppState, key: &str, url: String) -> Result<String, DataError> {
    Ok(load(
        &state.cache,
        key,
        DAY,
        false,
        || async move { state.api.text(&url).await },
        |text: &str| {
            // Error pages and query errors must not be cached for a day.
            let value: serde_json::Value =
                serde_json::from_str(text).map_err(|e| DataError::BadData(e.to_string()))?;
            if value["err"].is_string() || value["error"].is_string() {
                return Err(DataError::BadData("query failed".into()));
            }
            Ok(text.to_string())
        },
    )
    .await?
    .data)
}

fn json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, DataError> {
    serde_json::from_str(text).map_err(|e| DataError::BadData(e.to_string()))
}

#[derive(Deserialize)]
struct Rows<T> {
    rows: Vec<T>,
}

#[derive(Deserialize)]
struct Upgrades {
    a: Vec<u32>,
}

#[derive(Deserialize)]
struct Farm {
    lh: f64,
}

#[derive(Deserialize)]
struct Timing {
    item: String,
    time: i64,
    games: String,
}

#[derive(Deserialize)]
struct HeroAbilities {
    #[serde(default)]
    talents: Vec<TalentRef>,
}

#[derive(Deserialize)]
struct TalentRef {
    name: String,
    level: u8,
}

#[derive(Serialize)]
pub struct Talent {
    /// Hero level of the choice: 10, 15, 20 or 25.
    level: u8,
    name: String,
    /// Percent of the games that took either talent of this level.
    share: f64,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    /// Ability keys in the order each match upgraded them.
    orders: Vec<Vec<String>>,
    names: HashMap<String, String>,
    talents: Vec<Talent>,
    /// Median last hits of the hero at minute 0, 1, 2 and so on.
    last_hits: Vec<f64>,
    /// Median purchase second of the items that have statistics.
    timings: BTreeMap<String, i64>,
}

/// The time bucket in the middle of all purchases of an item.
fn median(mut buckets: Vec<(i64, u64)>) -> Option<i64> {
    buckets.sort_unstable();
    let total: u64 = buckets.iter().map(|b| b.1).sum();
    let mut seen = 0;
    buckets.into_iter().find_map(|(time, games)| {
        seen += games;
        (seen * 2 >= total).then_some(time)
    })
}

/// The more picked talent of every level.
fn talents(
    options: &[TalentRef],
    orders: &[Vec<String>],
    names: &HashMap<String, String>,
) -> Vec<Talent> {
    let count = |key: &str| orders.iter().filter(|o| o.iter().any(|a| a == key)).count();
    (1..=4u8)
        .filter_map(|tier| {
            let pair = options.iter().filter(|t| t.level == tier);
            let total: usize = pair.clone().map(|t| count(&t.name)).sum();
            let (best, taken) = pair.map(|t| (t, count(&t.name))).max_by_key(|(_, n)| *n)?;
            (taken > 0).then(|| Talent {
                level: 5 + 5 * tier,
                name: names.get(&best.name).unwrap_or(&best.name).clone(),
                share: taken as f64 / total as f64 * 100.0,
            })
        })
        .collect()
}

#[tauri::command]
pub async fn hero_guide(state: State<'_, AppState>, hero: u32) -> Result<Guide, DataError> {
    let from = format!(
        "FROM player_matches pm JOIN matches m USING(match_id) WHERE pm.hero_id = {hero} {RECENT}"
    );
    let mut guide = Guide::default();
    // Each part is independent: one that fails leaves its place empty.
    let sql = format!(
        "SELECT pm.ability_upgrades_arr AS a {from} AND pm.ability_upgrades_arr IS NOT NULL \
         ORDER BY m.start_time DESC LIMIT 300"
    );
    let orders: Result<(), DataError> = async {
        if let Ok(text) = fetch(&state, &format!("orders:{hero}"), explorer_url(&sql)).await {
            let ids: HashMap<String, String> = json(
                &fetch(
                    &state,
                    "constants:ability_ids",
                    format!("{CONSTANTS_URL}ability_ids"),
                )
                .await?,
            )?;
            let abilities: serde_json::Value = json(
                &fetch(
                    &state,
                    "constants:abilities",
                    format!("{CONSTANTS_URL}abilities"),
                )
                .await?,
            )?;
            guide.orders = json::<Rows<Upgrades>>(&text)?
                .rows
                .into_iter()
                .map(|row| {
                    row.a
                        .iter()
                        .filter_map(|id| ids.get(&id.to_string()).cloned())
                        .collect()
                })
                .collect();
            let used: BTreeSet<&String> = guide.orders.iter().flatten().collect();
            guide.names = used
                .into_iter()
                .filter_map(|key| {
                    Some((key.clone(), abilities[key]["dname"].as_str()?.to_string()))
                })
                .collect();
            let slug: Option<String> = crate::commands::hero_stats(&state, false)
                .await?
                .data
                .iter()
                .find(|h| h.id == hero)
                .map(|h| format!("npc_dota_hero_{}", h.slug));
            let mut all: HashMap<String, HeroAbilities> = json(
                &fetch(
                    &state,
                    "constants:hero_abilities",
                    format!("{CONSTANTS_URL}hero_abilities"),
                )
                .await?,
            )?;
            if let Some(own) = slug.and_then(|s| all.remove(&s)) {
                guide.talents = talents(&own.talents, &guide.orders, &guide.names);
            }
        }
        Ok(())
    }
    .await;
    if let Err(e) = orders {
        eprintln!("guide: {e}");
    }
    let sql = format!(
        "SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY u.v) AS lh \
         FROM player_matches pm JOIN matches m USING(match_id), \
         unnest(pm.lh_t) WITH ORDINALITY AS u(v, o) \
         WHERE pm.hero_id = {hero} {RECENT} AND u.o <= 46 GROUP BY u.o ORDER BY u.o"
    );
    if let Ok(text) = fetch(&state, &format!("farm:{hero}"), explorer_url(&sql)).await {
        guide.last_hits = json::<Rows<Farm>>(&text)?
            .rows
            .iter()
            .map(|f| f.lh)
            .collect();
    }
    if let Ok(text) = fetch(&state, &format!("timings:{hero}"), item_timings_url(hero)).await {
        let mut by_item: BTreeMap<String, Vec<(i64, u64)>> = BTreeMap::new();
        for t in json::<Vec<Timing>>(&text)? {
            let games = t.games.parse().unwrap_or(0);
            by_item.entry(t.item).or_default().push((t.time, games));
        }
        guide.timings = by_item
            .into_iter()
            .filter_map(|(item, buckets)| Some((item, median(buckets)?)))
            .collect();
    }
    Ok(guide)
}

#[derive(Deserialize)]
struct Benchmarks {
    result: HashMap<String, Vec<Point>>,
}

#[derive(Deserialize)]
struct Point {
    percentile: f64,
    value: Option<f64>,
}

#[derive(Serialize, PartialEq, Debug)]
pub struct Mark {
    /// The typical player of the rank.
    median: f64,
    /// Better than eight of ten: what to aim for.
    goal: f64,
}

/// OpenDota numbers ranks 1 (Herald) to 8; Immortal has no values, so it shares Divine's.
fn rank(bracket: Bracket) -> Option<u8> {
    match bracket {
        Bracket::All => None,
        Bracket::Herald => Some(1),
        Bracket::Guardian => Some(2),
        Bracket::Crusader => Some(3),
        Bracket::Archon => Some(4),
        Bracket::Legend => Some(5),
        Bracket::Ancient => Some(6),
        Bracket::Divine | Bracket::Immortal | Bracket::High => Some(7),
    }
}

fn marks(text: &str) -> Result<BTreeMap<String, Mark>, DataError> {
    let data: Benchmarks = json(text)?;
    Ok(data
        .result
        .into_iter()
        .filter_map(|(metric, points)| {
            let at = |p: f64| {
                points
                    .iter()
                    .find(|x| (x.percentile - p).abs() < 0.001)
                    .and_then(|x| x.value)
            };
            let mark = Mark {
                median: at(0.5)?,
                goal: at(0.8)?,
            };
            Some((metric, mark))
        })
        .collect())
}

/// Per-minute results of the hero among players of one rank.
#[tauri::command]
pub async fn hero_benchmarks(
    state: State<'_, AppState>,
    hero: u32,
    bracket: Bracket,
    support: bool,
) -> Result<BTreeMap<String, Mark>, DataError> {
    let rank = rank(bracket);
    let role = if support { "support" } else { "core" };
    let key = format!("benchmarks:{hero}:{}:{role}", rank.unwrap_or(0));
    let text = fetch(&state, &key, benchmarks_url(hero, rank, role)).await?;
    marks(&text)
}

#[derive(Serialize)]
pub struct Progress {
    /// The items held and everything they are assembled from.
    owned: Vec<String>,
    /// Gold each target still costs with those parts counted.
    remaining: HashMap<String, u32>,
    /// Shop price of everything held: the net worth without the loose gold.
    worth: u32,
}

#[tauri::command]
pub async fn item_progress(
    state: State<'_, AppState>,
    targets: Vec<String>,
    items: Vec<String>,
) -> Result<Progress, DataError> {
    let text = fetch(&state, "constants:items", format!("{CONSTANTS_URL}items")).await?;
    let all = patch::items(&text)?;
    let owned: BTreeSet<String> = items.iter().flat_map(|i| patch::parts(&all, i)).collect();
    let remaining = targets
        .into_iter()
        .map(|target| {
            let cost = patch::remaining(&all, &target, &mut items.clone());
            (target, cost)
        })
        .collect();
    let worth = items
        .iter()
        .filter_map(|i| all.get(i).and_then(|item| item.cost))
        .sum();
    Ok(Progress {
        worth,
        owned: owned.into_iter().collect(),
        remaining,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmarks_keep_only_complete_metrics() {
        let body = r#"{"result":{"gold_per_min":[{"percentile":0.5,"value":500},
            {"percentile":0.8,"value":650}],"xp_per_min":[{"percentile":0.5,"value":null}]}}"#;
        let got = marks(body).expect("marks");
        assert_eq!(got.len(), 1);
        assert_eq!(
            got["gold_per_min"],
            Mark {
                median: 500.0,
                goal: 650.0
            }
        );
        assert_eq!(rank(Bracket::Immortal), Some(7));
    }

    #[test]
    fn median_bucket_and_popular_talent() {
        assert_eq!(median(vec![(900, 5), (600, 4), (1200, 1)]), Some(900));
        assert_eq!(median(vec![]), None);
        let option = |name: &str| TalentRef {
            name: name.into(),
            level: 1,
        };
        let orders = vec![vec!["a".into()], vec!["b".into()], vec!["b".into()]];
        let got = talents(&[option("a"), option("b")], &orders, &HashMap::new());
        assert_eq!((got[0].level, got[0].name.as_str()), (10, "b"));
        assert!((got[0].share - 66.7).abs() < 0.1);
    }
}
