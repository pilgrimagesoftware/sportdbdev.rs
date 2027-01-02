//! Live odds.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// One bookmaker's live odds for a match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveOdds {
    /// The `eventId` field.
    #[serde(rename = "eventId")]
    pub event_id: String,
    /// The `bookmakerId` field.
    #[serde(rename = "bookmakerId")]
    pub bookmaker_id: String,
    /// The `hasOddsComparison` field.
    #[serde(
        rename = "hasOddsComparison",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_odds_comparison: Option<String>,
    /// The `odds0` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds0: Option<String>,
    /// The `odds0Previous` field.
    #[serde(
        rename = "odds0Previous",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub odds0_previous: Option<String>,
    /// The `odds1` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds1: Option<String>,
    /// The `odds1Previous` field.
    #[serde(
        rename = "odds1Previous",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub odds1_previous: Option<String>,
    /// The `odds2` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds2: Option<String>,
    /// The `odds2Previous` field.
    #[serde(
        rename = "odds2Previous",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub odds2_previous: Option<String>,
}

#[cfg(feature = "http-client")]
impl LiveOdds {
    /// Lists live odds for a sport.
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
    /// let found = LiveOdds::list(&client, "football").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, sport: &str) -> Result<Vec<Self>, Error> {
        let segments = [sport, constants::LIVE_SEGMENT, constants::ODDS_SEGMENT];

        client.list(&segments, &[]).await
    }
}
