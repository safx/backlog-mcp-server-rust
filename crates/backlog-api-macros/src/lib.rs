use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod to_form_params;

/// Derives `to_form(&self)` and `From<&Self> for Vec<(String, String)>`.
///
/// Both return unescaped pairs in field order. Field names default to camelCase.
/// An `Option` contributes its value when present. Empty strings are preserved.
/// Unit structs produce no pairs. Tuple structs and enums are unsupported.
///
/// # Field attributes
///
/// - `#[form(skip)]` omits the field.
/// - `#[form(name = "customName")]` overrides the key.
/// - `#[form(array)]` appends `[]` to the key and emits one pair per element
///   in iteration order, including duplicates. Empty collections emit no pairs.
/// - `#[form(date_format = "%Y-%m-%d")]` calls `format` on a scalar value.
///   Array elements always use `to_string`.
///
/// # Examples
///
/// ```
/// use backlog_api_macros::ToFormParams;
///
/// #[derive(ToFormParams)]
/// struct AddCommentParams {
///     content: String,
///     #[form(array, name = "notifiedUserId")]
///     notified_user_ids: Option<Vec<u32>>,
///     #[form(skip)]
///     issue_id: u32,
/// }
///
/// let params = AddCommentParams {
///     content: "A & B".into(),
///     notified_user_ids: Some(vec![7, 2]),
///     issue_id: 42,
/// };
/// let pairs = params.to_form();
/// assert_eq!(pairs, Vec::from(&params));
/// assert_eq!(pairs, [
///     ("content".to_owned(), "A & B".to_owned()),
///     ("notifiedUserId[]".to_owned(), "7".to_owned()),
///     ("notifiedUserId[]".to_owned(), "2".to_owned()),
/// ]);
/// ```
#[proc_macro_derive(ToFormParams, attributes(form))]
pub fn derive_to_form_params(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    to_form_params::expand_derive_to_form_params(&input)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}
