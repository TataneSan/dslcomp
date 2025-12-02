use crate::ast::{Assignment, ConstDecl, FieldDecl, GridDecl, Program, ScalarType, SimDecl, StepDecl};
use crate::diagnostic::Diagnostic;

pub fn parse_program(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let lines: Vec<(usize, String)> = source
        .lines()
        .enumerate()
        .map(|(idx, raw)| (idx + 1, strip_comments(raw).trim().to_string()))
        .collect();

    let mut sim: Option<SimDecl> = None;
    let mut grid: Option<GridDecl> = None;
    let mut fields = Vec::new();
    let mut consts = Vec::new();
    let mut steps = Vec::new();

    let mut i = 0;
    while i < lines.len() {
        let (line_no, line) = &lines[i];
        if line.is_empty() {
            i += 1;
            continue;
        }

        if line.starts_with("sim ") {
            match parse_sim_block(&lines, i) {
                Ok((decl, next_i)) => {
                    if sim.is_some() {
                        errors.push(Diagnostic::new(*line_no, "duplicate sim block"));
                    }
                    sim = Some(decl);
                    i = next_i;
                    continue;
                }
                Err(mut e) => {
                    errors.append(&mut e);
                    break;
                }
            }
        }

        if line.starts_with("grid ") {
            match parse_grid_block(&lines, i) {
                Ok((decl, next_i)) => {
                    if grid.is_some() {
                        errors.push(Diagnostic::new(*line_no, "duplicate grid block"));
                    }
                    grid = Some(decl);
                    i = next_i;
                    continue;
                }
                Err(mut e) => {
                    errors.append(&mut e);
                    break;
                }
            }
        }

        if line.starts_with("step ") {
            match parse_step_block(&lines, i) {
                Ok((decl, next_i)) => {
                    steps.push(decl);
                    i = next_i;
                    continue;
                }
                Err(mut e) => {
                    errors.append(&mut e);
                    break;
                }
            }
        }

        if line.starts_with("field ") {
            match parse_field_line(line, *line_no) {
                Ok(decl) => fields.push(decl),
                Err(err) => errors.push(err),
            }
            i += 1;
            continue;
        }

        if line.starts_with("const ") {
            match parse_const_line(line, *line_no) {
                Ok(decl) => consts.push(decl),
                Err(err) => errors.push(err),
            }
            i += 1;
            continue;
        }

        errors.push(Diagnostic::new(
            *line_no,
            format!("unknown top-level statement: {line}"),
        ));
        i += 1;
    }

    if sim.is_none() {
        errors.push(Diagnostic::new(0, "missing sim block"));
    }
    if grid.is_none() {
        errors.push(Diagnostic::new(0, "missing grid block"));
    }
    if steps.is_empty() {
        errors.push(Diagnostic::new(0, "missing step block"));
    }

    if errors.is_empty() {
        Ok(Program {
            sim: sim.expect("sim present"),
            grid: grid.expect("grid present"),
            fields,
            consts,
            steps,
        })
    } else {
        Err(errors)
    }
}

fn parse_sim_block(
    lines: &[(usize, String)],
    start: usize,
) -> Result<(SimDecl, usize), Vec<Diagnostic>> {
    let (line_no, header) = &lines[start];
    let (name, body, next_i) = collect_named_block("sim", header, lines, start)?;

    let mut dim = None;
    let mut dt = None;
    let mut steps = None;

    for (prop_line, prop_raw) in body {
        if prop_raw.is_empty() {
            continue;
        }
        let (k, v) = split_assignment(&prop_raw).ok_or_else(|| {
            vec![Diagnostic::new(
                prop_line,
                "expected key = value inside sim block",
            )]
        })?;
        match k {
            "dim" => dim = parse_usize(v, prop_line, "invalid sim.dim")?,
            "dt" => dt = parse_f64(v, prop_line, "invalid sim.dt")?,
            "steps" => steps = parse_usize(v, prop_line, "invalid sim.steps")?,
            _ => {
                return Err(vec![Diagnostic::new(
                    prop_line,
                    format!("unknown sim property: {k}"),
                )])
            }
        }
    }

    let mut errors = Vec::new();
    if dim.is_none() {
        errors.push(Diagnostic::new(*line_no, "sim.dim is required"));
    }
    if dt.is_none() {
        errors.push(Diagnostic::new(*line_no, "sim.dt is required"));
    }
    if steps.is_none() {
        errors.push(Diagnostic::new(*line_no, "sim.steps is required"));
    }

    if errors.is_empty() {
        Ok((
            SimDecl {
                name,
                dim: dim.expect("dim"),
                dt: dt.expect("dt"),
                steps: steps.expect("steps"),
            },
            next_i,
        ))
    } else {
        Err(errors)
    }
}

fn parse_grid_block(
    lines: &[(usize, String)],
    start: usize,
) -> Result<(GridDecl, usize), Vec<Diagnostic>> {
    let (line_no, header) = &lines[start];
    let (name, body, next_i) = collect_named_block("grid", header, lines, start)?;

    let mut size = None;
    let mut spacing = None;

    for (prop_line, prop_raw) in body {
        if prop_raw.is_empty() {
            continue;
        }
        let (k, v) = split_assignment(&prop_raw).ok_or_else(|| {
            vec![Diagnostic::new(
                prop_line,
                "expected key = value inside grid block",
            )]
        })?;
        match k {
            "size" => size = Some(parse_tuple_usize(v, prop_line)?),
            "spacing" => spacing = Some(parse_tuple_string(v, prop_line)?),
            _ => {
                return Err(vec![Diagnostic::new(
                    prop_line,
                    format!("unknown grid property: {k}"),
                )])
            }
        }
    }

    let mut errors = Vec::new();
    if size.is_none() {
        errors.push(Diagnostic::new(*line_no, "grid.size is required"));
    }
    if spacing.is_none() {
        errors.push(Diagnostic::new(*line_no, "grid.spacing is required"));
    }

    if errors.is_empty() {
        Ok((
            GridDecl {
                name,
                size: size.expect("size"),
                spacing: spacing.expect("spacing"),
            },
            next_i,
        ))
    } else {
        Err(errors)
    }
}

fn parse_step_block(
    lines: &[(usize, String)],
    start: usize,
) -> Result<(StepDecl, usize), Vec<Diagnostic>> {
    let (_, header) = &lines[start];
    let (name, body, next_i) = collect_named_block("step", header, lines, start)?;

    let mut assignments = Vec::new();
    let mut errors = Vec::new();

    for (line_no, raw) in body {
        if raw.is_empty() {
            continue;
        }
        match parse_assignment(&raw, line_no) {
            Ok(assign) => assignments.push(assign),
            Err(err) => errors.push(err),
        }
    }

    if assignments.is_empty() {
        errors.push(Diagnostic::new(start + 1, "step block has no assignments"));
    }

    if errors.is_empty() {
        Ok((StepDecl { name, assignments }, next_i))
    } else {
        Err(errors)
    }
}

fn parse_assignment(raw: &str, line_no: usize) -> Result<Assignment, Diagnostic> {
    let (lhs, rhs) = split_assignment(raw)
        .ok_or_else(|| Diagnostic::new(line_no, "expected assignment: lhs = rhs"))?;
    let open = lhs
        .find('[')
        .ok_or_else(|| Diagnostic::new(line_no, "lhs field access must include indices"))?;
    let close = lhs
        .rfind(']')
        .ok_or_else(|| Diagnostic::new(line_no, "lhs field access missing closing ]"))?;
    if close <= open {
        return Err(Diagnostic::new(line_no, "invalid lhs index syntax"));
    }

    let field = lhs[..open].trim().to_string();
    if field.is_empty() {
        return Err(Diagnostic::new(line_no, "missing lhs field name"));
    }

    let indices = lhs[open + 1..close]
        .split(',')
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();

    if indices.is_empty() {
        return Err(Diagnostic::new(line_no, "lhs must provide at least one index"));
    }

    Ok(Assignment {
        lhs_field: field,
        lhs_indices: indices,
        rhs: rhs.trim().to_string(),
        line: line_no,
    })
}

fn parse_field_line(raw: &str, line_no: usize) -> Result<FieldDecl, Diagnostic> {
    let rest = raw
        .strip_prefix("field ")
        .ok_or_else(|| Diagnostic::new(line_no, "invalid field declaration"))?;
    let (name, remainder) = rest
        .split_once(':')
        .ok_or_else(|| Diagnostic::new(line_no, "field declaration missing ':'"))?;

    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(Diagnostic::new(line_no, "field name is empty"));
    }

    let (type_part, grid_part) = remainder
        .split_once(" on ")
        .ok_or_else(|| Diagnostic::new(line_no, "field declaration missing 'on <grid>'"))?;

    let type_part = type_part.trim();
    let inner = type_part
        .strip_prefix("field<")
        .and_then(|s| s.strip_suffix('>'))
        .ok_or_else(|| {
            Diagnostic::new(
                line_no,
                "field type must follow field<scalar, dimension> format",
            )
        })?;

    let mut segments = inner.split(',').map(str::trim);
    let scalar_raw = segments
        .next()
        .ok_or_else(|| Diagnostic::new(line_no, "field scalar type is missing"))?;
    let dim_raw = segments
        .next()
        .ok_or_else(|| Diagnostic::new(line_no, "field dimension is missing"))?;

    if segments.next().is_some() {
        return Err(Diagnostic::new(
            line_no,
            "field type only accepts two parameters",
        ));
    }

    let scalar = ScalarType::parse(scalar_raw)
        .ok_or_else(|| Diagnostic::new(line_no, format!("unsupported scalar type: {scalar_raw}")))?;
    let dim = dim_raw
        .parse::<usize>()
        .map_err(|_| Diagnostic::new(line_no, "invalid field dimension"))?;

    Ok(FieldDecl {
        name,
        scalar,
        dim,
        grid: grid_part.trim().to_string(),
    })
}

fn parse_const_line(raw: &str, line_no: usize) -> Result<ConstDecl, Diagnostic> {
    let rest = raw
        .strip_prefix("const ")
        .ok_or_else(|| Diagnostic::new(line_no, "invalid const declaration"))?;
    let (left, value_raw) = rest
        .split_once('=')
        .ok_or_else(|| Diagnostic::new(line_no, "const declaration missing '='"))?;
    let (name, scalar_raw) = left
        .split_once(':')
        .ok_or_else(|| Diagnostic::new(line_no, "const declaration missing ':'"))?;

    let scalar = ScalarType::parse(scalar_raw.trim())
        .ok_or_else(|| Diagnostic::new(line_no, "unsupported const scalar type"))?;
    let value = value_raw
        .trim()
        .parse::<f64>()
        .map_err(|_| Diagnostic::new(line_no, "invalid const numeric value"))?;

    Ok(ConstDecl {
        name: name.trim().to_string(),
        scalar,
        value,
    })
}

fn collect_named_block(
    keyword: &str,
    header: &str,
    lines: &[(usize, String)],
    start: usize,
) -> Result<(String, Vec<(usize, String)>, usize), Vec<Diagnostic>> {
    let prefix = format!("{keyword} ");
    let rest = header
        .strip_prefix(&prefix)
        .ok_or_else(|| vec![Diagnostic::new(lines[start].0, format!("expected {keyword} block"))])?;
    let (name_raw, after_name) = rest.split_once('{').ok_or_else(|| {
        vec![Diagnostic::new(
            lines[start].0,
            format!("{keyword} block header must include '{{'"),
        )]
    })?;
    let name = name_raw.trim().to_string();
    if name.is_empty() {
        return Err(vec![Diagnostic::new(
            lines[start].0,
            format!("{keyword} name is required"),
        )]);
    }

    let mut body = Vec::new();
    let mut depth: i32 = 1;
    let mut i = start;

    let first_tail = after_name.trim();
    if !first_tail.is_empty() {
        let without_trailing = first_tail.replace('}', "");
        let cleaned = without_trailing.trim();
        if !cleaned.is_empty() {
            body.push((lines[start].0, cleaned.to_string()));
        }
        depth -= first_tail.matches('}').count() as i32;
    }

    while depth > 0 {
        i += 1;
        if i >= lines.len() {
            return Err(vec![Diagnostic::new(
                lines[start].0,
                format!("unterminated {keyword} block"),
            )]);
        }

        let (line_no, raw_line) = &lines[i];
        let mut line = raw_line.clone();
        let opens = line.matches('{').count() as i32;
        let closes = line.matches('}').count() as i32;
        depth += opens;
        depth -= closes;

        line = line.replace('{', " ").replace('}', " ");
        let cleaned = line.trim();
        if !cleaned.is_empty() {
            body.push((*line_no, cleaned.to_string()));
        }
    }

    Ok((name, body, i + 1))
}

fn split_assignment(raw: &str) -> Option<(&str, &str)> {
    raw.split_once('=')
        .map(|(left, right)| (left.trim(), right.trim()))
}

fn parse_usize(
    raw: &str,
    line: usize,
    context: &'static str,
) -> Result<Option<usize>, Vec<Diagnostic>> {
    let value = raw
        .trim()
        .parse::<usize>()
        .map_err(|_| vec![Diagnostic::new(line, context)])?;
    Ok(Some(value))
}

fn parse_f64(raw: &str, line: usize, context: &'static str) -> Result<Option<f64>, Vec<Diagnostic>> {
    let value = raw
        .trim()
        .parse::<f64>()
        .map_err(|_| vec![Diagnostic::new(line, context)])?;
    Ok(Some(value))
}

fn parse_tuple_usize(raw: &str, line_no: usize) -> Result<Vec<usize>, Vec<Diagnostic>> {
    let entries = parse_tuple_tokens(raw, line_no)?;
    let mut out = Vec::new();
    for entry in entries {
        let value = entry
            .parse::<usize>()
            .map_err(|_| vec![Diagnostic::new(line_no, "grid.size requires integer values")])?;
        out.push(value);
    }
    Ok(out)
}

fn parse_tuple_string(raw: &str, line_no: usize) -> Result<Vec<String>, Vec<Diagnostic>> {
    let entries = parse_tuple_tokens(raw, line_no)?;
    Ok(entries.into_iter().map(ToOwned::to_owned).collect())
}

fn parse_tuple_tokens(raw: &str, line_no: usize) -> Result<Vec<&str>, Vec<Diagnostic>> {
    let inner = raw
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| vec![Diagnostic::new(line_no, "tuple must use parentheses")])?;
    let parts = inner
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if parts.is_empty() {
        return Err(vec![Diagnostic::new(line_no, "tuple cannot be empty")]);
    }
    Ok(parts)
}

fn strip_comments(line: &str) -> String {
    if let Some((head, _)) = line.split_once("//") {
        head.to_string()
    } else {
        line.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::parse_program;

    const SAMPLE: &str = r#"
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

    #[test]
    fn parse_smoke() {
        let program = parse_program(SAMPLE).expect("sample should parse");
        assert_eq!(program.sim.name, "Heat2D");
        assert_eq!(program.grid.size, vec![64, 64]);
        assert_eq!(program.fields.len(), 2);
        assert_eq!(program.steps.len(), 1);
    }
}
