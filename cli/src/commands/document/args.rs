use clap::{Args, Parser};
#[cfg(feature = "document_writable")]
use std::path::PathBuf;

#[cfg(feature = "document")]
#[derive(Args)]
pub struct DocumentArgs {
    #[clap(subcommand)]
    pub command: DocumentCommands,
}

#[cfg(feature = "document")]
#[derive(Parser)]
pub enum DocumentCommands {
    /// List documents in selected projects, or all participating projects when omitted
    List {
        /// Numeric project ID (repeat for multiple projects; keys are not supported)
        #[clap(short, long)]
        project_id: Vec<u32>,
        /// Search keyword
        #[clap(short, long)]
        keyword: Option<String>,
        /// Sort key
        #[clap(short, long, value_parser = ["created", "updated"])]
        sort: Option<String>,
        /// Sort order (asc or desc)
        #[clap(short, long, value_parser = ["asc", "desc"])]
        order: Option<String>,
        /// Pagination offset
        #[clap(long)]
        offset: Option<u32>,
        /// Number of items to retrieve (default: 20, max: 100)
        #[clap(short, long, value_parser = clap::value_parser!(u32).range(1..=100))]
        count: Option<u32>,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    /// Count documents in one project (without keyword filtering)
    Count {
        /// Project ID or key (required)
        #[clap(short, long)]
        project_id: String,
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Add tags to a document
    TagAdd {
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Tag name (repeat to add multiple tags; commas are preserved)
        #[clap(long = "tag-name", required = true)]
        tag_names: Vec<String>,
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Upload a local file as an attachment of an existing document
    AttachmentAdd {
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// File to upload (sent under its own file name)
        #[clap(short, long)]
        file: PathBuf,
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Remove tags from a document
    TagRemove {
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Tag name (repeat to remove multiple tags; commas are preserved)
        #[clap(long = "tag-name", required = true)]
        tag_names: Vec<String>,
        #[clap(long)]
        json: bool,
    },
    /// Get document details
    Get {
        /// Document ID (32-character hex string)
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    /// Get comments on a document
    Comments {
        /// Document ID (32-character hex string)
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    /// Get document tree structure
    Tree {
        /// Project ID or Key (required)
        #[clap(short, long)]
        project_id: String,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    /// Download attachment from a document
    Download {
        /// Document ID
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Attachment ID
        #[clap(name = "ATTACHMENT_ID")]
        attachment_id: u32,
        /// Output path to create or overwrite. Defaults to a new file with the attachment's name.
        #[clap(short, long)]
        output: Option<String>,
    },
    #[cfg(feature = "document_writable")]
    /// Create a new document
    Add {
        /// Project ID (required, numeric only)
        #[clap(short, long)]
        project_id: String,
        /// Document title
        #[clap(short, long)]
        title: String,
        /// Document content
        #[clap(short, long)]
        content: Option<String>,
        /// Emoji
        #[clap(short, long)]
        emoji: Option<String>,
        /// Parent document ID (32-char hex)
        #[clap(long)]
        parent_id: Option<String>,
        /// Add as last child of parent
        #[clap(long)]
        add_last: bool,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Delete a document
    Delete {
        /// Document ID (32-char hex)
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Update document title or emoji
    #[command(group(clap::ArgGroup::new("metadata").required(true).multiple(true)))]
    Update {
        /// Document ID (32-char hex)
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// New title (empty string clears it)
        #[clap(short, long, group = "metadata")]
        title: Option<String>,
        /// New emoji (empty string removes it)
        #[clap(short, long, group = "metadata")]
        emoji: Option<String>,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
    #[cfg(feature = "document_writable")]
    /// Replace document content with Markdown
    #[command(group(clap::ArgGroup::new("body").required(true)))]
    UpdateContent {
        /// Document ID (32-char hex)
        #[clap(name = "DOCUMENT_ID")]
        document_id: String,
        /// Full Markdown content
        #[clap(short, long, group = "body")]
        content: Option<String>,
        /// Read Markdown content from file ("-" for stdin)
        #[clap(short, long, group = "body")]
        file: Option<PathBuf>,
        /// Output in JSON format
        #[clap(long)]
        json: bool,
    },
}
