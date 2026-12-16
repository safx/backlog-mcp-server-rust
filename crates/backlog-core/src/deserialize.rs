use serde::de::{self, Deserializer, Visitor};
use std::{fmt, marker::PhantomData, str::FromStr};

/// Parse directly from the deserializer's buffer, including escaped and owned strings.
pub(crate) fn from_str<'de, D, T>(deserializer: D, expected: &'static str) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    struct Parse<T> {
        expected: &'static str,
        marker: PhantomData<T>,
    }

    impl<T: FromStr> Visitor<'_> for Parse<T>
    where
        T::Err: fmt::Display,
    {
        type Value = T;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.expected)
        }

        fn visit_str<E: de::Error>(self, input: &str) -> Result<T, E> {
            input.parse().map_err(E::custom)
        }
    }

    deserializer.deserialize_str(Parse {
        expected,
        marker: PhantomData,
    })
}
