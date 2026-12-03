use serde::{Deserialize, Serialize};

/// Search ranking mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    /// Return results sooner.
    Fast,
    /// Favor relevance. This is the API default.
    Balanced,
}

/// Options for the nonstreaming Search API. Omitted options use the API defaults.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SearchRequest {
    /// A search query of 1 to 2,000 characters.
    pub query: String,
    /// Ranking mode. Defaults to balanced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<SearchMode>,
    /// Number of results to request, either 10 (the default), 15, or 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u8>,
    /// Earliest publication date, inclusive, in YYYY-MM-DD format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Latest publication date, inclusive, in YYYY-MM-DD format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Include the best matching passage. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights: Option<bool>,
    /// Include the full page text. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_text: Option<bool>,
    /// Include a short cited answer. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<bool>,
    /// Restrict matches to these domains and their subdomains. At most 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_domains: Option<Vec<String>>,
    /// Exclude these domains and their subdomains. At most 1,200. Exclusions take precedence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_domains: Option<Vec<String>>,
}

impl SearchRequest {
    /// Creates a search request that uses the API defaults for all options.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            ..Self::default()
        }
    }
}

/// Ranked search results and the billing metadata from the response body.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    /// A cited answer when requested and available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SearchSummary>,
    pub meta: SearchMeta,
    /// The billed amount in USD.
    pub cost_usd: f64,
    /// Billable units reported by the API.
    pub usage_count: u64,
    /// The service used for billing.
    pub service: String,
    /// The billing currency.
    pub currency: String,
}

/// A ranked web page.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchResult {
    pub url: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_text: Option<String>,
}

/// A short answer and the results it cites.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchSummary {
    pub text: String,
    #[serde(default)]
    pub citations: Vec<SummaryCitation>,
}

/// A reference to a search result, numbered in the summary text.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SummaryCitation {
    pub index: u64,
    pub url: String,
    pub title: String,
}

/// Additional information about the response.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchMeta {
    #[serde(default)]
    pub notices: Vec<String>,
}
