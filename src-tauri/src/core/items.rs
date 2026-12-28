//! Items that answer the enemy line-up.
use serde::{Deserialize, Serialize};

use super::rules::HeroInfo;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRule {
    /// Internal item key, e.g. `spirit_vessel`.
    pub item: String,
    pub name: String,
    #[serde(default)]
    pub cost: u32,
    /// Enemy tags this item answers.
    pub vs: Vec<String>,
    /// "core", "support" or "any".
    pub role: String,
    /// "early", "mid" or "late".
    pub stage: String,
    #[serde(default = "one")]
    pub weight: f64,
    /// Only useful to a hero that fights with attacks.
    #[serde(default)]
    pub attack_only: bool,
    #[serde(default)]
    pub melee_only: bool,
    /// Language code to explanation.
    #[serde(default)]
    pub why: std::collections::BTreeMap<String, String>,
}

fn one() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Against {
    pub hero: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Counter {
    #[serde(flatten)]
    pub rule: ItemRule,
    pub score: f64,
    pub against: Vec<Against>,
}

impl PartialEq for ItemRule {
    fn eq(&self, other: &Self) -> bool {
        self.item == other.item
    }
}

/// Who is buying.
#[derive(Debug, Clone, Copy, Default)]
pub struct Buyer<'a> {
    /// `None` shows items of every role.
    pub position: Option<u8>,
    pub hero: Option<(&'a HeroInfo, bool)>,
}

impl ItemRule {
    /// Whether this buyer has a use for the item.
    pub fn fits(&self, buyer: Buyer) -> bool {
        fits(self, buyer)
    }
}

fn fits(rule: &ItemRule, buyer: Buyer) -> bool {
    let support = buyer.position.is_some_and(|p| p >= 4);
    let role_ok = match (rule.role.as_str(), buyer.position) {
        ("any", _) | (_, None) => true,
        ("support", _) => support,
        ("core", _) => !support,
        _ => true,
    };
    let hero_ok = match buyer.hero {
        Some((info, melee)) => {
            (!rule.attack_only || info.has("attack_carry")) && (!rule.melee_only || melee)
        }
        None => !rule.attack_only || !support,
    };
    role_ok && hero_ok
}

/// Items ranked by how much of the enemy line-up they answer.
pub fn counters(rules: &[ItemRule], enemies: &[(&str, &HeroInfo)], buyer: Buyer) -> Vec<Counter> {
    let mut out: Vec<Counter> = rules
        .iter()
        .filter(|r| fits(r, buyer))
        .filter_map(|rule| {
            let against: Vec<Against> = enemies
                .iter()
                .filter_map(|(name, info)| {
                    let tags: Vec<String> =
                        rule.vs.iter().filter(|t| info.has(t)).cloned().collect();
                    (!tags.is_empty()).then(|| Against {
                        hero: name.to_string(),
                        tags,
                    })
                })
                .collect();
            (!against.is_empty()).then(|| {
                let hits: usize = against.iter().map(|a| a.tags.len()).sum();
                Counter {
                    rule: rule.clone(),
                    // A second trait of the same hero counts for less than a second hero.
                    score: rule.weight
                        * (against.len() as f64 + 0.25 * (hits - against.len()) as f64),
                    against,
                }
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.rule.item.cmp(&b.rule.item))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::rules::Rules;

    fn info(tags: &[&str]) -> HeroInfo {
        HeroInfo {
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..Default::default()
        }
    }

    fn keys(list: &[Counter]) -> Vec<&str> {
        list.iter().map(|c| c.rule.item.as_str()).collect()
    }

    #[test]
    fn matches_enemy_traits_and_buyer_role() {
        let rules = Rules::built_in().expect("rules").items;
        let healer = info(&["heal"]);
        let sneak = info(&["invis", "evasion"]);
        let enemies = [("Healer", &healer), ("Sneak", &sneak)];
        let support = counters(
            &rules,
            &enemies,
            Buyer {
                position: Some(5),
                hero: None,
            },
        );
        assert!(keys(&support).contains(&"spirit_vessel") && keys(&support).contains(&"dust"));
        assert!(!keys(&support).contains(&"monkey_king_bar"));
        let carry = info(&["attack_carry"]);
        let core = counters(
            &rules,
            &enemies,
            Buyer {
                position: Some(1),
                hero: Some((&carry, false)),
            },
        );
        assert!(keys(&core).contains(&"monkey_king_bar"));
        // Battle Fury is melee only; this buyer is ranged.
        assert!(!keys(&core).contains(&"bfury") && !keys(&core).contains(&"dust"));
    }

    #[test]
    fn no_enemies_no_items() {
        let rules = Rules::built_in().expect("rules").items;
        assert!(counters(&rules, &[], Buyer::default()).is_empty());
    }

    #[test]
    fn built_in_items_are_explained_in_every_language() {
        for rule in Rules::built_in().expect("rules").items {
            for lang in ["ru", "uk", "en"] {
                assert!(
                    rule.why.get(lang).is_some_and(|s| !s.is_empty()),
                    "{}",
                    rule.item
                );
            }
        }
    }
}
