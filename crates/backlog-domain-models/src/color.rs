// Each palette defines the public order, CLI spellings, and Backlog hex codes together.
// Only the hex codes are valid in JSON and in the generated schema.
macro_rules! define_color {
    (
        $(#[$attr:meta])*
        pub enum $color:ident ($kind:literal) {
            $($variant:ident => ($name:literal, $hex:literal)),+ $(,)?
        }
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
        pub enum $color {
            $(#[serde(rename = $hex)] $variant),+
        }

        impl $color {
            /// Returns the hex code used by the Backlog API.
            pub fn as_hex(&self) -> &'static str {
                match self {
                    $(Self::$variant => $hex),+
                }
            }

            /// Returns the human-readable name of the color.
            pub fn name(&self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }

            /// Returns all available colors in palette order.
            pub fn all_colors() -> &'static [Self] {
                &[$(Self::$variant),+]
            }

            /// Returns all color names in palette order.
            pub fn all_names() -> Vec<&'static str> {
                vec![$($name),+]
            }

            /// Returns all hex codes in palette order.
            pub fn all_hex_codes() -> Vec<&'static str> {
                vec![$($hex),+]
            }
        }

        impl std::fmt::Display for $color {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_hex())
            }
        }

        impl std::str::FromStr for $color {
            type Err = $crate::ParseColorError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                const VALID_NAMES: &str = $crate::color::define_color!(@names $($name),+);
                match input {
                    $($hex | $name => Ok(Self::$variant),)+
                    _ => Err(Self::Err::new(input, $kind, VALID_NAMES)),
                }
            }
        }
    };
    (@names $first:literal $(, $rest:literal)*) => {
        concat!($first $(, ", ", $rest)*)
    };
}

pub(crate) use define_color;
