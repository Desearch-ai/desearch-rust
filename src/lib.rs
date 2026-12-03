//! An asynchronous client for the Desearch web Search API.
//!
//! ```no_run
//! use desearch::{Client, SearchRequest};
//!
//! # async fn search() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Client::new(&std::env::var("DESEARCH_API_KEY")?)?;
//! let response = client.search(&SearchRequest::new("Rust ownership guide")).await?;
//! println!("{} results, {} billable units", response.results.len(), response.usage_count);
//! # Ok(())
//! # }
//! ```

mod search;

use std::{fmt, time::Duration};

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
pub use search::{
    SearchMeta, SearchMode, SearchRequest, SearchResponse, SearchResult, SearchSummary,
    SummaryCitation,
};

const SEARCH_URL: &str = "https://api.desearch.ai/search";
const USER_AGENT: &str = concat!("desearch-rust/", env!("CARGO_PKG_VERSION"));
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// A reusable Search API client. Clones share its connection pool.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
}

impl Client {
    /// Creates a client with a raw Desearch API key and a 30-second timeout.
    pub fn new(api_key: &str) -> Result<Self, Error> {
        Self::with_timeout(api_key, DEFAULT_TIMEOUT)
    }

    /// Creates a client with a timeout covering the request and the response body.
    pub fn with_timeout(api_key: &str, timeout: Duration) -> Result<Self, Error> {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization(api_key)?);

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent(USER_AGENT)
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|_| Error::ClientConfiguration)?;
        Ok(Self { http })
    }

    /// Sends one nonstreaming search request and decodes its results and billing fields.
    pub async fn search(&self, request: &SearchRequest) -> Result<SearchResponse, Error> {
        self.search_at(SEARCH_URL, request).await
    }

    async fn search_at(
        &self,
        endpoint: &str,
        request: &SearchRequest,
    ) -> Result<SearchResponse, Error> {
        let response = self
            .http
            .post(endpoint)
            .json(request)
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        match status.as_u16() {
            401 => return Err(Error::Unauthorized),
            code if !status.is_success() => return Err(Error::HttpStatus(code)),
            _ => {}
        }

        let body = response.bytes().await.map_err(transport_error)?;
        serde_json::from_slice(&body).map_err(|_| Error::Decode)
    }
}

fn authorization(api_key: &str) -> Result<HeaderValue, Error> {
    if api_key.is_empty() || !api_key.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(Error::InvalidApiKey);
    }
    let mut value = HeaderValue::from_str(api_key).map_err(|_| Error::InvalidApiKey)?;
    value.set_sensitive(true);
    Ok(value)
}

fn transport_error(error: reqwest::Error) -> Error {
    if error.is_timeout() {
        Error::Timeout
    } else {
        Error::Transport
    }
}

/// A Search API failure. Diagnostics contain only SDK messages and HTTP status codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The supplied key is empty or contains invalid characters.
    InvalidApiKey,
    /// The HTTP client could not be initialized.
    ClientConfiguration,
    /// The server rejected the key with HTTP 401.
    Unauthorized,
    /// The server returned an unsuccessful HTTP status.
    HttpStatus(u16),
    /// The request or response body exceeded the configured deadline.
    Timeout,
    /// An HTTP, DNS, TLS or connection error prevented a complete response.
    Transport,
    /// The successful response did not match the Search API JSON schema.
    Decode,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidApiKey => f.write_str("Provide a raw Desearch API key with no whitespace."),
            Self::ClientConfiguration => {
                f.write_str("Could not initialize the Search HTTP client. Check the TLS and proxy configuration.")
            }
            Self::Unauthorized => {
                f.write_str("Search returned HTTP 401. Check that your Desearch API key is valid.")
            }
            Self::HttpStatus(code) => {
                let hint = match code {
                    400 | 422 => "Check the search query and options against the Search API documentation.",
                    402 => "Check your Desearch account credits in Console.",
                    403 => "Check your API key, account access, and network access to the Search API.",
                    429 => "Check your Desearch rate limits and wait before sending another request.",
                    500..=599 => "Check the Desearch API status.",
                    _ => "Check the Search API documentation for this status.",
                };
                write!(f, "Search returned HTTP {code}. {hint}")
            }
            Self::Timeout => f.write_str("Search timed out. Check your connection or increase the timeout."),
            Self::Transport => {
                f.write_str("Search could not complete the HTTP exchange. Check your connection to api.desearch.ai.")
            }
            Self::Decode => f.write_str("Search returned a body that could not be decoded as a Search API response."),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
