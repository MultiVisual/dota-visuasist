//! Turns a draft into ranked recommendations. All scores are in "win rate points".
use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use super::draft::{Draft, Mode, Phase, SLOTS};
use super::hero::{hero_rows, Bracket, Hero, HeroRow};
use super::rules::{HeroInfo, Rules};
use super::team;

/// Games of one hero against an enemy: `(games, enemy wins)`.
pub type Matchups = HashMap<u32, (u64, u64)>;

/// Pseudo-games that pull small matchup samples towards the expected value.
const SMOOTHING: f64 = 100.0;
/// Most that one matchup sample may move the score.
const STAT_CAP: f64 = 5.0;
const COMFORT: f64 = 3.0;
/// Share of games at a position below which a hero is not suggested for it.
const MIN_SHARE: f64 = 0.10;
const ENEMY_CAP: f64 = 4.0;
const ALLY_CAP: f64 = 3.0;
const LIST_LEN: usize = 30;
const GROUP_LEN: usize = 6;
/// Weights of the three most dangerous heroes the enemy can still pick.
const THREAT_WEIGHTS: [f64; 3] = [0.5, 0.3, 0.2];
/// Threat penalty per point of danger while all five enemy picks are open.
const THREAT_SCALE: f64 = 1.0;
const THREAT_CAP: f64 = 6.0;
/// Possible counter-picks listed for one hero.
const LISTED_THREATS: usize = 4;
/// Danger from which a hero counts as a counter-pick.
pub const REAL_THREAT: f64 = 1.0;
/// Danger from which the hero behind a threat is named.
const NAMED_THREAT: f64 = 1.5;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Reason {
    /// The pick answers `tag` of an enemy with `answer`.
    Counter {
        hero: String,
        tag: String,
        answer: String,
    },
    /// An enemy's `answer` punishes `tag` of the pick.
    Countered {
        hero: String,
        tag: String,
        answer: String,
    },
    Synergy {
        hero: String,
        tag: String,
        answer: String,
    },
    Need {
        tag: String,
    },
    Stat {
        hero: String,
        value: f64,
        games: u64,
    },
    Pair {
        hero: String,
        note: String,
    },
    /// How the two have done in one team, against what their strengths predict.
    Together {
        hero: String,
        value: f64,
        games: u64,
    },
    /// A hero the enemy can still pick that is dangerous for this one.
    Open {
        hero: String,
    },
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Breakdown {
    pub matchup: f64,
    pub synergy: f64,
    pub meta: f64,
    pub comfort: f64,
    pub role: f64,
    pub need: f64,
    /// Counters that are neither banned nor picked while the enemy still chooses.
    pub threat: f64,
}

impl Breakdown {
    pub fn total(&self) -> f64 {
        self.matchup + self.synergy + self.meta + self.comfort + self.role + self.need + self.threat
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct Threat {
    pub id: u32,
    pub danger: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pick {
    pub id: u32,
    pub score: f64,
    pub parts: Breakdown,
    pub in_pool: bool,
    pub in_meta: bool,
    /// Has a strong mechanical answer to this draft.
    #[serde(skip)]
    pub situational: bool,
    pub win_rate: Option<f64>,
    pub reasons: Vec<Reason>,
    /// Who the enemy can still pick against this hero, most dangerous first.
    pub threats: Vec<Threat>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupportGroups {
    pub pool_meta: Vec<Pick>,
    pub meta: Vec<Pick>,
    pub situational: Vec<Pick>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Advice {
    pub phase: Phase,
    pub picks: Vec<Pick>,
    /// Only for positions 4 and 5 in `Best` mode.
    pub supports: Option<SupportGroups>,
    pub allies: team::Report,
    pub enemies: team::Report,
}

pub struct Context<'a> {
    pub heroes: &'a [Hero],
    pub rules: &'a Rules,
    /// One entry per enemy whose statistics could be loaded.
    pub matchups: &'a HashMap<u32, Matchups>,
    /// Statistics of candidates, as far as loaded: how the others do against them.
    pub own: &'a HashMap<u32, Matchups>,
    /// Hero to ally to `(games, wins of the pair)`.
    pub together: &'a HashMap<u32, Matchups>,
    pub pool: &'a BTreeSet<u32>,
}

fn shrunk(wins: u64, games: u64, prior_games: f64) -> f64 {
    (wins as f64 + prior_games / 2.0) / (games as f64 + prior_games)
}

/// Win chance of a hero with strength `a` against one with strength `b` (log5).
fn expected(a: f64, b: f64) -> f64 {
    a * (1.0 - b) / (a * (1.0 - b) + b * (1.0 - a))
}

/// Points by which `hero` does better against the enemy than their strengths predict.
pub fn advantage(hero: &Hero, enemy: &Matchups) -> Option<(f64, u64)> {
    let &(games, enemy_wins) = enemy.get(&hero.id)?;
    let (all, won) = enemy
        .values()
        .fold((0, 0), |(g, w), &(games, wins)| (g + games, w + wins));
    if games == 0 || all == 0 {
        return None;
    }
    let base = expected(
        shrunk(hero.pro.wins, hero.pro.picks, 50.0),
        shrunk(won, all, 50.0),
    );
    let hero_wins = games.saturating_sub(enemy_wins) as f64;
    let rate = (hero_wins + SMOOTHING * base) / (games as f64 + SMOOTHING);
    Some((((rate - base) * 100.0).clamp(-STAT_CAP, STAT_CAP), games))
}

/// Points by which the two do better in one team than their strengths predict.
fn pairing(together: &HashMap<u32, Matchups>, hero: &Hero, ally: &Hero) -> Option<(f64, u64)> {
    let &(games, wins) = together.get(&hero.id)?.get(&ally.id)?;
    if games == 0 {
        return None;
    }
    let strength = |h: &Hero| shrunk(h.pro.wins, h.pro.picks, 50.0);
    let base = (strength(hero) + strength(ally) - 0.5).clamp(0.05, 0.95);
    let rate = (wins as f64 + SMOOTHING * base) / (games as f64 + SMOOTHING);
    Some((((rate - base) * 100.0).clamp(-STAT_CAP, STAT_CAP), games))
}

struct Member<'a> {
    hero: &'a Hero,
    info: &'a HeroInfo,
}

fn members<'a>(ctx: &Context<'a>, ids: &[u32], empty: &'a HeroInfo) -> Vec<Member<'a>> {
    ids.iter()
        .filter_map(|id| ctx.heroes.iter().find(|h| h.id == *id))
        .map(|hero| Member {
            hero,
            info: ctx.rules.heroes.get(&hero.slug).unwrap_or(empty),
        })
        .collect()
}

fn pair_weight<'r>(rules: &'r Rules, hero: &str, other: &str, versus: bool) -> Vec<(f64, &'r str)> {
    rules
        .pairs
        .iter()
        .filter(|p| {
            let target = if versus { &p.vs } else { &p.with };
            let target = target.as_deref();
            // A synergy works both ways; a counter only as written.
            (p.hero == hero && target == Some(other))
                || (!versus && p.hero == other && target == Some(hero))
        })
        .map(|p| (p.weight, p.note.as_str()))
        .collect()
}

struct Scorer<'a> {
    rules: &'a Rules,
    allies: Vec<Member<'a>>,
    enemies: Vec<Member<'a>>,
    needs: Vec<team::Need>,
    missing_damage: Option<&'static str>,
}

impl Scorer<'_> {
    fn matchup(
        &self,
        ctx: &Context,
        hero: &Hero,
        info: &HeroInfo,
        reasons: &mut Vec<(f64, Reason)>,
    ) -> (f64, f64) {
        let (mut total, mut best_answer) = (0.0, 0.0_f64);
        for enemy in &self.enemies {
            let name = &enemy.hero.name;
            let mut mech = 0.0;
            for rule in &self.rules.counters {
                if enemy.info.has(&rule.enemy) && info.has(&rule.pick) {
                    mech += rule.weight;
                    reasons.push((
                        rule.weight,
                        Reason::Counter {
                            hero: name.clone(),
                            tag: rule.enemy.clone(),
                            answer: rule.pick.clone(),
                        },
                    ));
                }
                if info.has(&rule.enemy) && enemy.info.has(&rule.pick) {
                    mech -= rule.weight / 2.0;
                    reasons.push((
                        rule.weight / 2.0,
                        Reason::Countered {
                            hero: name.clone(),
                            tag: rule.enemy.clone(),
                            answer: rule.pick.clone(),
                        },
                    ));
                }
            }
            for (weight, note) in pair_weight(self.rules, &hero.slug, &enemy.hero.slug, true) {
                mech += weight;
                reasons.push((
                    weight.abs() + 1.0,
                    Reason::Pair {
                        hero: name.clone(),
                        note: note.to_string(),
                    },
                ));
            }
            let mech = mech.clamp(-ENEMY_CAP, ENEMY_CAP);
            best_answer = best_answer.max(mech);
            total += mech;
            if let Some((value, games)) = ctx
                .matchups
                .get(&enemy.hero.id)
                .and_then(|m| advantage(hero, m))
            {
                total += value;
                if value.abs() >= 1.0 {
                    reasons.push((
                        value.abs(),
                        Reason::Stat {
                            hero: name.clone(),
                            value,
                            games,
                        },
                    ));
                }
            }
        }
        (total, best_answer)
    }

    fn synergy(
        &self,
        ctx: &Context,
        hero: &Hero,
        info: &HeroInfo,
        reasons: &mut Vec<(f64, Reason)>,
    ) -> f64 {
        let mut total = 0.0;
        for ally in &self.allies {
            let mut sum = 0.0;
            for rule in &self.rules.synergies {
                if ally.info.has(&rule.ally) && info.has(&rule.pick) {
                    sum += rule.weight;
                    reasons.push((
                        rule.weight,
                        Reason::Synergy {
                            hero: ally.hero.name.clone(),
                            tag: rule.ally.clone(),
                            answer: rule.pick.clone(),
                        },
                    ));
                }
            }
            for (weight, note) in pair_weight(self.rules, &hero.slug, &ally.hero.slug, false) {
                sum += weight;
                reasons.push((
                    weight.abs() + 1.0,
                    Reason::Pair {
                        hero: ally.hero.name.clone(),
                        note: note.to_string(),
                    },
                ));
            }
            total += sum.min(ALLY_CAP);
            if let Some((value, games)) = pairing(ctx.together, hero, ally.hero) {
                total += value;
                if value.abs() >= 1.0 {
                    reasons.push((
                        value.abs(),
                        Reason::Together {
                            hero: ally.hero.name.clone(),
                            value,
                            games,
                        },
                    ));
                }
            }
        }
        // Four allies must not outweigh everything else.
        total / 2.0
    }

    fn need(&self, info: &HeroInfo, reasons: &mut Vec<(f64, Reason)>) -> f64 {
        let mut total = 0.0;
        let mut add = |weight: f64, tag: &str| {
            total += weight;
            reasons.push((weight, Reason::Need { tag: tag.into() }));
        };
        for need in &self.needs {
            if info.has(need.tag) {
                add(need.weight, need.tag);
            }
        }
        if let Some(damage) = self.missing_damage {
            if info.damage == damage || info.damage == "mixed" {
                add(1.5, damage);
            }
        }
        total.min(4.0)
    }

    /// Penalty for the counters still open to the enemy. Bans and picks remove them,
    /// and there is none once the enemy has all five heroes.
    fn threat(
        &self,
        ctx: &Context,
        draft: &Draft,
        hero: &Hero,
        info: &HeroInfo,
        reasons: &mut Vec<(f64, Reason)>,
    ) -> (f64, Vec<Threat>) {
        let open = SLOTS.saturating_sub(draft.enemies.len()) as f64 / SLOTS as f64;
        if open == 0.0 {
            return (0.0, Vec::new());
        }
        let dangers = open_threats(ctx, draft, hero, info);
        if let Some(worst) = dangers.first().filter(|t| t.danger >= NAMED_THREAT) {
            if let Some(other) = ctx.heroes.iter().find(|h| h.id == worst.id) {
                let reason = Reason::Open {
                    hero: other.name.clone(),
                };
                // High enough to be among the first reasons shown.
                reasons.push((worst.danger + 2.0, reason));
            }
        }
        let weighted: f64 = dangers
            .iter()
            .zip(THREAT_WEIGHTS)
            .map(|(t, weight)| t.danger * weight)
            .sum();
        let penalty = (weighted * open * THREAT_SCALE).min(THREAT_CAP);
        let listed = dangers
            .into_iter()
            .take_while(|t| t.danger >= REAL_THREAT)
            .take(LISTED_THREATS)
            .collect();
        (-penalty, listed)
    }
}

/// How much `other` punishes `hero`, by the rules and by the hero's own statistics.
pub fn danger(ctx: &Context, hero: &Hero, info: &HeroInfo, other: &Hero) -> f64 {
    let empty = HeroInfo::default();
    let theirs = ctx.rules.heroes.get(&other.slug).unwrap_or(&empty);
    let mut mech: f64 = ctx
        .rules
        .counters
        .iter()
        .filter(|r| info.has(&r.enemy) && theirs.has(&r.pick))
        .map(|r| r.weight / 2.0)
        .sum();
    mech += pair_weight(ctx.rules, &other.slug, &hero.slug, true)
        .iter()
        .map(|(weight, _)| weight)
        .sum::<f64>();
    let stat = ctx
        .own
        .get(&hero.id)
        .and_then(|m| advantage(other, m))
        .map_or(0.0, |(value, _)| value);
    mech.clamp(0.0, ENEMY_CAP) + stat.max(0.0)
}

/// Heroes neither picked nor banned that punish `hero`, most dangerous first.
pub fn open_threats(ctx: &Context, draft: &Draft, hero: &Hero, info: &HeroInfo) -> Vec<Threat> {
    let mut out: Vec<Threat> = ctx
        .heroes
        .iter()
        .filter(|h| h.id != hero.id && !draft.taken(h.id))
        .map(|h| Threat {
            id: h.id,
            danger: danger(ctx, hero, info, h),
        })
        .filter(|t| t.danger > 0.0)
        .collect();
    out.sort_by(|a, b| b.danger.total_cmp(&a.danger).then(a.id.cmp(&b.id)));
    out
}

/// Popularity-damped win rate, falling back to all ranks when a rank has no data.
fn meta(row: &HeroRow, fallback: &HeroRow) -> (f64, Option<f64>) {
    let row = if row.picks == 0 { fallback } else { row };
    let Some(win_rate) = row.win_rate else {
        return (0.0, None);
    };
    let wins = (win_rate / 100.0 * row.picks as f64).round() as u64;
    let strength = shrunk(wins, row.picks, 200.0) * 100.0 - 50.0;
    let popularity = (row.pick_rate.unwrap_or(0.0) / 10.0).min(2.0) - 0.5;
    (strength + popularity, Some(win_rate))
}

pub fn advise(ctx: &Context, draft: &Draft) -> Advice {
    let empty = HeroInfo::default();
    let allies = members(ctx, &draft.allies, &empty);
    let enemies = members(ctx, &draft.enemies, &empty);
    let ally_info: Vec<&HeroInfo> = allies.iter().map(|m| m.info).collect();
    let enemy_info: Vec<&HeroInfo> = enemies.iter().map(|m| m.info).collect();
    let ally_report = team::report(&ally_info, &enemy_info);
    let enemy_report = team::report(&enemy_info, &ally_info);
    let scorer = Scorer {
        rules: ctx.rules,
        needs: team::needs(&ally_info, &enemy_info),
        missing_damage: team::missing_damage(&ally_info),
        allies,
        enemies,
    };

    let phase = draft.phase();
    let rows = hero_rows(ctx.heroes, draft.bracket);
    let all_ranks = hero_rows(ctx.heroes, Bracket::All);
    let support = matches!(draft.position, 4 | 5);

    let mut picks: Vec<Pick> = Vec::new();
    for ((hero, row), fallback) in ctx.heroes.iter().zip(&rows).zip(&all_ranks) {
        if draft.taken(hero.id) {
            continue;
        }
        let in_pool = ctx.pool.contains(&hero.id);
        let info = ctx.rules.heroes.get(&hero.slug).unwrap_or(&empty);
        let share = info.positions.get(&draft.position).copied().unwrap_or(0.0);
        // The user's own heroes stay visible even off-role.
        if (draft.mode == Mode::Pool && !in_pool) || (share < MIN_SHARE && !in_pool) {
            continue;
        }
        let mut reasons = Vec::new();
        let (matchup, best_answer) = scorer.matchup(ctx, hero, info, &mut reasons);
        let (meta, win_rate) = meta(row, fallback);
        let (threat, threats) = scorer.threat(ctx, draft, hero, info, &mut reasons);
        let parts = Breakdown {
            matchup,
            synergy: scorer.synergy(ctx, hero, info, &mut reasons),
            meta,
            comfort: if in_pool { COMFORT } else { 0.0 },
            role: -(1.0 - share / 0.4).max(0.0) * 3.0,
            need: scorer.need(info, &mut reasons),
            threat,
        };
        // A support can also be worth it for saving a core from the enemy's burst.
        let saves_core = info.has("save")
            && scorer.allies.iter().any(|a| a.info.has("late"))
            && scorer
                .enemies
                .iter()
                .any(|e| e.info.has("burst") || e.info.has("initiation"));
        reasons.sort_by(|a, b| b.0.total_cmp(&a.0));
        picks.push(Pick {
            id: hero.id,
            score: parts.total(),
            parts,
            in_pool,
            in_meta: meta > 0.0,
            situational: best_answer >= 3.0 || saves_core,
            win_rate,
            reasons: reasons.into_iter().take(6).map(|(_, r)| r).collect(),
            threats,
        });
    }
    picks.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.id.cmp(&b.id)));

    let supports = (support && draft.mode == Mode::Best).then(|| {
        let group = |keep: &dyn Fn(&Pick) -> bool| {
            picks
                .iter()
                .filter(|p| keep(p))
                .take(GROUP_LEN)
                .cloned()
                .collect()
        };
        SupportGroups {
            pool_meta: group(&|p| p.in_pool && (p.in_meta || p.situational)),
            meta: group(&|p| !p.in_pool && p.in_meta),
            situational: group(&|p| !p.in_pool && !p.in_meta && p.situational),
        }
    });
    picks.truncate(LIST_LEN);

    Advice {
        phase,
        picks,
        supports,
        allies: ally_report,
        enemies: enemy_report,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::hero::{BracketStat, BRACKET_COUNT};

    fn hero(id: u32, slug: &str, win_percent: u64) -> Hero {
        Hero {
            id,
            slug: slug.into(),
            name: slug.to_uppercase(),
            primary_attr: "str".into(),
            roles: vec![],
            melee: false,
            pick_trend: vec![],
            win_trend: vec![],
            pro: BracketStat {
                picks: 100,
                wins: 50,
            },
            brackets: [BracketStat {
                picks: 1000,
                wins: win_percent * 10,
            }; BRACKET_COUNT],
        }
    }

    fn rules() -> Rules {
        let mut rules: Rules = serde_json::from_str(
            r#"{"counters":[{"enemy":"illusions","pick":"aoe","weight":3}],
                "synergies":[{"ally":"late","pick":"save","weight":2}]}"#,
        )
        .expect("rules");
        for (slug, tags) in [
            ("splitter", vec!["illusions", "burst"]),
            ("cleaver", vec!["aoe"]),
            ("plain", vec!["stun"]),
            ("guardian", vec!["save"]),
            ("carry", vec!["late"]),
        ] {
            let info = HeroInfo {
                tags: tags.into_iter().map(String::from).collect(),
                damage: "mixed".into(),
                positions: [(5, 1.0)].into(),
            };
            rules.heroes.insert(slug.into(), info);
        }
        rules
    }

    fn roster() -> Vec<Hero> {
        vec![
            hero(1, "splitter", 50),
            hero(2, "cleaver", 48),
            hero(3, "plain", 51),
            hero(4, "guardian", 47),
            hero(5, "carry", 50),
        ]
    }

    fn draft(mode: Mode, allies: &[u32], enemies: &[u32]) -> Draft {
        Draft {
            position: 5,
            bracket: Bracket::All,
            mode,
            allies: allies.to_vec(),
            enemies: enemies.to_vec(),
            bans: vec![],
        }
    }

    fn run(draft: &Draft, pool: &[u32], matchups: HashMap<u32, Matchups>) -> Advice {
        let (heroes, rules) = (roster(), rules());
        let pool = pool.iter().copied().collect();
        advise(
            &Context {
                heroes: &heroes,
                rules: &rules,
                matchups: &matchups,
                own: &HashMap::new(),
                together: &HashMap::new(),
                pool: &pool,
            },
            draft,
        )
    }

    fn ids(picks: &[Pick]) -> Vec<u32> {
        picks.iter().map(|p| p.id).collect()
    }

    #[test]
    fn advantage_is_smoothed_by_sample_size() {
        let h = hero(2, "cleaver", 50);
        let sample = |games: u64| -> Matchups {
            // The hero wins every game; a mirror entry keeps the enemy at 50% overall.
            [(2, (games, 0)), (9, (games, games))].into()
        };
        let small = advantage(&h, &sample(2)).expect("small").0;
        let large = advantage(&h, &sample(400)).expect("large").0;
        assert!(small > 0.0 && small < 5.0, "{small}");
        assert_eq!(large, STAT_CAP);
        assert_eq!(advantage(&hero(7, "none", 50), &sample(2)), None);
    }

    #[test]
    fn mechanical_counter_beats_higher_win_rate() {
        let got = run(&draft(Mode::Best, &[], &[1, 5]), &[], HashMap::new());
        assert_eq!(got.picks[0].id, 2);
        assert!(matches!(got.picks[0].reasons[0], Reason::Counter { .. }));
        assert_eq!(got.phase, Phase::Reactive);
    }

    #[test]
    fn matchup_statistics_move_the_score() {
        let stats: Matchups = [(3, (500, 400)), (4, (500, 100))].into();
        let got = run(&draft(Mode::Best, &[], &[1]), &[], [(1, stats)].into());
        let part = |id| {
            got.picks
                .iter()
                .find(|p| p.id == id)
                .expect("pick")
                .parts
                .matchup
        };
        assert!(part(4) >= STAT_CAP && part(3) <= -STAT_CAP);
    }

    #[test]
    fn taken_heroes_are_excluded_and_pool_mode_filters() {
        let mut d = draft(Mode::Pool, &[5], &[1]);
        d.bans = vec![4];
        let got = run(&d, &[1, 3, 4, 5], HashMap::new());
        assert_eq!(ids(&got.picks), [3]);
        assert!(got.picks[0].parts.comfort > 0.0);
        assert!(got.supports.is_none());
    }

    #[test]
    fn off_role_heroes_need_to_be_in_pool() {
        let mut d = draft(Mode::Best, &[], &[]);
        d.position = 1;
        assert!(run(&d, &[], HashMap::new()).picks.is_empty());
        let got = run(&d, &[3], HashMap::new());
        assert_eq!(ids(&got.picks), [3]);
        assert!(got.picks[0].parts.role < 0.0);
    }

    #[test]
    fn supports_split_into_pool_meta_and_situational() {
        let got = run(&draft(Mode::Best, &[5], &[1]), &[3], HashMap::new());
        let groups = got.supports.expect("groups");
        assert_eq!(ids(&groups.pool_meta), [3]);
        assert!(groups.meta.iter().all(|p| p.in_meta && !p.in_pool));
        // Off-meta: the save hero protects the late-game carry, the AoE hero counters illusions.
        let mut situational = ids(&groups.situational);
        situational.sort_unstable();
        assert_eq!(situational, [2, 4]);
    }

    #[test]
    fn open_counters_are_penalized_until_banned_or_too_late() {
        let threat = |d: &Draft| {
            let got = run(d, &[1], HashMap::new());
            let pick = got.picks.iter().find(|p| p.id == 1).expect("pick").clone();
            (pick.parts.threat, pick.reasons)
        };
        let (open, reasons) = threat(&draft(Mode::Best, &[], &[]));
        assert!(open < 0.0);
        assert!(reasons.contains(&Reason::Open {
            hero: "CLEAVER".into()
        }));
        // The only counter is banned.
        let mut banned = draft(Mode::Best, &[], &[]);
        banned.bans = vec![2];
        assert_eq!(threat(&banned).0, 0.0);
        // Fewer picks left, smaller risk; none left, no risk.
        assert!(threat(&draft(Mode::Best, &[], &[3, 4, 5])).0 > open);
        assert_eq!(threat(&draft(Mode::Best, &[], &[3, 4, 5, 6, 7])).0, 0.0);
    }
}
