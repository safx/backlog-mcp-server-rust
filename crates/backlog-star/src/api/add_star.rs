use super::STARS_PATH;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::{CommentId, IssueId, PullRequestCommentId, PullRequestId, WikiId};
use serde::Serialize;

/// Parameters for adding a star to a resource.
///
/// # Example
/// ```
/// use backlog_star::AddStarParams;
///
/// let params = AddStarParams::comment(123, 456);
/// let form: Vec<(String, String)> = (&params).into();
/// assert_eq!(form, [("commentId".to_owned(), "456".to_owned())]);
/// ```
#[derive(Debug, Clone)]
pub struct AddStarParams {
    target: StarTarget,
}

/// The resource that receives a star.
#[derive(Debug, Clone)]
pub enum StarTarget {
    /// Star an issue
    Issue { id: IssueId },
    /// Star a comment
    Comment {
        issue_id: IssueId,
        comment_id: CommentId,
    },
    /// Star a wiki page
    Wiki { id: WikiId },
    /// Star a pull request
    PullRequest { id: PullRequestId },
    /// Star a pull request comment
    PullRequestComment { comment_id: PullRequestCommentId },
}

impl StarTarget {
    fn form_pair(&self) -> (&'static str, String) {
        match self {
            Self::Issue { id } => ("issueId", id.to_string()),
            Self::Comment { comment_id, .. } => ("commentId", comment_id.to_string()),
            Self::Wiki { id } => ("wikiId", id.to_string()),
            Self::PullRequest { id } => ("pullRequestId", id.to_string()),
            Self::PullRequestComment { comment_id } => {
                ("pullRequestCommentId", comment_id.to_string())
            }
        }
    }
}

impl AddStarParams {
    /// Creates parameters for adding a star to an issue.
    pub fn issue(id: impl Into<IssueId>) -> Self {
        Self {
            target: StarTarget::Issue { id: id.into() },
        }
    }

    /// Creates parameters for an issue comment.
    ///
    /// The target retains both IDs. The API takes only `commentId` in the form.
    pub fn comment(issue_id: impl Into<IssueId>, comment_id: impl Into<CommentId>) -> Self {
        Self {
            target: StarTarget::Comment {
                issue_id: issue_id.into(),
                comment_id: comment_id.into(),
            },
        }
    }

    /// Creates parameters for adding a star to a wiki page.
    pub fn wiki(id: impl Into<WikiId>) -> Self {
        Self {
            target: StarTarget::Wiki { id: id.into() },
        }
    }

    /// Creates parameters for adding a star to a pull request.
    pub fn pull_request(id: impl Into<PullRequestId>) -> Self {
        Self {
            target: StarTarget::PullRequest { id: id.into() },
        }
    }

    /// Creates parameters for adding a star to a pull request comment.
    pub fn pull_request_comment(comment_id: impl Into<PullRequestCommentId>) -> Self {
        Self {
            target: StarTarget::PullRequestComment {
                comment_id: comment_id.into(),
            },
        }
    }
}

impl IntoRequest for AddStarParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        STARS_PATH.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        vec![self.target.form_pair()]
    }
}

impl From<&AddStarParams> for Vec<(String, String)> {
    fn from(params: &AddStarParams) -> Self {
        let (key, value) = params.target.form_pair();
        vec![(key.to_owned(), value)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comment_target_retains_the_parent_issue_id() {
        let params = AddStarParams::comment(123, 456);
        let StarTarget::Comment {
            issue_id,
            comment_id,
        } = params.target
        else {
            panic!("expected an issue comment");
        };
        assert_eq!(issue_id, IssueId::new(123));
        assert_eq!(comment_id, CommentId::new(456));
    }
}
