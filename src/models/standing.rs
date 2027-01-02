//! Competition standings.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::models::CompetitionPath;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A recent or upcoming match listed in a standings row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StandingMatch {
    /// The `eventId` field.
    #[serde(rename = "eventId")]
    pub event_id: String,
    /// The `eventType` field.
    #[serde(rename = "eventType", default, skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// The `eventStartTime` field.
    #[serde(
        rename = "eventStartTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_start_time: Option<String>,
    /// The `eventStageId` field.
    #[serde(
        rename = "eventStageId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_stage_id: Option<String>,
    /// The `eventSymbol` field.
    #[serde(
        rename = "eventSymbol",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_symbol: Option<String>,
    /// The `eventSwitchedParticipant` field.
    #[serde(
        rename = "eventSwitchedParticipant",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_switched_participant: Option<String>,
    /// The `eventHomeParticipantId` field.
    #[serde(
        rename = "eventHomeParticipantId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_home_participant_id: Option<String>,
    /// The `eventHomeParticipantName` field.
    #[serde(
        rename = "eventHomeParticipantName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_home_participant_name: Option<String>,
    /// The `eventHomeScore` field.
    #[serde(
        rename = "eventHomeScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_home_score: Option<String>,
    /// The `homeFullTimeResult` field.
    #[serde(
        rename = "homeFullTimeResult",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_full_time_result: Option<String>,
    /// The `eventAwayParticipantId` field.
    #[serde(
        rename = "eventAwayParticipantId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_away_participant_id: Option<String>,
    /// The `eventAwayParticipantName` field.
    #[serde(
        rename = "eventAwayParticipantName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_away_participant_name: Option<String>,
    /// The `eventAwayScore` field.
    #[serde(
        rename = "eventAwayScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_away_score: Option<String>,
    /// The `awayFullTimeResult` field.
    #[serde(
        rename = "awayFullTimeResult",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_full_time_result: Option<String>,
}

/// One team's row in a standings table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    /// The `rank` field.
    pub rank: String,
    /// The `teamId` field.
    #[serde(rename = "teamId")]
    pub team_id: String,
    /// The `teamName` field.
    #[serde(rename = "teamName")]
    pub team_name: String,
    /// The `teamSlug` field.
    #[serde(rename = "teamSlug", default, skip_serializing_if = "Option::is_none")]
    pub team_slug: Option<String>,
    /// The `teamUrl` field.
    #[serde(rename = "teamUrl", default, skip_serializing_if = "Option::is_none")]
    pub team_url: Option<String>,
    /// The `rankClass` field.
    #[serde(rename = "rankClass", default, skip_serializing_if = "Option::is_none")]
    pub rank_class: Option<String>,
    /// The `rankColor` field.
    #[serde(rename = "rankColor", default, skip_serializing_if = "Option::is_none")]
    pub rank_color: Option<String>,
    /// The `matches` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matches: Option<String>,
    /// The `wins` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wins: Option<String>,
    /// The `winsRegular` field.
    #[serde(
        rename = "winsRegular",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub wins_regular: Option<String>,
    /// The `winsOvertime` field.
    #[serde(
        rename = "winsOvertime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub wins_overtime: Option<String>,
    /// The `winsAfterPenalties` field.
    #[serde(
        rename = "winsAfterPenalties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub wins_after_penalties: Option<String>,
    /// The `winsInOvertimeAfterPenalties` field.
    #[serde(
        rename = "winsInOvertimeAfterPenalties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub wins_in_overtime_after_penalties: Option<String>,
    /// The `draws` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draws: Option<String>,
    /// The `lossesRegular` field.
    #[serde(
        rename = "lossesRegular",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub losses_regular: Option<String>,
    /// The `lossesOvertime` field.
    #[serde(
        rename = "lossesOvertime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub losses_overtime: Option<String>,
    /// The `lossesAfterPenalties` field.
    #[serde(
        rename = "lossesAfterPenalties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub losses_after_penalties: Option<String>,
    /// The `lossesInOvertimeAfterPenalties` field.
    #[serde(
        rename = "lossesInOvertimeAfterPenalties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub losses_in_overtime_after_penalties: Option<String>,
    /// The `noResultsMatches` field.
    #[serde(
        rename = "noResultsMatches",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub no_results_matches: Option<String>,
    /// The `goals` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goals: Option<String>,
    /// The `goalDiff` field.
    #[serde(rename = "goalDiff", default, skip_serializing_if = "Option::is_none")]
    pub goal_diff: Option<String>,
    /// The `points` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<String>,
    /// The `pointsPerMatchesPlayed` field.
    #[serde(
        rename = "pointsPerMatchesPlayed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub points_per_matches_played: Option<String>,
    /// The `againstPctg` field.
    #[serde(
        rename = "againstPctg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub against_pctg: Option<String>,
    /// The `eventTournamentStageCaptionPart2` field.
    #[serde(
        rename = "eventTournamentStageCaptionPart2",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_tournament_stage_caption_part2: Option<String>,
    /// The `events` field.
    #[serde(default)]
    pub events: Vec<StandingMatch>,
}

#[cfg(feature = "http-client")]
impl Standing {
    /// Lists the standings of a season such as `2026-2027`.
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
    /// let found = Standing::list(&client, &competition, "2026-2027").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(
        client: &Client,
        path: &CompetitionPath<'_>,
        season: &str,
    ) -> Result<Vec<Self>, Error> {
        let segments = [
            path.sport,
            path.country,
            path.competition,
            season,
            constants::STANDINGS_SEGMENT,
        ];

        client.list(&segments, &[]).await
    }
}
