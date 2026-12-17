use super::{
    DownloadAttachmentParams, GetDocumentCommentsParams, GetDocumentCommentsResponse,
    GetDocumentCountParams, GetDocumentCountResponse, GetDocumentParams, GetDocumentResponse,
    GetDocumentTreeParams, GetDocumentTreeResponse, ListDocumentsParams, ListDocumentsResponse,
};

#[cfg(feature = "writable")]
use super::{
    AddDocumentAttachmentParams, AddDocumentAttachmentResponse, AddDocumentParams,
    AddDocumentResponse, AddDocumentTagParams, AddDocumentTagResponse, DeleteDocumentParams,
    DeleteDocumentResponse, RemoveDocumentTagParams, RemoveDocumentTagResponse,
    UpdateDocumentContentParams, UpdateDocumentContentResponse, UpdateDocumentParams,
    UpdateDocumentResponse,
};
use backlog_api_core::Result;
use backlog_client::{Client, DownloadedFile};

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
        params: ListDocumentsParams,
    ) -> Result<ListDocumentsResponse> {
        self.0.execute(params).await
    }

    /// Corresponds to `GET /api/v2/documents/count`.
    pub async fn get_document_count(
        &self,
        params: GetDocumentCountParams,
    ) -> Result<GetDocumentCountResponse> {
        self.0.execute(params).await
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
    pub async fn get_document(&self, params: GetDocumentParams) -> Result<GetDocumentResponse> {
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
}

#[cfg(feature = "writable")]
impl DocumentApi {
    /// Add document
    ///
    /// Corresponds to `POST /api/v2/documents`.
    pub async fn add_document(&self, params: AddDocumentParams) -> Result<AddDocumentResponse> {
        self.0.execute(params).await
    }

    /// Upload a file as an attachment of an existing document
    ///
    /// Corresponds to `POST /api/v2/documents/:documentId/attachments`.
    /// This endpoint is undocumented. To include the upload in the document body,
    /// reference it with [`Self::update_document_content`].
    pub async fn add_document_attachment(
        &self,
        params: AddDocumentAttachmentParams,
    ) -> Result<AddDocumentAttachmentResponse> {
        self.0.upload_file(params).await
    }

    /// Delete document
    ///
    /// Corresponds to `DELETE /api/v2/documents/:documentId`.
    pub async fn delete_document(
        &self,
        params: DeleteDocumentParams,
    ) -> Result<DeleteDocumentResponse> {
        self.0.execute(params).await
    }

    /// Update document title or emoji
    ///
    /// Corresponds to `PATCH /api/v2/documents/:documentId`.
    pub async fn update_document(
        &self,
        params: UpdateDocumentParams,
    ) -> Result<UpdateDocumentResponse> {
        self.0.execute(params).await
    }

    /// Replace document content with Markdown
    ///
    /// Corresponds to `PATCH /api/v2/documents/:documentId/content`.
    pub async fn update_document_content(
        &self,
        params: UpdateDocumentContentParams,
    ) -> Result<UpdateDocumentContentResponse> {
        self.0.execute(params).await
    }

    /// Corresponds to `POST /api/v2/documents/:documentId/tags`.
    pub async fn add_document_tag(
        &self,
        params: AddDocumentTagParams,
    ) -> Result<AddDocumentTagResponse> {
        self.0.execute(params).await
    }

    /// Corresponds to `DELETE /api/v2/documents/:documentId/tags` (204 No Content).
    pub async fn remove_document_tag(
        &self,
        params: RemoveDocumentTagParams,
    ) -> Result<RemoveDocumentTagResponse> {
        self.0.execute_no_content(params).await
    }
}
