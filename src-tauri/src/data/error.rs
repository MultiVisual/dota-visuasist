use serde::ser::SerializeStruct;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("network error: {0}")]
    Network(String),
    #[error("request limit reached")]
    RateLimit,
    #[error("unexpected data: {0}")]
    BadData(String),
    #[error("storage error: {0}")]
    Storage(String),
}

impl DataError {
    /// Stable code the UI translates.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Network(_) => "network",
            Self::RateLimit => "rate_limit",
            Self::BadData(_) => "bad_data",
            Self::Storage(_) => "storage",
        }
    }
}

impl From<rusqlite::Error> for DataError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Storage(e.to_string())
    }
}

impl From<reqwest::Error> for DataError {
    fn from(e: reqwest::Error) -> Self {
        Self::Network(e.to_string())
    }
}

impl serde::Serialize for DataError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("DataError", 2)?;
        s.serialize_field("kind", self.kind())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
