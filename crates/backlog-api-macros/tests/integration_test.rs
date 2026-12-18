use backlog_api_macros::ToFormParams;

fn pairs<const N: usize>(entries: [(&str, &str); N]) -> [(String, String); N] {
    entries.map(|(name, value)| (name.to_owned(), value.to_owned()))
}

#[derive(ToFormParams)]
struct SimpleParams {
    content: String,
    issue_id: u32,
}

#[derive(ToFormParams)]
struct OptionalParams {
    required_field: String,
    optional_field: Option<String>,
    optional_number: Option<u32>,
}

#[derive(ToFormParams)]
struct ArrayParams {
    content: String,
    #[form(array, name = "notifiedUserId")]
    notified_user_ids: Option<Vec<u32>>,
    #[form(array)]
    tag_ids: Vec<u32>,
}

#[derive(ToFormParams)]
struct CustomNameParams {
    #[form(name = "customName")]
    field_with_custom_name: String,
    normal_field: String,
}

#[derive(ToFormParams)]
struct SkipFieldParams {
    included_field: String,
    #[form(skip)]
    #[allow(dead_code)]
    skipped_field: String,
}

#[test]
fn test_simple_params() {
    let params = SimpleParams {
        content: "Hello".to_string(),
        issue_id: 123,
    };

    let expected = pairs([("content", "Hello"), ("issueId", "123")]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_optional_params() {
    let params = OptionalParams {
        required_field: "required".to_string(),
        optional_field: Some("optional".to_string()),
        optional_number: None,
    };

    let expected = pairs([("requiredField", "required"), ("optionalField", "optional")]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_array_params() {
    let params = ArrayParams {
        content: "Hello".to_string(),
        notified_user_ids: Some(vec![2, 1, 2]),
        tag_ids: vec![10, 20],
    };

    let expected = pairs([
        ("content", "Hello"),
        ("notifiedUserId[]", "2"),
        ("notifiedUserId[]", "1"),
        ("notifiedUserId[]", "2"),
        ("tagIds[]", "10"),
        ("tagIds[]", "20"),
    ]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_empty_optional_array() {
    let params = ArrayParams {
        content: "Hello".to_string(),
        notified_user_ids: None,
        tag_ids: vec![],
    };

    let expected = pairs([("content", "Hello")]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
    let empty = ArrayParams {
        notified_user_ids: Some(vec![]),
        ..params
    };
    assert_eq!(Vec::from(&empty), expected);
    assert_eq!(empty.to_form(), expected);
}

#[test]
fn test_custom_name() {
    let params = CustomNameParams {
        field_with_custom_name: "custom".to_string(),
        normal_field: "normal".to_string(),
    };

    let expected = pairs([("customName", "custom"), ("normalField", "normal")]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_skip_field() {
    let params = SkipFieldParams {
        included_field: "included".to_string(),
        skipped_field: "should not appear".to_string(),
    };

    let expected = pairs([("includedField", "included")]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_snake_case_to_camel_case_conversion() {
    #[derive(ToFormParams)]
    struct CaseTestParams {
        snake_case_field: String,
        already_camel: String,
        multi_word_snake_case: String,
    }

    let params = CaseTestParams {
        snake_case_field: "value1".to_string(),
        already_camel: "value2".to_string(),
        multi_word_snake_case: "value3".to_string(),
    };

    let expected = pairs([
        ("snakeCaseField", "value1"),
        ("alreadyCamel", "value2"),
        ("multiWordSnakeCase", "value3"),
    ]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn test_date_format_attribute() {
    use chrono::{DateTime, TimeZone, Utc};

    #[derive(ToFormParams)]
    struct DateFormatParams {
        content: String,
        #[form(date_format = "%Y-%m-%d")]
        start_date: DateTime<Utc>,
        #[form(name = "dueDate", date_format = "%Y-%m-%d")]
        due_date: Option<DateTime<Utc>>,
    }

    let start = Utc.with_ymd_and_hms(2024, 1, 15, 10, 30, 0).unwrap();
    let due = Utc.with_ymd_and_hms(2024, 2, 20, 0, 0, 0).unwrap();

    let params = DateFormatParams {
        content: "test".to_string(),
        start_date: start,
        due_date: Some(due),
    };

    let expected = pairs([
        ("content", "test"),
        ("startDate", "2024-01-15"),
        ("dueDate", "2024-02-20"),
    ]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
    let no_due_date = DateFormatParams {
        due_date: None,
        ..params
    };
    assert_eq!(Vec::from(&no_due_date), expected[..2]);
    assert_eq!(no_due_date.to_form(), expected[..2]);
}

#[test]
fn combined_attributes_keep_raw_values_and_repeated_names_in_order() {
    #[derive(ToFormParams)]
    struct Params {
        #[form(skip)]
        _internal: Vec<u8>,
        #[form(name = "value")]
        first: std::option::Option<String>,
        #[form(name = "discarded")]
        #[form(name = "value")]
        second: String,
        #[form(name = "tag")]
        #[form(array, date_format = "%Y")]
        tags: std::option::Option<Vec<String>>,
        flag: Option<bool>,
    }

    let params = Params {
        _internal: vec![1],
        first: Some(String::new()),
        second: "a+b & 日本語".to_owned(),
        tags: Some(vec![String::new(), "x".to_owned()]),
        flag: Some(false),
    };

    // Arrays use each element's string representation, even with date_format.
    let expected = pairs([
        ("value", ""),
        ("value", "a+b & 日本語"),
        ("tag[]", ""),
        ("tag[]", "x"),
        ("flag", "false"),
    ]);
    assert_eq!(Vec::from(&params), expected);
    assert_eq!(params.to_form(), expected);
}

#[test]
fn structs_without_serialized_fields_return_empty_forms() {
    #[derive(ToFormParams)]
    struct Unit;

    #[derive(ToFormParams)]
    struct Empty {}

    #[derive(ToFormParams)]
    struct Skipped {
        #[form(skip)]
        _field: (),
    }

    assert_eq!(Unit.to_form(), []);
    assert_eq!(Vec::from(&Unit), []);
    assert_eq!(Empty {}.to_form(), []);
    assert_eq!(Skipped { _field: () }.to_form(), []);
}
