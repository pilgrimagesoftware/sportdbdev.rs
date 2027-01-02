//! Team details.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A team's country.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamCountry {
    /// The `name` field.
    pub name: String,
    /// The `slug` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

/// A player listed in a squad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SquadPlayer {
    /// The `id` field.
    pub id: String,
    /// The `slug` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The `jerseyNumber` field.
    #[serde(
        rename = "jerseyNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub jersey_number: Option<String>,
    /// The `firstName` field.
    #[serde(rename = "firstName", default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The `lastName` field.
    #[serde(rename = "lastName", default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The `position` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    /// The `countryName` field.
    #[serde(
        rename = "countryName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub country_name: Option<String>,
    /// The `countryId` field.
    #[serde(rename = "countryId", default, skip_serializing_if = "Option::is_none")]
    pub country_id: Option<i64>,
    /// The `link` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

/// The squad registered for one tournament.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Squad {
    /// The `tournamentId` field.
    #[serde(rename = "tournamentId")]
    pub tournament_id: String,
    /// The `tournamentType` field.
    #[serde(
        rename = "tournamentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_type: Option<String>,
    /// The `players` field.
    #[serde(default)]
    pub players: Vec<SquadPlayer>,
}

/// A team with its squads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    /// The `id` field.
    pub id: String,
    /// The `slug` field.
    pub slug: String,
    /// The `teamName` field.
    #[serde(rename = "teamName")]
    pub team_name: String,
    /// The `teamLogo` field.
    #[serde(rename = "teamLogo", default, skip_serializing_if = "Option::is_none")]
    pub team_logo: Option<String>,
    /// The `teamClass` field.
    #[serde(rename = "teamClass", default, skip_serializing_if = "Option::is_none")]
    pub team_class: Option<String>,
    /// The `stadiumName` field.
    #[serde(
        rename = "stadiumName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stadium_name: Option<String>,
    /// The `stadiumCapacity` field.
    #[serde(
        rename = "stadiumCapacity",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stadium_capacity: Option<i64>,
    /// The `country` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<TeamCountry>,
    /// The `squad` field.
    #[serde(default)]
    pub squad: Vec<Squad>,
}

#[cfg(feature = "http-client")]
impl Team {
    /// Gets a team by slug and ID.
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
    /// let found = Team::get(&client, "arsenal", "hA1Zm19f").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, slug: &str, id: &str) -> Result<Self, Error> {
        client.get(&[constants::TEAM_SEGMENT, slug, id], &[]).await
    }
}
