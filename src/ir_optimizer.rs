use crate::ir::{IrBinOp, IrExpr, IrProgram};

pub fn optimize(program: &mut IrProgram) {
    for kernel in &mut program.kernels {
        for op in &mut kernel.ops {
            op.expr = simplify(op.expr.clone());
        }
    }
}

fn simplify(expr: IrExpr) -> IrExpr {
    match expr {
        IrExpr::UnaryMinus(inner) => {
            let inner = simplify(*inner);
            match inner {
                IrExpr::Const(v) => IrExpr::Const(-v),
                other => IrExpr::UnaryMinus(Box::new(other)),
            }
        }
        IrExpr::Binary { op, left, right } => {
            let left = simplify(*left);
            let right = simplify(*right);

            if let (IrExpr::Const(a), IrExpr::Const(b)) = (&left, &right) {
                let folded = match op {
                    IrBinOp::Add => a + b,
                    IrBinOp::Sub => a - b,
                    IrBinOp::Mul => a * b,
                    IrBinOp::Div => a / b,
                };
                return IrExpr::Const(folded);
            }

            match (op, &left, &right) {
                (IrBinOp::Add, _, IrExpr::Const(0.0)) => left,
                (IrBinOp::Add, IrExpr::Const(0.0), _) => right,
                (IrBinOp::Sub, _, IrExpr::Const(0.0)) => left,
                (IrBinOp::Mul, _, IrExpr::Const(1.0)) => left,
                (IrBinOp::Mul, IrExpr::Const(1.0), _) => right,
                (IrBinOp::Mul, _, IrExpr::Const(0.0)) => IrExpr::Const(0.0),
                (IrBinOp::Mul, IrExpr::Const(0.0), _) => IrExpr::Const(0.0),
                (IrBinOp::Div, _, IrExpr::Const(1.0)) => left,
                _ => IrExpr::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            }
        }
        IrExpr::Call { name, args } => IrExpr::Call {
            name,
            args: args.into_iter().map(simplify).collect(),
        },
        IrExpr::Field { .. }
        | IrExpr::Laplacian { .. }
        | IrExpr::Const(_)
        | IrExpr::Dt => expr,
    }
}

#[cfg(test)]
mod tests {
    use crate::ir::{IrAssign, IrBinOp, IrExpr, IrKernel, IrProgram, IrSim};

    use super::optimize;

    #[test]
    fn folds_constants_and_neutral_elements() {
        let mut ir = IrProgram {
            sim: IrSim {
                name: "S".to_string(),
                dim: 2,
                dt: 0.1,
                steps: 1,
            },
            grid: crate::ir::IrGrid {
                name: "G".to_string(),
                size: vec![8, 8],
            },
            fields: vec![],
            kernels: vec![IrKernel {
                name: "k".to_string(),
                ops: vec![IrAssign {
                    dst_field: "T".to_string(),
                    dst_indices: vec![],
                    expr: IrExpr::Binary {
                        op: IrBinOp::Mul,
                        left: Box::new(IrExpr::Binary {
                            op: IrBinOp::Add,
                            left: Box::new(IrExpr::Const(4.0)),
                            right: Box::new(IrExpr::Const(2.0)),
                        }),
                        right: Box::new(IrExpr::Const(1.0)),
                    },
                    line: 1,
                }],
            }],
        };

        optimize(&mut ir);
        assert_eq!(ir.kernels[0].ops[0].expr, IrExpr::Const(6.0));
    }
}
