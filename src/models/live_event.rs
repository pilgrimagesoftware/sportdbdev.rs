//! Live scores and events.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::models::Event;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A match from the live feed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveEvent {
    /// Fields common to every match listing.
    #[serde(flatten)]
    pub event: Event,
    /// The `infoNotice` field.
    #[serde(
        rename = "infoNotice",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub info_notice: Option<String>,
    /// The `stageStartUtime` field.
    #[serde(
        rename = "stageStartUtime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stage_start_utime: Option<String>,
}

#[cfg(feature = "http-client")]
impl LiveEvent {
    /// Lists a sport's live feed. `offset` is a day offset (0 is today) and `tz`
    /// a UTC offset in hours.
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
    /// let found = LiveEvent::list(&client, "football", 0, 0).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(
        client: &Client,
        sport: &str,
        offset: i32,
        tz: i32,
    ) -> Result<Vec<Self>, Error> {
        let (offset, tz) = (offset.to_string(), tz.to_string());
        let query = [
            (constants::OFFSET_QUERY, offset.as_str()),
            (constants::TZ_QUERY, tz.as_str()),
        ];

        client.list(&[sport, constants::LIVE_SEGMENT], &query).await
    }
}
