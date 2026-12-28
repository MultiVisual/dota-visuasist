//! What the player's own hero showed in the seconds before it died. The game does not
//! tell a player which damage killed them, so nothing here claims to know it.
use std::collections::VecDeque;

use serde::Serialize;

/// Game seconds looked back from a death.
const WINDOW: i64 = 8;
/// Health share from which the hero counts as healthy.
const HEALTHY: i64 = 70;
/// Healthy to dead within this many seconds is burst damage.
const BURST: i64 = 3;
const KEPT: usize = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sample {
    pub clock: i64,
    pub alive: bool,
    pub health: i64,
    pub stunned: bool,
    pub silenced: bool,
    pub hexed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Death {
    pub clock: i64,
    /// Seconds from last being healthy; absent when the hero was low all along.
    pub fell_in: Option<i64>,
    pub burst: bool,
    pub stunned: bool,
    pub silenced: bool,
    pub hexed: bool,
}

#[derive(Default)]
pub struct Log {
    recent: VecDeque<Sample>,
    deaths: Vec<Death>,
}

impl Log {
    pub fn push(&mut self, sample: Sample) {
        if let Some(last) = self.recent.back() {
            // A clock that went back means a new game.
            if sample.clock + WINDOW < last.clock {
                self.recent.clear();
                self.deaths.clear();
            }
        }
        let died = !sample.alive && self.recent.back().is_some_and(|s| s.alive);
        if died {
            let near = |s: &&Sample| sample.clock - s.clock <= WINDOW;
            let seen = |flag: fn(&Sample) -> bool| self.recent.iter().filter(near).any(flag);
            let fell_in = self
                .recent
                .iter()
                .filter(near)
                .filter(|s| s.health >= HEALTHY)
                .map(|s| sample.clock - s.clock)
                .min();
            let death = Death {
                clock: sample.clock,
                fell_in,
                burst: fell_in.is_some_and(|s| s <= BURST),
                stunned: seen(|s| s.stunned),
                silenced: seen(|s| s.silenced),
                hexed: seen(|s| s.hexed),
            };
            self.deaths.push(death);
            if self.deaths.len() > KEPT {
                self.deaths.remove(0);
            }
        }
        self.recent.push_back(sample);
        while self
            .recent
            .front()
            .is_some_and(|s| sample.clock - s.clock > WINDOW)
        {
            self.recent.pop_front();
        }
    }

    /// Oldest first.
    pub fn deaths(&self) -> &[Death] {
        &self.deaths
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(clock: i64, health: i64) -> Sample {
        Sample {
            clock,
            alive: health > 0,
            health,
            ..Default::default()
        }
    }

    #[test]
    fn tells_burst_from_a_slow_death_and_keeps_the_disables() {
        let mut log = Log::default();
        log.push(sample(100, 90));
        log.push(Sample {
            stunned: true,
            ..sample(101, 40)
        });
        log.push(sample(102, 0));
        log.push(sample(103, 0));
        let death = &log.deaths()[0];
        assert_eq!(
            (death.fell_in, death.burst, death.stunned),
            (Some(2), true, true)
        );
        assert_eq!(log.deaths().len(), 1);
        for (clock, health) in [(200, 100), (206, 40), (207, 0)] {
            log.push(sample(clock, health));
        }
        assert_eq!(log.deaths()[1].fell_in, Some(7));
        assert!(!log.deaths()[1].burst && !log.deaths()[1].stunned);
        // A new game forgets the old one.
        log.push(sample(-60, 100));
        assert!(log.deaths().is_empty());
    }
}
