//! Match lineups.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::models::OneOrMany;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A player in a lineup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineupPlayer {
    /// The `participantId` field.
    #[serde(rename = "participantId")]
    pub participant_id: String,
    /// The `participantName` field.
    #[serde(rename = "participantName")]
    pub participant_name: String,
    /// The `participantSurname` field.
    #[serde(
        rename = "participantSurname",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_surname: Option<String>,
    /// The `participantNumber` field.
    #[serde(
        rename = "participantNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_number: Option<String>,
    /// The `participantGender` field.
    #[serde(
        rename = "participantGender",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_gender: Option<String>,
    /// The `participantUrl` field.
    #[serde(
        rename = "participantUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_url: Option<String>,
    /// The `participantCountry` field.
    #[serde(
        rename = "participantCountry",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_country: Option<String>,
    /// The `participantCountryId` field.
    #[serde(
        rename = "participantCountryId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_country_id: Option<String>,
    /// The `participantRating` field.
    #[serde(
        rename = "participantRating",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_rating: Option<String>,
    /// The `participantRatingRank` field.
    #[serde(
        rename = "participantRatingRank",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_rating_rank: Option<String>,
    /// The `participantImage` field.
    #[serde(
        rename = "participantImage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image: Option<String>,
    /// The `participantImageVariant42` field.
    #[serde(
        rename = "participantImageVariant42",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image_variant42: Option<String>,
    /// The `participantImageVariant72` field.
    #[serde(
        rename = "participantImageVariant72",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image_variant72: Option<String>,
    /// The `participantImageVariant84` field.
    #[serde(
        rename = "participantImageVariant84",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image_variant84: Option<String>,
    /// The `participantImageVariant108` field.
    #[serde(
        rename = "participantImageVariant108",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image_variant108: Option<String>,
    /// The `participantImageVariant126` field.
    #[serde(
        rename = "participantImageVariant126",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_image_variant126: Option<String>,
    /// The `participantSpecialPosition` field.
    #[serde(
        rename = "participantSpecialPosition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_special_position: Option<String>,
    /// The `participantSpecialPositionName` field.
    #[serde(
        rename = "participantSpecialPositionName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_special_position_name: Option<String>,
    /// The `positionId` field.
    #[serde(
        rename = "positionId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub position_id: Option<String>,
    /// The `positionKey` field.
    #[serde(
        rename = "positionKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub position_key: Option<String>,
    /// The `playerType` field.
    #[serde(
        rename = "playerType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub player_type: Option<String>,
    /// The `rowIndex` field.
    #[serde(rename = "rowIndex", default, skip_serializing_if = "Option::is_none")]
    pub row_index: Option<String>,
    /// The `formation` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formation: Option<String>,
    /// The `homeTeamRating` field.
    #[serde(
        rename = "homeTeamRating",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_team_rating: Option<String>,
    /// The `awayTeamRating` field.
    #[serde(
        rename = "awayTeamRating",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_team_rating: Option<String>,
    /// The `lineupIncident` field.
    #[serde(
        rename = "lineupIncident",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub lineup_incident: Option<OneOrMany>,
    /// The `incidentTooltip` field.
    #[serde(
        rename = "incidentTooltip",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_tooltip: Option<OneOrMany>,
    /// The `incidentTypeName` field.
    #[serde(
        rename = "incidentTypeName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_type_name: Option<OneOrMany>,
    /// The `incidentUrl` field.
    #[serde(
        rename = "incidentUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_url: Option<String>,
    /// The `incidentEventTime` field.
    #[serde(
        rename = "incidentEventTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_event_time: Option<String>,
}

/// A lineup section, such as the starting players.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineupGroup {
    /// The `group` field.
    pub group: String,
    /// The `home` field.
    #[serde(default)]
    pub home: Vec<LineupPlayer>,
    /// The `away` field.
    #[serde(default)]
    pub away: Vec<LineupPlayer>,
}

#[cfg(feature = "http-client")]
impl LineupGroup {
    /// Lists a match's lineup sections.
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
    /// let found = LineupGroup::list(&client, "196EkBPwrD").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, match_id: &str) -> Result<Vec<Self>, Error> {
        let segments = [
            constants::MATCH_SEGMENT,
            match_id,
            constants::LINEUPS_SEGMENT,
        ];

        client.list(&segments, &[]).await
    }
}
