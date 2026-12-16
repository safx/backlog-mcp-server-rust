use backlog_core::{ApiDate, Date};
use chrono::{DateTime, Utc};

#[test]
fn api_date_reads_its_own_output_at_midnight_utc() -> Result<(), Box<dyn std::error::Error>> {
    let original = ApiDate::new("2024-02-29T23:59:59Z".parse()?);
    let json = serde_json::to_string(&original)?;
    assert_eq!(json, r#""2024-02-29""#);

    let parsed: ApiDate = serde_json::from_str(&json)?;
    let midnight: DateTime<Utc> = "2024-02-29T00:00:00Z".parse()?;
    assert_eq!(parsed.into_datetime(), midnight);
    assert_eq!(serde_json::to_string(&parsed)?, json);
    Ok(())
}

#[test]
fn timestamp_offsets_affect_api_date_but_preserve_the_local_calendar_date()
-> Result<(), Box<dyn std::error::Error>> {
    let json = r#""2025-01-01T01:23:45.678+09:00""#;
    let api_date: ApiDate = serde_json::from_str(json)?;
    let instant: DateTime<Utc> = "2024-12-31T16:23:45.678Z".parse()?;
    assert_eq!(api_date.into_datetime(), instant);
    assert_eq!(serde_json::to_string(&api_date)?, r#""2024-12-31""#);

    let date: Date = serde_json::from_str(json)?;
    assert_eq!(date.to_string(), "2025-01-01");
    assert_eq!(serde_json::to_string(&date)?, r#""2025-01-01T00:00:00Z""#);
    Ok(())
}

#[test]
fn invalid_dates_are_rejected() {
    for json in [
        r#""2023-02-29""#,
        r#""2024/03/01""#,
        r#""2024-03-01T25:00:00Z""#,
        "0",
        "null",
    ] {
        assert!(
            serde_json::from_str::<ApiDate>(json).is_err(),
            "ApiDate accepted {json}"
        );
        assert!(
            serde_json::from_str::<Date>(json).is_err(),
            "Date accepted {json}"
        );
    }
}
