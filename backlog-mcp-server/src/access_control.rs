use crate::error::Error;
use crate::project_cache::{CacheConfig, ProjectCacheManager};
use backlog_api_client::client::BacklogApiClient;
use backlog_core::identifier::ProjectId;
use backlog_core::{ProjectIdOrKey, ProjectKey};
use futures_util::{StreamExt, TryStreamExt, stream};
use std::collections::HashSet;
use std::env;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

const PROJECT_RESOLUTION_CONCURRENCY: usize = 8;

#[derive(Debug, Clone)]
pub struct AccessControl {
    allowed_projects: Option<Arc<[ProjectKey]>>,
    project_cache: Arc<ProjectCacheManager>,
}

impl AccessControl {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let projects = env::var("BACKLOG_PROJECTS").unwrap_or_default();
        Ok(Self::from_projects(&projects)?)
    }

    fn from_projects(value: &str) -> Result<Self, backlog_core::Error> {
        let keys = value
            .split(',')
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(ProjectKey::from_str)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::with_allowed_projects(
            (!keys.is_empty()).then_some(keys),
        ))
    }

    fn with_allowed_projects(keys: Option<Vec<ProjectKey>>) -> Self {
        let config = CacheConfig {
            ttl: Some(Duration::from_secs(300)),
            max_size: Some(1000),
        };
        Self {
            allowed_projects: keys.map(Into::into),
            project_cache: Arc::new(ProjectCacheManager::with_config(config)),
        }
    }

    fn denied(project: impl ToString, allowed: &[ProjectKey]) -> Error {
        Error::ProjectAccessDenied {
            project: project.to_string(),
            allowed_projects: allowed.iter().map(ToString::to_string).collect(),
        }
    }

    pub async fn check_project_access_by_id_async(
        &self,
        project_id: &ProjectId,
        client: &BacklogApiClient,
    ) -> Result<(), Error> {
        let Some(allowed_keys) = &self.allowed_projects else {
            return Ok(());
        };

        // A lookup failure must not grant access to a restricted project.
        if let Ok(project) = self.project_cache.get_by_id(project_id, client).await
            && allowed_keys.contains(&project.project_key)
        {
            return Ok(());
        }

        Err(Self::denied(project_id, allowed_keys))
    }

    pub async fn check_project_access_by_key_async(
        &self,
        project_key: &ProjectKey,
    ) -> Result<(), Error> {
        self.check_project_access_by_key(project_key)
    }

    pub async fn check_project_access_id_or_key_async(
        &self,
        project: &ProjectIdOrKey,
        client: &BacklogApiClient,
    ) -> Result<(), Error> {
        match project {
            ProjectIdOrKey::Key(key) => self.check_project_access_by_key(key),
            ProjectIdOrKey::Id(id) | ProjectIdOrKey::EitherIdOrKey(id, _) => {
                self.check_project_access_by_id_async(id, client).await
            }
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.allowed_projects.is_some()
    }

    /// Resolve the document search scope before paging through the API.
    /// An empty or unresolvable allowlist must never become an unrestricted query.
    pub(crate) async fn scope_document_projects(
        &self,
        requested: Option<Vec<ProjectId>>,
        client: &BacklogApiClient,
    ) -> Result<Option<Vec<ProjectId>>, Error> {
        if let Some(ids) = requested {
            if ids.is_empty() {
                return Err(Error::Parameter("project_ids must not be empty".into()));
            }
            for id in &ids {
                self.check_project_access_by_id_async(id, client).await?;
            }
            return Ok(Some(ids));
        }
        let Some(keys) = &self.allowed_projects else {
            return Ok(None);
        };
        let mut seen_keys = HashSet::new();
        // Keep allowlist order while limiting concurrent cold-cache requests.
        // Any resolution failure aborts the query, including partial success.
        let lookups: Vec<_> = keys
            .iter()
            .filter(|key| seen_keys.insert(*key))
            .map(|key| self.project_cache.get_by_key(key, client))
            .collect();
        let mut ids: Vec<_> = stream::iter(lookups)
            .buffered(PROJECT_RESOLUTION_CONCURRENCY)
            .map_ok(|project| project.id)
            .try_collect()
            .await?;
        let mut seen_ids = HashSet::new();
        ids.retain(|id| seen_ids.insert(*id));
        if ids.is_empty() {
            return Err(Error::Parameter(
                "No allowed projects could be resolved".into(),
            ));
        }
        Ok(Some(ids))
    }

    #[cfg(test)]
    pub(crate) fn for_test(allowed_projects: Option<Vec<ProjectKey>>) -> Self {
        Self::with_allowed_projects(allowed_projects)
    }

    pub fn project_cache(&self) -> &Arc<ProjectCacheManager> {
        &self.project_cache
    }

    /// Without an API client, an ID cannot establish membership in a key allowlist.
    pub fn check_project_access_by_id(&self, project_id: &ProjectId) -> Result<(), Error> {
        if let Some(keys) = &self.allowed_projects {
            return Err(Self::denied(project_id, keys));
        }
        Ok(())
    }

    pub fn check_project_access_by_key(&self, project_key: &ProjectKey) -> Result<(), Error> {
        if let Some(keys) = &self.allowed_projects
            && !keys.contains(project_key)
        {
            return Err(Self::denied(project_key, keys));
        }
        Ok(())
    }

    pub fn check_project_access_id_or_key(&self, project: &ProjectIdOrKey) -> Result<(), Error> {
        match project {
            ProjectIdOrKey::Key(key) => self.check_project_access_by_key(key),
            ProjectIdOrKey::Id(id) | ProjectIdOrKey::EitherIdOrKey(id, _) => {
                self.check_project_access_by_id(id)
            }
        }
    }
}

impl Default for AccessControl {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self::with_allowed_projects(None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_allowlists_do_not_restrict_keys_or_ids() {
        for value in ["", "   ", " , , "] {
            let access = AccessControl::from_projects(value).unwrap();
            assert!(!access.is_enabled());
            access
                .check_project_access_by_id(&ProjectId::new(42))
                .unwrap();
            access
                .check_project_access_by_key(&"ANY_PROJECT".parse().unwrap())
                .unwrap();
        }
    }

    #[tokio::test]
    async fn allowlist_trims_keys_and_preserves_order_in_denials() {
        let access = AccessControl::from_projects(" PROJECT_B, , PROJECT_A ,PROJECT_B, ").unwrap();
        assert!(access.is_enabled());
        for key in ["PROJECT_A", "PROJECT_B"] {
            let key = key.parse().unwrap();
            access.check_project_access_by_key(&key).unwrap();
            access
                .check_project_access_by_key_async(&key)
                .await
                .unwrap();
        }
        let key = "PROJECT_C".parse().unwrap();
        let denied = access.check_project_access_by_key(&key).unwrap_err();
        let error = access
            .check_project_access_by_key_async(&key)
            .await
            .unwrap_err();
        assert_eq!(denied.to_string(), error.to_string());
        assert!(
            matches!(error, Error::ProjectAccessDenied { project, allowed_projects }
            if project == "PROJECT_C" && allowed_projects == ["PROJECT_B", "PROJECT_A", "PROJECT_B"])
        );
    }

    #[tokio::test]
    async fn unresolvable_id_cannot_be_bypassed_with_an_allowed_key() {
        let server = wiremock::MockServer::start().await;
        let client = BacklogApiClient::new(&server.uri()).unwrap();
        let key: ProjectKey = "ALLOWED".parse().unwrap();
        let project = ProjectIdOrKey::EitherIdOrKey(ProjectId::new(42), key.clone());
        let restricted = AccessControl::for_test(Some(vec![key]));
        let open = AccessControl::for_test(None);

        assert!(
            open.check_project_access_id_or_key_async(&project, &client)
                .await
                .is_ok()
        );
        assert!(server.received_requests().await.unwrap().is_empty());
        let denied = restricted
            .check_project_access_id_or_key(&project)
            .unwrap_err();
        let error = restricted
            .check_project_access_id_or_key_async(&project, &client)
            .await
            .unwrap_err();
        assert_eq!(denied.to_string(), error.to_string());
        assert!(
            matches!(error, Error::ProjectAccessDenied { project, allowed_projects }
            if project == "42" && allowed_projects == ["ALLOWED"])
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}
