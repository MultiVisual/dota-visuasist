//! What to remind the player of, from the game clock and the player's own hero.
use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

/// A clock jump larger than this (reconnect, start mid-game) does not replay old events.
const MAX_STEP: i64 = 5;

/// One timed event of the map. Times are game clock seconds.
#[derive(Debug, Clone, Deserialize)]
pub struct Event {
    pub key: String,
    pub first: i64,
    /// 0 when it happens once.
    #[serde(default)]
    pub period: i64,
    /// No occurrences after this second; 0 for no end.
    #[serde(default)]
    pub until: i64,
    /// Seconds of warning before the event.
    #[serde(default)]
    pub lead: i64,
    /// The player has to walk there: the warning comes earlier by `Config::walk`.
    #[serde(default)]
    pub walk: bool,
    /// Positions that care; empty means everyone.
    #[serde(default)]
    pub roles: Vec<u8>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub enabled: bool,
    /// Minute after which nothing is shown; 0 for never.
    pub stop_after: i64,
    pub role: u8,
    /// Extra seconds of warning for events the player has to walk to.
    pub walk: i64,
    /// Keys of events and hints the player switched off.
    pub muted: BTreeSet<String>,
    /// The enemy draft has invisible heroes.
    pub enemy_invis: bool,
    /// Fireworks for the player's own kills.
    pub cheer: bool,
}

impl Config {
    fn lead(&self, event: &Event) -> i64 {
        event.lead + if event.walk { self.walk } else { 0 }
    }
}

/// What GSI tells about the player's own hero.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Own {
    pub alive: bool,
    pub gold: i64,
    pub buyback_cost: i64,
    pub buyback_cooldown: i64,
    /// Item keys in all slots, without the `item_` prefix.
    pub items: Vec<String>,
    /// Observer ward stock cooldown of the team.
    pub ward_cooldown: i64,
    pub respawn: i64,
    pub last_hits: i64,
    pub denies: i64,
    pub gpm: i64,
    pub level: i64,
    /// Items of the six usable slots.
    pub main: Vec<String>,
    /// Charges of the items that have them, by key.
    pub charges: HashMap<String, i64>,
    /// Current level of every ability, by key.
    pub abilities: HashMap<String, i64>,
    /// Health in percent, and the disables on the hero right now.
    pub health: i64,
    pub stunned: bool,
    pub silenced: bool,
    pub hexed: bool,
    pub xpm: i64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
}

impl Own {
    fn has(&self, item: &str) -> bool {
        self.items.iter().any(|i| i == item)
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Note {
    pub key: String,
    /// Seconds until the event; 0 for a hint about the hero.
    pub lead: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Timer {
    pub key: String,
    pub seconds: i64,
}

/// The next occurrence of every event the player follows, soonest first.
pub fn upcoming(events: &[Event], config: &Config, clock: i64) -> Vec<Timer> {
    let mut out: Vec<Timer> = Vec::new();
    for event in events {
        let followed = (event.roles.is_empty() || event.roles.contains(&config.role))
            && !config.muted.contains(&event.key);
        let mut at = event.first;
        if event.period > 0 && clock > at {
            at += (clock - at + event.period - 1) / event.period * event.period;
        }
        if !followed || at < clock || (event.until > 0 && at > event.until) {
            continue;
        }
        let seconds = at - clock;
        match out.iter_mut().find(|t| t.key == event.key) {
            Some(timer) => timer.seconds = timer.seconds.min(seconds),
            None => out.push(Timer {
                key: event.key.clone(),
                seconds,
            }),
        }
    }
    out.sort_by(|a, b| a.seconds.cmp(&b.seconds).then(a.key.cmp(&b.key)));
    out
}

#[derive(Default)]
pub struct Tracker {
    clock: Option<i64>,
    /// Game second each hint was last shown at.
    shown: HashMap<&'static str, i64>,
    was_alive: bool,
}

/// Whether a warning moment of the event lies in `(from, to]`.
fn due(event: &Event, lead: i64, from: i64, to: i64) -> bool {
    // The first occurrence whose warning is after `from`.
    let mut at = event.first;
    if event.period > 0 {
        let behind = from + lead - event.first;
        if behind >= 0 {
            at += (behind / event.period + 1) * event.period;
        }
    }
    let warn = at - lead;
    warn > from && warn <= to && (event.until == 0 || at <= event.until)
}

impl Tracker {
    pub fn update(
        &mut self,
        events: &[Event],
        config: &Config,
        clock: i64,
        own: Option<&Own>,
    ) -> Vec<Note> {
        let previous = self.clock.replace(clock);
        // A second report of the same second must leave the death for the next one to see.
        if previous == Some(clock) {
            return Vec::new();
        }
        let was_alive = self.was_alive;
        self.was_alive = own.is_some_and(|o| o.alive);
        // A new game starts with a clock behind the last one.
        if previous.is_some_and(|p| clock + MAX_STEP < p) {
            self.shown.clear();
        }
        let over = config.stop_after > 0 && clock >= config.stop_after * 60;
        if !config.enabled || over {
            return Vec::new();
        }
        let from = match previous {
            Some(p) if p < clock && clock - p <= MAX_STEP => p,
            _ => clock - 1,
        };
        let mut notes: Vec<Note> = events
            .iter()
            .filter(|e| e.roles.is_empty() || e.roles.contains(&config.role))
            .filter(|e| !config.muted.contains(&e.key))
            .filter_map(|e| {
                let lead = config.lead(e);
                due(e, lead, from, clock).then(|| Note {
                    key: e.key.clone(),
                    lead,
                })
            })
            .collect();
        if let Some(own) = own {
            self.hints(config, clock, own, was_alive, &mut notes);
        }
        notes
    }

    fn hints(
        &mut self,
        config: &Config,
        clock: i64,
        own: &Own,
        was_alive: bool,
        notes: &mut Vec<Note>,
    ) {
        let support = config.role >= 4;
        let mut hint = |key: &'static str, wanted: bool, every: i64| {
            let rested = self.shown.get(key).is_none_or(|&at| clock - at >= every);
            if wanted && rested && !config.muted.contains(key) {
                self.shown.insert(key, clock);
                notes.push(Note {
                    key: key.into(),
                    lead: 0,
                });
            }
        };
        let died = was_alive && !own.alive;
        hint("spend_gold", died && own.gold >= 1000, 30);
        if !own.alive {
            return;
        }
        hint("tp", clock >= 180 && !own.has("tpscroll"), 90);
        let no_buyback = own.buyback_cooldown == 0 && own.gold < own.buyback_cost;
        hint("buyback", clock >= 1800 && no_buyback, 240);
        if support {
            let wards = own.has("ward_observer") || own.has("ward_dispenser");
            hint("wards", clock >= 0 && own.ward_cooldown == 0 && !wards, 120);
            let detection = ["dust", "ward_sentry", "ward_dispenser", "gem"]
                .iter()
                .any(|i| own.has(i));
            hint(
                "detection",
                config.enemy_invis && clock >= 120 && !detection,
                180,
            );
            hint("smoke", clock >= 600 && !own.has("smoke_of_deceit"), 420);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(first: i64, period: i64, lead: i64) -> Event {
        Event {
            key: "stack".into(),
            first,
            period,
            until: 0,
            lead,
            walk: false,
            roles: vec![],
        }
    }

    fn config(role: u8) -> Config {
        Config {
            enabled: true,
            role,
            ..Default::default()
        }
    }

    /// Clock seconds at which anything is announced.
    fn fired(
        events: &[Event],
        config: &Config,
        seconds: std::ops::RangeInclusive<i64>,
    ) -> Vec<i64> {
        let mut tracker = Tracker::default();
        seconds
            .filter(|&c| !tracker.update(events, config, c, None).is_empty())
            .collect()
    }

    #[test]
    fn warns_ahead_of_every_occurrence_once() {
        let events = [event(120, 60, 20)];
        assert_eq!(fired(&events, &config(5), 0..=240), [100, 160, 220]);
        let once = [event(100, 0, 10)];
        assert_eq!(fired(&once, &config(5), 0..=400), [90]);
    }

    #[test]
    fn walking_time_moves_only_the_events_one_walks_to() {
        let mut stack = event(120, 60, 20);
        stack.walk = true;
        let mut cfg = config(5);
        cfg.walk = 20;
        assert_eq!(fired(&[stack], &cfg, 0..=200), [80, 140, 200]);
        assert_eq!(fired(&[event(120, 60, 20)], &cfg, 0..=200), [100, 160]);
    }

    #[test]
    fn upcoming_lists_each_event_once_at_its_next_time() {
        let mut late = event(1800, 150, 0);
        late.key = "siege".into();
        let mut early = event(300, 300, 0);
        early.key = "siege".into();
        early.until = 1799;
        let events = [early, late, event(120, 60, 20)];
        let list = |clock| {
            upcoming(&events, &config(1), clock)
                .into_iter()
                .map(|t| (t.key, t.seconds))
                .collect::<Vec<_>>()
        };
        assert_eq!(list(120), [("stack".into(), 0), ("siege".into(), 180)]);
        assert_eq!(list(1700), [("stack".into(), 40), ("siege".into(), 100)]);
    }

    #[test]
    fn respects_switch_stop_time_role_and_clock_jumps() {
        let events = [event(60, 60, 0)];
        assert!(fired(&events, &Config::default(), 0..=200).is_empty());
        let mut stop = config(1);
        stop.stop_after = 2;
        assert_eq!(fired(&events, &stop, 0..=300), [60]);
        let mut carry = [event(60, 60, 0)];
        carry[0].roles = vec![5];
        assert!(fired(&carry, &config(1), 0..=200).is_empty());
        // Joining mid-game must not replay everything that already happened.
        let mut tracker = Tracker::default();
        assert!(tracker.update(&events, &config(5), 1000, None).is_empty());
    }

    #[test]
    fn hints_about_the_own_hero_repeat_slowly() {
        let own = Own {
            alive: true,
            ..Default::default()
        };
        let mut tracker = Tracker::default();
        let mut cfg = config(5);
        cfg.enemy_invis = true;
        let keys = |notes: Vec<Note>| notes.into_iter().map(|n| n.key).collect::<Vec<_>>();
        let first = keys(tracker.update(&[], &cfg, 700, Some(&own)));
        for key in ["tp", "wards", "detection", "smoke"] {
            assert!(first.iter().any(|k| k == key), "{key}");
        }
        assert!(tracker.update(&[], &cfg, 701, Some(&own)).is_empty());
        let dead = Own {
            gold: 1500,
            ..Default::default()
        };
        assert_eq!(
            keys(tracker.update(&[], &cfg, 702, Some(&dead))),
            ["spend_gold"]
        );
    }
}

/// Kills closer together than this many game seconds make one streak.
const STREAK: i64 = 18;

/// Names the player's own kills, for the fireworks: `cheer1` to `cheer5`.
#[derive(Default)]
pub struct Cheer {
    kills: Option<i64>,
    last: i64,
    streak: u8,
}

impl Cheer {
    pub fn update(&mut self, kills: i64, clock: i64) -> Option<Note> {
        let previous = self.kills.replace(kills)?;
        if kills <= previous {
            return None;
        }
        let gained = (kills - previous).min(5) as u8;
        let running = self.streak > 0 && clock >= self.last && clock - self.last <= STREAK;
        self.streak = (if running { self.streak } else { 0 } + gained).min(5);
        self.last = clock;
        Some(Note {
            key: format!("cheer{}", self.streak),
            lead: 0,
        })
    }
}

#[cfg(test)]
mod cheer_tests {
    use super::Cheer;

    #[test]
    fn counts_quick_kills_and_ignores_the_first_report() {
        let mut cheer = Cheer::default();
        let mut key = |kills, clock| cheer.update(kills, clock).map(|n| n.key);
        assert_eq!(key(3, 100), None);
        assert_eq!(key(4, 110).as_deref(), Some("cheer1"));
        assert_eq!(key(4, 111), None);
        assert_eq!(key(5, 120).as_deref(), Some("cheer2"));
        assert_eq!(key(6, 200).as_deref(), Some("cheer1"));
        // A new game starts the count again.
        assert_eq!(key(0, 0), None);
    }
}
