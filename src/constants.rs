//! Crate-wide constants.

/// Default base URL; `api/flashscore/` and the route are appended to it.
#[cfg(feature = "http-client")]
pub const API_BASE_URL: &str = "https://api.sportdb.dev/";

#[cfg(feature = "http-client")]
mod http {
    use std::time::Duration;

    pub(crate) const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
    pub(crate) const API_KEY_HEADER: &str = "X-API-Key";
    pub(crate) const USER_AGENT: &str = concat!("sportdbdev-rs/", env!("CARGO_PKG_VERSION"));

    pub(crate) const PATH_PREFIX: [&str; 2] = ["api", "flashscore"];
    pub(crate) const SPORTS_PATH: &str = "sports";
    pub(crate) const STANDINGS_SEGMENT: &str = "standings";
    pub(crate) const FIXTURES_SEGMENT: &str = "fixtures";
    pub(crate) const RESULTS_SEGMENT: &str = "results";
    pub(crate) const LIVE_SEGMENT: &str = "live";
    pub(crate) const ODDS_SEGMENT: &str = "odds";
    pub(crate) const MATCH_SEGMENT: &str = "match";
    pub(crate) const DETAILS_SEGMENT: &str = "details";
    pub(crate) const STATS_SEGMENT: &str = "stats";
    pub(crate) const LINEUPS_SEGMENT: &str = "lineups";
    pub(crate) const TEAM_SEGMENT: &str = "team";
    pub(crate) const PLAYER_SEGMENT: &str = "player";
    pub(crate) const SEARCH_SEGMENT: &str = "search";

    pub(crate) const PAGE_QUERY: &str = "page";
    pub(crate) const OFFSET_QUERY: &str = "offset";
    pub(crate) const TZ_QUERY: &str = "tz";
    pub(crate) const SEARCH_QUERY: &str = "q";
    pub(crate) const TYPE_QUERY: &str = "type";

    /// How much of an error body is kept in [`crate::Error::Api`].
    pub(crate) const MESSAGE_LIMIT: usize = 200;
}

#[cfg(feature = "http-client")]
pub(crate) use http::*;
