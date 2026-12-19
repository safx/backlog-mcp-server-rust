use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    time::timeout,
};
use wiremock::MockServer;

pub async fn exchange(server: &MockServer, prefix: &str, requests: Vec<Value>) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mcp-backlog-server"))
        .env("BACKLOG_BASE_URL", server.uri())
        .env("BACKLOG_API_KEY", "dummy")
        .env("BACKLOG_PREFIX", prefix)
        .env_remove("BACKLOG_PROJECTS")
        .env_remove("BACKLOG_UPLOAD_DIRS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut stderr = child.stderr.take().unwrap();
    let stderr_task = tokio::spawn(async move {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).await.map(|_| bytes)
    });
    let expected = requests.len() + 1;
    let outcome = timeout(Duration::from_secs(30), async {
        let mut messages = vec![
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"document-test","version":"1"}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        ];
        messages.extend(requests);
        for message in messages { stdin.write_all(format!("{message}\n").as_bytes()).await?; }
        let mut replies = Vec::new();
        while replies.len() < expected {
            let line = lines.next_line().await?.ok_or_else(|| std::io::Error::other("MCP closed stdout before replying"))?;
            let reply: Value = serde_json::from_str(&line)?;
            if reply.get("id").is_some() { replies.push(reply); }
        }
        replies.sort_by_key(|reply| reply["id"].as_u64());
        Ok::<_, std::io::Error>(replies)
    }).await;
    drop(stdin);
    let _ = child.kill().await;
    let _ = child.wait().await;
    let stderr = timeout(Duration::from_secs(5), stderr_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    outcome
        .expect("MCP timeout")
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&stderr)))
}

pub fn call(id: u32, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})
}

#[allow(dead_code)]
pub fn content(reply: &Value) -> Value {
    assert!(reply.get("error").is_none(), "{reply}");
    assert_ne!(reply["result"]["isError"], json!(true), "{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}
