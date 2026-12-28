//! Items, builds, tier lists, patch notes and pool import.
use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

use serde::Serialize;
use tauri::State;

use super::hero_stats;
use crate::core::build::{self, Foe, Save, Swap, Usual};
use crate::core::draft::{Draft, Mode, SLOTS};
use crate::core::hero::{Bracket, Hero};
use crate::core::items::{counters, Buyer, Counter};
use crate::core::meta::{self, TierRow};
use crate::core::pool;
use crate::core::rules::{HeroInfo, Rules};
use crate::core::scoring::{danger, open_threats, Context, REAL_THREAT};
use crate::data::api::{
    patch_notes_url, player_heroes_url, popularity_url, CONSTANTS_URL, PATCH_LIST_URL,
};
use crate::data::error::DataError;
use crate::data::parse;
use crate::data::patch::{self, Names, PatchNotes};
use crate::data::profile::Profile;
use crate::data::public::public;
use crate::data::repository::{load, now, Loaded};
use crate::AppState;

const DAY: Duration = Duration::from_secs(24 * 3600);
const HOUR: Duration = Duration::from_secs(3600);
/// Items kept per stage of a build.
const PER_STAGE: usize = 8;

async fn cached<T>(
    state: &AppState,
    key: &str,
    url: String,
    ttl: Duration,
    parse: fn(&str) -> Result<T, DataError>,
) -> Result<Loaded<T>, DataError> {
    load(
        &state.cache,
        key,
        ttl,
        false,
        || async move { state.api.text(&url).await },
        parse,
    )
    .await
}

fn raw(text: &str) -> Result<String, DataError> {
    // Reject error pages before they are cached.
    serde_json::from_str::<serde_json::Value>(text)
        .map_err(|e| DataError::BadData(e.to_string()))?;
    Ok(text.to_string())
}

/// An answer without notes must not be cached for a day.
fn notes_body(text: &str) -> Result<String, DataError> {
    patch::parse(text, &Names::default())?;
    Ok(text.to_string())
}

async fn constants(state: &AppState, name: &str) -> Result<String, DataError> {
    let url = format!("{CONSTANTS_URL}{name}");
    Ok(cached(state, &format!("constants:{name}"), url, DAY, raw)
        .await?
        .data)
}

fn enemies<'a>(heroes: &'a [Hero], rules: &'a Rules, ids: &[u32]) -> Vec<(&'a str, &'a HeroInfo)> {
    ids.iter()
        .filter_map(|id| heroes.iter().find(|h| h.id == *id))
        .filter_map(|h| Some((h.name.as_str(), rules.heroes.get(&h.slug)?)))
        .collect()
}

fn counter_list(
    heroes: &[Hero],
    rules: &Rules,
    enemy_ids: &[u32],
    position: Option<u8>,
    hero: Option<u32>,
) -> Vec<Counter> {
    let mine = hero
        .and_then(|id| heroes.iter().find(|h| h.id == id))
        .and_then(|h| Some((rules.heroes.get(&h.slug)?, h.melee)));
    counters(
        &rules.items,
        &enemies(heroes, rules, enemy_ids),
        Buyer {
            position,
            hero: mine,
        },
    )
}

#[tauri::command]
pub async fn counter_items(
    state: State<'_, AppState>,
    enemy_ids: Vec<u32>,
    position: Option<u8>,
    hero: Option<u32>,
) -> Result<Vec<Counter>, DataError> {
    let heroes = hero_stats(&state, false).await?;
    let (rules, _) = state.store.rules()?;
    Ok(counter_list(
        &heroes.data,
        &rules,
        &enemy_ids,
        position,
        hero,
    ))
}

#[derive(Serialize)]
pub struct BuildItem {
    item: String,
    name: String,
    cost: u32,
    /// Percent of the most bought item of the stage.
    share: f64,
    /// What it is assembled from, itself not included.
    parts: Vec<String>,
    /// Also answers the current enemy line-up.
    counters: bool,
}

#[derive(Serialize)]
pub struct Stage {
    stage: &'static str,
    items: Vec<BuildItem>,
}

#[derive(Serialize)]
pub struct Build {
    stages: Vec<Stage>,
    counters: Vec<Counter>,
    /// Picked enemies that punish this hero, and the ones that still can.
    threats: Vec<FoeRow>,
    swaps: Vec<Swap>,
    /// Only for positions 4 and 5.
    saves: Vec<Save>,
}

#[derive(Serialize)]
pub struct FoeRow {
    id: u32,
    danger: f64,
    picked: bool,
}

#[tauri::command]
pub async fn hero_build(
    state: State<'_, AppState>,
    hero: u32,
    position: u8,
    enemy_ids: Vec<u32>,
    bans: Vec<u32>,
) -> Result<Build, DataError> {
    let heroes = hero_stats(&state, false).await?;
    let (rules, _) = state.store.rules()?;
    let popular = cached(
        &state,
        &format!("popularity:{hero}"),
        popularity_url(hero),
        DAY,
        parse::popularity,
    )
    .await?
    .data;
    let items = patch::items(&constants(&state, "items").await?)?;
    let by_id: HashMap<String, (&String, &patch::Item)> = items
        .iter()
        .map(|(key, item)| (item.id.to_string(), (key, item)))
        .collect();
    let counters = counter_list(&heroes.data, &rules, &enemy_ids, Some(position), Some(hero));

    let stage = |name: &'static str, counts: &HashMap<String, u64>, consumables: bool| {
        let mut sorted: Vec<(&String, &u64)> = counts.iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let list: Vec<(&String, &patch::Item, u64)> = sorted
            .into_iter()
            .filter_map(|(id, &n)| by_id.get(id).map(|&(key, item)| (key, item, n)))
            // Wards and potions say nothing about a build once the game has started.
            .filter(|(_, item, _)| consumables || item.qual.as_deref() != Some("consumable"))
            .take(PER_STAGE)
            .collect();
        let top = list.first().map_or(1, |x| x.2).max(1) as f64;
        Stage {
            stage: name,
            items: list
                .into_iter()
                .map(|(key, item, n)| BuildItem {
                    item: key.clone(),
                    name: item.dname.clone().unwrap_or_else(|| key.clone()),
                    cost: item.cost.unwrap_or(0),
                    share: n as f64 / top * 100.0,
                    parts: patch::parts(&items, key).split_off(1),
                    counters: counters.iter().any(|c| &c.rule.item == key),
                })
                .collect(),
        }
    };
    let stages = vec![
        stage("start", &popular.start_game_items, true),
        stage("early", &popular.early_game_items, false),
        stage("mid", &popular.mid_game_items, false),
        stage("late", &popular.late_game_items, false),
    ];
    let mine = heroes
        .data
        .iter()
        .find(|h| h.id == hero)
        .ok_or_else(|| DataError::BadData("unknown hero".into()))?;
    let empty = HeroInfo::default();
    let info = rules.heroes.get(&mine.slug).unwrap_or(&empty);
    let data = public();
    let baseline = data.baseline(&heroes.data);
    let strong = baseline
        .iter()
        .find(|h| h.id == hero)
        .ok_or_else(|| DataError::BadData("unknown hero".into()))?;
    let pool = BTreeSet::new();
    let context = Context {
        heroes: &baseline,
        rules: &rules,
        matchups: &data.vs,
        own: &data.vs,
        together: &data.with,
        pool: &pool,
    };
    let draft = Draft {
        position,
        bracket: Bracket::All,
        mode: Mode::Best,
        allies: Vec::new(),
        enemies: enemy_ids.clone(),
        bans,
    };
    let picked = enemy_ids.iter().filter_map(|id| {
        let other = baseline.iter().find(|h| h.id == *id)?;
        Some((*id, danger(&context, strong, info, other), true))
    });
    // Counter-picks are possible only while the enemy still has a slot.
    let still_open = if enemy_ids.len() < SLOTS {
        open_threats(&context, &draft, strong, info)
    } else {
        Vec::new()
    };
    let open = still_open
        .into_iter()
        .take_while(|t| t.danger >= REAL_THREAT)
        .take(4)
        .map(|t| (t.id, t.danger, false));
    let foes: Vec<Foe> = picked
        .chain(open)
        .filter_map(|(id, danger, picked)| {
            let slug = &heroes.data.iter().find(|h| h.id == id)?.slug;
            Some(Foe {
                id,
                info: rules.heroes.get(slug)?,
                danger,
                picked,
            })
        })
        .collect();
    let buyer = Buyer {
        position: Some(position),
        hero: Some((info, mine.melee)),
    };
    let usual: Vec<(&str, Vec<Usual>)> = stages
        .iter()
        .map(|stage| {
            let items = stage.items.iter().map(|i| Usual {
                item: i.item.clone(),
                name: i.name.clone(),
                cost: i.cost,
            });
            (stage.stage, items.collect())
        })
        .collect();
    // Against the build only enemies that actually punish this hero matter.
    let punishing: Vec<Foe> = foes
        .iter()
        .filter(|f| f.danger >= REAL_THREAT)
        .copied()
        .collect();
    let swaps = build::swaps(&rules.items, buyer, &punishing, &usual);
    let saves = if position >= 4 {
        build::saves(&rules.items, buyer, &foes)
    } else {
        Vec::new()
    };
    let threats = foes
        .iter()
        .filter(|f| f.danger >= REAL_THREAT)
        .map(|f| FoeRow {
            id: f.id,
            danger: f.danger,
            picked: f.picked,
        })
        .collect();
    Ok(Build {
        stages,
        counters,
        threats,
        swaps,
        saves,
    })
}

async fn patch_versions(state: &AppState) -> Result<Vec<String>, DataError> {
    Ok(cached(
        state,
        "patchVersions",
        PATCH_LIST_URL.to_string(),
        HOUR,
        parse::patch_versions,
    )
    .await?
    .data)
}

#[tauri::command]
pub async fn get_patch_versions(state: State<'_, AppState>) -> Result<Vec<String>, DataError> {
    let mut versions = patch_versions(&state).await?;
    versions.truncate(12);
    Ok(versions)
}

/// Stores the statistics as this patch's, unless they were fetched before it was out
/// (or so soon after that they still describe the old one).
fn save_snapshot(state: &AppState, current: &str) {
    let released = state.cache.get("patchList").ok().flatten().and_then(|e| {
        let patch = parse::latest_patch(std::str::from_utf8(&e.body).ok()?).ok()?;
        (patch.version == current).then_some(patch.released_at)
    });
    let stats = state.cache.get("heroStats").ok().flatten();
    if let (Some(released), Some(stats)) = (released, stats) {
        if stats.fetched_at > released + DAY.as_secs() {
            // Without the snapshot only the later comparison is missing.
            let _ = state
                .cache
                .put(&format!("snapshot:{current}"), &stats.body, now());
        }
    }
}

#[tauri::command]
pub async fn get_tier_list(
    state: State<'_, AppState>,
    position: u8,
    bracket: Bracket,
) -> Result<Vec<TierRow>, DataError> {
    let heroes = hero_stats(&state, false).await?;
    let (rules, _) = state.store.rules()?;
    let mut previous = None;
    // Keep the latest statistics seen in each patch, to compare after the next one.
    if let Ok(versions) = patch_versions(&state).await {
        if let Some(current) = versions.first() {
            save_snapshot(&state, current);
        }
        previous = versions.get(1).and_then(|v| {
            let entry = state.cache.get(&format!("snapshot:{v}")).ok()??;
            parse::heroes(std::str::from_utf8(&entry.body).ok()?).ok()
        });
    }
    Ok(meta::tier_list(
        &heroes.data,
        previous.as_deref(),
        &rules,
        position,
        bracket,
    ))
}

async fn names(state: &AppState) -> Result<Names, DataError> {
    let heroes = hero_stats(state, false).await?;
    let items = patch::items(&constants(state, "items").await?)?;
    let abilities = patch::ability_names(
        &constants(state, "ability_ids").await?,
        &constants(state, "abilities").await?,
    )?;
    Ok(Names {
        heroes: heroes
            .data
            .into_iter()
            .map(|h| (u64::from(h.id), h.name))
            .collect(),
        items: items
            .into_values()
            .filter_map(|i| Some((i.id, i.dname?)))
            .collect(),
        abilities,
    })
}

#[tauri::command]
pub async fn get_patch_notes(
    state: State<'_, AppState>,
    version: String,
    language: String,
) -> Result<PatchNotes, DataError> {
    // Both values go into a URL, so only known shapes are accepted.
    if !patch_versions(&state).await?.contains(&version)
        || !["russian", "ukrainian", "english"].contains(&language.as_str())
    {
        return Err(DataError::BadData("unknown patch or language".into()));
    }
    let body = cached(
        &state,
        &format!("patchNotes:{version}:{language}"),
        patch_notes_url(&version, &language),
        DAY,
        notes_body,
    )
    .await?
    .data;
    patch::parse(&body, &names(&state).await?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    profile: Profile,
    added: usize,
}

/// Adds the player's most played heroes to the pools; nothing is removed.
#[tauri::command]
pub async fn import_pool(
    state: State<'_, AppState>,
    account_id: u32,
) -> Result<Imported, DataError> {
    let heroes = hero_stats(&state, false).await?;
    let (rules, _) = state.store.rules()?;
    let played = cached(
        &state,
        &format!("player:{account_id}"),
        player_heroes_url(account_id),
        HOUR,
        parse::player_heroes,
    )
    .await?
    .data;
    let history: Vec<(u32, &str, u64)> = played
        .iter()
        .filter_map(|p| {
            let hero = heroes.data.iter().find(|h| h.id == p.hero_id)?;
            Some((hero.id, hero.slug.as_str(), p.games))
        })
        .collect();
    let mut profile = state.store.profile()?;
    let mut added = 0;
    for (position, ids) in pool::from_history(&history, &rules) {
        let pool = profile.pools.entry(position).or_default();
        added += ids.into_iter().filter(|&id| pool.insert(id)).count();
    }
    state.store.save_profile(&profile)?;
    Ok(Imported { profile, added })
}
