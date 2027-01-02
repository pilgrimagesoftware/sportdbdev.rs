//! The API client.

use std::fmt;

use reqwest::{header::HeaderValue, redirect::Policy, StatusCode};
use serde::de::DeserializeOwned;
use url::Url;

use crate::{constants, Error};

/// A sportdb.dev client bound to one API key.
///
/// The key is always supplied by the caller; the library never reads the
/// environment. Redirects are not followed, so the key is never forwarded to
/// another host.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), sportdbdev::Error> {
/// let client = sportdbdev::Client::new("your-api-key")?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: Url,
    key: HeaderValue,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Creates a client for the public API.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApiKey`] if the key is empty or has characters other
    /// than printable ASCII.
    pub fn new(api_key: impl AsRef<str>) -> Result<Self, Error> {
        Self::with_base_url(api_key, constants::API_BASE_URL)
    }

    /// Creates a client for another server, such as a local mock. The URL is
    /// the part before `api/flashscore/`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApiKey`] for a bad key, [`Error::Url`] for a bad URL.
    pub fn with_base_url(api_key: impl AsRef<str>, base_url: &str) -> Result<Self, Error> {
        let key = api_key.as_ref();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::InvalidApiKey);
        }
        let mut key = HeaderValue::from_str(key).map_err(|_| Error::InvalidApiKey)?;
        key.set_sensitive(true);

        let base = Url::parse(base_url).map_err(|e| Error::Url(e.to_string()))?;
        if base.cannot_be_a_base() {
            return Err(Error::Url("URL cannot have a path".to_owned()));
        }

        let http = reqwest::Client::builder()
            .user_agent(constants::USER_AGENT)
            .timeout(constants::REQUEST_TIMEOUT)
            .redirect(Policy::none())
            .build()?;

        Ok(Self { http, base, key })
    }

    /// Builds a route URL. Each segment is percent-encoded, so a caller's
    /// value cannot add path levels or a query.
    fn url(&self, segments: &[&str], query: &[(&str, &str)]) -> Result<Url, Error> {
        // `url` drops dot segments, which would silently change the route.
        if segments.iter().any(|s| matches!(*s, "" | "." | "..")) {
            return Err(Error::Url("empty or dot path segment".to_owned()));
        }

        let mut url = self.base.clone();
        if let Ok(mut path) = url.path_segments_mut() {
            path.pop_if_empty()
                .extend(constants::PATH_PREFIX)
                .extend(segments);
        }
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }

        Ok(url)
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        query: &[(&str, &str)],
    ) -> Result<T, Error> {
        let response = self
            .http
            .get(self.url(segments, query)?)
            .header(constants::API_KEY_HEADER, self.key.clone())
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;

        match status {
            StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
            StatusCode::UNAUTHORIZED => Err(Error::InvalidApiKey),
            s if !s.is_success() => Err(Error::Api {
                status: s.as_u16(),
                message: body.chars().take(constants::MESSAGE_LIMIT).collect(),
            }),
            _ => Ok(serde_json::from_str(&body)?),
        }
    }

    /// Like [`Client::get`] for arrays; the API sends `null` past the last page.
    pub(crate) async fn list<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        query: &[(&str, &str)],
    ) -> Result<Vec<T>, Error> {
        let items: Option<Vec<T>> = self.get(segments, query).await?;

        Ok(items.unwrap_or_default())
    }
}
