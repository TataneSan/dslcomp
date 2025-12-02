use std::collections::{HashMap, HashSet};

use crate::ast::{Program, ScalarType};
use crate::diagnostic::Diagnostic;

const INTRINSICS: &[&str] = &["sin", "cos", "sqrt", "exp", "dot", "length", "laplacian", "grad", "div"];

pub fn validate(program: &Program) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();

    if program.sim.dim == 0 || program.sim.dim > 3 {
        errors.push(Diagnostic::new(
            0,
            "sim.dim must be between 1 and 3 for the MVP",
        ));
    }
    if program.grid.size.len() != program.sim.dim {
        errors.push(Diagnostic::new(
            0,
            format!(
                "grid.size has {} dimensions but sim.dim is {}",
                program.grid.size.len(),
                program.sim.dim
            ),
        ));
    }
    if program.grid.spacing.len() != program.sim.dim {
        errors.push(Diagnostic::new(
            0,
            format!(
                "grid.spacing has {} dimensions but sim.dim is {}",
                program.grid.spacing.len(),
                program.sim.dim
            ),
        ));
    }

    let mut field_names = HashSet::new();
    let mut field_types = HashMap::new();
    for field in &program.fields {
        if !field_names.insert(field.name.clone()) {
            errors.push(Diagnostic::new(0, format!("duplicate field declaration: {}", field.name)));
        }
        if field.grid != program.grid.name {
            errors.push(Diagnostic::new(
                0,
                format!("field {} references unknown grid {}", field.name, field.grid),
            ));
        }
        if field.dim != program.sim.dim {
            errors.push(Diagnostic::new(
                0,
                format!(
                    "field {} has dimension {} but sim.dim is {}",
                    field.name, field.dim, program.sim.dim
                ),
            ));
        }
        field_types.insert(field.name.clone(), field.scalar);
    }

    if field_names.is_empty() {
        errors.push(Diagnostic::new(0, "at least one field must be declared"));
    }

    let mut const_names = HashSet::new();
    for cst in &program.consts {
        if !const_names.insert(cst.name.clone()) {
            errors.push(Diagnostic::new(0, format!("duplicate const declaration: {}", cst.name)));
        }
        if !cst.scalar.is_numeric() {
            errors.push(Diagnostic::new(0, format!("const {} must be numeric", cst.name)));
        }
    }

    for step in &program.steps {
        let mut writes = HashSet::new();

        for assign in &step.assignments {
            if assign.lhs_indices.len() != program.sim.dim {
                errors.push(Diagnostic::new(
                    assign.line,
                    format!(
                        "assignment for {} uses {} indices but sim.dim is {}",
                        assign.lhs_field,
                        assign.lhs_indices.len(),
                        program.sim.dim
                    ),
                ));
            }

            if !field_names.contains(&assign.lhs_field) {
                errors.push(Diagnostic::new(
                    assign.line,
                    format!("write to undeclared field {}", assign.lhs_field),
                ));
            }

            if !writes.insert(assign.lhs_field.clone()) {
                errors.push(Diagnostic::new(
                    assign.line,
                    format!("field {} written more than once in step {}", assign.lhs_field, step.name),
                ));
            }

            for reference in find_field_references(&assign.rhs) {
                if !field_names.contains(&reference) {
                    errors.push(Diagnostic::new(
                        assign.line,
                        format!("read from undeclared field {}", reference),
                    ));
                }
            }

            if let Some(scalar) = field_types.get(&assign.lhs_field) {
                if *scalar != ScalarType::F32 && *scalar != ScalarType::F64 {
                    errors.push(Diagnostic::new(
                        assign.line,
                        format!("field {} must be floating-point for arithmetic kernels", assign.lhs_field),
                    ));
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn find_field_references(rhs: &str) -> Vec<String> {
    let chars: Vec<char> = rhs.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        if !is_ident_start(chars[i]) {
            i += 1;
            continue;
        }

        let start = i;
        i += 1;
        while i < chars.len() && is_ident_continue(chars[i]) {
            i += 1;
        }

        let ident: String = chars[start..i].iter().collect();
        if INTRINSICS.contains(&ident.as_str()) {
            continue;
        }

        let mut j = i;
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }

        if j < chars.len() && chars[j] == '[' {
            out.push(ident);
        }
    }

    out
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use crate::parser::parse_program;

    use super::validate;

    #[test]
    fn detects_duplicate_write() {
        let src = r#"
sim Heat2D {
  dim = 2
  dt = 0.01
  steps = 20
}

grid G {
  size = (16, 16)
  spacing = (dx, dy)
}

field T: field<f32, 2> on G

step evolve {
  T[x, y] = 1.0
  T[x, y] = 2.0
}
"#;
        let program = parse_program(src).expect("program should parse");
        let errors = validate(&program).expect_err("validation should fail");
        assert!(errors.iter().any(|e| e.message.contains("written more than once")));
    }
}
