use serde::{Deserialize, Serialize};

pub const BRACKET_COUNT: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BracketStat {
    pub picks: u64,
    pub wins: u64,
}

#[derive(Debug, Clone)]
pub struct Hero {
    pub id: u32,
    pub slug: String,
    pub name: String,
    pub primary_attr: String,
    pub roles: Vec<String>,
    pub melee: bool,
    /// Recent public games per time bucket, oldest first.
    pub pick_trend: Vec<u64>,
    pub win_trend: Vec<u64>,
    /// Professional matches; the baseline for matchup samples.
    pub pro: BracketStat,
    /// Herald (index 0) to Immortal (index 7).
    pub brackets: [BracketStat; BRACKET_COUNT],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bracket {
    All,
    Herald,
    Guardian,
    Crusader,
    Archon,
    Legend,
    Ancient,
    Divine,
    Immortal,
    /// Divine and Immortal together.
    High,
}

impl Bracket {
    fn indices(self) -> std::ops::Range<usize> {
        match self {
            Self::All => 0..BRACKET_COUNT,
            Self::Herald => 0..1,
            Self::Guardian => 1..2,
            Self::Crusader => 2..3,
            Self::Archon => 3..4,
            Self::Legend => 4..5,
            Self::Ancient => 5..6,
            Self::Divine => 6..7,
            Self::Immortal => 7..8,
            Self::High => 6..8,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HeroRow {
    pub id: u32,
    pub slug: String,
    pub name: String,
    pub primary_attr: String,
    pub roles: Vec<String>,
    pub picks: u64,
    /// Percent, `None` when the bracket has no games for this hero.
    pub win_rate: Option<f64>,
    /// Percent of matches that include this hero.
    pub pick_rate: Option<f64>,
}

fn sum(hero: &Hero, bracket: Bracket) -> BracketStat {
    hero.brackets[bracket.indices()]
        .iter()
        .fold(BracketStat::default(), |acc, s| BracketStat {
            picks: acc.picks + s.picks,
            wins: acc.wins + s.wins,
        })
}

fn percent(part: u64, whole: f64) -> Option<f64> {
    (whole > 0.0).then(|| part as f64 / whole * 100.0)
}

pub fn hero_rows(heroes: &[Hero], bracket: Bracket) -> Vec<HeroRow> {
    let stats: Vec<BracketStat> = heroes.iter().map(|h| sum(h, bracket)).collect();
    // Every match has ten hero picks.
    let matches = stats.iter().map(|s| s.picks).sum::<u64>() as f64 / 10.0;
    heroes
        .iter()
        .zip(stats)
        .map(|(h, s)| HeroRow {
            id: h.id,
            slug: h.slug.clone(),
            name: h.name.clone(),
            primary_attr: h.primary_attr.clone(),
            roles: h.roles.clone(),
            picks: s.picks,
            win_rate: percent(s.wins, s.picks as f64),
            pick_rate: percent(s.picks, matches),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hero(id: u32, stats: &[(usize, u64, u64)]) -> Hero {
        let mut brackets = [BracketStat::default(); BRACKET_COUNT];
        for &(i, picks, wins) in stats {
            brackets[i] = BracketStat { picks, wins };
        }
        Hero {
            id,
            slug: format!("h{id}"),
            name: format!("Hero {id}"),
            primary_attr: "str".into(),
            roles: vec![],
            melee: false,
            pick_trend: vec![],
            win_trend: vec![],
            pro: BracketStat::default(),
            brackets,
        }
    }

    #[test]
    fn bracket_selects_only_its_games() {
        let heroes = [hero(1, &[(0, 100, 60), (6, 300, 90), (7, 100, 70)])];
        assert_eq!(hero_rows(&heroes, Bracket::Herald)[0].win_rate, Some(60.0));
        assert_eq!(hero_rows(&heroes, Bracket::High)[0].win_rate, Some(40.0));
        assert_eq!(hero_rows(&heroes, Bracket::All)[0].picks, 500);
    }

    #[test]
    fn pick_rate_is_share_of_matches() {
        // 1000 picks in total = 100 matches; hero 1 is in 30 of them.
        let heroes = [hero(1, &[(0, 30, 15)]), hero(2, &[(0, 970, 400)])];
        assert_eq!(hero_rows(&heroes, Bracket::All)[0].pick_rate, Some(30.0));
    }

    #[test]
    fn empty_bracket_gives_no_rates() {
        let row = &hero_rows(&[hero(1, &[])], Bracket::Immortal)[0];
        assert_eq!((row.win_rate, row.pick_rate), (None, None));
    }
}
