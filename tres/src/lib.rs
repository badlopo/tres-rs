use serde::de::{self, Visitor};
use serde::ser::Serialize;
use serde::{Deserialize, Deserializer, Serializer};
use std::fmt;
use std::marker::PhantomData;

#[derive(Debug, Default, PartialEq, Eq)]
pub enum Tres<T> {
    #[default]
    Absent,
    Null,
    Value(T),
}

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
                E: de::Error,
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

// region serialize 处理
impl<T> Tres<T> {
    pub fn is_absent(tres: &Self) -> bool {
        matches!(tres, Tres::Absent)
    }
}

impl<T> Serialize for Tres<T>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Tres::Absent => Err(serde::ser::Error::custom(
                "cannot serialize Tres::Absent; use #[serde(skip_serializing_if = \"Tres::is_absent\")] on struct fields",
            )),
            Tres::Null => serializer.serialize_none(),
            Tres::Value(value) => value.serialize(serializer),
        }
    }
}
//endregion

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

#[cfg(test)]
mod ser_tests {
    use super::*;
    use serde::Serialize;

    #[derive(Debug, Serialize, PartialEq, Eq)]
    struct Example {
        #[serde(skip_serializing_if = "Tres::is_absent")]
        field: Tres<String>,
    }

    #[test]
    fn absent_serializes_as_missing_field() {
        let value = Example {
            field: Tres::Absent,
        };
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, "{}");
    }

    #[test]
    fn null_serializes_as_null() {
        let value = Example { field: Tres::Null };
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, r#"{"field":null}"#);
    }

    #[test]
    fn value_serializes_normally() {
        let value = Example {
            field: Tres::Value("hello".into()),
        };
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, r#"{"field":"hello"}"#);
    }

    #[test]
    fn standalone_null_serializes() {
        let json = serde_json::to_string(&Tres::<i32>::Null).unwrap();
        assert_eq!(json, "null");
    }

    #[test]
    fn standalone_value_serializes() {
        let json = serde_json::to_string(&Tres::Value(42)).unwrap();
        assert_eq!(json, "42");
    }
}
