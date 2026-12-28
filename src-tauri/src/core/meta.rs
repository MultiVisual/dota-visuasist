//! Tier lists and short-term trends.
use serde::Serialize;

use super::hero::{hero_rows, Bracket, Hero};
use super::rules::Rules;

/// Share of games at a position needed to appear in its tier list.
const MIN_SHARE: f64 = 0.15;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TierRow {
    pub id: u32,
    pub tier: char,
    pub win_rate: f64,
    pub pick_rate: f64,
    /// Change in win rate over the trend window, in points.
    pub win_trend: Option<f64>,
    /// Change in pick volume over the trend window, in percent.
    pub pick_trend: Option<f64>,
    /// Win rate change since the previous patch, when a snapshot of it exists.
    pub since_patch: Option<f64>,
}

/// Compares the later half of a series with the earlier half.
fn halves(series: &[u64]) -> Option<(u64, u64)> {
    let half = series.len() / 2;
    if half == 0 {
        return None;
    }
    let early = series[..half].iter().sum();
    let late = series[series.len() - half..].iter().sum();
    Some((early, late))
}

fn trends(hero: &Hero) -> (Option<f64>, Option<f64>) {
    let (Some(picks), Some(wins)) = (halves(&hero.pick_trend), halves(&hero.win_trend)) else {
        return (None, None);
    };
    if picks.0 == 0 || picks.1 == 0 {
        return (None, None);
    }
    let win = (wins.1 as f64 / picks.1 as f64 - wins.0 as f64 / picks.0 as f64) * 100.0;
    let pick = (picks.1 as f64 / picks.0 as f64 - 1.0) * 100.0;
    (Some(win), Some(pick))
}

/// S is the top tenth of the list, then 20%, 30%, 25% and 15%.
fn tier(index: usize, len: usize) -> char {
    let place = (index as f64 + 0.5) / len as f64;
    match place {
        p if p < 0.10 => 'S',
        p if p < 0.30 => 'A',
        p if p < 0.60 => 'B',
        p if p < 0.85 => 'C',
        _ => 'D',
    }
}

pub fn tier_list(
    heroes: &[Hero],
    previous: Option<&[Hero]>,
    rules: &Rules,
    position: u8,
    bracket: Bracket,
) -> Vec<TierRow> {
    let rows = hero_rows(heroes, bracket);
    let old = previous.map(|h| hero_rows(h, bracket));
    let mut list: Vec<(f64, TierRow)> = heroes
        .iter()
        .zip(&rows)
        .filter(|(hero, _)| {
            rules
                .heroes
                .get(&hero.slug)
                .and_then(|i| i.positions.get(&position))
                .is_some_and(|&share| share >= MIN_SHARE)
        })
        .filter_map(|(hero, row)| {
            let win_rate = row.win_rate?;
            let pick_rate = row.pick_rate.unwrap_or(0.0);
            // Few games pull the strength towards 50%; popularity breaks near-ties.
            let wins = win_rate / 100.0 * row.picks as f64;
            let strength = (wins + 100.0) / (row.picks as f64 + 200.0) * 100.0 - 50.0;
            let score = strength + (pick_rate / 10.0).min(2.0);
            let (win_trend, pick_trend) = trends(hero);
            let since_patch = old
                .as_ref()
                .and_then(|rows| rows.iter().find(|r| r.id == hero.id))
                .and_then(|r| r.win_rate)
                .map(|before| win_rate - before);
            let row = TierRow {
                id: hero.id,
                tier: 'D',
                win_rate,
                pick_rate,
                win_trend,
                pick_trend,
                since_patch,
            };
            Some((score, row))
        })
        .collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    let len = list.len();
    list.into_iter()
        .enumerate()
        .map(|(i, (_, row))| TierRow {
            tier: tier(i, len),
            ..row
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_distribution() {
        let got: String = (0..20).map(|i| tier(i, 20)).collect();
        assert_eq!(got, "SSAAAABBBBBBCCCCCDDD");
    }

    #[test]
    fn trend_compares_halves() {
        assert_eq!(halves(&[1, 2, 3, 10, 20]), Some((3, 30)));
        assert_eq!(halves(&[5]), None);
    }
}
