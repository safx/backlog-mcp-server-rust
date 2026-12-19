use backlog_api_client::{DownloadedFile, bytes};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use rmcp::{ErrorData as McpError, model::ContentBlock};

#[derive(Debug, Clone)]
pub enum FileFormat {
    Text,
    Image,
    Raw,
}

impl std::str::FromStr for FileFormat {
    type Err = McpError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "image" => Ok(FileFormat::Image),
            "text" => Ok(FileFormat::Text),
            "raw" => Ok(FileFormat::Raw),
            other => Err(McpError::invalid_request(
                format!("Invalid format '{other}'. Valid options: 'image', 'text', 'raw'",),
                None,
            )),
        }
    }
}

impl FileFormat {
    pub(crate) fn parse_optional(format: Option<&str>) -> Result<Option<Self>, McpError> {
        format.map(str::parse).transpose()
    }

    fn detect_format(file: &DownloadedFile) -> Self {
        if file.content_type.starts_with("image/") {
            Self::Image
        } else if Self::is_text_content(&file.content_type) || Self::is_likely_text(&file.bytes) {
            Self::Text
        } else {
            Self::Raw
        }
    }

    fn is_text_content(content_type: &str) -> bool {
        content_type.starts_with("text/")
            || matches!(
                content_type,
                "application/json"
                    | "application/xml"
                    | "application/javascript"
                    | "application/x-httpd-php"
                    | "application/x-sh"
            )
    }

    fn is_likely_text(bytes: &[u8]) -> bool {
        let sample = &bytes[..bytes.len().min(512)];
        let printable = sample
            .iter()
            .filter(|b| b.is_ascii_graphic() || b.is_ascii_whitespace())
            .count();
        sample.is_empty() || printable * 100 > sample.len() * 85
    }
}

pub struct SerializableFile {
    filename: String,
    content_type: String,
    content: SerializableFileContent,
}

pub enum SerializableFileContent {
    Image(bytes::Bytes),
    Text(String),
    Raw(bytes::Bytes),
}

impl SerializableFile {
    pub fn new(
        file: DownloadedFile,
        explicit_format: Option<FileFormat>,
    ) -> Result<Self, McpError> {
        let format = explicit_format.unwrap_or_else(|| FileFormat::detect_format(&file));
        let DownloadedFile {
            filename,
            content_type,
            bytes,
        } = file;
        let content = match format {
            FileFormat::Text => {
                let text = String::from_utf8(bytes.into()).map_err(|_| {
                    McpError::invalid_request(
                        format!("File '{filename}' is not a valid UTF-8 text file."),
                        None,
                    )
                })?;
                SerializableFileContent::Text(text)
            }
            FileFormat::Image => {
                if !content_type.starts_with("image/") {
                    return Err(McpError::invalid_request(
                        format!(
                            "File '{filename}' is not an image. Reported content type: {content_type}"
                        ),
                        None,
                    ));
                }
                SerializableFileContent::Image(bytes)
            }
            FileFormat::Raw => SerializableFileContent::Raw(bytes),
        };

        Ok(Self {
            filename,
            content_type,
            content,
        })
    }

    pub fn text(file: DownloadedFile) -> Result<Self, McpError> {
        Self::new(file, Some(FileFormat::Text))
    }

    pub fn image(file: DownloadedFile) -> Result<Self, McpError> {
        Self::new(file, Some(FileFormat::Image))
    }

    pub fn raw(file: DownloadedFile) -> Self {
        Self {
            filename: file.filename,
            content_type: file.content_type,
            content: SerializableFileContent::Raw(file.bytes),
        }
    }

    pub fn auto(file: DownloadedFile) -> Result<Self, McpError> {
        Self::new(file, None)
    }
}

impl TryFrom<SerializableFile> for ContentBlock {
    type Error = McpError;
    fn try_from(file: SerializableFile) -> Result<Self, Self::Error> {
        match file.content {
            SerializableFileContent::Text(text) => Ok(ContentBlock::text(text)),
            SerializableFileContent::Image(bytes) => Ok(ContentBlock::image(
                BASE64_STANDARD.encode(bytes),
                file.content_type,
            )),
            SerializableFileContent::Raw(bytes) => Ok(ContentBlock::json(serde_json::json!({
                "filename": file.filename,
                "content_type": file.content_type,
                "content": BASE64_STANDARD.encode(bytes),
            }))?),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn download(content_type: &str, bytes: &'static [u8]) -> DownloadedFile {
        DownloadedFile {
            filename: "sample".into(),
            content_type: content_type.into(),
            bytes: bytes.into(),
        }
    }

    fn block(file: SerializableFile) -> Value {
        serde_json::to_value(ContentBlock::try_from(file).unwrap()).unwrap()
    }

    #[test]
    fn automatic_format_respects_content_type_and_explicit_raw_overrides_it() {
        let image = download("image/png", b"abc");
        assert_eq!(
            block(SerializableFile::auto(image).unwrap()),
            json!({"type": "image", "data": "YWJj", "mimeType": "image/png"})
        );
        let text = download("application/json", "日本語".as_bytes());
        assert_eq!(
            block(SerializableFile::auto(text).unwrap()),
            json!({"type": "text", "text": "日本語"})
        );

        let raw =
            SerializableFile::new(download("image/png", b"abc"), Some(FileFormat::Raw)).unwrap();
        let payload: Value = serde_json::from_str(block(raw)["text"].as_str().unwrap()).unwrap();
        assert_eq!(
            payload,
            json!({"filename": "sample", "content_type": "image/png", "content": "YWJj"})
        );
    }

    #[test]
    fn unknown_types_require_more_than_85_percent_ascii_text() {
        let auto = |bytes| {
            SerializableFile::auto(download("application/octet-stream", bytes))
                .unwrap()
                .content
        };
        assert!(matches!(auto(b""), SerializableFileContent::Text(_)));
        assert!(matches!(
            auto(b"12345678901234567\0\0\0"),
            SerializableFileContent::Raw(_)
        ));
        assert!(matches!(
            auto(b"123456789012345678\0\0"),
            SerializableFileContent::Text(_)
        ));
        assert!(matches!(
            auto("日本語".as_bytes()),
            SerializableFileContent::Raw(_)
        ));
    }

    #[test]
    fn invalid_text_and_image_data_report_the_filename() {
        for format in [None, Some(FileFormat::Text)] {
            let err = SerializableFile::new(download("text/plain", b"\xff"), format)
                .err()
                .unwrap();
            assert_eq!(err.message, "File 'sample' is not a valid UTF-8 text file.");
        }
        let err = SerializableFile::image(download("text/plain", b"hello"))
            .err()
            .unwrap();
        assert_eq!(
            err.message,
            "File 'sample' is not an image. Reported content type: text/plain"
        );
    }
}
