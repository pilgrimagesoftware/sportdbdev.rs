//! Competition fixtures.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::models::CompetitionPath;
use crate::models::{Event, TournamentStage};
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A scheduled match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fixture {
    /// Fields common to every match listing.
    #[serde(flatten)]
    pub event: Event,
    /// The `round` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<String>,
    /// The `standingGroup` field.
    #[serde(rename = "standingGroup", default)]
    pub standing_group: Option<serde_json::Value>,
    /// The `tournamentStage` field.
    #[serde(
        rename = "tournamentStage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_stage: Option<TournamentStage>,
    /// The `____` field.
    #[serde(rename = "____", default, skip_serializing_if = "Option::is_none")]
    pub unnamed: Option<String>,
}

#[cfg(feature = "http-client")]
impl Fixture {
    /// Lists one page of upcoming fixtures, starting at page 1. A page past the end is
    /// empty.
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
    /// let found = Fixture::list(&client, &competition, "2026-2027", 1).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(
        client: &Client,
        path: &CompetitionPath<'_>,
        season: &str,
        page: u32,
    ) -> Result<Vec<Self>, Error> {
        let segments = [
            path.sport,
            path.country,
            path.competition,
            season,
            constants::FIXTURES_SEGMENT,
        ];
        let page = page.to_string();

        client
            .list(&segments, &[(constants::PAGE_QUERY, &page)])
            .await
    }
}
