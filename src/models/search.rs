//! Search.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// Restricts a search to one kind of result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SearchKind {
    /// Players only.
    Player,
    /// Teams only.
    Team,
    /// Competitions only.
    Competition,
}

#[cfg(feature = "http-client")]
impl SearchKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Team => "team",
            Self::Competition => "competition",
        }
    }
}

/// An ID and name pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Named {
    /// The `id` field.
    pub id: i64,
    /// The `name` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The country of a search result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchCountry {
    /// The `id` field.
    pub id: i64,
    /// The `name` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The `link` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The `images` field.
    #[serde(default)]
    pub images: Vec<String>,
}

/// A team a search result belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchTeam {
    /// The `id` field.
    pub id: String,
    /// The `name` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The `link` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The `kind` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The `participantType` field.
    #[serde(
        rename = "participantType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub participant_type: Option<Named>,
}

/// One match for a search query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    /// The `id` field.
    pub id: String,
    /// The `name` field.
    pub name: String,
    /// The `type` field.
    #[serde(rename = "type")]
    pub kind: String,
    /// The `url` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The `link` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The `gender` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<Named>,
    /// The `sport` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sport: Option<Named>,
    /// The `country` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<SearchCountry>,
    /// The `images` field.
    #[serde(default)]
    pub images: Vec<String>,
    /// Teams of a player result. Absent on some searches, empty on others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teams: Option<Vec<SearchTeam>>,
}

/// A search response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Search {
    /// The `query` field.
    pub query: String,
    /// The `results` field.
    #[serde(default)]
    pub results: Vec<SearchResult>,
}

#[cfg(feature = "http-client")]
impl Search {
    /// Searches players, teams, and competitions. `kind` narrows the results.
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
    /// let found = Search::get(&client, "saka", Some(SearchKind::Player)).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(
        client: &Client,
        query: &str,
        kind: Option<SearchKind>,
    ) -> Result<Self, Error> {
        let mut pairs = vec![(constants::SEARCH_QUERY, query)];
        if let Some(kind) = kind {
            pairs.push((constants::TYPE_QUERY, kind.as_str()));
        }

        client.get(&[constants::SEARCH_SEGMENT], &pairs).await
    }
}
