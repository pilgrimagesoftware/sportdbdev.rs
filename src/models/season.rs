//! Competition seasons.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::models::CompetitionPath;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// One season of a competition, with links to its data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Season {
    /// The `season` field.
    pub season: String,
    /// The `results` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<String>,
    /// The `fixtures` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixtures: Option<String>,
    /// The `standings` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standings: Option<String>,
    /// The `stages` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stages: Option<String>,
    /// The `flashcoreUrl` field.
    #[serde(
        rename = "flashcoreUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub flashcore_url: Option<String>,
}

#[cfg(feature = "http-client")]
impl Season {
    /// Lists a competition's seasons.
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
    /// let found = Season::list(&client, &competition).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, path: &CompetitionPath<'_>) -> Result<Vec<Self>, Error> {
        client
            .list(&[path.sport, path.country, path.competition], &[])
            .await
    }
}
