//! Countries.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A country that has competitions in a sport.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Country {
    /// The `id` field.
    pub id: i64,
    /// The `name` field.
    pub name: String,
    /// The `slug` field.
    pub slug: String,
    /// The `sportId` field.
    #[serde(rename = "sportId", default, skip_serializing_if = "Option::is_none")]
    pub sport_id: Option<i64>,
    /// The `competitions` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub competitions: Option<String>,
}

#[cfg(feature = "http-client")]
impl Country {
    /// Lists a sport's countries. `sport` is a slug such as `football`.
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
    /// let found = Country::list(&client, "football").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, sport: &str) -> Result<Vec<Self>, Error> {
        client.list(&[sport], &[]).await
    }
}
