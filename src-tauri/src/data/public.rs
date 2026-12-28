//! Matchup and pairing statistics of public ranked All Pick matches, collected ahead of
//! time by `tools/update_matchups.py`: large samples, and nothing to wait for during a pick.
use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::core::hero::{BracketStat, Hero};
use crate::core::scoring::Matchups;

type Rows = HashMap<String, Vec<(u32, u64, u64)>>;

#[derive(Deserialize)]
struct File {
    vs: Rows,
    with: Rows,
}

#[derive(Default)]
pub struct Public {
    /// Hero to opponent to `(games, wins of the hero)`.
    pub vs: HashMap<u32, Matchups>,
    /// The same for two heroes of one team.
    pub with: HashMap<u32, Matchups>,
    totals: HashMap<u32, BracketStat>,
}

fn tables(rows: Rows) -> HashMap<u32, Matchups> {
    rows.into_iter()
        .filter_map(|(hero, list)| {
            let games = list.into_iter().map(|(id, g, w)| (id, (g, w))).collect();
            Some((hero.parse().ok()?, games))
        })
        .collect()
}

fn load(text: &str) -> Public {
    // Built-in data; a test makes sure it parses.
    let Ok(file) = serde_json::from_str::<File>(text) else {
        return Public::default();
    };
    let vs = tables(file.vs);
    let totals = vs
        .iter()
        .map(|(&hero, list)| {
            let (picks, wins) = list
                .values()
                .fold((0, 0), |(g, w), &(games, won)| (g + games, w + won));
            (hero, BracketStat { picks, wins })
        })
        .collect();
    Public {
        vs,
        with: tables(file.with),
        totals,
    }
}

pub fn public() -> &'static Public {
    static PUBLIC: OnceLock<Public> = OnceLock::new();
    PUBLIC.get_or_init(|| load(include_str!("../../data/public.json")))
}

impl Public {
    /// Heroes with their baseline strength taken from the same matches as the matchups,
    /// so that a matchup is compared with the right expectation.
    pub fn baseline(&self, heroes: &[Hero]) -> Vec<Hero> {
        heroes
            .iter()
            .map(|hero| {
                let mut hero = hero.clone();
                if let Some(total) = self.totals.get(&hero.id) {
                    hero.pro = *total;
                }
                hero
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::public;

    #[test]
    fn built_in_statistics_are_large_and_symmetric() {
        let data = public();
        assert!(data.vs.len() > 120 && data.with.len() > 120);
        let (games, wins) = data.vs[&1][&2];
        assert_eq!(data.vs[&2][&1], (games, games - wins));
        assert!(games > 50);
    }
}
