use backlog_core::{
    Error, IssueKey, ProjectIdOrKey, ProjectKey, RepositoryIdOrName, RepositoryName, SpaceKey,
    id::DocumentId,
};

#[test]
fn issue_numbers_require_canonical_positive_decimal_notation() {
    for input in [
        "A-",
        "A-+1",
        "A--1",
        "A-0",
        "A-01",
        "A-1-2",
        "A- 1",
        "A-1\n",
        "A-１",
        "A-4294967296",
    ] {
        assert_eq!(
            input.parse::<IssueKey>(),
            Err(Error::InvalidIssueKey(input.into())),
            "input {input:?}"
        );
    }
}

#[test]
fn project_keys_follow_the_same_rules_inside_issue_keys() -> backlog_core::Result<()> {
    for project in ["_", "0", "A9_B", &"A".repeat(25)] {
        let input = format!("{project}-{}", u32::MAX);
        let issue: IssueKey = input.parse()?;
        assert_eq!(
            issue.project_key(),
            &project.parse::<ProjectKey>()?,
            "input {input}"
        );
        assert_eq!(issue.to_string(), input);
    }
    for project in ["", "a", "Ａ", "A-B", "ABC\n", &"A".repeat(26)] {
        assert!(
            project.parse::<ProjectKey>().is_err(),
            "project {project:?}"
        );
        let input = format!("{project}-1");
        assert_eq!(
            input.parse::<IssueKey>(),
            Err(Error::InvalidIssueKey(input))
        );
    }
    Ok(())
}

#[test]
fn repository_names_require_an_ascii_alphanumeric_first_character() -> backlog_core::Result<()> {
    let longest = format!("Z{}", ".".repeat(99));
    for valid in ["0", "valid-repo.name", "a-_.9", &longest] {
        assert_eq!(valid.parse::<RepositoryName>()?.as_ref(), valid);
    }
    for invalid in [
        "",
        "invalid repo name",
        "_repo",
        ".repo",
        "-repo",
        "répo",
        "a/b",
        "a\n",
        &"a".repeat(101),
    ] {
        assert_eq!(
            invalid.parse::<RepositoryName>(),
            Err(Error::InvalidRepositoryName(invalid.into()))
        );
    }
    Ok(())
}

#[test]
fn numeric_strings_preserve_id_and_key_disambiguation() -> backlog_core::Result<()> {
    let project = "001".parse::<ProjectIdOrKey>()?;
    assert_eq!(project.to_string(), "1");
    assert!(matches!(project, ProjectIdOrKey::EitherIdOrKey(_, key) if key.as_ref() == "001"));
    assert!(matches!(
        "001".parse::<RepositoryIdOrName>()?,
        RepositoryIdOrName::Id(_)
    ));
    assert!(matches!(
        "4294967296".parse::<RepositoryIdOrName>()?,
        RepositoryIdOrName::Name(_)
    ));
    Ok(())
}

#[test]
fn response_identifiers_can_be_less_restrictive_than_user_input() -> serde_json::Result<()> {
    let space: SpaceKey = serde_json::from_str(r#""MYSPACE""#)?;
    assert_eq!(space.as_ref(), "MYSPACE");
    assert!(space.as_ref().parse::<SpaceKey>().is_err());
    let document: DocumentId = serde_json::from_str(r#""doc1""#)?;
    assert_eq!(document.as_str(), "doc1");
    assert!(document.as_str().parse::<DocumentId>().is_err());
    Ok(())
}

#[test]
fn project_key_boundaries() {
    for valid in ["BLG", "TOO_LONG_PROJECT_KEY_LN25"] {
        assert_eq!(
            valid.parse::<ProjectKey>().map(String::from),
            Ok(valid.to_owned())
        );
    }
    for invalid in ["", "B$G", "TOO_LONG_PROJECT_KEY_LEN26"] {
        assert_eq!(
            invalid.parse::<ProjectKey>(),
            Err(Error::InvalidProjectKey(invalid.into()))
        );
    }
}

#[test]
fn issue_key_boundaries() -> backlog_core::Result<()> {
    for valid in ["BLG-9", "BLG-123", "TOO_LONG_PROJECT_KEY_LN25-9999"] {
        let issue: IssueKey = valid.parse()?;
        assert_eq!(issue.to_string(), valid);
    }
    for invalid in [
        "BLG-09",
        "BLG9",
        "BLG-0",
        "BLG-a9",
        "TOO_LONG_PROJECT_KEY_LEN26-123",
        "PROJ-9999999999999",
    ] {
        assert_eq!(
            invalid.parse::<IssueKey>(),
            Err(Error::InvalidIssueKey(invalid.into()))
        );
    }
    Ok(())
}

#[test]
fn issue_key_json_round_trip() -> serde_json::Result<()> {
    let json = r#""BLG-123""#;
    let key: IssueKey = serde_json::from_str(json)?;
    assert_eq!(key.project_key().as_ref(), "BLG");
    assert_eq!(serde_json::to_string(&key)?, json);
    let escaped: IssueKey = serde_json::from_str(r#""BLG\u002d123""#)?;
    assert_eq!(key, escaped);
    let owned: IssueKey = serde_json::from_value(serde_json::json!("BLG-123"))?;
    assert_eq!(key, owned);
    assert!(serde_json::from_str::<IssueKey>(r#""invalid-key""#).is_err());
    Ok(())
}

#[test]
fn space_key_boundaries() {
    for valid in ["a-1", "nulab", "nulab-inc", "too-long10"] {
        assert_eq!(
            valid.parse::<SpaceKey>().map(String::from),
            Ok(valid.to_owned())
        );
    }
    for invalid in ["NULAB", "nulab_inc", "nu", "too-long-11", "あ", "a1b\n"] {
        assert_eq!(
            invalid.parse::<SpaceKey>(),
            Err(Error::InvalidSpaceKey(invalid.into()))
        );
    }
}
