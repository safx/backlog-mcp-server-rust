#![cfg(any(feature = "document", feature = "wiki"))]

use std::fs;
use tokio::process::Command;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

#[tokio::test]
async fn implicit_download_preserves_existing_files_and_explicit_output_can_replace_them() {
    for (args, endpoint) in [
        #[cfg(feature = "document")]
        (
            [
                "document",
                "download",
                "01939983409c79d5a06a49859789e38f",
                "1",
            ],
            "/api/v2/documents/01939983409c79d5a06a49859789e38f/attachments/1",
        ),
        #[cfg(feature = "wiki")]
        (
            ["wiki", "download-attachment", "2", "1"],
            "/api/v2/wikis/2/attachments/1",
        ),
    ] {
        let server = MockServer::start().await;
        Mock::given(path(endpoint))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Content-Disposition", "attachment; filename=\"report.txt\"")
                    .set_body_bytes(b"download".as_slice()),
            )
            .expect(3)
            .mount(&server)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let command = || {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_blg"));
            cmd.args(args)
                .current_dir(dir.path())
                .env("BACKLOG_BASE_URL", server.uri())
                .env("BACKLOG_API_KEY", "dummy");
            cmd
        };
        let target = dir.path().join("report.txt");
        let first = command().output().await.unwrap();
        assert!(
            first.status.success(),
            "{}",
            String::from_utf8_lossy(&first.stderr)
        );
        assert_eq!(fs::read(&target).unwrap(), b"download");

        fs::write(&target, b"keep this").unwrap();
        let repeated = command().output().await.unwrap();
        assert!(!repeated.status.success());
        assert!(String::from_utf8_lossy(&repeated.stderr).contains("--output"));
        assert_eq!(fs::read(&target).unwrap(), b"keep this");

        let chosen = dir.path().join("chosen.txt");
        fs::write(&chosen, b"replace this").unwrap();
        let explicit = command()
            .arg("--output")
            .arg(&chosen)
            .output()
            .await
            .unwrap();
        assert!(
            explicit.status.success(),
            "{}",
            String::from_utf8_lossy(&explicit.stderr)
        );
        assert_eq!(fs::read(&chosen).unwrap(), b"download");
        assert_eq!(fs::read(target).unwrap(), b"keep this");
    }
}
