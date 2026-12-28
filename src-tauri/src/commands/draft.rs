use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;
use tauri::State;

use super::hero_stats;
use crate::core::draft::{Draft, Mode};
use crate::core::scoring::{advise, Advice, Context};
use crate::core::team::open_positions;
use crate::data::error::DataError;
use crate::data::profile::Profile;
use crate::data::public::public;
use crate::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    advice: Advice,
    /// Enemies whose matchup statistics could not be loaded.
    without_stats: Vec<u32>,
    warning: Option<&'static str>,
    rules_error: Option<String>,
}

#[tauri::command]
pub async fn recommend(
    state: State<'_, AppState>,
    draft: Draft,
) -> Result<Recommendation, DataError> {
    draft.validate().map_err(|e| DataError::BadData(e.into()))?;
    let heroes = hero_stats(&state, false).await?;
    let (rules, rules_error) = state.store.rules()?;
    // A damaged profile must not take the advice away with it.
    let (profile, profile_warning) = match state.store.profile() {
        Ok(profile) => (profile, None),
        Err(e) => (Profile::default(), Some(e.kind())),
    };
    let empty = BTreeSet::new();
    let data = public();
    let without_stats = draft
        .enemies
        .iter()
        .filter(|id| !data.vs.contains_key(id))
        .copied()
        .collect();
    let baseline = data.baseline(&heroes.data);
    let advice = advise(
        &Context {
            heroes: &baseline,
            rules: &rules,
            matchups: &data.vs,
            own: &data.vs,
            together: &data.with,
            pool: profile.pools.get(&draft.position).unwrap_or(&empty),
        },
        &draft,
    );
    Ok(Recommendation {
        advice,
        without_stats,
        warning: profile_warning.or(heroes.warning),
        rules_error,
    })
}

#[derive(Serialize)]
pub struct Ban {
    id: u32,
    score: f64,
    /// The enemy position this hero would be strongest in.
    position: u8,
}

/// Captain's Mode bans: the heroes that would suit the enemy team best.
#[tauri::command]
pub async fn suggest_bans(state: State<'_, AppState>, draft: Draft) -> Result<Vec<Ban>, DataError> {
    draft.validate().map_err(|e| DataError::BadData(e.into()))?;
    let heroes = hero_stats(&state, false).await?;
    let (rules, _) = state.store.rules()?;
    let data = public();
    let baseline = data.baseline(&heroes.data);
    let pool = BTreeSet::new();
    // Seen from the other side: our picks are their enemies.
    let context = Context {
        heroes: &baseline,
        rules: &rules,
        matchups: &data.vs,
        own: &data.vs,
        together: &data.with,
        pool: &pool,
    };
    let mut best: HashMap<u32, (f64, u8)> = HashMap::new();
    // Only the roles the enemy has not filled yet are worth banning for.
    let picked: Vec<_> = draft
        .enemies
        .iter()
        .filter_map(|id| heroes.data.iter().find(|h| h.id == *id))
        .filter_map(|h| rules.heroes.get(&h.slug))
        .collect();
    for position in open_positions(&picked) {
        let theirs = Draft {
            position,
            bracket: draft.bracket,
            mode: Mode::Best,
            allies: draft.enemies.iter().copied().take(4).collect(),
            enemies: draft.allies.clone(),
            bans: draft.bans.clone(),
        };
        for pick in advise(&context, &theirs).picks {
            let entry = best.entry(pick.id).or_insert((pick.score, position));
            if pick.score > entry.0 {
                *entry = (pick.score, position);
            }
        }
    }
    let mut bans: Vec<Ban> = best
        .into_iter()
        // With five enemy picks the list above only excluded the first four.
        .filter(|(id, _)| !draft.taken(*id))
        .map(|(id, (score, position))| Ban {
            id,
            score,
            position,
        })
        .collect();
    bans.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.id.cmp(&b.id)));
    bans.truncate(12);
    Ok(bans)
}

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>) -> Result<Profile, DataError> {
    state.store.profile()
}

#[tauri::command]
pub fn set_pool(
    state: State<'_, AppState>,
    position: u8,
    heroes: BTreeSet<u32>,
) -> Result<Profile, DataError> {
    if !(1..=5).contains(&position) {
        return Err(DataError::BadData("position must be 1..=5".into()));
    }
    let mut profile = state.store.profile()?;
    profile.pools.insert(position, heroes);
    state.store.save_profile(&profile)?;
    Ok(profile)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesInfo {
    path: String,
    error: Option<String>,
    /// Hero slug to the positions it is played in.
    positions: BTreeMap<String, Vec<u8>>,
}

#[tauri::command]
pub fn get_rules_info(state: State<'_, AppState>) -> Result<RulesInfo, DataError> {
    let (rules, error) = state.store.rules()?;
    Ok(RulesInfo {
        path: state.store.rules_path().display().to_string(),
        error,
        positions: rules
            .heroes
            .into_iter()
            .map(|(slug, info)| (slug, info.positions.into_keys().collect()))
            .collect(),
    })
}
