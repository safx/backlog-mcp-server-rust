use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Attribute, Data, DeriveInput, Error, Field, Fields, Lit, Meta, Result, Type,
    meta::ParseNestedMeta, spanned::Spanned,
};

#[derive(Default)]
struct FieldConfig {
    skip: bool,
    name: Option<String>,
    is_array: bool,
    date_format: Option<String>,
}

pub(super) fn expand_derive_to_form_params(input: &DeriveInput) -> Result<TokenStream> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(
            input.span(),
            "ToFormParams can only be derived for structs",
        ));
    };
    if matches!(data.fields, Fields::Unnamed(_)) {
        return Err(Error::new(
            data.fields.span(),
            "ToFormParams does not support tuple structs",
        ));
    }

    let struct_name = &input.ident;
    let field_serializations = data
        .fields
        .iter()
        .map(generate_field_serialization)
        .collect::<Result<TokenStream>>()?;

    Ok(quote! {
        impl From<&#struct_name> for Vec<(String, String)> {
            fn from(params: &#struct_name) -> Self {
                let mut __form_params = Vec::new();
                #field_serializations
                __form_params
            }
        }

        impl #struct_name {
            /// Returns unescaped query or form pairs, preserving repeated keys.
            pub fn to_form(&self) -> Vec<(String, String)> {
                self.into()
            }
        }
    })
}

fn generate_field_serialization(field: &Field) -> Result<TokenStream> {
    let field_name = field
        .ident
        .as_ref()
        .ok_or_else(|| Error::new(field.span(), "Field must have a name"))?;
    let config = parse_field_attributes(&field.attrs)?;
    if config.skip {
        return Ok(TokenStream::new());
    }

    let mut key = config
        .name
        .unwrap_or_else(|| snake_to_camel_case(&field_name.to_string()));
    if config.is_array {
        key.push_str("[]");
    }

    let optional = is_option_type(&field.ty);
    let value = if optional || config.is_array {
        quote!(__value)
    } else {
        quote!(params.#field_name)
    };
    // date_format applies only to scalar fields. Array elements always use to_string().
    let value = match (config.is_array, config.date_format) {
        (false, Some(format)) => quote!(#value.format(#format)),
        _ => value,
    };
    let push = quote! {
        __form_params.push((#key.to_string(), #value.to_string()));
    };

    Ok(match (config.is_array, optional) {
        (false, false) => push,
        (false, true) => quote! {
            if let Some(ref __value) = params.#field_name {
                #push
            }
        },
        (true, false) => quote! {
            for __value in &params.#field_name {
                #push
            }
        },
        (true, true) => quote! {
            if let Some(ref __values) = params.#field_name {
                for __value in __values {
                    #push
                }
            }
        },
    })
}

fn parse_field_attributes(attrs: &[Attribute]) -> Result<FieldConfig> {
    let mut config = FieldConfig::default();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("form")) {
        match &attr.meta {
            Meta::Path(_) => {
                return Err(Error::new(
                    attr.span(),
                    r#"#[form] attribute requires arguments. Use #[form(skip)], #[form(name = "...")], #[form(array)], or #[form(date_format = "...")]"#,
                ));
            }
            Meta::NameValue(value) => {
                return Err(Error::new(
                    value.span(),
                    "form attribute does not support this syntax",
                ));
            }
            Meta::List(list) => list.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    config.skip = true;
                } else if meta.path.is_ident("array") {
                    config.is_array = true;
                } else if meta.path.is_ident("name") {
                    config.name = Some(string_value(&meta, "name")?);
                } else if meta.path.is_ident("date_format") {
                    config.date_format = Some(string_value(&meta, "date_format")?);
                } else {
                    return Err(meta.error("unsupported form attribute"));
                }
                Ok(())
            })?,
        }
    }
    Ok(config)
}

fn string_value(meta: &ParseNestedMeta<'_>, name: &str) -> Result<String> {
    match meta.value()?.parse::<Lit>()? {
        Lit::Str(value) => Ok(value.value()),
        _ => Err(meta.error(format_args!("{name} attribute must be a string literal"))),
    }
}

fn is_option_type(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Option")
}

fn snake_to_camel_case(snake_str: &str) -> String {
    let mut camel = String::with_capacity(snake_str.len());
    let mut capitalize_next = false;

    for ch in snake_str.chars() {
        if ch == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            camel.push(ch.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            camel.push(ch);
        }
    }

    camel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_to_camel_case() {
        assert_eq!(snake_to_camel_case("user_id"), "userId");
        assert_eq!(snake_to_camel_case("notified_user_ids"), "notifiedUserIds");
        assert_eq!(snake_to_camel_case("content"), "content");
        assert_eq!(snake_to_camel_case("issue_id"), "issueId");
    }
}
