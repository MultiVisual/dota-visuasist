use serde::{Deserialize, Serialize};

use super::hero::Bracket;

pub const SLOTS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Only heroes from the user's pool.
    Pool,
    /// The strongest heroes of the whole roster.
    Best,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Draft {
    pub position: u8,
    pub bracket: Bracket,
    pub mode: Mode,
    /// Teammates, without the user (all five in Captain's Mode).
    #[serde(default)]
    pub allies: Vec<u32>,
    #[serde(default)]
    pub enemies: Vec<u32>,
    #[serde(default)]
    pub bans: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Little is known about the enemy: avoid heroes that are easy to counter.
    Blind,
    /// Enough is known to answer it.
    Reactive,
}

impl Draft {
    pub fn phase(&self) -> Phase {
        if self.enemies.len() <= 1 {
            Phase::Blind
        } else {
            Phase::Reactive
        }
    }

    pub fn taken(&self, id: u32) -> bool {
        [&self.allies, &self.enemies, &self.bans]
            .iter()
            .any(|list| list.contains(&id))
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=5).contains(&self.position) {
            return Err("position must be 1..=5");
        }
        if self.allies.len() > SLOTS || self.enemies.len() > SLOTS {
            return Err("too many heroes in a team");
        }
        Ok(())
    }
}
