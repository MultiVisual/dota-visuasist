//! What a line-up as a whole has and lacks.
use serde::Serialize;

use super::rules::HeroInfo;

/// Capabilities every draft wants.
const BASE_NEEDS: [(&str, f64); 6] = [
    ("stun", 1.5),
    ("frontline", 1.2),
    ("initiation", 1.0),
    ("save", 0.8),
    ("bkb_pierce", 0.8),
    ("push", 0.8),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Need {
    pub tag: &'static str,
    pub weight: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    /// Tag and number of heroes that bring it.
    pub has: Vec<(&'static str, usize)>,
    pub missing: Vec<&'static str>,
    pub physical: usize,
    pub magical: usize,
    pub late: usize,
    pub tempo: usize,
}

fn count(team: &[&HeroInfo], tag: &str) -> usize {
    team.iter().filter(|h| h.has(tag)).count()
}

fn dealers(team: &[&HeroInfo], damage: &str) -> usize {
    team.iter()
        .filter(|h| h.damage == damage || h.damage == "mixed")
        .count()
}

/// Gaps in `team`, including answers the enemy line-up calls for.
pub fn needs(team: &[&HeroInfo], enemies: &[&HeroInfo]) -> Vec<Need> {
    if team.is_empty() && enemies.is_empty() {
        return Vec::new();
    }
    let mut wanted: Vec<(&'static str, f64)> = Vec::new();
    if !team.is_empty() {
        wanted.extend(BASE_NEEDS);
    }
    if count(enemies, "invis") > 0 {
        wanted.push(("reveal", 1.0));
    }
    if count(enemies, "illusions") + count(enemies, "summons") > 0 {
        wanted.push(("aoe", 1.5));
    }
    if count(enemies, "heal") >= 2 {
        wanted.push(("anti_heal", 1.2));
    }
    wanted
        .into_iter()
        .filter(|(tag, _)| count(team, tag) == 0)
        .map(|(tag, weight)| Need { tag, weight })
        .collect()
}

/// Damage type the team lacks, once it has enough heroes to judge.
pub fn missing_damage(team: &[&HeroInfo]) -> Option<&'static str> {
    if team.len() < 2 {
        return None;
    }
    ["physical", "magical"]
        .into_iter()
        .find(|d| dealers(team, d) == 0)
}

/// Best one-hero-per-position fit: `(total share, positions used as a bit set)`.
fn assign(team: &[&HeroInfo], used: u8) -> (f64, u8) {
    let Some((hero, rest)) = team.split_first() else {
        return (0.0, used);
    };
    (1..=5u8)
        .filter(|p| used & (1 << p) == 0)
        .map(|p| {
            let (score, all) = assign(rest, used | (1 << p));
            (score + hero.positions.get(&p).copied().unwrap_or(0.0), all)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((0.0, used))
}

/// Positions still free after the picked heroes take the roles they fit best.
pub fn open_positions(team: &[&HeroInfo]) -> Vec<u8> {
    let (_, used) = assign(&team[..team.len().min(5)], 0);
    (1..=5u8).filter(|p| used & (1 << p) == 0).collect()
}

pub fn report(team: &[&HeroInfo], enemies: &[&HeroInfo]) -> Report {
    const SHOWN: [&str; 8] = [
        "stun",
        "bkb_pierce",
        "frontline",
        "initiation",
        "save",
        "aoe",
        "push",
        "heal",
    ];
    let mut missing: Vec<&'static str> = needs(team, enemies).iter().map(|n| n.tag).collect();
    missing.extend(missing_damage(team));
    Report {
        has: SHOWN.iter().map(|&t| (t, count(team, t))).collect(),
        missing,
        physical: dealers(team, "physical"),
        magical: dealers(team, "magical"),
        late: count(team, "late"),
        tempo: count(team, "tempo"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hero(tags: &[&str], damage: &str) -> HeroInfo {
        HeroInfo {
            tags: tags.iter().map(|t| t.to_string()).collect(),
            damage: damage.into(),
            ..Default::default()
        }
    }

    #[test]
    fn picked_heroes_close_their_roles() {
        let at = |positions: &[(u8, f64)]| HeroInfo {
            positions: positions.iter().copied().collect(),
            ..Default::default()
        };
        let carry = at(&[(1, 1.0)]);
        let flex = at(&[(1, 0.6), (2, 0.4)]);
        assert_eq!(open_positions(&[&flex, &carry]), [3, 4, 5]);
        assert_eq!(open_positions(&[]), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn reports_gaps_and_enemy_answers() {
        let a = hero(&["stun", "frontline"], "physical");
        let b = hero(&["push"], "physical");
        let sneaky = hero(&["invis", "illusions"], "physical");
        let tags: Vec<_> = needs(&[&a, &b], &[&sneaky]).iter().map(|n| n.tag).collect();
        assert!(!tags.contains(&"stun") && !tags.contains(&"push"));
        assert!(tags.contains(&"reveal") && tags.contains(&"aoe") && tags.contains(&"save"));
        assert_eq!(missing_damage(&[&a, &b]), Some("magical"));
        assert!(needs(&[], &[]).is_empty());
    }
}
