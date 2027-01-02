//! Match statistics.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// One statistic for both sides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stat {
    /// The `statId` field.
    #[serde(rename = "statId")]
    pub stat_id: String,
    /// The `statName` field.
    #[serde(rename = "statName", default, skip_serializing_if = "Option::is_none")]
    pub stat_name: Option<String>,
    /// The `homeValue` field.
    #[serde(rename = "homeValue", default, skip_serializing_if = "Option::is_none")]
    pub home_value: Option<String>,
    /// The `awayValue` field.
    #[serde(rename = "awayValue", default, skip_serializing_if = "Option::is_none")]
    pub away_value: Option<String>,
}

/// Statistics for one period of a match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PeriodStats {
    /// The `period` field.
    pub period: String,
    /// The `stats` field.
    #[serde(default)]
    pub stats: Vec<Stat>,
}

#[cfg(feature = "http-client")]
impl PeriodStats {
    /// Lists a match's statistics by period.
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if the request or decoding fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> Result<(), sportdbdev::Error> {
    /// # use sportdbdev::models::*;
    /// let client = sportdbdev::Client::new("your-api-key")?;
    /// # let competition = CompetitionPath {
    /// #     sport: "football",
    /// #     country: "england:198",
    /// #     competition: "premier-league:dYlOSQOD",
    /// # };
    /// let found = PeriodStats::list(&client, "196EkBPwrD").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, match_id: &str) -> Result<Vec<Self>, Error> {
        let segments = [constants::MATCH_SEGMENT, match_id, constants::STATS_SEGMENT];

        client.list(&segments, &[]).await
    }
}
