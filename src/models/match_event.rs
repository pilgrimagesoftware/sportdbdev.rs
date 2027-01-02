//! Match details and events.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::models::OneOrMany;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// An incident in a match. Fields that can carry several values are
/// [`OneOrMany`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchEvent {
    /// The `eventId` field.
    #[serde(rename = "eventId")]
    pub event_id: String,
    /// The `incidentHalf` field.
    #[serde(
        rename = "incidentHalf",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_half: Option<String>,
    /// The `incidentTime` field.
    #[serde(
        rename = "incidentTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_time: Option<String>,
    /// The `incidentAddedTime` field.
    #[serde(
        rename = "incidentAddedTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_added_time: Option<String>,
    /// The `incidentSide` field.
    #[serde(
        rename = "incidentSide",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_side: Option<String>,
    /// The `homeScore` field.
    #[serde(rename = "homeScore", default, skip_serializing_if = "Option::is_none")]
    pub home_score: Option<String>,
    /// The `awayScore` field.
    #[serde(rename = "awayScore", default, skip_serializing_if = "Option::is_none")]
    pub away_score: Option<String>,
    /// The `incidentType` field.
    #[serde(
        rename = "incidentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_type: Option<OneOrMany>,
    /// The `incidentTypeName` field.
    #[serde(
        rename = "incidentTypeName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_type_name: Option<OneOrMany>,
    /// The `incidentSubtype` field.
    #[serde(
        rename = "incidentSubtype",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_subtype: Option<String>,
    /// The `incidentSubtypeName` field.
    #[serde(
        rename = "incidentSubtypeName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_subtype_name: Option<String>,
    /// The `incidentPlayerId` field.
    #[serde(
        rename = "incidentPlayerId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_player_id: Option<OneOrMany>,
    /// The `incidentPlayerName` field.
    #[serde(
        rename = "incidentPlayerName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_player_name: Option<OneOrMany>,
    /// The `incidentPlayerUrl` field.
    #[serde(
        rename = "incidentPlayerUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_player_url: Option<OneOrMany>,
    /// The `incidentCommentary` field.
    #[serde(
        rename = "incidentCommentary",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub incident_commentary: Option<OneOrMany>,
    /// The `feedSignature` field.
    #[serde(
        rename = "feedSignature",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub feed_signature: Option<String>,
}

/// A match summary with its events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchDetails {
    /// The `homeId` field.
    #[serde(rename = "homeId")]
    pub home_id: String,
    /// The `homeSlug` field.
    #[serde(rename = "homeSlug", default, skip_serializing_if = "Option::is_none")]
    pub home_slug: Option<String>,
    /// The `homeName` field.
    #[serde(rename = "homeName", default, skip_serializing_if = "Option::is_none")]
    pub home_name: Option<String>,
    /// The `homeLogo` field.
    #[serde(rename = "homeLogo", default, skip_serializing_if = "Option::is_none")]
    pub home_logo: Option<String>,
    /// The `awayId` field.
    #[serde(rename = "awayId")]
    pub away_id: String,
    /// The `awaySlug` field.
    #[serde(rename = "awaySlug", default, skip_serializing_if = "Option::is_none")]
    pub away_slug: Option<String>,
    /// The `awayName` field.
    #[serde(rename = "awayName", default, skip_serializing_if = "Option::is_none")]
    pub away_name: Option<String>,
    /// The `awayLogo` field.
    #[serde(rename = "awayLogo", default, skip_serializing_if = "Option::is_none")]
    pub away_logo: Option<String>,
    /// The `referee` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referee: Option<String>,
    /// The `venue` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<String>,
    /// The `venueCity` field.
    #[serde(rename = "venueCity", default, skip_serializing_if = "Option::is_none")]
    pub venue_city: Option<String>,
    /// The `attendance` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attendance: Option<String>,
    /// The `capacity` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<String>,
    /// The `events` field.
    #[serde(default)]
    pub events: Vec<MatchEvent>,
}

#[cfg(feature = "http-client")]
impl MatchDetails {
    /// Gets a match's details by its event ID.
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
    /// let found = MatchDetails::get(&client, "196EkBPwrD").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, match_id: &str) -> Result<Self, Error> {
        let segments = [
            constants::MATCH_SEGMENT,
            match_id,
            constants::DETAILS_SEGMENT,
        ];

        client.get(&segments, &[]).await
    }
}
