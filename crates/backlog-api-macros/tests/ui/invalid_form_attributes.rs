use backlog_api_macros::ToFormParams;

#[derive(ToFormParams)]
struct InvalidName {
    #[form(name = 42)]
    field: String,
}

#[derive(ToFormParams)]
struct InvalidDateFormat {
    #[form(date_format = false)]
    field: String,
}

#[derive(ToFormParams)]
struct UnknownAttribute {
    #[form(skip, unknown)]
    field: String,
}

#[derive(ToFormParams)]
struct InvalidSyntax {
    #[form = "skip"]
    field: String,
}

fn main() {}
