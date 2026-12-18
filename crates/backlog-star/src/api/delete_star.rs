use super::STARS_PATH;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::StarId;
use serde::Serialize;

/// Parameters for deleting a star.
///
/// Corresponds to `DELETE /api/v2/stars/:starId`.
#[derive(Debug, Clone)]
pub struct DeleteStarParams {
    /// ID of the star to remove.
    pub star_id: StarId,
}

impl DeleteStarParams {
    /// Identifies a star by its own ID.
    pub fn new(star_id: impl Into<StarId>) -> Self {
        Self {
            star_id: star_id.into(),
        }
    }
}

impl IntoRequest for DeleteStarParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!("{STARS_PATH}/{}", self.star_id)
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::new()
    }
}
