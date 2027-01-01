# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Status
- **Primary Branch**: `main` 
- **Current Focus**: OAuth support and webhook management
- **Rust Edition**: 2024 (stable toolchain)


## Architecture Overview

Rust workspace for Backlog API client ecosystem:
- **Library** (`crates/backlog-api-client/`): Core client library with modular API wrappers
- **CLI** (`cli/`): Command-line interface built on the library
- **MCP Server** (`backlog-mcp-server/`): Model Context Protocol server for AI integration

### Workspace Structure
```
cli/                        # CLI binary application
backlog-mcp-server/         # MCP server implementation
crates/
├── backlog-api-client/     # Main library facade
├── backlog-api-macros/     # Procedural macros for API parameter serialization
├── backlog-core/           # Core types and identifiers
├── backlog-api-core/       # Common API utilities and error types
├── backlog-domain-models/  # Shared domain models
├── backlog-issue/          # Issue management API
├── backlog-project/        # Project management API
├── backlog-space/          # Space management API
├── backlog-user/           # User management API
├── backlog-document/       # Document API
├── backlog-wiki/           # Wiki API
├── backlog-git/            # Git repository API
├── backlog-file/           # Shared file API
├── backlog-activity/       # Activity API
├── backlog-team/           # Team management API
├── backlog-star/           # Star management API
├── backlog-rate-limit/     # Rate limit API
├── backlog-watching/       # Watching management API
├── backlog-webhook/        # Webhook management API
└── backlog-client/         # Generic HTTP client wrapper
```

## Quick Start

### Environment Setup
```bash
export BACKLOG_BASE_URL="https://your-space.backlog.jp"
export BACKLOG_API_KEY="your_api_key"
```

### Development Commands
```bash
# Build and test
cargo check --all-targets --all-features
cargo test --all-features --all-targets
cargo clippy --all-features --all-targets -- -D warnings
cargo fmt --all

# Run specific tests
cargo test test_name --package package_name
cargo test --doc  # Run documentation tests

# Build variants
cargo build --package blg                           # Read-only CLI
cargo build --package blg --features "all_writable" # Full CLI
cargo build --package mcp-backlog-server           # MCP server

# Generate documentation
cargo doc --open --all-features

```

## Key Design Patterns

### Date Handling
| Context | Type | Format | Example |
|---------|------|--------|---------|
| Request parameters | `ApiDate` | yyyy-MM-dd | `start_date`, `due_date` |
| Response timestamps | `DateTime<Utc>` | ISO 8601 | `created`, `updated` |
| Legacy fields | `String` | varies | `Issue.start_date` |

### Form Encoding
Array parameters require special `foo[]` syntax and manual serialization:
```rust
// Manual form encoding
impl From<&AddCommentParams> for Vec<(String, String)> {
    fn from(params: &AddCommentParams) -> Self {
        let mut seq = Vec::new();
        seq.push(("content".to_string(), params.content.clone()));
        
        if let Some(user_ids) = &params.notified_user_ids {
            user_ids.iter().for_each(|id| {
                seq.push(("notifiedUserId[]".to_string(), id.to_string()));
            });
        }
        seq
    }
}
```

### ToFormParams Macro
Automates form parameter serialization:
```rust
use backlog_api_macros::ToFormParams;

#[derive(ToFormParams)]
struct AddCommentParams {
    content: String,                           // → "content"
    #[form(array, name = "notifiedUserId")]
    notified_user_ids: Option<Vec<u32>>,      // → "notifiedUserId[]"
    #[form(skip)]
    issue_id_or_key: IssueIdOrKey,            // Skipped
}
```

### Domain Crate Structure
Standard template for all domain crates:
```
crates/backlog-{domain}/
├── src/
│   ├── lib.rs                    # Public exports
│   ├── models.rs                 # Domain models
│   └── api/
│       ├── mod.rs                # Module exports
│       ├── {domain}_api.rs       # Main API struct (behind the `client` feature)
│       ├── get_*.rs              # Read operations
│       ├── add_*.rs              # Create operations (feature-gated)
│       ├── update_*.rs           # Update operations (feature-gated)
│       └── delete_*.rs           # Delete operations (feature-gated)
└── tests/
    ├── common/mod.rs             # Shared test utilities
    ├── {domain}_api_test.rs      # Read-only tests
    └── {domain}_writable_test.rs # Write operation tests
```

### API Implementation Pattern

#### Using derive_builder
For read-only APIs with optional parameters, use `derive_builder`:
```rust
use backlog_api_core::{Error as ApiError, IntoRequest};
use backlog_api_macros::ToFormParams;
use derive_builder::Builder;
use serde::Serialize;

#[derive(Debug, Clone, Builder, ToFormParams)]
#[builder(build_fn(error = "ApiError"))]
pub struct GetRecentlyViewedWikisParams {
    #[builder(default, setter(into, strip_option))]
    pub order: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub count: Option<u32>,
}

impl IntoRequest for GetRecentlyViewedWikisParams {
    fn path(&self) -> String {
        "/api/v2/users/myself/recentlyViewedWikis".to_string()
    }
    
    fn to_query(&self) -> impl Serialize {
        let params: Vec<(String, String)> = self.into();
        params
    }
}
```

Important: When using `derive_builder`, export the builder type in `mod.rs`:
```rust
pub use get_recently_viewed_wikis::{
    GetRecentlyViewedWikisParams, GetRecentlyViewedWikisParamsBuilder,
    GetRecentlyViewedWikisResponse,
};
```

#### Common builder patterns:
- `#[builder(default)]` - Optional field with None default
- `#[builder(setter(into))]` - Allow Into<T> conversions
- `#[builder(setter(strip_option))]` - Allow direct value setting for Option<T>
- `#[builder(setter(custom))]` - Custom setter implementation

#### Manual implementation for write operations
```rust
// Parameter struct
#[cfg(feature = "writable")]
#[derive(Debug, Clone)]
pub struct UpdateEntityParams {
    pub required_field: String,
    pub optional_field: Option<String>,
}

// Form serialization
#[cfg(feature = "writable")]
impl From<&UpdateEntityParams> for Vec<(String, String)> {
    fn from(params: &UpdateEntityParams) -> Self {
        let mut seq = Vec::new();
        seq.push(("requiredField".to_string(), params.required_field.clone()));
        
        if let Some(value) = &params.optional_field {
            seq.push(("optionalField".to_string(), value.clone()));
        }
        seq
    }
}

// API method
#[cfg(feature = "writable")]
pub async fn update_entity(
    &self,
    project_id_or_key: impl Into<ProjectIdOrKey>,
    entity_id: impl Into<EntityId>,
    params: &UpdateEntityParams,
) -> Result<Entity> {
    let params_vec: Vec<(String, String)> = params.into();
    let path = format!("/api/v2/projects/{}/entities/{}", 
        project_id_or_key.into(), entity_id.into());
    self.client.patch(&path, &params_vec).await
}
```

### Custom Fields
Type-safe handling with dynamic form parameter names:
```rust
// Response type (reading)
pub enum CustomFieldValue {
    Text(String),
    Numeric(f64),
    SingleList { item: CustomFieldListItem, other_value: Option<String> },
    MultipleList { items: Vec<CustomFieldListItem>, other_value: Option<String> },
    // ...
}

// Request type (writing)
pub enum CustomFieldInput {
    Text(String),
    Numeric(f64),
    SingleList { id: u32, other_value: Option<String> },
    MultipleList { ids: Vec<u32>, other_value: Option<String> },
    // ...
}

// Form serialization
params.push((format!("customField_{}", id.value()), value));
```

## Development Process

### TDD Workflow
1. **Research**: Read official Backlog API docs
2. **Test First**: Write comprehensive unit tests
   - Create test file in `tests/` directory of the domain crate
   - Use common test utilities from `tests/common/mod.rs`
   - Mock different HTTP status codes and edge cases
3. **Implement**: Minimal implementation to pass tests
   - Follow the domain crate structure pattern
   - Use `derive_builder` for read-only APIs with optional parameters
   - Manual implementation for write operations
4. **CLI**: Add commands when applicable
   - Update `cli/src/commands/` with new subcommands
   - Follow existing patterns for command structure
5. **Integration**: Test with real Backlog instance
   - Use environment variables for authentication
   - Test both success and error cases
6. **Document**: Update API.md, README.md, CLAUDE.md
   - Mark implemented APIs in API.md
   - Add usage examples to CLI README.md
   - Update feature counts in project_structure.md

### Testing Requirements
- Test success, error, and edge cases
- Mock different HTTP status codes (200, 400, 401, 403, 404, 500)
- Test minimal and maximal parameter sets
- Include integration tests when possible
- Use `assert_json_eq!` for response verification
- Test array parameter serialization separately

### Pre-commit Checklist
```bash
cargo check --all-targets --all-features
cargo test --all-features --all-targets
cargo clippy --all-features --all-targets -- -D warnings
cargo fmt --all
```

### Recommended Development Tools
- **ripgrep (`rg`)**: Fast code search - use instead of grep
- **fd**: Fast file finding - use instead of find
- **ast-grep (`sg`)**: Structural code search and refactoring
- **jq**: JSON processing for API responses
- **yq**: YAML/XML processing

### derive_builder Pattern
For read operations with optional parameters:
```rust
#[derive(Debug, Clone, Builder, ToFormParams)]
#[builder(build_fn(error = "ApiError"))]
pub struct GetIssuesParams {
    #[builder(default, setter(into, strip_option))]
    pub project_ids: Option<Vec<u32>>,
    #[builder(default, setter(into, strip_option))]
    pub issue_type_ids: Option<Vec<u32>>,
    // ... more fields
}
```

Remember to export the builder type in `mod.rs`:
```rust
pub use get_issues::{GetIssuesParams, GetIssuesParamsBuilder};
```

## Important Guidelines

### Feature Flags
- Read operations: Always available
- Write operations: Behind `writable` feature flags
- Common combinations:
  - `--features "cli git issue project space"` (read-only)
  - `--features "cli git issue project project_writable space"` (with writes)
  - `--all-features` (development)
- All available feature flags:
  - Domain modules: `git`, `issue`, `project`, `space`, `user`, `document`, `file`, `wiki`, `activity`, `team`, `star`, `rate-limit`, `watching`, `webhook`
  - Write features: `issue_writable`, `project_writable`, `space_writable`, `git_writable`, `wiki_writable`, `document_writable`, `team_writable`, `star_writable`, `user_writable`, `watching_writable`, `webhook_writable`
  - Bundles: `all` (all read operations), `all_writable` (all write operations)
- Per-crate transport features (both on by default):
  - `client` on each domain crate: its `XxxApi` struct and the `backlog-client` (reqwest/tokio) dependency
  - `reqwest` on `backlog-api-core`: `IntoRequest::into_request` / `IntoDownloadRequest::into_request` and `Error::Http`
  - A domain crate depends on `backlog-api-core` and on other domain crates with `default-features = false`; a default-features dependency would bring reqwest back to users that only want the types

### Error Handling
- Use `ApiError` from `backlog-api-core`
- Domain-specific errors wrap core types
- MCP server converts to `rmcp::ErrorData`; `Server::call_tool` then returns any failure inside a known tool as an `isError: true` result, keeping JSON-RPC errors for protocol failures such as an unknown tool name

### Type Safety
- Use strongly-typed identifiers (`ProjectId`, `IssueKey`, etc.)
- Use `XxxResponse` type aliases for API responses
- Custom deserialization with `Raw*` structs for complex JSON
- Note: `Activity` type is located in `backlog-core`, not `backlog-activity`
- Custom field types are in `backlog-domain-models`

### Documentation
- API methods must include endpoint mapping
- Example: `/// Corresponds to \`GET /api/v2/projects/:projectIdOrKey\`.`
- Update API.md counts after adding endpoints

## Recent Updates
- **Requests without reqwest**: `IntoRequest::to_http_request` / `IntoDownloadRequest::to_http_request` build an `http::Request<Vec<u8>>`, and `parse_response`, `parse_no_content_response` (204 APIs) and `parse_download_response` read the reply, so an application with its own HTTP client (for example one without a tokio runtime) can use the parameter and response types with `default-features = false`. Checks and defaults that a request needs belong in `IntoRequest::validate_request` and `to_query` / `to_form`, not in the `XxxApi` methods, because `to_http_request` never goes through `XxxApi`; `to_http_request` and `into_request` share one encoder that calls `validate_request`, and a test checks it against reqwest's `query` / `form` builders. The caller adds `API_KEY_HEADER` or `Authorization: Bearer <token>` and must not follow a cross-origin redirect with it. Uploads (`IntoUploadRequest`, multipart) still need `backlog-client`. `Error` is `#[non_exhaustive]` because `Error::Http` exists only with the `reqwest` feature, which another crate in the dependency graph can turn on. The `client` crate was renamed `backlog-client` so that it does not clash with a `client` package in a consuming workspace (Zed has one).
- **Security hardening**: the client sends the API key in the `Backlog-API-Key` header, not the `apiKey` query parameter, because reqwest puts the request URL into its error messages. It follows redirects only within the base URL's origin, because reqwest forwards custom headers to other hosts. `download_file` follows a redirect to another origin with a new request that carries no credentials, because user and team icons redirect (303) to Nulab's account service and then a CDN; JSON requests still stop there. `backlog_api_core::join_api_path` refuses `.`/`..` path segments (including `%2e` and `\`-separated forms) for every request, since `Url::join` would resolve them past an access check. The MCP issue tools and `issue_add` check a key against `BACKLOG_PROJECTS` before fetching, and `wiki_list_get` checks the project before searching.
- **MCP 2026-07-28 alignment**: rmcp 3.11 handles the protocol layer (`server/discover`, `resultType`, cache hints). Since only `tools` is advertised, rmcp answers `resources/list`, `resources/templates/list` and `prompts/list` with -32601 instead of empty lists. The server reports its own `serverInfo` (rmcp's `Implementation::from_build_env()` would report rmcp itself), returns tool failures as `isError` results, and annotates every tool (`readOnlyHint` for `*_get` / `*_download`, `destructiveHint` / `idempotentHint` for writes).
- **Document attachment upload**: `POST /api/v2/documents/:documentId/attachments` (multipart `file`, not on the public developer site) is in the library, CLI (`document attachment-add`) and MCP (`document_attachment_add`). Attachments need an existing document and only show up once the body references them, so the flow is add → upload → content edit; the MCP tool returns `![name](/document/backend/{projectKey}/{documentId}/file/{id})`, the image syntax the collaboration service parses. The response is a `DocumentAttachment` (numeric `id`, full `createdUser`), as confirmed against a live space; it has no `documentId`. The MCP tool reads only files whose resolved path is under `BACKLOG_UPLOAD_DIRS` (unset = uploads refused) and at most 50 MiB, It uploads the resolved path, so re-pointing the given symlink after the check has no effect. Replacing the resolved file or a parent directory between the check and the read is not prevented, so those directories must be writable only by trusted users. The CLI has no such restriction because its user names the file.
- **Slim MCP responses**: `document_details_get` and `document_comment_list_get` omit ProseMirror (`json` / `content`); `document_add`, `document_update`, `issue_add`, `issue_update` and `wiki_update` return a few identifying fields instead of echoing the entity; every tool result goes through `util::json_block`, which reduces embedded users to `{id, userId, name}` (`user_list_get` excepted).
- **Large document editing (MCP)**: `document_content_get` pages or regex-filters a document's Markdown body with line numbers (text block capped at 50,000 bytes, `next_line` for paging, `truncated_line` for a single oversized line). `document_content_edit` does a server-side exact-match `old_string`/`new_string` replacement and PATCHes the full body, so the LLM never holds the whole document. Write responses are slim (`{document_id, title, updated}` plus `code` on NO_CHANGE); pure text helpers live in `backlog-mcp-server/src/document/content.rs`.
- **Document APIs**: List/count and add/remove tags are available in CLI and MCP. List accepts numeric project IDs, count accepts ID or key. Tag operations require `document_writable`; DELETE tags uses `execute_no_content()`.
- **MCP writable routing**: Writable tools of each domain (`issue_writable`, `wiki_writable`, `git_writable`, `document_writable`) live in their own feature-gated tool router, so a new write tool cannot reach the read-only build through a forgotten method-level `cfg` (rmcp honors those since 3.17.0, so this is a choice, not a macro limitation); `--no-default-features` builds a read-only server. List scopes queries to `BACKLOG_PROJECTS` before pagination; tag mutations check document ownership first.
- **OAuth Support**: Added OAuth 2.0 authentication flow and webhook management APIs  
- **New Domain Modules**: Added support for Team, Star, Rate Limit, Watching, and Webhook APIs
- **Layered Architecture Refactoring**: Completed migration to clean dependency structure (see LAYERED_ARCHITECTURE_REFACTORING_PLAN.md)
- **Activity API Integration**: Unified Activity, Content, and Notification types in backlog-core
- **Custom Field System**: Full type-safe implementation with `CustomFieldValue`/`CustomFieldInput` enums
- **ToFormParams Macro**: Procedural macro for automated form parameter serialization
- **Unified File Downloads**: Intelligent format detection (Image/Text/Raw) across all file operations
- **Wiki API**: Complete implementation with create/update/delete and file attachment support
- **Issue API Enhancements**: Comment updates, participant lists, and comment notifications
- **Date Range Filtering**: Added date-based filtering for issue lists
- **Recently Viewed APIs**: Added support for recently viewed issues, projects, and wikis
- **MCP Server Improvements**: 
  - AI-friendly custom field transformation
  - Project-level access control via `BACKLOG_PROJECTS` environment variable
  - Extended to Document and Wiki modules with access control

## MCP Server
- Domain modules: `issue/`, `git/`, `document/`, `project/`, `file/`, `user/`, `wiki/`
- Each module has `request.rs` and `bridge.rs`
- Project access control via `BACKLOG_PROJECTS` environment variable
- Local file reads for uploads are confined to `BACKLOG_UPLOAD_DIRS`
- Unified file handling with intelligent format detection
- Available tools follow `category_resource_action` naming pattern (e.g., `issue_details_get`, `wiki_update`)
- 49 tools available covering read and write operations across all domains
- New writable tools go in the domain's feature-gated `#[tool_router(router = <feature>_tool_router)]` impl, not the main router, and need `annotations(...)`

## Release Process

### Creating a New Release

1. **Update version in Cargo.toml**:
   ```bash
   # Update version in workspace Cargo.toml
   # version = "0.1.0" → "0.1.1"
   ```

2. **Commit version changes**:
   ```bash
   git add Cargo.toml
   git commit -m "chore: bump version to 0.1.1"
   git push github main
   ```

3. **Create and push a tag**:
   ```bash
   git tag v0.1.1
   git push github v0.1.1
   ```

4. **Automated release process**:
   - GitHub Actions will automatically:
     - Build binaries for multiple platforms (Linux, macOS, Windows)
     - Create a GitHub Release with the binaries
     - Update the Homebrew tap at https://github.com/safx/homebrew-tap

5. **Verify the release**:
   - Check https://github.com/safx/backlog-mcp-server-rust/releases
   - Test Homebrew installation: `brew update && brew upgrade blg`

### Prerequisites

- `TAP_GITHUB_TOKEN` must be set in GitHub repository secrets
- Token needs write access to safx/homebrew-tap repository

## Common Pitfalls and Solutions

### 1. Array Parameter Serialization
**Problem**: Backlog API expects array parameters as `foo[]` format.
**Solution**: Use `#[form(array, name = "fieldName")]` attribute with ToFormParams macro, or manually append `[]` in From implementation.

### 2. Custom Field Handling
**Problem**: Custom fields require dynamic parameter names like `customField_123`.
**Solution**: Use the custom field helper functions and CustomFieldInput enum for type-safe handling.

### 3. Date Format Inconsistencies
**Problem**: Different date formats for requests (yyyy-MM-dd) vs responses (ISO 8601).
**Solution**: Use `ApiDate` for request parameters and `DateTime<Utc>` for response fields.

### 4. Missing Builder Export
**Problem**: `derive_builder` generates a builder type that needs to be exported.
**Solution**: Always export `XxxParamsBuilder` alongside `XxxParams` in the module's public API.

### 5. Forgotten Feature Gates
**Problem**: Write operations must be behind feature flags but easy to forget.
**Solution**: Always use `#[cfg(feature = "domain_writable")]` for write operations and their tests.

## CLI Custom Fields Usage
See `cli/CUSTOM_FIELDS_USAGE.md` for detailed examples of using custom fields in the CLI, including:
- Command-line argument format: `--custom-field "id:type:value[:other]"`
- JSON file format for complex configurations
- Support for all custom field types (text, numeric, date, lists, checkbox, radio)
