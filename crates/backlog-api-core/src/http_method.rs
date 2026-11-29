/// HTTP methods supported by the Backlog API
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    /// Convert to http::Method, which reqwest re-exports as reqwest::Method
    /// This is intentionally not a From implementation to keep it internal
    pub(crate) fn to_http_method(self) -> http::Method {
        match self {
            HttpMethod::Get => http::Method::GET,
            HttpMethod::Post => http::Method::POST,
            HttpMethod::Put => http::Method::PUT,
            HttpMethod::Patch => http::Method::PATCH,
            HttpMethod::Delete => http::Method::DELETE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_http_method_get() {
        assert_eq!(
            HttpMethod::Get.to_http_method(),
            http::Method::GET,
            "GET should convert correctly"
        );
    }

    #[test]
    fn test_to_http_method_post() {
        assert_eq!(
            HttpMethod::Post.to_http_method(),
            http::Method::POST,
            "POST should convert correctly"
        );
    }

    #[test]
    fn test_to_http_method_put() {
        assert_eq!(
            HttpMethod::Put.to_http_method(),
            http::Method::PUT,
            "PUT should convert correctly"
        );
    }

    #[test]
    fn test_to_http_method_patch() {
        assert_eq!(
            HttpMethod::Patch.to_http_method(),
            http::Method::PATCH,
            "PATCH should convert correctly"
        );
    }

    #[test]
    fn test_to_http_method_delete() {
        assert_eq!(
            HttpMethod::Delete.to_http_method(),
            http::Method::DELETE,
            "DELETE should convert correctly"
        );
    }
}
