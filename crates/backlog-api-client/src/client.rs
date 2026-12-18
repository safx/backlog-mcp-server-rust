use backlog_api_core::Result;
use backlog_client::Client;

/// Entry point for the Backlog APIs enabled by this crate's features.
///
/// Each domain client keeps the credentials configured when it was created
/// and can be used independently of this client.
pub struct BacklogApiClient {
    client: Client,
}

macro_rules! api_accessor {
    ($feature:literal, $method:ident, $api:ident) => {
        #[cfg(feature = $feature)]
        #[doc = concat!("Available with the `", $feature, "` feature.")]
        pub fn $method(&self) -> $crate::$api {
            $crate::$api::new(self.client.clone())
        }
    };
}

impl BacklogApiClient {
    /// Creates a client for a Backlog space.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Url`](crate::ApiError::Url) if the base URL cannot
    /// be parsed, or [`ApiError::Http`](crate::ApiError::Http) if HTTP client
    /// initialization fails.
    pub fn new(base_url: &str) -> Result<Self> {
        Ok(Self {
            client: Client::new(base_url)?,
        })
    }

    /// Sets the bearer token sent in the `Authorization` header.
    pub fn with_auth_token(mut self, token: impl Into<String>) -> Self {
        self.client = self.client.with_auth_token(token);
        self
    }

    /// Sets the API key sent in the `Backlog-API-Key` header.
    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.client = self.client.with_api_key(key);
        self
    }

    api_accessor!("issue", issue, IssueApi);
    api_accessor!("project", project, ProjectApi);
    api_accessor!("space", space, SpaceApi);
    api_accessor!("user", user, UserApi);
    api_accessor!("document", document, DocumentApi);
    api_accessor!("git", git, GitApi);
    api_accessor!("file", file, FileApi);
    api_accessor!("wiki", wiki, WikiApi);
    api_accessor!("activity", activity, ActivityApi);
    api_accessor!("team", team, TeamApi);
    api_accessor!("star", star, StarApi);
    api_accessor!("rate-limit", rate_limit, RateLimitApi);
    api_accessor!("watching", watching, WatchingApi);
    api_accessor!("webhook", webhook, WebhookApi);
}
