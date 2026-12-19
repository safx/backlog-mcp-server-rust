use std::process::Command;

fn commands(args: &[&str]) -> Vec<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_blg"))
        .env_remove("BACKLOG_BASE_URL")
        .env_remove("BACKLOG_API_KEY")
        .args(args)
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| *name != "help")
        .map(str::to_owned)
        .collect()
}

#[test]
fn binary_lists_only_enabled_commands() {
    let expected = [
        ("repo", cfg!(feature = "git")),
        ("pr", cfg!(feature = "git")),
        ("issue", cfg!(feature = "issue")),
        ("document", cfg!(feature = "document")),
        ("space", cfg!(feature = "space")),
        ("project", cfg!(feature = "project")),
        ("user", cfg!(feature = "user")),
        ("wiki", cfg!(feature = "wiki")),
        ("activity", cfg!(feature = "project")),
        ("team", cfg!(feature = "team")),
        (
            "star",
            cfg!(all(feature = "star", feature = "star_writable")),
        ),
        ("rate-limit", cfg!(feature = "rate-limit")),
        ("watching", cfg!(feature = "watching")),
        ("webhook", cfg!(feature = "webhook")),
    ];
    let enabled: Vec<_> = expected
        .into_iter()
        .filter_map(|(name, enabled)| enabled.then_some(name))
        .collect();
    assert_eq!(commands(&[]), enabled);
}

#[test]
fn write_commands_require_their_own_feature() {
    let root = commands(&[]);
    for (group, read, write, writable) in [
        ("pr", "list", "create", cfg!(feature = "git_writable")),
        ("issue", "list", "create", cfg!(feature = "issue_writable")),
        (
            "document",
            "list",
            "add",
            cfg!(feature = "document_writable"),
        ),
        (
            "space",
            "logo",
            "upload-attachment",
            cfg!(feature = "space_writable"),
        ),
        ("project", "list", "add", cfg!(feature = "project_writable")),
        (
            "user",
            "me",
            "reset-notifications",
            cfg!(feature = "user_writable"),
        ),
        (
            "wiki",
            "list-attachments",
            "attach-file",
            cfg!(feature = "wiki_writable"),
        ),
        (
            "watching",
            "get",
            "add",
            cfg!(feature = "watching_writable"),
        ),
        ("webhook", "list", "add", cfg!(feature = "webhook_writable")),
    ] {
        if root.iter().any(|name| name == group) {
            let names = commands(&[group]);
            assert!(names.iter().any(|name| name == read), "{group} {read}");
            assert_eq!(
                names.iter().any(|name| name == write),
                writable,
                "{group} {write}"
            );
        }
    }
}
