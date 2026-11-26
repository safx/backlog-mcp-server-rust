use super::common::CliResult;
use anyhow::{Context, ensure};
use backlog_api_client::DownloadedFile;
use std::{fs::File, io::Write};

/// An explicit destination belongs to the caller. A suggested name may only create a new file.
pub(super) async fn save_attachment(
    file: &DownloadedFile,
    output: Option<String>,
) -> CliResult<String> {
    if let Some(path) = output {
        tokio::fs::write(&path, &file.bytes).await?;
        return Ok(path);
    }

    ensure!(
        is_portable_filename(&file.filename),
        "Attachment has an unsafe filename. Choose a local path with --output."
    );
    let filename = file.filename.clone();
    let bytes = file.bytes.clone();
    tokio::task::spawn_blocking(move || {
        // Publish only a complete file, including when concurrent downloads use the same name.
        let mut staged = tempfile::Builder::new().make_in(".", |path| File::create_new(path))?;
        staged.write_all(&bytes)?;
        staged.persist_noclobber(&filename).with_context(|| {
            format!("Could not create {filename:?}. Use --output to choose a path or replace an existing file.")
        })?;
        Ok(filename)
    })
    .await?
}

fn is_portable_filename(name: &str) -> bool {
    if name.is_empty()
        || name.ends_with(['.', ' '])
        || name.contains(['/', '\\', ':', '<', '>', '"', '|', '?', '*'])
        || name.chars().any(char::is_control)
    {
        return false;
    }

    // Windows reserves device names even with a file extension.
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    let port = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    !matches!(
        port,
        Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
    )
}

#[cfg(test)]
mod tests {
    use super::{DownloadedFile, is_portable_filename, save_attachment};

    #[tokio::test]
    async fn a_server_suggested_path_requires_an_explicit_destination() {
        let dir = tempfile::tempdir().unwrap();
        let suggested = dir.path().join("suggested.txt");
        let file = DownloadedFile {
            filename: suggested.to_str().unwrap().to_owned(),
            content_type: "text/plain".into(),
            bytes: "report".into(),
        };
        let error = save_attachment(&file, None).await.unwrap_err();
        assert!(error.to_string().contains("--output"));
        assert!(!suggested.exists());

        let chosen = dir.path().join("chosen.txt");
        save_attachment(&file, Some(chosen.to_str().unwrap().to_owned()))
            .await
            .unwrap();
        assert_eq!(std::fs::read(chosen).unwrap(), b"report");
        assert!(!suggested.exists());
    }

    #[test]
    fn accepts_ordinary_filenames() {
        for name in [
            "report.txt",
            "設計 2026.pdf",
            "archive.tar.gz",
            ".notes",
            "company.txt",
            "lpt10.log",
        ] {
            assert!(is_portable_filename(name), "{name:?}");
        }
    }

    #[test]
    fn rejects_paths_and_nonportable_names() {
        for name in [
            "",
            ".",
            "..",
            "../notes",
            "sub/notes",
            r"sub\notes",
            "/notes",
            r"C:\notes",
            r"\\host\share",
            "C:notes",
            "notes:stream",
            "report.",
            "report ",
            "x?y",
            "line\nbreak",
            "NUL",
            "con.txt",
            "Aux .log",
            "COM1.txt",
            "lpt²",
            "CONOUT$",
        ] {
            assert!(!is_portable_filename(name), "{name:?}");
        }
    }
}
