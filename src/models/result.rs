//! Competition results.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::models::CompetitionPath;
use crate::models::{Event, OneOrMany, TournamentStage};
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A finished match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchResult {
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
    /// The `stageStartUtime` field.
    #[serde(
        rename = "stageStartUtime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stage_start_utime: Option<String>,
    /// The `homeScore` field.
    #[serde(rename = "homeScore", default, skip_serializing_if = "Option::is_none")]
    pub home_score: Option<String>,
    /// The `awayScore` field.
    #[serde(rename = "awayScore", default, skip_serializing_if = "Option::is_none")]
    pub away_score: Option<String>,
    /// The `homeFullTimeScore` field.
    #[serde(
        rename = "homeFullTimeScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_full_time_score: Option<String>,
    /// The `awayFullTimeScore` field.
    #[serde(
        rename = "awayFullTimeScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_full_time_score: Option<String>,
    /// The `homeResultPeriod2` field.
    #[serde(
        rename = "homeResultPeriod2",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_result_period2: Option<String>,
    /// The `awayResultPeriod2` field.
    #[serde(
        rename = "awayResultPeriod2",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_result_period2: Option<String>,
    /// The `homeRedCardCount` field.
    #[serde(
        rename = "homeRedCardCount",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_red_card_count: Option<String>,
    /// The `awayRedCardCount` field.
    #[serde(
        rename = "awayRedCardCount",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_red_card_count: Option<String>,
    /// The `winner` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<OneOrMany>,
    /// The `ftWinner` field.
    #[serde(rename = "ftWinner", default, skip_serializing_if = "Option::is_none")]
    pub ft_winner: Option<OneOrMany>,
}

#[cfg(feature = "http-client")]
impl MatchResult {
    /// Lists one page of results, starting at page 1. A page past the end is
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
    /// let found = MatchResult::list(&client, &competition, "2026-2027", 1).await?;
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
            constants::RESULTS_SEGMENT,
        ];
        let page = page.to_string();

        client
            .list(&segments, &[(constants::PAGE_QUERY, &page)])
            .await
    }
}
