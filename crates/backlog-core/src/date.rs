//! Calendar dates used in Backlog responses and custom fields.

use chrono::{DateTime, NaiveDate};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, str::FromStr};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Backlog represents date-only response fields as timestamps at midnight UTC.
const SER_FORMAT: &str = "%Y-%m-%dT00:00:00Z";

/// A calendar date that retains the date in the input timestamp's local offset.
///
/// Display uses `YYYY-MM-DD`. Serialization appends `T00:00:00Z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct Date(NaiveDate);

impl From<NaiveDate> for Date {
    fn from(date: NaiveDate) -> Self {
        Self(date)
    }
}

impl From<Date> for NaiveDate {
    fn from(date: Date) -> Self {
        date.0
    }
}

impl FromStr for Date {
    type Err = chrono::ParseError;

    /// Parses a calendar date or the date portion of a timestamp.
    ///
    /// # Errors
    ///
    /// Returns an error if the input is neither a date nor an RFC 3339 timestamp.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(datetime) = DateTime::parse_from_rfc3339(s) {
            Ok(Date(datetime.date_naive()))
        } else {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map(Date)
        }
    }
}

impl Serialize for Date {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(&self.0.format(SER_FORMAT))
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        crate::deserialize::from_str(deserializer, "a date or an RFC 3339 timestamp")
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_serialization() {
        let date = Date(NaiveDate::from_ymd_opt(2025, 12, 24).unwrap());
        let json = serde_json::to_string(&date).unwrap();
        assert_eq!(json, "\"2025-12-24T00:00:00Z\"");
    }

    #[test]
    fn test_date_deserialization_from_date() {
        let json = "\"2025-12-24\"";
        let date: Date = serde_json::from_str(json).unwrap();
        assert_eq!(date, Date(NaiveDate::from_ymd_opt(2025, 12, 24).unwrap()));
    }

    #[test]
    fn test_date_deserialization_from_datetime() {
        let json = "\"2025-12-24T10:30:00Z\"";
        let date: Date = serde_json::from_str(json).unwrap();
        assert_eq!(date, Date(NaiveDate::from_ymd_opt(2025, 12, 24).unwrap()));
    }

    #[test]
    fn test_date_deserialization_error() {
        let json = "\"2025/12/24\"";
        let result: Result<Date, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }
}
