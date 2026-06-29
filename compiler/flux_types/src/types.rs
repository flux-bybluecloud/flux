#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Char,
    Unit,
    Unknown,
    Function(Vec<Type>, Box<Type>), // Params, Return type
    Struct(flux_sema::SymbolId),
    Enum(flux_sema::SymbolId),
}

impl Type {
    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::Int | Type::Float)
    }

    pub fn to_string(&self) -> String {
        match self {
            Type::Int => "Int".to_string(),
            Type::Float => "Float".to_string(),
            Type::Bool => "Bool".to_string(),
            Type::String => "String".to_string(),
            Type::Char => "Char".to_string(),
            Type::Unit => "Unit".to_string(),
            Type::Unknown => "Unknown".to_string(),
            Type::Function(params, ret) => {
                let params_str: Vec<String> = params.iter().map(|p| p.to_string()).collect();
                format!("fn({}) -> {}", params_str.join(", "), ret.to_string())
            }
            Type::Struct(id) => format!("Struct({:?})", id),
            Type::Enum(id) => format!("Enum({:?})", id),
        }
    }
}
