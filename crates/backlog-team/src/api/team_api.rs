use crate::api::{
    GetTeamIconParams, GetTeamParams, GetTeamResponse, ListTeamsParams, ListTeamsResponse,
};
use backlog_api_core::Result;
use backlog_client::{Client, DownloadedFile};

/// Team API client for interacting with Backlog team endpoints.
pub struct TeamApi(Client);

impl TeamApi {
    /// Creates a new `TeamApi` instance.
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Gets a team and its members with `GET /api/v2/teams/:teamId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the caller lacks administrator permission (403), the team
    /// does not exist (404), or the request or response cannot be processed.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use backlog_team::api::{TeamApi, GetTeamParams};
    /// use backlog_core::id::TeamId;
    ///
    /// # async fn example(api: TeamApi) -> backlog_api_core::Result<()> {
    /// let params = GetTeamParams {
    ///     team_id: TeamId::new(123),
    /// };
    /// let team = api.get_team(params).await?;
    /// println!("{}", team.name);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_team(&self, params: GetTeamParams) -> Result<GetTeamResponse> {
        self.0.execute(params).await
    }

    /// Lists teams in the space with `GET /api/v2/teams`.
    ///
    /// # Errors
    ///
    /// Returns an error if the caller lacks administrator or project administrator
    /// permission (403), or the request or response cannot be processed.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use backlog_team::api::{TeamApi, ListTeamsParams, ListTeamsOrder};
    ///
    /// # async fn example(api: TeamApi) -> backlog_api_core::Result<()> {
    /// let params = ListTeamsParams {
    ///     order: Some(ListTeamsOrder::Asc),
    ///     count: Some(50),
    ///     ..Default::default()
    /// };
    /// let teams = api.list_teams(params).await?;
    /// for entry in teams {
    ///     println!("{} (ID {})", entry.team.name, entry.team.id);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list_teams(&self, params: ListTeamsParams) -> Result<ListTeamsResponse> {
        self.0.execute(params).await
    }

    /// Downloads the team icon with `GET /api/v2/teams/:teamId/icon`.
    ///
    /// # Errors
    ///
    /// Returns an error if access is denied (403), the team does not exist (404),
    /// or the download fails.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use backlog_team::api::{TeamApi, GetTeamIconParams};
    /// use backlog_core::id::TeamId;
    ///
    /// # async fn example(api: TeamApi) -> backlog_api_core::Result<()> {
    /// let params = GetTeamIconParams {
    ///     team_id: TeamId::new(168),
    /// };
    /// let icon = api.get_team_icon(params).await?;
    /// println!("Downloaded {} bytes", icon.bytes.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_team_icon(&self, params: GetTeamIconParams) -> Result<DownloadedFile> {
        self.0.download_file(params).await
    }
}
