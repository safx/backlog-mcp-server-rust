use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// A UTC timestamp sent to Backlog as a `YYYY-MM-DD` request parameter.
///
/// Formatting and serialization discard the time of day. Parsing a date without
/// a time sets it to midnight UTC. Equality and ordering use the full timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApiDate(DateTime<Utc>);

impl ApiDate {
    /// Retains the full timestamp until the date is formatted or serialized.
    #[must_use]
    pub fn new(datetime: DateTime<Utc>) -> Self {
        Self(datetime)
    }

    /// Returns the original timestamp, including its time of day.
    #[must_use]
    pub fn into_datetime(self) -> DateTime<Utc> {
        self.0
    }

    /// Borrows the original timestamp, including its time of day.
    #[must_use]
    pub fn datetime(&self) -> &DateTime<Utc> {
        &self.0
    }
}

impl FromStr for ApiDate {
    type Err = chrono::ParseError;

    /// Parses a calendar date or converts a timestamp to UTC.
    ///
    /// # Errors
    ///
    /// Returns an error if the input is neither a date nor an RFC 3339 timestamp.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if let Ok(date) = input.parse::<NaiveDate>() {
            return Ok(Self(date.and_time(NaiveTime::MIN).and_utc()));
        }
        input.parse().map(Self)
    }
}

impl From<DateTime<Utc>> for ApiDate {
    fn from(datetime: DateTime<Utc>) -> Self {
        Self::new(datetime)
    }
}

impl From<ApiDate> for DateTime<Utc> {
    fn from(api_date: ApiDate) -> Self {
        api_date.into_datetime()
    }
}

impl fmt::Display for ApiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

impl Serialize for ApiDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ApiDate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::deserialize::from_str(deserializer, "a date or an RFC 3339 timestamp")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_api_date_display() {
        let datetime = Utc.with_ymd_and_hms(2024, 6, 24, 12, 30, 45).unwrap();
        let api_date = ApiDate::new(datetime);

        assert_eq!(api_date.to_string(), "2024-06-24");
    }

    #[test]
    fn test_api_date_from_datetime() {
        let datetime = Utc.with_ymd_and_hms(2024, 1, 15, 9, 0, 0).unwrap();
        let api_date: ApiDate = datetime.into();

        assert_eq!(api_date.to_string(), "2024-01-15");
        assert_eq!(api_date.into_datetime(), datetime);
    }

    #[test]
    fn test_api_date_serialization() {
        let datetime = Utc.with_ymd_and_hms(2024, 12, 31, 23, 59, 59).unwrap();
        let api_date = ApiDate::new(datetime);

        let serialized = serde_json::to_string(&api_date).unwrap();
        assert_eq!(serialized, "\"2024-12-31\"");
    }

    #[test]
    fn test_api_date_ordering() {
        let date1 = ApiDate::new(Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap());
        let date2 = ApiDate::new(Utc.with_ymd_and_hms(2024, 12, 31, 23, 59, 59).unwrap());

        assert!(date1 < date2);
    }

    #[test]
    fn test_api_date_datetime_reference() {
        let datetime = Utc.with_ymd_and_hms(2024, 6, 24, 12, 30, 45).unwrap();
        let api_date = ApiDate::new(datetime);
        assert_eq!(*api_date.datetime(), datetime);
    }
}
