use crate::ast::ScalarType;

#[derive(Debug, Clone, PartialEq)]
pub struct IrProgram {
    pub sim: IrSim,
    pub grid: IrGrid,
    pub fields: Vec<IrField>,
    pub kernels: Vec<IrKernel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrSim {
    pub name: String,
    pub dim: usize,
    pub dt: f64,
    pub steps: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrGrid {
    pub name: String,
    pub size: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrField {
    pub name: String,
    pub scalar: ScalarType,
    pub dim: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrKernel {
    pub name: String,
    pub ops: Vec<IrAssign>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrAssign {
    pub dst_field: String,
    pub dst_indices: Vec<IndexExpr>,
    pub expr: IrExpr,
    pub line: usize,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum IrBinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrExpr {
    Const(f64),
    Dt,
    Field {
        field: String,
        indices: Vec<IndexExpr>,
    },
    Laplacian {
        field: String,
        indices: Vec<IndexExpr>,
    },
    UnaryMinus(Box<IrExpr>),
    Binary {
        op: IrBinOp,
        left: Box<IrExpr>,
        right: Box<IrExpr>,
    },
    Call {
        name: String,
        args: Vec<IrExpr>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexExpr {
    Coord(String),
    Offset { coord: String, delta: i32 },
    Const(i32),
}
