use serde::{Deserialize, Serialize};
use tres::{Tres as MyTres, tres_object};

#[tres_object(tres_name = "MyTres")]
#[derive(Debug, Serialize, Deserialize)]
struct MyStruct {
    absent: MyTres<String>,
    null: MyTres<String>,
    value: MyTres<String>,
}

fn main() {
    let obj = MyStruct {
        absent: MyTres::Absent,
        null: MyTres::Null,
        value: MyTres::Value("hello".into()),
    };

    // Serialize: Absent fields are skipped
    // => {"null":null,"value":"hello"}
    println!("{:?}", serde_json::to_string(&obj).unwrap());

    // Deserialize: missing fields become Absent, null becomes Null
    let json = r#"{"null":null,"value":"hello"}"#;
    let obj: MyStruct = serde_json::from_str(json).unwrap();
    println!("{:?}", obj);
}

#[cfg(test)]
mod ser {
    use serde::Serialize;
    use tres::{Tres, tres_object};

    #[tres_object(serialize)]
    #[derive(Debug, Serialize, PartialEq, Eq)]
    struct Example {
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

#[cfg(test)]
mod de {
    use serde::Deserialize;
    use tres::{Tres, tres_object};

    #[tres_object(deserialize)]
    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Example {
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
