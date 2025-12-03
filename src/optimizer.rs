use crate::ast::Program;

pub fn optimize(program: &mut Program) {
    for step in &mut program.steps {
        for assign in &mut step.assignments {
            assign.rhs = simplify_expr(&assign.rhs);
        }
    }
}

fn simplify_expr(expr: &str) -> String {
    let mut s = format!(" {} ", expr.trim());

    // Cheap peephole rules for MVP-level simplification.
    for token in ["0", "0.0", "0.0f", "0f"] {
        s = s.replace(&format!(" + {token} "), " ");
        s = s.replace(&format!(" - {token} "), " ");
    }

    for token in ["1", "1.0", "1.0f", "1f"] {
        s = s.replace(&format!(" * {token} "), " ");
        s = s.replace(&format!(" / {token} "), " ");
    }

    while s.contains("  ") {
        s = s.replace("  ", " ");
    }

    s.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::simplify_expr;

    #[test]
    fn simplification_rules_apply() {
        assert_eq!(simplify_expr("a + 0.0"), "a");
        assert_eq!(simplify_expr("a * 1.0"), "a");
        assert_eq!(simplify_expr("a - 0"), "a");
        assert_eq!(simplify_expr("a / 1"), "a");
    }
}
