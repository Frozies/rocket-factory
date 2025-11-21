use crate::ir::{Field, FieldType};
use heck::{ToSnakeCase};

/// Convert a field name to a Rust friendly identifier.
pub fn rust_field_name(name: &str) -> String {
    name.to_snake_case()
}

/// Map a field definition to a Rust type for struct fields.
/// Optionality is decided by the not_null flag.
pub fn rust_type_for_field(field: &Field) -> String {
    let base = match field.field_type {
        FieldType::String | FieldType::Text => "String".to_string(),
        FieldType::Uuid => "Uuid".to_string(),
        FieldType::Int => "i32".to_string(),
        FieldType::Bool => "bool".to_string(),
        FieldType::DateTime => "NaiveDateTime".to_string(),
    };

    if field.is_not_null || field.is_primary_key {
        base
    } else {
        format!("Option<{}>", base)
    }
}

/// Module name for a model, based on its name.
pub fn module_name_for_model(model_name: &str) -> String {
    model_name.to_snake_case()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Field, FieldType};

    #[test]
    fn field_name_snake_cases() {
        assert_eq!(rust_field_name("created_at"), "created_at");
        assert_eq!(rust_field_name("userId"), "user_id");
        assert_eq!(rust_field_name("UserID"), "user_id");
    }

    fn mk_field(name: &str, ft: FieldType, pk: bool, not_null: bool) -> Field {
        Field {
            name: name.to_string(),
            field_type: ft,
            is_primary_key: pk,
            is_not_null: not_null,
            is_unique: false,
            default: None,
            foreign_key: None,
        }
    }

    #[test]
    fn rust_type_optional_and_required() {
        let f_req = mk_field("id", FieldType::Uuid, true, true);
        assert_eq!(rust_type_for_field(&f_req), "Uuid");

        let mut f_opt = mk_field("maybe", FieldType::String, false, false);
        assert_eq!(rust_type_for_field(&f_opt), "Option<String>");

        f_opt.is_not_null = true;
        assert_eq!(rust_type_for_field(&f_opt), "String");
    }

    #[test]
    fn module_naming() {
        assert_eq!(module_name_for_model("User"), "user");
        assert_eq!(module_name_for_model("BlogPost"), "blog_post");
    }
}
