use super::{
    DownloadAttachmentParams, GetDocumentCommentsParams, GetDocumentCommentsResponse,
    GetDocumentCountParams, GetDocumentCountResponse, GetDocumentParams, GetDocumentTreeParams,
    GetDocumentTreeResponse, ListDocumentsParams, ListDocumentsResponse,
};

#[cfg(feature = "writable")]
use super::{
    AddDocumentAttachmentParams, AddDocumentAttachmentResponse, AddDocumentParams,
    AddDocumentResponse, AddDocumentTagParams, AddDocumentTagResponse, DeleteDocumentParams,
    DeleteDocumentResponse, RemoveDocumentTagParams, RemoveDocumentTagResponse,
    UpdateDocumentContentParams, UpdateDocumentContentResponse, UpdateDocumentParams,
    UpdateDocumentResponse,
};
use crate::models::DocumentDetail;
use backlog_api_core::Result;
use client::{Client, DownloadedFile};

pub struct DocumentApi(Client);

impl DocumentApi {
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Get documents
    ///
    /// Corresponds to `GET /api/v2/documents`.
    pub async fn list_documents(
        &self,
        mut params: ListDocumentsParams,
    ) -> Result<ListDocumentsResponse> {
        params.validate()?;
        params.offset.get_or_insert(0);
        self.0.execute(params).await
    }

    /// Corresponds to `GET /api/v2/documents/count`.
    pub async fn get_document_count(
        &self,
        params: GetDocumentCountParams,
    ) -> Result<GetDocumentCountResponse> {
        self.0.execute(params).await
    }

    /// Corresponds to `POST /api/v2/documents/:documentId/tags`.
    #[cfg(feature = "writable")]
    pub async fn add_document_tag(
        &self,
        params: AddDocumentTagParams,
    ) -> Result<AddDocumentTagResponse> {
        params.validate()?;
        self.0.execute(params).await
    }

    /// Corresponds to `DELETE /api/v2/documents/:documentId/tags` (204 No Content).
    #[cfg(feature = "writable")]
    pub async fn remove_document_tag(
        &self,
        params: RemoveDocumentTagParams,
    ) -> Result<RemoveDocumentTagResponse> {
        params.validate()?;
        self.0.execute_no_content(params).await
    }

    /// Get document tree
    ///
    /// Corresponds to `GET /api/v2/documents/tree`.
    pub async fn get_document_tree(
        &self,
        params: GetDocumentTreeParams,
    ) -> Result<GetDocumentTreeResponse> {
        self.0.execute(params).await
    }

    /// Get document
    ///
    /// Corresponds to `GET /api/v2/documents/:documentId`.
    pub async fn get_document(&self, params: GetDocumentParams) -> Result<DocumentDetail> {
        self.0.execute(params).await
    }

    /// Get document comments
    ///
    /// Corresponds to `GET /api/v2/documents/:documentId/comments`.
    pub async fn get_document_comments(
        &self,
        params: GetDocumentCommentsParams,
    ) -> Result<GetDocumentCommentsResponse> {
        self.0.execute(params).await
    }

    /// Get document attachment
    ///
    /// Corresponds to `GET /api/v2/documents/:documentId/attachments/:attachmentId`.
    pub async fn download_attachment(
        &self,
        params: DownloadAttachmentParams,
    ) -> Result<DownloadedFile> {
        self.0.download_file(params).await
    }

    /// Add document
    ///
    /// Corresponds to `POST /api/v2/documents`.
    #[cfg(feature = "writable")]
    pub async fn add_document(&self, params: AddDocumentParams) -> Result<AddDocumentResponse> {
        self.0.execute(params).await
    }

    /// Upload a file as an attachment of an existing document
    ///
    /// Corresponds to `POST /api/v2/documents/:documentId/attachments`.
    /// Not listed on the public developer site; the upload alone does not place
    /// the file in the body, so reference it with `update_document_content`.
    #[cfg(feature = "writable")]
    pub async fn add_document_attachment(
        &self,
        params: AddDocumentAttachmentParams,
    ) -> Result<AddDocumentAttachmentResponse> {
        self.0.upload_file(params).await
    }

    /// Delete document
    ///
    /// Corresponds to `DELETE /api/v2/documents/:documentId`.
    #[cfg(feature = "writable")]
    pub async fn delete_document(
        &self,
        params: DeleteDocumentParams,
    ) -> Result<DeleteDocumentResponse> {
        self.0.execute(params).await
    }

    /// Update document title or emoji
    ///
    /// Corresponds to `PATCH /api/v2/documents/:documentId`.
    #[cfg(feature = "writable")]
    pub async fn update_document(
        &self,
        params: UpdateDocumentParams,
    ) -> Result<UpdateDocumentResponse> {
        self.0.execute(params).await
    }

    /// Replace document content with Markdown
    ///
    /// Corresponds to `PATCH /api/v2/documents/:documentId/content`.
    #[cfg(feature = "writable")]
    pub async fn update_document_content(
        &self,
        params: UpdateDocumentContentParams,
    ) -> Result<UpdateDocumentContentResponse> {
        self.0.execute(params).await
    }
}
