use crate::Tres;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use std::fmt;
use std::marker::PhantomData;

// region deserialize 处理
impl<'de, T> Deserialize<'de> for Tres<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TresVisitor<T>(PhantomData<T>);

        impl<'de, T> Visitor<'de> for TresVisitor<T>
        where
            T: Deserialize<'de>,
        {
            type Value = Tres<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("null or a value")
            }

            fn visit_none<E>(self) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(Tres::Null)
            }

            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: Deserializer<'de>,
            {
                T::deserialize(deserializer).map(Tres::Value)
            }
        }

        deserializer.deserialize_option(TresVisitor(PhantomData))
    }
}
// endregion
#[cfg(test)]
mod de_tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Example {
        #[serde(default)]
        field: Tres<String>,
    }

    #[test]
    fn absent_when_field_missing() {
        let value: Example = serde_json::from_str(r#"{"other": 1}"#).unwrap();
        assert_eq!(value.field, Tres::Absent);
    }

    #[test]
    fn null_when_field_is_null() {
        let value: Example = serde_json::from_str(r#"{"field": null}"#).unwrap();
        assert_eq!(value.field, Tres::Null);
    }

    #[test]
    fn value_when_field_is_present() {
        let value: Example = serde_json::from_str(r#"{"field": "hello"}"#).unwrap();
        assert_eq!(value.field, Tres::Value("hello".into()));
    }

    #[test]
    fn standalone_null() {
        let value: Tres<i32> = serde_json::from_str("null").unwrap();
        assert_eq!(value, Tres::Null);
    }

    #[test]
    fn standalone_value() {
        let value: Tres<i32> = serde_json::from_str("42").unwrap();
        assert_eq!(value, Tres::Value(42));
    }
}
