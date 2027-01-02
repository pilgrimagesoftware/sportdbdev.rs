//! Player details.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// One career statistic. `value` keeps the wire form: integer, decimal, or null.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CareerStat {
    /// The `name` field.
    pub name: String,
    /// The `value` field.
    #[serde(default)]
    pub value: Option<serde_json::Number>,
}

/// A player's record for one season and competition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CareerEntry {
    /// The `season` field.
    pub season: String,
    /// The `teamName` field.
    #[serde(rename = "teamName", default, skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
    /// The `teamSlug` field.
    #[serde(rename = "teamSlug", default, skip_serializing_if = "Option::is_none")]
    pub team_slug: Option<String>,
    /// The `teamId` field.
    #[serde(rename = "teamId", default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
    /// The `competitionName` field.
    #[serde(
        rename = "competitionName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub competition_name: Option<String>,
    /// The `competitionSlug` field.
    #[serde(
        rename = "competitionSlug",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub competition_slug: Option<String>,
    /// The `countrySlug` field.
    #[serde(
        rename = "countrySlug",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub country_slug: Option<String>,
    /// The `countryId` field.
    #[serde(rename = "countryId", default, skip_serializing_if = "Option::is_none")]
    pub country_id: Option<String>,
    /// The `stats` field.
    #[serde(default)]
    pub stats: Vec<CareerStat>,
}

/// Career records by competition type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Careers {
    /// The `league` field.
    #[serde(default)]
    pub league: Vec<CareerEntry>,
    /// The `nationalCups` field.
    #[serde(rename = "nationalCups", default)]
    pub national_cups: Vec<CareerEntry>,
    /// The `internationalCups` field.
    #[serde(rename = "internationalCups", default)]
    pub international_cups: Vec<CareerEntry>,
    /// The `nationalTeams` field.
    #[serde(rename = "nationalTeams", default)]
    pub national_teams: Vec<CareerEntry>,
}

/// An injury spell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Injury {
    /// The `name` field.
    pub name: String,
    /// The `from` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The `until` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The `isCurrent` field.
    #[serde(rename = "isCurrent", default, skip_serializing_if = "Option::is_none")]
    pub is_current: Option<bool>,
}

/// A player profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    /// The `id` field.
    pub id: String,
    /// The `slug` field.
    pub slug: String,
    /// The `firstName` field.
    #[serde(rename = "firstName", default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The `lastName` field.
    #[serde(rename = "lastName", default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The `teamName` field.
    #[serde(rename = "teamName", default, skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
    /// The `teamSlug` field.
    #[serde(rename = "teamSlug", default, skip_serializing_if = "Option::is_none")]
    pub team_slug: Option<String>,
    /// The `teamId` field.
    #[serde(rename = "teamId", default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
    /// The `photo` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// The `position` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    /// The `dob` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dob: Option<String>,
    /// The `marketValue` field.
    #[serde(
        rename = "marketValue",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub market_value: Option<String>,
    /// The `contractExpires` field.
    #[serde(
        rename = "contractExpires",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub contract_expires: Option<String>,
    /// The `playerStatus` field.
    #[serde(
        rename = "playerStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub player_status: Option<String>,
    /// The `countryName` field.
    #[serde(
        rename = "countryName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub country_name: Option<String>,
    /// The `countrySlug` field.
    #[serde(
        rename = "countrySlug",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub country_slug: Option<String>,
    /// The `countryId` field.
    #[serde(rename = "countryId", default, skip_serializing_if = "Option::is_none")]
    pub country_id: Option<String>,
    /// The `careers` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub careers: Option<Careers>,
    /// The `injuries` field.
    #[serde(default)]
    pub injuries: Vec<Injury>,
}

#[cfg(feature = "http-client")]
impl Player {
    /// Gets a player by slug and ID.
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
    /// let found = Player::get(&client, "saka-bukayo", "vgOOdZbd").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, slug: &str, id: &str) -> Result<Self, Error> {
        client
            .get(&[constants::PLAYER_SEGMENT, slug, id], &[])
            .await
    }
}
