//! Adapts a hero's usual build to the enemies that can punish this hero.
use std::collections::BTreeMap;

use serde::Serialize;

use super::items::{Buyer, ItemRule};
use super::rules::HeroInfo;

/// Enemy heroes not yet picked matter less than the ones already in the game.
const OPEN_DISCOUNT: f64 = 0.6;
const PER_STAGE: usize = 2;
const PER_SAVE: usize = 3;
/// Items that keep an ally alive.
const SAVES: [&str; 7] = [
    "glimmer_cape",
    "force_staff",
    "lotus_orb",
    "solar_crest",
    "pipe",
    "wind_waker",
    "guardian_greaves",
];

/// An enemy that is, or may become, a problem.
#[derive(Clone, Copy)]
pub struct Foe<'a> {
    pub id: u32,
    pub info: &'a HeroInfo,
    pub danger: f64,
    pub picked: bool,
}

impl Foe<'_> {
    fn weight(&self) -> f64 {
        if self.picked {
            self.danger.max(1.0)
        } else {
            self.danger * OPEN_DISCOUNT
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Advised {
    pub item: String,
    pub name: String,
    pub cost: u32,
    pub why: BTreeMap<String, String>,
}

fn advised(rule: &ItemRule) -> Advised {
    Advised {
        item: rule.item.clone(),
        name: rule.name.clone(),
        cost: rule.cost,
        why: rule.why.clone(),
    }
}

/// An item of the usual build, most bought first.
pub struct Usual {
    pub item: String,
    pub name: String,
    pub cost: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Named {
    pub item: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Swap {
    pub stage: String,
    pub take: Advised,
    /// The usual item to give up; `None` when the advised one is already a usual buy.
    pub instead: Option<Named>,
    /// Ids of the enemies this answers.
    pub against: Vec<u32>,
}

/// Boots are never traded for another item.
fn is_boots(item: &str) -> bool {
    item.contains("boots") || matches!(item, "power_treads" | "guardian_greaves")
}

fn answers(rule: &ItemRule, foe: &Foe) -> bool {
    rule.vs.iter().any(|tag| foe.info.has(tag))
}

/// Rules useful to this buyer, strongest answer to these foes first.
fn ranked<'r>(
    rules: impl Iterator<Item = &'r ItemRule>,
    foes: &[Foe],
    buyer: Buyer,
) -> Vec<(f64, &'r ItemRule)> {
    let mut out: Vec<(f64, &ItemRule)> = rules
        .filter(|r| r.fits(buyer))
        .map(|rule| {
            let score: f64 = foes
                .iter()
                .filter(|f| answers(rule, f))
                .map(Foe::weight)
                .sum();
            (score * rule.weight, rule)
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.item.cmp(&b.1.item)));
    out
}

/// For every stage of the game: what to buy because of the threats, and instead of what.
pub fn swaps(
    rules: &[ItemRule],
    buyer: Buyer,
    foes: &[Foe],
    usual: &[(&str, Vec<Usual>)],
) -> Vec<Swap> {
    let mut out: Vec<Swap> = Vec::new();
    for (stage, items) in usual {
        let best = ranked(rules.iter().filter(|r| r.stage == *stage), foes, buyer);
        let best: Vec<_> = best.into_iter().take(PER_STAGE).collect();
        let mut given_up: Vec<&str> = Vec::new();
        for (_, rule) in &best {
            let usual_buy = items.iter().take(3).any(|u| u.item == rule.item);
            // The least bought item of a comparable price makes room.
            let instead = (!usual_buy)
                .then(|| {
                    items.iter().rev().find(|u| {
                        let (cost, wanted) = (f64::from(u.cost), f64::from(rule.cost));
                        !is_boots(&u.item)
                            && cost >= wanted * 0.5
                            && cost <= wanted * 1.7
                            && !given_up.contains(&u.item.as_str())
                            && !best.iter().any(|(_, r)| r.item == u.item)
                    })
                })
                .flatten();
            if let Some(u) = instead {
                given_up.push(&u.item);
            }
            out.push(Swap {
                stage: stage.to_string(),
                take: advised(rule),
                instead: instead.map(|u| Named {
                    item: u.item.clone(),
                    name: u.name.clone(),
                }),
                against: foes
                    .iter()
                    .filter(|f| answers(rule, f))
                    .map(|f| f.id)
                    .collect(),
            });
        }
    }
    out
}

#[derive(Debug, Clone, Serialize)]
pub struct Save {
    pub enemy: u32,
    pub picked: bool,
    pub items: Vec<Advised>,
}

/// What a support can buy to save allies from each enemy.
pub fn saves(rules: &[ItemRule], buyer: Buyer, foes: &[Foe]) -> Vec<Save> {
    foes.iter()
        .filter_map(|foe| {
            let pool = rules.iter().filter(|r| SAVES.contains(&r.item.as_str()));
            let items: Vec<Advised> = ranked(pool, std::slice::from_ref(foe), buyer)
                .into_iter()
                .take(PER_SAVE)
                .map(|(_, rule)| advised(rule))
                .collect();
            (!items.is_empty()).then_some(Save {
                enemy: foe.id,
                picked: foe.picked,
                items,
            })
        })
        .collect()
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

    fn usual(item: &str, cost: u32) -> Usual {
        Usual {
            item: item.into(),
            name: item.into(),
            cost,
        }
    }

    #[test]
    fn replaces_a_usual_item_to_answer_a_threat() {
        let rules = Rules::built_in().expect("rules").items;
        let caster = info(&["stun", "aoe", "initiation"]);
        let foes = [Foe {
            id: 7,
            info: &caster,
            danger: 3.0,
            picked: false,
        }];
        let buyer = Buyer {
            position: Some(2),
            hero: None,
        };
        let mid = vec![
            usual("orchid", 3275),
            usual("yasha", 2050),
            usual("maelstrom", 2950),
            usual("travel_boots", 2500),
        ];
        let got = swaps(&rules, buyer, &foes, &[("mid", mid)]);
        assert_eq!(got[0].take.item, "black_king_bar");
        assert_eq!(
            got[0].instead.as_ref().map(|i| i.item.as_str()),
            Some("maelstrom")
        );
        assert_eq!(got[0].against, [7]);
    }

    #[test]
    fn saves_are_listed_per_enemy() {
        let rules = Rules::built_in().expect("rules").items;
        let jumper = info(&["initiation", "burst"]);
        let fighter = info(&["attack_carry"]);
        let foe = |id, info| Foe {
            id,
            info,
            danger: 0.0,
            picked: true,
        };
        let buyer = Buyer {
            position: Some(5),
            hero: None,
        };
        let got = saves(&rules, buyer, &[foe(1, &jumper), foe(2, &fighter)]);
        assert!(got[0].items.iter().any(|i| i.item == "force_staff"));
        assert_eq!(got[1].items[0].item, "solar_crest");
    }
}
