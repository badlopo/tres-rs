extern crate proc_macro;
use darling::FromMeta;
use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemStruct, Type, parse_macro_input, parse_quote};

fn is_tres(ty: &Type, tres_name: &str) -> bool {
    match ty {
        Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == tres_name),
        _ => false,
    }
}

/// Injects the serde attributes needed for `Tres` fields to serialize and deserialize correctly.
/// Only structs are supported.
///
/// # Attribute order
///
/// The `#[tres_object]` **MUST** be placed above `#[derive(...)]`.
///
/// Since rust expands attributes outside-in, if `derive(Serialize)` / `derive(Deserialize)`
/// runs first, it will not see the serde attributes this macro injects, and they will
/// have no effect.
///
/// # Usage
///
/// All below are accepted:
/// - `#[tres_object]`
/// - `#[tres_object(serialize)]`
/// - `#[tres_object(serialize = true)]`
/// - `#[tres_object(serialize = "true")]`
/// - `#[tres_object(tres_name = "MyTres")]`
///
/// Parameters:
/// - `serialize` — when truthy, add `skip_serializing_if` on matching fields.
/// - `deserialize` — when truthy, add `default` on matching fields.
/// - `tres_name` — the type name used to recognize `Tres` fields (default: `"Tres"`).
///   Useful if you rename or alias the type, e.g. `use tres::Tres as MyTres`.
///
/// **Note:**
/// - If neither `serialize` nor `deserialize` is specified, both default to `true`
///   (e.g. `#[tres_object]` and `#[tres_object(tres_name = "MyTres")]`).
/// - If only one of them is specified, the other defaults to `false`
///   (e.g. `#[tres_object(serialize)]` → `serialize=true, deserialize=false`).
/// - Do not rename the `tres` crate dependency (e.g. `my_tres = { package = "tres", ... }`).
///   The injected `skip_serializing_if` path is hardcoded as `tres::Tres::is_absent`.
///
/// # Example
///
/// ```rust,ignore
/// #[tres_object]
/// #[derive(Debug, Serialize, Deserialize)]
/// struct MyStruct {
///     absent: Tres<String>,
///     null: Tres<String>,
///     value: Tres<String>,
/// }
///
/// fn main() {
///     let obj = MyStruct {
///         absent: Tres::Absent,
///         null: Tres::Null,
///         value: Tres::Value("hello".into()),
///     };
///
///     // Serialize: Absent fields are skipped
///     // => {"null":null,"value":"hello"}
///     println!("{:?}", serde_json::to_string(&obj).unwrap());
///
///     // Deserialize: missing fields become Absent, null becomes Null
///     let json = r#"{"null":null,"value":"hello"}"#;
///     let obj: MyStruct = serde_json::from_str(json).unwrap();
///     println!("{:?}", obj);
/// }
/// ```
#[proc_macro_attribute]
pub fn tres_object(attr: TokenStream, item: TokenStream) -> TokenStream {
    #[derive(Debug, FromMeta)]
    #[darling(derive_syn_parse)]
    struct TresObjectMacroAttrs {
        serialize: Option<bool>,
        deserialize: Option<bool>,
        tres_name: Option<String>,
    }

    let (tres_name, serialize, deserialize) = if attr.is_empty() {
        ("Tres".to_string(), true, true)
    } else {
        match syn::parse::<TresObjectMacroAttrs>(attr) {
            Ok(TresObjectMacroAttrs {
                tres_name,
                serialize,
                deserialize,
            }) => {
                let tres_name = tres_name.unwrap_or_else(|| "Tres".to_string());
                match (serialize, deserialize) {
                    (None, None) => (tres_name, true, true),
                    (Some(v1), None) => (tres_name, v1, false),
                    (None, Some(v2)) => (tres_name, false, v2),
                    (Some(v1), Some(v2)) => (tres_name, v1, v2),
                }
            }
            Err(e) => return e.to_compile_error().into(),
        }
    };

    let mut input = parse_macro_input!(item as ItemStruct);

    for field in &mut input.fields {
        if is_tres(&field.ty, &tres_name) {
            if serialize {
                field.attrs.push(parse_quote!(
                    #[serde(skip_serializing_if = "tres::Tres::is_absent")]
                ));
            }
            if deserialize {
                field.attrs.push(parse_quote!(
                    #[serde(default)]
                ));
            }
        }
    }

    quote! {#input}.into()
}
