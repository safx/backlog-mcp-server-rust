use std::{
    process::{Output, Stdio},
    time::Duration,
};
use tokio::{io::AsyncReadExt, process::Command, time::timeout};
use wiremock::MockServer;

pub async fn run(server: &MockServer, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_blg"))
        .args(args)
        .env("BACKLOG_BASE_URL", server.uri())
        .env("BACKLOG_API_KEY", "dummy")
        .env_remove("BACKLOG_PROJECTS")
        .env_remove("BACKLOG_PREFIX")
        .env_remove("RUST_BACKTRACE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let outcome = timeout(Duration::from_secs(30), async {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let (status, _, _) = tokio::try_join!(
            child.wait(),
            stdout.read_to_end(&mut out),
            stderr.read_to_end(&mut err)
        )?;
        Ok::<_, std::io::Error>(Output {
            status,
            stdout: out,
            stderr: err,
        })
    })
    .await;
    if !matches!(&outcome, Ok(Ok(_))) {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
    outcome.expect("CLI timeout").expect("CLI I/O")
}
