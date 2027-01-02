//! Competitions.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// Identifies a competition in request paths.
///
/// `country` and `competition` are `slug:id` pairs, such as `england:198` and
/// `premier-league:dYlOSQOD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompetitionPath<'a> {
    /// Sport slug, such as `football`.
    pub sport: &'a str,
    /// Country as `slug:id`.
    pub country: &'a str,
    /// Competition as `slug:id`.
    pub competition: &'a str,
}

/// A competition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Competition {
    /// The `id` field.
    pub id: String,
    /// The `name` field.
    pub name: String,
    /// The `slug` field.
    pub slug: String,
    /// The `link` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

#[cfg(feature = "http-client")]
impl Competition {
    /// Lists a country's competitions. `country` is a `slug:id` pair.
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
    /// let found = Competition::list(&client, "football", "england:198").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, sport: &str, country: &str) -> Result<Vec<Self>, Error> {
        client.list(&[sport, country], &[]).await
    }

    /// Gets one competition from its country's list; the API has no competition
    /// detail route. Returns `None` if the country does not list it.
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
    /// let found = Competition::get(&client, &competition).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, path: &CompetitionPath<'_>) -> Result<Option<Self>, Error> {
        let found = Self::list(client, path.sport, path.country).await?;
        let wanted = path.competition;

        Ok(found
            .into_iter()
            .find(|c| wanted.split_once(':') == Some((c.slug.as_str(), c.id.as_str()))))
    }
}
