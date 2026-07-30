use crate::Tres;
use serde::{Serialize, Serializer};

// region serialize 处理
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
                "cannot serialize Tres::Absent; use #[serde(skip_serializing_if = \"tres::Tres::is_absent\")] on struct fields",
            )),
            Tres::Null => serializer.serialize_none(),
            Tres::Value(value) => value.serialize(serializer),
        }
    }
}
//endregion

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
