mod de;
mod ser;

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tres<T> {
    #[default]
    Absent,
    Null,
    Value(T),
}

impl<T> Tres<T> {
    pub fn is_absent(&self) -> bool {
        matches!(self, Tres::Absent)
    }
}

#[cfg(feature = "validator")]
pub mod validation {
    use super::Tres;
    use std::borrow::Cow;

    impl<T> validator::Validate for Tres<T>
    where
        T: validator::Validate,
    {
        fn validate(&self) -> Result<(), validator::ValidationErrors> {
            if let Tres::Value(v) = self {
                v.validate()
            } else {
                Ok(())
            }
        }
    }

    impl<T> validator::ValidateContains for Tres<T>
    where
        T: validator::ValidateContains,
    {
        fn validate_contains(&self, needle: &str) -> bool {
            if let Tres::Value(v) = self {
                v.validate_contains(needle)
            } else {
                true
            }
        }
    }

    impl<T> validator::ValidateEmail for Tres<T>
    where
        T: validator::ValidateEmail,
    {
        fn as_email_string(&self) -> Option<Cow<'_, str>> {
            if let Tres::Value(v) = self {
                v.as_email_string()
            } else {
                None
            }
        }
    }

    impl<T> validator::ValidateLength<u64> for Tres<T>
    where
        T: validator::ValidateLength<u64>,
    {
        fn length(&self) -> Option<u64> {
            if let Tres::Value(v) = self {
                v.length()
            } else {
                None
            }
        }
    }

    impl<T> validator::ValidateRange<T> for Tres<T>
    where
        T: validator::ValidateRange<T>,
    {
        fn greater_than(&self, max: T) -> Option<bool> {
            if let Tres::Value(v) = self {
                v.greater_than(max)
            } else {
                None
            }
        }

        fn less_than(&self, min: T) -> Option<bool> {
            if let Tres::Value(v) = self {
                v.less_than(min)
            } else {
                None
            }
        }
    }

    impl<T> validator::ValidateRegex for Tres<T>
    where
        T: validator::ValidateRegex,
    {
        fn validate_regex(&self, regex: impl validator::AsRegex) -> bool {
            if let Tres::Value(v) = self {
                v.validate_regex(regex)
            } else {
                true
            }
        }
    }

    impl<T> validator::ValidateRequired for Tres<T> {
        fn is_some(&self) -> bool {
            matches!(self, Tres::Value(_))
        }
    }
    impl<T> validator::ValidateUrl for Tres<T>
    where
        T: validator::ValidateUrl,
    {
        fn as_url_string(&self) -> Option<Cow<'_, str>> {
            if let Tres::Value(v) = self {
                v.as_url_string()
            } else {
                None
            }
        }
    }
}

pub use tres_macros::tres_object;
