//! Editable draft knowledge: hero tags, positions and tag-to-tag relations.
//! The built-in set can be extended by a user file; see `UserRules`.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::items::ItemRule;

pub type Tag = String;

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct HeroInfo {
    #[serde(default)]
    pub tags: BTreeSet<Tag>,
    /// "physical", "magical" or "mixed".
    #[serde(default)]
    pub damage: String,
    /// Position (1..=5) to the share of this hero's games played there.
    #[serde(default)]
    pub positions: BTreeMap<u8, f64>,
}

impl HeroInfo {
    pub fn has(&self, tag: &str) -> bool {
        self.tags.contains(tag)
    }
}

/// A hero with `pick` answers an enemy with `enemy`.
#[derive(Debug, Clone, Deserialize)]
pub struct Counter {
    pub enemy: Tag,
    pub pick: Tag,
    pub weight: f64,
}

/// A hero with `pick` works well beside an ally with `ally`.
#[derive(Debug, Clone, Deserialize)]
pub struct Synergy {
    pub ally: Tag,
    pub pick: Tag,
    pub weight: f64,
}

/// A hand-written relation between two concrete heroes, by slug.
#[derive(Debug, Clone, Deserialize)]
pub struct Pair {
    pub hero: String,
    #[serde(default)]
    pub vs: Option<String>,
    #[serde(default)]
    pub with: Option<String>,
    pub weight: f64,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Rules {
    #[serde(default)]
    pub heroes: BTreeMap<String, HeroInfo>,
    #[serde(default)]
    pub counters: Vec<Counter>,
    #[serde(default)]
    pub synergies: Vec<Synergy>,
    #[serde(default)]
    pub pairs: Vec<Pair>,
    #[serde(default)]
    pub items: Vec<ItemRule>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroPatch {
    #[serde(default)]
    pub add_tags: Vec<Tag>,
    #[serde(default)]
    pub remove_tags: Vec<Tag>,
    #[serde(default)]
    pub damage: Option<String>,
    /// Replaces the built-in positions when present.
    #[serde(default)]
    pub positions: Option<BTreeMap<u8, f64>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserRules {
    #[serde(default)]
    pub heroes: BTreeMap<String, HeroPatch>,
    #[serde(default)]
    pub counters: Vec<Counter>,
    #[serde(default)]
    pub synergies: Vec<Synergy>,
    #[serde(default)]
    pub pairs: Vec<Pair>,
    /// Replaces the built-in rule of the same item key.
    #[serde(default)]
    pub items: Vec<ItemRule>,
}

const HEROES: &str = include_str!("../../data/heroes.json");
const RELATIONS: &str = include_str!("../../data/relations.json");
const ITEMS: &str = include_str!("../../data/items.json");

impl Rules {
    pub fn built_in() -> Result<Self, serde_json::Error> {
        let mut rules: Rules = serde_json::from_str(RELATIONS)?;
        rules.heroes = serde_json::from_str(HEROES)?;
        rules.items = serde_json::from_str(ITEMS)?;
        Ok(rules)
    }

    /// A user relation with the same tags replaces the built-in weight (0 disables it).
    pub fn apply(&mut self, user: UserRules) {
        for (slug, patch) in user.heroes {
            let info = self.heroes.entry(slug).or_default();
            info.tags.extend(patch.add_tags);
            for tag in &patch.remove_tags {
                info.tags.remove(tag);
            }
            if let Some(damage) = patch.damage {
                info.damage = damage;
            }
            if let Some(positions) = patch.positions {
                info.positions = positions;
            }
        }
        for c in user.counters {
            self.counters
                .retain(|x| (&x.enemy, &x.pick) != (&c.enemy, &c.pick));
            self.counters.push(c);
        }
        for s in user.synergies {
            self.synergies
                .retain(|x| (&x.ally, &x.pick) != (&s.ally, &s.pick));
            self.synergies.push(s);
        }
        self.pairs.extend(user.pairs);
        for item in user.items {
            self.items.retain(|x| x.item != item.item);
            self.items.push(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_data_is_complete_and_consistent() {
        let rules = Rules::built_in().expect("parse");
        assert!(rules.heroes.len() >= 128);
        let known: BTreeSet<&Tag> = rules.heroes.values().flat_map(|h| &h.tags).collect();
        for (slug, hero) in &rules.heroes {
            assert!(!hero.tags.is_empty(), "{slug} has no tags");
            assert!(!hero.positions.is_empty(), "{slug} has no position");
        }
        for c in &rules.counters {
            assert!(known.contains(&c.enemy) && known.contains(&c.pick), "{c:?}");
        }
        for s in &rules.synergies {
            assert!(known.contains(&s.ally) && known.contains(&s.pick), "{s:?}");
        }
    }

    #[test]
    fn user_rules_override_built_in() {
        let mut rules = Rules::built_in().expect("parse");
        let user: UserRules = serde_json::from_str(
            r#"{"heroes":{"axe":{"add_tags":["save"],"remove_tags":["initiation"],"positions":{"1":1.0}}},
                "counters":[{"enemy":"invis","pick":"reveal","weight":9}]}"#,
        )
        .expect("user");
        rules.apply(user);
        let axe = &rules.heroes["axe"];
        assert!(axe.has("save") && !axe.has("initiation"));
        assert_eq!(axe.positions.len(), 1);
        let reveal: Vec<_> = rules
            .counters
            .iter()
            .filter(|c| c.enemy == "invis" && c.pick == "reveal")
            .collect();
        assert_eq!((reveal.len(), reveal[0].weight), (1, 9.0));
    }
}
