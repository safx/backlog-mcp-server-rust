use crate::models::Comment;
use backlog_api_core::{Error as ApiError, IntoRequest};
use backlog_core::{Error as CoreError, IssueIdOrKey};
use derive_builder::Builder;
use serde::Serialize;
use std::{fmt, str::FromStr};

/// Response type for getting a list of comments
pub type GetCommentListResponse = Vec<Comment>;

/// Specifies the sort order for listing comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentOrder {
    /// Sorts comments in ascending order (oldest first).
    Asc,
    /// Sorts comments in descending order (newest first).
    Desc,
}

impl fmt::Display for CommentOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Asc => f.write_str("asc"),
            Self::Desc => f.write_str("desc"),
        }
    }
}

impl FromStr for CommentOrder {
    type Err = CoreError;

    /// Parses the sort direction without regard to ASCII case.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidParameter`] for any direction other than `asc` or `desc`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("asc") {
            Ok(Self::Asc)
        } else if s.eq_ignore_ascii_case("desc") {
            Ok(Self::Desc)
        } else {
            Err(CoreError::InvalidParameter("CommentOrder".to_owned()))
        }
    }
}

/// Comment range and ordering for an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Builder, Serialize)]
#[serde(rename_all = "camelCase")]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct GetCommentListParams {
    /// Issue ID or key used in the request path.
    #[builder(setter(into))]
    #[serde(skip)]
    pub issue_id_or_key: IssueIdOrKey,
    /// Lower bound on comment IDs.
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_id: Option<u64>,
    /// Upper bound on comment IDs.
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_id: Option<u64>,
    /// Number of results to request.
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u8>,
    /// Sort direction for the results.
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<CommentOrder>,
}

impl GetCommentListParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> GetCommentListParamsBuilder {
        GetCommentListParamsBuilder::default()
    }
}

impl IntoRequest for GetCommentListParams {
    fn path(&self) -> String {
        format!("/api/v2/issues/{}/comments", self.issue_id_or_key)
    }

    fn to_query(&self) -> impl Serialize {
        self
    }
}
