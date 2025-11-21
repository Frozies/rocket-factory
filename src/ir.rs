use std::collections::HashMap;

/// Top level schema representation.
#[derive(Debug, Clone)]
pub struct Schema {
    pub service_name: String,
    pub models: Vec<Model>,
    pub models_by_name: HashMap<String, usize>,
}

/// A model represents a table and its fields.
#[derive(Debug, Clone)]
pub struct Model {
    pub name: String,
    pub table_name: String,
    pub fields: Vec<Field>,
    pub relations: Vec<Relation>,
}

/// Field data type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    String,
    Uuid,
    Int,
    Bool,
    DateTime,
    Text,
}

/// A field in a model.
#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub field_type: FieldType,
    pub is_primary_key: bool,
    pub is_not_null: bool,
    pub is_unique: bool,
    pub default: Option<String>,
    pub foreign_key: Option<ForeignKey>,
}

/// Foreign key description taken from a field that references another model.
#[derive(Debug, Clone)]
pub struct ForeignKey {
    pub target_model: String,
    pub target_field: String,
}

/// Relationship between models inferred from foreign keys.
#[derive(Debug, Clone)]
pub struct Relation {
    pub relation_type: RelationType,
    pub source_model: String,
    pub target_model: String,
    pub source_field: String,
    pub target_field: String,
}

/// Relationship kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationType {
    ManyToOne,
    OneToMany,
}

impl Schema {
    pub fn new(service_name: String, models: Vec<Model>) -> Self {
        let mut models_by_name = HashMap::new();
        for (idx, m) in models.iter().enumerate() {
            models_by_name.insert(m.name.clone(), idx);
        }
        Schema {
            service_name,
            models,
            models_by_name,
        }
    }

    pub fn find_model(&self, name: &str) -> Option<&Model> {
        self.models_by_name.get(name).and_then(|idx| self.models.get(*idx))
    }

    pub fn primary_key_field<'a>(&self, model: &'a Model) -> Option<&'a Field> {
        for f in &model.fields {
            if f.is_primary_key {
                return Some(f);
            }
        }
        None
    }
}
