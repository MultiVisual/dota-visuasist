use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::time::Duration;

use reqwest::{Client, Response, StatusCode};

use super::error::DataError;

pub const CONSTANTS_URL: &str = "https://api.opendota.com/api/constants/";

pub fn patch_notes_url(version: &str, language: &str) -> String {
    format!("https://www.dota2.com/datafeed/patchnotes?version={version}&language={language}")
}

/// Read-only SQL over the public match database.
pub fn explorer_url(sql: &str) -> String {
    let sql = utf8_percent_encode(sql, NON_ALPHANUMERIC);
    format!("https://api.opendota.com/api/explorer?sql={sql}")
}

pub fn benchmarks_url(hero_id: u32, rank: Option<u8>, role: &str) -> String {
    let rank = rank.map_or(String::new(), |r| format!("&bracket={r}"));
    format!("https://api.opendota.com/api/benchmarks?hero_id={hero_id}&role={role}{rank}")
}

pub fn item_timings_url(hero_id: u32) -> String {
    format!("https://api.opendota.com/api/scenarios/itemTimings?hero_id={hero_id}")
}

pub fn popularity_url(hero_id: u32) -> String {
    format!("https://api.opendota.com/api/heroes/{hero_id}/itemPopularity")
}

pub fn player_heroes_url(account_id: u32) -> String {
    format!("https://api.opendota.com/api/players/{account_id}/heroes")
}

pub const HERO_STATS_URL: &str = "https://api.opendota.com/api/heroStats";
pub const PATCH_LIST_URL: &str = "https://www.dota2.com/datafeed/patchnoteslist?language=english";
const IMAGE_BASE: &str = "https://cdn.cloudflare.steamstatic.com/apps/dota2/images/dota_react";

#[derive(Clone)]
pub struct Api {
    client: Client,
}

impl Api {
    pub fn new() -> Result<Self, DataError> {
        let client = Client::builder()
            .user_agent(concat!("dota-draft-assistant/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .build()?;
        Ok(Self { client })
    }

    async fn get(&self, url: &str) -> Result<Response, DataError> {
        let response = self.client.get(url).send().await?;
        match response.status() {
            StatusCode::TOO_MANY_REQUESTS => Err(DataError::RateLimit),
            status if !status.is_success() => Err(DataError::Network(format!("HTTP {status}"))),
            _ => Ok(response),
        }
    }

    pub async fn text(&self, url: &str) -> Result<String, DataError> {
        Ok(self.get(url).await?.text().await?)
    }

    /// `folder` is "heroes" or "items".
    pub async fn image(&self, folder: &str, slug: &str) -> Result<Vec<u8>, DataError> {
        let url = format!("{IMAGE_BASE}/{folder}/{slug}.png");
        Ok(self.get(&url).await?.bytes().await?.to_vec())
    }
}
