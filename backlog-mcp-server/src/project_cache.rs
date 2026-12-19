use crate::error::Result;
use backlog_api_client::backlog_project::GetProjectDetailParams;
use backlog_api_client::client::BacklogApiClient;
use backlog_core::identifier::ProjectId;
use backlog_core::{ProjectIdOrKey, ProjectKey};
use backlog_domain_models::Project;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug)]
struct CacheEntry {
    project: Arc<Project>,
    cached_at: Instant,
}

/// Cache configuration
#[derive(Debug, Clone, Default)]
pub struct CacheConfig {
    /// Cache TTL (time to live)
    pub ttl: Option<Duration>,
    /// Maximum cache size
    pub max_size: Option<usize>,
}

/// Both indexes and the eviction order change together under one lock.
#[derive(Debug, Default)]
struct CacheState {
    by_id: HashMap<ProjectId, CacheEntry>,
    by_key: HashMap<ProjectKey, ProjectId>,
    access_order: Vec<ProjectId>,
}

impl CacheState {
    fn remove(&mut self, id: ProjectId) {
        if let Some(entry) = self.by_id.remove(&id) {
            self.by_key.remove(&entry.project.project_key);
            self.access_order.retain(|&other| other != id);
        }
    }

    fn insert(&mut self, project: Arc<Project>, max_size: Option<usize>) {
        if max_size == Some(0) {
            return;
        }

        // A rename or a reassigned key replaces its old mapping before counting capacity.
        let id = project.id;
        self.remove(id);
        if let Some(&previous) = self.by_key.get(&project.project_key) {
            self.remove(previous);
        }
        if max_size == Some(self.by_id.len())
            && let Some(&oldest) = self.access_order.first()
        {
            self.remove(oldest);
        }

        self.by_key.insert(project.project_key.clone(), id);
        self.by_id.insert(
            id,
            CacheEntry {
                project,
                cached_at: Instant::now(),
            },
        );
        self.access_order.push(id);
    }

    fn get(&mut self, id: ProjectId, ttl: Option<Duration>) -> Option<Arc<Project>> {
        let entry = self.by_id.get(&id)?;
        if ttl.is_some_and(|ttl| entry.cached_at.elapsed() > ttl) {
            self.remove(id);
            return None;
        }

        self.access_order.retain(|&other| other != id);
        self.access_order.push(id);
        Some(Arc::clone(&entry.project))
    }
}

/// Manages project information cache
#[derive(Debug, Clone, Default)]
pub struct ProjectCacheManager {
    state: Arc<Mutex<CacheState>>,
    config: CacheConfig,
}

impl ProjectCacheManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config(config: CacheConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub async fn cache_project(&self, project: Project) {
        self.insert(Arc::new(project)).await;
    }

    async fn insert(&self, project: Arc<Project>) {
        self.state
            .lock()
            .await
            .insert(project, self.config.max_size);
    }

    pub async fn get_from_cache_by_id(&self, id: &ProjectId) -> Option<Arc<Project>> {
        self.state.lock().await.get(*id, self.config.ttl)
    }

    pub async fn get_from_cache_by_key(&self, key: &ProjectKey) -> Option<Arc<Project>> {
        let mut state = self.state.lock().await;
        let id = *state.by_key.get(key)?;
        state.get(id, self.config.ttl)
    }

    pub async fn get_by_id(
        &self,
        id: &ProjectId,
        client: &BacklogApiClient,
    ) -> Result<Arc<Project>> {
        if let Some(project) = self.get_from_cache_by_id(id).await {
            return Ok(project);
        }
        self.fetch(ProjectIdOrKey::Id(*id), client).await
    }

    pub async fn get_by_key(
        &self,
        key: &ProjectKey,
        client: &BacklogApiClient,
    ) -> Result<Arc<Project>> {
        if let Some(project) = self.get_from_cache_by_key(key).await {
            return Ok(project);
        }
        self.fetch(ProjectIdOrKey::Key(key.clone()), client).await
    }

    async fn fetch(
        &self,
        id_or_key: ProjectIdOrKey,
        client: &BacklogApiClient,
    ) -> Result<Arc<Project>> {
        let params = GetProjectDetailParams::new(id_or_key);
        let project = Arc::new(client.project().get_project(params).await?);
        self.insert(Arc::clone(&project)).await;
        Ok(project)
    }

    pub async fn resolve(
        &self,
        id_or_key: &ProjectIdOrKey,
        client: &BacklogApiClient,
    ) -> Result<Arc<Project>> {
        match id_or_key {
            ProjectIdOrKey::Id(id) | ProjectIdOrKey::EitherIdOrKey(id, _) => {
                self.get_by_id(id, client).await
            }
            ProjectIdOrKey::Key(key) => self.get_by_key(key, client).await,
        }
    }

    pub async fn clear(&self) {
        *self.state.lock().await = CacheState::default();
    }

    pub async fn size(&self) -> usize {
        self.state.lock().await.by_id.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_api_client::client::BacklogApiClient;
    use backlog_core::identifier::{Identifier, ProjectId};
    use backlog_core::{ProjectIdOrKey, ProjectKey};
    use backlog_domain_models::Project;
    use std::str::FromStr;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers};

    fn create_test_project(id: u32, key: &str) -> Project {
        Project {
            id: ProjectId::new(id),
            project_key: ProjectKey::from_str(key).unwrap(),
            name: format!("Test Project {id}"),
            chart_enabled: false,
            subtasking_enabled: false,
            project_leader_can_edit_project_leader: false,
            use_wiki: false,
            use_file_sharing: false,
            use_wiki_tree_view: false,
            use_original_image_size_at_wiki: false,
            text_formatting_rule: backlog_core::TextFormattingRule::Markdown,
            archived: false,
            display_order: 0,
            use_dev_attributes: false,
        }
    }

    fn create_test_client(base_url: &str) -> BacklogApiClient {
        BacklogApiClient::new(base_url).unwrap()
    }

    #[tokio::test]
    async fn test_cache_and_retrieve_by_id() {
        let cache = ProjectCacheManager::new();
        let project = create_test_project(123, "TEST_PROJ");
        let project_id = project.id;

        cache.cache_project(project.clone()).await;

        // IDで取得（キャッシュから）
        let cached = cache.get_from_cache_by_id(&project_id).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, project_id);
    }

    #[tokio::test]
    async fn test_cache_and_retrieve_by_key() {
        let cache = ProjectCacheManager::new();
        let project = create_test_project(456, "ANOTHER_PROJ");
        let project_key = project.project_key.clone();

        cache.cache_project(project.clone()).await;

        // Keyで取得（キャッシュから）
        let cached = cache.get_from_cache_by_key(&project_key).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().project_key, project_key);
    }

    #[tokio::test]
    async fn test_bidirectional_cache() {
        let cache = ProjectCacheManager::new();
        let project = create_test_project(789, "BIDIRECT_PROJ");
        let project_id = project.id;
        let project_key = project.project_key.clone();

        cache.cache_project(project.clone()).await;

        let by_id = cache.get_from_cache_by_id(&project_id).await;
        let by_key = cache.get_from_cache_by_key(&project_key).await;

        assert!(by_id.is_some());
        assert!(by_key.is_some());
        assert_eq!(by_id.unwrap().id, by_key.unwrap().id);
    }

    #[tokio::test]
    async fn test_get_by_id_with_api_call() {
        let mock_server = MockServer::start().await;
        let cache = ProjectCacheManager::new();
        let client = create_test_client(&mock_server.uri());
        let project_id = ProjectId::new(999);

        Mock::given(matchers::method("GET"))
            .and(matchers::path("/api/v2/projects/999"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 999,
                "projectKey": "API_PROJ",
                "name": "API Project",
                "chartEnabled": false,
                "subtaskingEnabled": false,
                "projectLeaderCanEditProjectLeader": false,
                "useWiki": false,
                "useFileSharing": false,
                "useWikiTreeView": false,
                "useOriginalImageSizeAtWiki": false,
                "textFormattingRule": "markdown",
                "archived": false,
                "displayOrder": 0,
                "useDevAttributes": false
            })))
            .mount(&mock_server)
            .await;

        let result = cache.get_by_id(&project_id, &client).await;
        assert!(result.is_ok());
        let project = result.unwrap();
        assert_eq!(project.id, project_id);
        assert_eq!(project.project_key.as_ref(), "API_PROJ");

        let cached = cache.get_from_cache_by_id(&project_id).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, project_id);
    }

    #[tokio::test]
    async fn test_get_by_key_with_api_call() {
        let mock_server = MockServer::start().await;
        let cache = ProjectCacheManager::new();
        let client = create_test_client(&mock_server.uri());
        let project_key = ProjectKey::from_str("KEY_PROJ").unwrap();

        Mock::given(matchers::method("GET"))
            .and(matchers::path("/api/v2/projects/KEY_PROJ"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": 1234,
                "projectKey": "KEY_PROJ",
                "name": "Key Project",
                "chartEnabled": false,
                "subtaskingEnabled": false,
                "projectLeaderCanEditProjectLeader": false,
                "useWiki": false,
                "useFileSharing": false,
                "useWikiTreeView": false,
                "useOriginalImageSizeAtWiki": false,
                "textFormattingRule": "markdown",
                "archived": false,
                "displayOrder": 0,
                "useDevAttributes": false
            })))
            .mount(&mock_server)
            .await;

        let result = cache.get_by_key(&project_key, &client).await;
        assert!(result.is_ok());
        let project = result.unwrap();
        assert_eq!(project.project_key, project_key);
        assert_eq!(project.id.value(), 1234);

        let cached = cache.get_from_cache_by_key(&project_key).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().project_key, project_key);
    }

    #[tokio::test]
    async fn test_cache_not_found() {
        let cache = ProjectCacheManager::new();
        let project_id = ProjectId::new(99999);
        let project_key = ProjectKey::from_str("NOTFOUND").unwrap();

        let by_id = cache.get_from_cache_by_id(&project_id).await;
        let by_key = cache.get_from_cache_by_key(&project_key).await;

        assert!(by_id.is_none());
        assert!(by_key.is_none());
    }

    #[tokio::test]
    async fn test_resolve_project_id_or_key() {
        let mock_server = MockServer::start().await;
        let cache = ProjectCacheManager::new();
        let client = create_test_client(&mock_server.uri());

        let project = create_test_project(5555, "RESOLVE_PROJ");
        cache.cache_project(project.clone()).await;

        let id_or_key = ProjectIdOrKey::Id(ProjectId::new(5555));
        let result = cache.resolve(&id_or_key, &client).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().id.value(), 5555);

        let id_or_key = ProjectIdOrKey::Key(ProjectKey::from_str("RESOLVE_PROJ").unwrap());
        let result = cache.resolve(&id_or_key, &client).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().project_key.as_ref(), "RESOLVE_PROJ");

        let id_or_key = ProjectIdOrKey::EitherIdOrKey(
            ProjectId::new(5555),
            ProjectKey::from_str("RESOLVE_PROJ").unwrap(),
        );
        let result = cache.resolve(&id_or_key, &client).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().id.value(), 5555);
    }

    #[tokio::test]
    async fn test_concurrent_access() {
        use std::sync::Arc;
        use tokio::task::JoinSet;

        let cache = Arc::new(ProjectCacheManager::new());
        let mut tasks = JoinSet::new();

        for i in 0..10 {
            let cache_clone = cache.clone();
            tasks.spawn(async move {
                let project = create_test_project(i, &format!("CONCURRENT_{i}"));
                cache_clone.cache_project(project).await;
            });
        }

        while let Some(result) = tasks.join_next().await {
            result.unwrap();
        }

        for i in 0..10 {
            let project_id = ProjectId::new(i);
            let cached = cache.get_from_cache_by_id(&project_id).await;
            assert!(cached.is_some());
            assert_eq!(cached.unwrap().id.value(), i);
        }
    }

    #[tokio::test]
    async fn test_cache_with_ttl() {
        use std::time::Duration;
        use tokio::time;

        let config = CacheConfig {
            ttl: Some(Duration::from_millis(100)),
            max_size: None,
        };
        let cache = ProjectCacheManager::with_config(config);
        let project = create_test_project(111, "TTL_PROJ");
        let project_id = project.id;

        cache.cache_project(project.clone()).await;

        let cached = cache.get_from_cache_by_id(&project_id).await;
        assert!(cached.is_some());

        time::sleep(Duration::from_millis(150)).await;

        let expired = cache.get_from_cache_by_id(&project_id).await;
        assert!(expired.is_none());

        cache
            .cache_project(create_test_project(111, "REFRESHED"))
            .await;
        assert!(
            cache
                .get_from_cache_by_key(&project.project_key)
                .await
                .is_none()
        );
        assert!(cache.get_from_cache_by_id(&project_id).await.is_some());
    }

    #[tokio::test]
    async fn refreshing_at_capacity_keeps_other_projects() {
        let cache = ProjectCacheManager::with_config(CacheConfig {
            ttl: None,
            max_size: Some(2),
        });
        cache.cache_project(create_test_project(1, "FIRST")).await;
        cache.cache_project(create_test_project(2, "SECOND")).await;
        cache.cache_project(create_test_project(2, "SECOND")).await;

        let first = ProjectKey::from_str("FIRST").unwrap();
        assert!(cache.get_from_cache_by_key(&first).await.is_some());
        cache.cache_project(create_test_project(3, "THIRD")).await;
        assert!(
            cache
                .get_from_cache_by_id(&ProjectId::new(2))
                .await
                .is_none()
        );
        assert!(cache.get_from_cache_by_key(&first).await.is_some());
    }

    #[tokio::test]
    async fn renaming_a_project_removes_the_old_key() {
        let cache = ProjectCacheManager::new();
        cache.cache_project(create_test_project(1, "OLD")).await;
        cache.cache_project(create_test_project(1, "NEW")).await;

        let old = ProjectKey::from_str("OLD").unwrap();
        assert!(cache.get_from_cache_by_key(&old).await.is_none());
        let project = cache
            .get_from_cache_by_id(&ProjectId::new(1))
            .await
            .unwrap();
        assert_eq!(project.project_key.as_ref(), "NEW");
    }

    #[tokio::test]
    async fn reassigning_a_key_removes_the_old_id() {
        let cache = ProjectCacheManager::new();
        cache.cache_project(create_test_project(1, "SHARED")).await;
        cache.cache_project(create_test_project(2, "SHARED")).await;

        assert!(
            cache
                .get_from_cache_by_id(&ProjectId::new(1))
                .await
                .is_none()
        );
        let key = ProjectKey::from_str("SHARED").unwrap();
        assert_eq!(
            cache.get_from_cache_by_key(&key).await.unwrap().id,
            ProjectId::new(2)
        );
    }

    #[tokio::test]
    async fn zero_capacity_disables_caching() {
        let cache = ProjectCacheManager::with_config(CacheConfig {
            ttl: None,
            max_size: Some(0),
        });
        cache.cache_project(create_test_project(1, "FIRST")).await;
        assert_eq!(cache.size().await, 0);
    }

    #[tokio::test]
    async fn test_cache_with_max_size() {
        let config = CacheConfig {
            ttl: None,
            max_size: Some(3),
        };
        let cache = ProjectCacheManager::with_config(config);

        for i in 0..3 {
            let project = create_test_project(i, &format!("SIZE_{i}"));
            cache.cache_project(project).await;
        }

        for i in 0..3 {
            let project_id = ProjectId::new(i);
            let cached = cache.get_from_cache_by_id(&project_id).await;
            assert!(cached.is_some());
        }

        let project = create_test_project(3, "SIZE_3");
        cache.cache_project(project).await;

        let oldest = cache.get_from_cache_by_id(&ProjectId::new(0)).await;
        assert!(oldest.is_none());

        let newest = cache.get_from_cache_by_id(&ProjectId::new(3)).await;
        assert!(newest.is_some());
    }

    #[tokio::test]
    async fn test_clear_cache() {
        let cache = ProjectCacheManager::new();

        for i in 0..5 {
            let project = create_test_project(i, &format!("CLEAR_{i}"));
            cache.cache_project(project).await;
        }

        // キャッシュをクリア
        cache.clear().await;

        for i in 0..5 {
            let project_id = ProjectId::new(i);
            let cached = cache.get_from_cache_by_id(&project_id).await;
            assert!(cached.is_none());
        }
    }

    #[tokio::test]
    async fn test_cache_size() {
        let cache = ProjectCacheManager::new();

        assert_eq!(cache.size().await, 0);

        for i in 0..3 {
            let project = create_test_project(i, &format!("SIZE_TEST_{i}"));
            cache.cache_project(project).await;
        }

        assert_eq!(cache.size().await, 3);

        cache.clear().await;
        assert_eq!(cache.size().await, 0);
    }
}
