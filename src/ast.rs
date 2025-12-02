use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub sim: SimDecl,
    pub grid: GridDecl,
    pub fields: Vec<FieldDecl>,
    pub consts: Vec<ConstDecl>,
    pub steps: Vec<StepDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimDecl {
    pub name: String,
    pub dim: usize,
    pub dt: f64,
    pub steps: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GridDecl {
    pub name: String,
    pub size: Vec<usize>,
    pub spacing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub name: String,
    pub scalar: ScalarType,
    pub dim: usize,
    pub grid: String,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ScalarType {
    F32,
    F64,
    I32,
    U32,
}

impl ScalarType {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "f32" => Some(Self::F32),
            "f64" => Some(Self::F64),
            "i32" => Some(Self::I32),
            "u32" => Some(Self::U32),
            _ => None,
        }
    }

    pub fn as_wgsl(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F64 => "f32",
            Self::I32 => "i32",
            Self::U32 => "u32",
        }
    }

    pub fn as_cuda(self) -> &'static str {
        match self {
            Self::F32 => "float",
            Self::F64 => "double",
            Self::I32 => "int",
            Self::U32 => "unsigned int",
        }
    }

    pub fn is_numeric(self) -> bool {
        true
    }
}

impl fmt::Display for ScalarType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::I32 => "i32",
            Self::U32 => "u32",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstDecl {
    pub name: String,
    pub scalar: ScalarType,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepDecl {
    pub name: String,
    pub assignments: Vec<Assignment>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    pub lhs_field: String,
    pub lhs_indices: Vec<String>,
    pub rhs: String,
    pub line: usize,
}
