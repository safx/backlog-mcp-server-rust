use blg::custom_fields::{CustomFieldSpec, parse_custom_field_args, parse_custom_fields_json};
use serde_json::{Value, json};

#[test]
fn cli_and_json_resolve_the_same_custom_fields() {
    let args = [
        "1:text:old",
        "1:text:Sample text",
        "2:numeric:123.45",
        "3:date:2024-06-24",
        "4:single_list:100:Other: description",
        "5:multiple_list:100, 200,100:Other",
        "6:checkbox:10,20,30",
        "7:radio:400:",
        "8:textarea:Notes",
        "9:multiple_list:",
    ]
    .map(String::from);
    let json = json!({
        "1": {"type": "text", "value": "Sample text"},
        "2": {"type": "numeric", "value": 123.45},
        "3": {"type": "date", "value": "2024-06-24"},
        "4": {"type": "single_list", "id": 100, "other_value": "Other: description"},
        "5": {"type": "multiple_list", "ids": [100, 200, 100], "other_value": "Other"},
        "6": {"type": "check_box", "ids": [10, 20, 30]},
        "7": {"type": "radio", "id": 400, "other_value": ""},
        "8": {"type": "text_area", "value": "Notes"},
        "9": {"type": "multiple_list", "ids": []}
    });
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fields.json");
    std::fs::write(&path, json.to_string()).unwrap();
    let fields = parse_custom_fields_json(path.to_str().unwrap()).unwrap();
    assert_eq!(fields.len(), 9);
    assert_eq!(parse_custom_field_args(&args).unwrap(), fields);
}

#[test]
fn documented_field_types_are_accepted_without_changing_serialized_names() {
    for (input, canonical) in [
        (json!({"type": "checkbox", "ids": [4,2]}), "check_box"),
        (json!({"type": "textarea", "value": "abc"}), "text_area"),
    ] {
        let spec: CustomFieldSpec = serde_json::from_value(input).unwrap();
        let serialized: Value = serde_json::to_value(&spec).unwrap();
        assert_eq!(serialized["type"], canonical);
        let round_trip: CustomFieldSpec = serde_json::from_value(serialized).unwrap();
        assert_eq!(spec.to_input().unwrap(), round_trip.to_input().unwrap());
    }
}
