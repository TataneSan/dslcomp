use std::collections::{HashMap, HashSet};

use crate::ast::Program;
use crate::diagnostic::Diagnostic;
use crate::expr::{parse_expression, BinOp, Expr};
use crate::ir::{IndexExpr, IrAssign, IrBinOp, IrExpr, IrField, IrGrid, IrKernel, IrProgram, IrSim};

pub fn lower(program: &Program) -> Result<IrProgram, Vec<Diagnostic>> {
    let field_names: HashSet<String> = program.fields.iter().map(|f| f.name.clone()).collect();
    let const_values: HashMap<String, f64> = program
        .consts
        .iter()
        .map(|c| (c.name.clone(), c.value))
        .collect();

    let mut errors = Vec::new();
    let mut kernels = Vec::new();

    for step in &program.steps {
        let mut ops = Vec::new();

        for assign in &step.assignments {
            let parsed = match parse_expression(&assign.rhs, assign.line) {
                Ok(expr) => expr,
                Err(err) => {
                    errors.push(err);
                    continue;
                }
            };

            let lowered_rhs = match lower_expr(&parsed, assign.line, &field_names, &const_values) {
                Ok(expr) => expr,
                Err(err) => {
                    errors.push(err);
                    continue;
                }
            };

            let mut lowered_dst = Vec::new();
            for idx in &assign.lhs_indices {
                match parse_expression(idx, assign.line)
                    .and_then(|expr| lower_index_expr(&expr, assign.line))
                {
                    Ok(idx_expr) => lowered_dst.push(idx_expr),
                    Err(err) => errors.push(err),
                }
            }

            if lowered_dst.len() != program.sim.dim {
                errors.push(Diagnostic::new(
                    assign.line,
                    format!(
                        "destination index for {} has {} dimensions, expected {}",
                        assign.lhs_field,
                        lowered_dst.len(),
                        program.sim.dim
                    ),
                ));
            }
            validate_index_values(&lowered_dst, assign.line, program.sim.dim, &mut errors);

            validate_index_dims(&lowered_rhs, assign.line, program.sim.dim, &mut errors);

            ops.push(IrAssign {
                dst_field: assign.lhs_field.clone(),
                dst_indices: lowered_dst,
                expr: lowered_rhs,
                line: assign.line,
            });
        }

        kernels.push(IrKernel {
            name: step.name.clone(),
            ops,
        });
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(IrProgram {
        sim: IrSim {
            name: program.sim.name.clone(),
            dim: program.sim.dim,
            dt: program.sim.dt,
            steps: program.sim.steps,
        },
        grid: IrGrid {
            name: program.grid.name.clone(),
            size: program.grid.size.clone(),
        },
        fields: program
            .fields
            .iter()
            .map(|field| IrField {
                name: field.name.clone(),
                scalar: field.scalar,
                dim: field.dim,
            })
            .collect(),
        kernels,
    })
}

fn lower_expr(
    expr: &Expr,
    line: usize,
    field_names: &HashSet<String>,
    const_values: &HashMap<String, f64>,
) -> Result<IrExpr, Diagnostic> {
    match expr {
        Expr::Number(value) => Ok(IrExpr::Const(*value)),
        Expr::Ident(name) => {
            if name == "dt" {
                Ok(IrExpr::Dt)
            } else if let Some(value) = const_values.get(name) {
                Ok(IrExpr::Const(*value))
            } else {
                Err(Diagnostic::new(
                    line,
                    format!(
                        "unsupported bare identifier '{name}' in expression, expected const/dt or indexed field"
                    ),
                ))
            }
        }
        Expr::UnaryMinus(inner) => Ok(IrExpr::UnaryMinus(Box::new(lower_expr(
            inner,
            line,
            field_names,
            const_values,
        )?))),
        Expr::Binary { op, left, right } => Ok(IrExpr::Binary {
            op: lower_bin_op(*op),
            left: Box::new(lower_expr(left, line, field_names, const_values)?),
            right: Box::new(lower_expr(right, line, field_names, const_values)?),
        }),
        Expr::Call { name, args } => {
            let mut lowered_args = Vec::new();
            for arg in args {
                lowered_args.push(lower_expr(arg, line, field_names, const_values)?);
            }
            Ok(IrExpr::Call {
                name: name.clone(),
                args: lowered_args,
            })
        }
        Expr::Index { base, indices } => {
            let mut lowered_indices = Vec::new();
            for idx in indices {
                lowered_indices.push(lower_index_expr(idx, line)?);
            }

            match base.as_ref() {
                Expr::Ident(field) => {
                    if !field_names.contains(field) {
                        return Err(Diagnostic::new(
                            line,
                            format!("indexed read uses undeclared field '{field}'"),
                        ));
                    }
                    Ok(IrExpr::Field {
                        field: field.clone(),
                        indices: lowered_indices,
                    })
                }
                Expr::Call { name, args } if name == "laplacian" => {
                    if args.len() != 1 {
                        return Err(Diagnostic::new(
                            line,
                            "laplacian(...) expects exactly one field argument",
                        ));
                    }
                    let field = match &args[0] {
                        Expr::Ident(field) => field,
                        _ => {
                            return Err(Diagnostic::new(
                                line,
                                "laplacian argument must be a field identifier",
                            ))
                        }
                    };
                    if !field_names.contains(field) {
                        return Err(Diagnostic::new(
                            line,
                            format!("laplacian argument references undeclared field '{field}'"),
                        ));
                    }
                    Ok(IrExpr::Laplacian {
                        field: field.clone(),
                        indices: lowered_indices,
                    })
                }
                _ => Err(Diagnostic::new(
                    line,
                    "unsupported indexed expression; expected field[...] or laplacian(field)[...]",
                )),
            }
        }
    }
}

fn lower_bin_op(op: BinOp) -> IrBinOp {
    match op {
        BinOp::Add => IrBinOp::Add,
        BinOp::Sub => IrBinOp::Sub,
        BinOp::Mul => IrBinOp::Mul,
        BinOp::Div => IrBinOp::Div,
    }
}

fn lower_index_expr(expr: &Expr, line: usize) -> Result<IndexExpr, Diagnostic> {
    match expr {
        Expr::Ident(name) => Ok(IndexExpr::Coord(name.clone())),
        Expr::Number(value) => {
            let int = numeric_to_i32(*value)
                .ok_or_else(|| Diagnostic::new(line, "index literal must be an integer"))?;
            Ok(IndexExpr::Const(int))
        }
        Expr::UnaryMinus(inner) => {
            if let Expr::Number(value) = inner.as_ref() {
                let int = numeric_to_i32(*value)
                    .ok_or_else(|| Diagnostic::new(line, "index literal must be an integer"))?;
                return Ok(IndexExpr::Const(-int));
            }
            Err(Diagnostic::new(
                line,
                "index unary minus only supports integer literals",
            ))
        }
        Expr::Binary { op, left, right } => {
            let coord = if let Expr::Ident(name) = left.as_ref() {
                name
            } else {
                return Err(Diagnostic::new(
                    line,
                    "index offsets must follow coord +/- int pattern",
                ));
            };

            let rhs_value = match right.as_ref() {
                Expr::Number(value) => numeric_to_i32(*value)
                    .ok_or_else(|| Diagnostic::new(line, "index offset must be an integer"))?,
                _ => {
                    return Err(Diagnostic::new(
                        line,
                        "index offsets must follow coord +/- int pattern",
                    ))
                }
            };

            let delta = match op {
                BinOp::Add => rhs_value,
                BinOp::Sub => -rhs_value,
                _ => {
                    return Err(Diagnostic::new(
                        line,
                        "index offsets must use + or - operators",
                    ))
                }
            };

            Ok(IndexExpr::Offset {
                coord: coord.clone(),
                delta,
            })
        }
        _ => Err(Diagnostic::new(
            line,
            "unsupported index expression, expected coord, coord+int or coord-int",
        )),
    }
}

fn numeric_to_i32(value: f64) -> Option<i32> {
    if value.fract() != 0.0 {
        return None;
    }
    if value < i32::MIN as f64 || value > i32::MAX as f64 {
        return None;
    }
    Some(value as i32)
}

fn validate_index_dims(expr: &IrExpr, line: usize, expected_dim: usize, errors: &mut Vec<Diagnostic>) {
    match expr {
        IrExpr::Field { indices, .. } | IrExpr::Laplacian { indices, .. } => {
            if indices.len() != expected_dim {
                errors.push(Diagnostic::new(
                    line,
                    format!(
                        "indexed expression uses {} dimensions, expected {}",
                        indices.len(),
                        expected_dim
                    ),
                ));
            }
            validate_index_values(indices, line, expected_dim, errors);
        }
        IrExpr::UnaryMinus(inner) => validate_index_dims(inner, line, expected_dim, errors),
        IrExpr::Binary { left, right, .. } => {
            validate_index_dims(left, line, expected_dim, errors);
            validate_index_dims(right, line, expected_dim, errors);
        }
        IrExpr::Call { args, .. } => {
            for arg in args {
                validate_index_dims(arg, line, expected_dim, errors);
            }
        }
        IrExpr::Const(_) | IrExpr::Dt => {}
    }
}

fn validate_index_values(
    indices: &[IndexExpr],
    line: usize,
    expected_dim: usize,
    errors: &mut Vec<Diagnostic>,
) {
    for idx in indices {
        match idx {
            IndexExpr::Coord(coord) => {
                if !is_valid_coord_name(coord, expected_dim) {
                    errors.push(Diagnostic::new(
                        line,
                        format!("unsupported coordinate '{coord}' for {expected_dim}D simulation"),
                    ));
                }
            }
            IndexExpr::Offset { coord, .. } => {
                if !is_valid_coord_name(coord, expected_dim) {
                    errors.push(Diagnostic::new(
                        line,
                        format!("unsupported coordinate '{coord}' for {expected_dim}D simulation"),
                    ));
                }
            }
            IndexExpr::Const(_) => {}
        }
    }
}

fn is_valid_coord_name(name: &str, dim: usize) -> bool {
    match dim {
        1 => name == "x",
        2 => name == "x" || name == "y",
        3 => name == "x" || name == "y" || name == "z",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::{parser::parse_program, semantic::validate};

    use super::lower;

    #[test]
    fn lowers_heat_expression_to_ir() {
        let src = r#"
sim Heat2D {
  dim = 2
  dt = 0.001
  steps = 10
}

grid G {
  size = (64, 64)
  spacing = (dx, dy)
}

field T: field<f32, 2> on G
field T_next: field<f32, 2> on G
const alpha: f32 = 0.1

step evolve {
  T_next[x, y] = T[x, y] + dt * alpha * laplacian(T)[x, y]
}
"#;
        let program = parse_program(src).expect("program should parse");
        validate(&program).expect("semantic validation should pass");
        let ir = lower(&program).expect("lowering should pass");

        assert_eq!(ir.kernels.len(), 1);
        assert_eq!(ir.kernels[0].ops.len(), 1);
    }
}
