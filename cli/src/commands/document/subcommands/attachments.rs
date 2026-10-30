use crate::commands::common::CliResult;
use backlog_api_client::client::BacklogApiClient;
use backlog_core::identifier::DocumentId;
use backlog_document::AddDocumentAttachmentParams;
use std::path::PathBuf;

pub(crate) async fn add(
    client: &BacklogApiClient,
    document_id: String,
    file: PathBuf,
    json: bool,
) -> CliResult<()> {
    let document_id: DocumentId = document_id.trim().parse()?;
    let params = AddDocumentAttachmentParams::new(document_id, file);
    let attachment = client.document().add_document_attachment(params).await?;
    if json {
        println!("{}", serde_json::to_string_pretty(&attachment)?);
    } else {
        println!(
            "Attachment {} ({}, {} bytes) added to document {}",
            attachment.id, attachment.name, attachment.size, attachment.document_id
        );
    }
    Ok(())
}
