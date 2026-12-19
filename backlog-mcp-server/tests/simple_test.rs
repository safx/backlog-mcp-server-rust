use std::process::Command;

fn tool_count() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_test_tool_count"));
    command
        .env_remove("BACKLOG_PROJECTS")
        .env_remove("BACKLOG_UPLOAD_DIRS")
        .env_remove("BACKLOG_PREFIX");
    command
}

#[test]
fn default_router_uses_the_backlog_prefix() {
    let output = tool_count().output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let names: Vec<_> = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("  - "))
        .collect();
    assert!(names.contains(&"backlog_issue_details_get"));
    assert!(names.iter().all(|name| name.starts_with("backlog_")));
    assert!(stdout.starts_with(&format!("Total tools registered: {}\n", names.len())));
}

#[test]
fn invalid_project_configuration_prevents_startup() {
    let output = tool_count()
        .env("BACKLOG_PROJECTS", "PUBLIC,invalid-key")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid-key"));
}
