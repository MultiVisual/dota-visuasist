//! Building hero pools from a player's match history.
use std::collections::{BTreeMap, BTreeSet};

use super::rules::Rules;

const MIN_GAMES: u64 = 10;
const PER_POSITION: usize = 12;
const MIN_SHARE: f64 = 0.20;

/// `history` is `(hero id, hero slug, games)`. Each hero goes to every position it
/// is commonly played in; the most played come first.
pub fn from_history(history: &[(u32, &str, u64)], rules: &Rules) -> BTreeMap<u8, BTreeSet<u32>> {
    let mut sorted: Vec<_> = history.iter().filter(|h| h.2 >= MIN_GAMES).collect();
    sorted.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    (1..=5u8)
        .map(|position| {
            let heroes = sorted
                .iter()
                .filter(|(_, slug, _)| {
                    rules
                        .heroes
                        .get(*slug)
                        .and_then(|i| i.positions.get(&position))
                        .is_some_and(|&s| s >= MIN_SHARE)
                })
                .take(PER_POSITION)
                .map(|h| h.0)
                .collect();
            (position, heroes)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::rules::HeroInfo;

    #[test]
    fn keeps_played_heroes_on_their_positions() {
        let mut rules = Rules::default();
        for (slug, position) in [("a", 1), ("b", 5), ("c", 5)] {
            let info = HeroInfo {
                positions: [(position, 1.0)].into(),
                ..Default::default()
            };
            rules.heroes.insert(slug.into(), info);
        }
        let pools = from_history(&[(1, "a", 50), (2, "b", 40), (3, "c", 3)], &rules);
        assert_eq!(pools[&1], [1].into());
        assert_eq!(pools[&5], [2].into());
    }
}
