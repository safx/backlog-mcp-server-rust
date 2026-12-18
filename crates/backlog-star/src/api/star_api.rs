use backlog_client::Client;

#[cfg(feature = "writable")]
use backlog_api_core::Result;

/// Client for stars. Enable `writable` to add and remove them.
#[derive(Debug)]
pub struct StarApi(#[cfg_attr(not(feature = "writable"), allow(dead_code))] Client);

impl StarApi {
    /// Uses the configured Backlog client for star requests.
    pub fn new(client: impl Into<Client>) -> Self {
        Self(client.into())
    }

    /// Adds a star with `POST /api/v2/stars`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response status is not 204.
    ///
    /// # Example
    /// ```no_run
    /// use backlog_star::{AddStarParams, StarApi};
    ///
    /// # async fn example(api: StarApi) -> backlog_api_core::Result<()> {
    /// api.add_star(AddStarParams::issue(123)).await?;
    /// api.add_star(AddStarParams::wiki(456)).await?;
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "writable")]
    pub async fn add_star(&self, params: super::AddStarParams) -> Result<()> {
        self.0.execute_no_content(params).await
    }

    /// Removes a star with `DELETE /api/v2/stars/:starId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response status is not 204.
    #[cfg(feature = "writable")]
    pub async fn delete_star(&self, params: super::DeleteStarParams) -> Result<()> {
        self.0.execute_no_content(params).await
    }
}
