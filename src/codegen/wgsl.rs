use std::path::Path;

use crate::ast::Program;

pub fn emit(program: &Program, out_dir: &Path) -> Result<Vec<String>, String> {
    if program.sim.dim != 2 && program.sim.dim != 3 {
        return Err("WGSL backend currently supports only 2D/3D simulations".to_string());
    }

    let mut code = String::new();
    code.push_str("struct Params {\n");
    code.push_str("  nx: u32,\n");
    code.push_str("  ny: u32,\n");
    if program.sim.dim == 3 {
        code.push_str("  nz: u32,\n");
    }
    code.push_str("  dt: f32,\n");
    code.push_str("};\n\n");

    for (idx, field) in program.fields.iter().enumerate() {
        code.push_str(&format!(
            "@group(0) @binding({idx}) var<storage, read_write> {}: array<{}>;\n",
            field.name,
            field.scalar.as_wgsl()
        ));
    }
    code.push_str(&format!(
        "@group(0) @binding({}) var<uniform> params: Params;\n\n",
        program.fields.len()
    ));

    if program.sim.dim == 2 {
        code.push_str(
            "fn idx2(x: u32, y: u32) -> u32 {\n  return y * params.nx + x;\n}\n\n",
        );
        code.push_str(
            "fn clampi(v: i32, lo: i32, hi: i32) -> i32 {\n  return min(max(v, lo), hi);\n}\n\n",
        );
    } else {
        code.push_str(
            "fn idx3(x: u32, y: u32, z: u32) -> u32 {\n  return (z * params.ny + y) * params.nx + x;\n}\n\n",
        );
        code.push_str(
            "fn clampi(v: i32, lo: i32, hi: i32) -> i32 {\n  return min(max(v, lo), hi);\n}\n\n",
        );
    }

    for field in &program.fields {
        if program.sim.dim == 2 {
            code.push_str(&format!(
                "fn laplacian_{name}(x: u32, y: u32) -> f32 {{\n  let xi = i32(x);\n  let yi = i32(y);\n  let xm = u32(clampi(xi - 1, 0, i32(params.nx) - 1));\n  let xp = u32(clampi(xi + 1, 0, i32(params.nx) - 1));\n  let ym = u32(clampi(yi - 1, 0, i32(params.ny) - 1));\n  let yp = u32(clampi(yi + 1, 0, i32(params.ny) - 1));\n\n  let c = {name}[idx2(x, y)];\n  let l = {name}[idx2(xm, y)];\n  let r = {name}[idx2(xp, y)];\n  let d = {name}[idx2(x, ym)];\n  let u = {name}[idx2(x, yp)];\n  return (l + r + d + u - 4.0 * c);\n}}\n\n",
                name = field.name
            ));
        } else {
            code.push_str(&format!(
                "fn laplacian_{name}(x: u32, y: u32, z: u32) -> f32 {{\n  let xi = i32(x);\n  let yi = i32(y);\n  let zi = i32(z);\n  let xm = u32(clampi(xi - 1, 0, i32(params.nx) - 1));\n  let xp = u32(clampi(xi + 1, 0, i32(params.nx) - 1));\n  let ym = u32(clampi(yi - 1, 0, i32(params.ny) - 1));\n  let yp = u32(clampi(yi + 1, 0, i32(params.ny) - 1));\n  let zm = u32(clampi(zi - 1, 0, i32(params.nz) - 1));\n  let zp = u32(clampi(zi + 1, 0, i32(params.nz) - 1));\n\n  let c = {name}[idx3(x, y, z)];\n  let x0 = {name}[idx3(xm, y, z)];\n  let x1 = {name}[idx3(xp, y, z)];\n  let y0 = {name}[idx3(x, ym, z)];\n  let y1 = {name}[idx3(x, yp, z)];\n  let z0 = {name}[idx3(x, y, zm)];\n  let z1 = {name}[idx3(x, y, zp)];\n  return (x0 + x1 + y0 + y1 + z0 + z1 - 6.0 * c);\n}}\n\n",
                name = field.name
            ));
        }
    }

    for step in &program.steps {
        code.push_str(&format!("@compute @workgroup_size(8, 8, 1)\nfn step_{}(@builtin(global_invocation_id) gid: vec3<u32>) {{\n", step.name));
        if program.sim.dim == 2 {
            code.push_str("  let x = gid.x;\n  let y = gid.y;\n  if (x >= params.nx || y >= params.ny) { return; }\n  let idx = idx2(x, y);\n\n");
        } else {
            code.push_str("  let x = gid.x;\n  let y = gid.y;\n  let z = gid.z;\n  if (x >= params.nx || y >= params.ny || z >= params.nz) { return; }\n  let idx = idx3(x, y, z);\n\n");
        }

        for assign in &step.assignments {
            let rhs = rewrite_expression(program, &assign.rhs);
            code.push_str(&format!("  {}[idx] = {};\n", assign.lhs_field, rhs));
        }
        code.push_str("}\n\n");
    }

    let shader_path = out_dir.join("kernel.wgsl");
    std::fs::write(&shader_path, code)
        .map_err(|e| format!("failed to write {}: {e}", shader_path.display()))?;

    let entries: Vec<String> = program
        .steps
        .iter()
        .map(|s| format!("\"step_{}\"", s.name))
        .collect();
    let metadata = format!(
        "{{\n  \"target\": \"webgpu\",\n  \"entry_points\": [{}],\n  \"workgroup\": [8, 8, 1],\n  \"dim\": {}\n}}\n",
        entries.join(", "),
        program.sim.dim
    );
    let meta_path = out_dir.join("pipeline.json");
    std::fs::write(&meta_path, metadata)
        .map_err(|e| format!("failed to write {}: {e}", meta_path.display()))?;

    Ok(vec![
        shader_path.display().to_string(),
        meta_path.display().to_string(),
    ])
}

fn rewrite_expression(program: &Program, expr: &str) -> String {
    let mut out = expr.to_string();

    for constant in &program.consts {
        out = replace_ident(&out, &constant.name, &float_literal(constant.value));
    }

    out = replace_ident(&out, "dt", "params.dt");

    if program.sim.dim == 2 {
        out = out.replace("[x, y]", "[idx]").replace("[x,y]", "[idx]");

        for field in &program.fields {
            let lap_a = format!("laplacian({})[idx]", field.name);
            let lap_b = format!("laplacian({}) [idx]", field.name);
            let replacement = format!("laplacian_{}(x, y)", field.name);
            out = out.replace(&lap_a, &replacement);
            out = out.replace(&lap_b, &replacement);
        }
    } else {
        out = out
            .replace("[x, y, z]", "[idx]")
            .replace("[x,y,z]", "[idx]");

        for field in &program.fields {
            let lap_a = format!("laplacian({})[idx]", field.name);
            let lap_b = format!("laplacian({}) [idx]", field.name);
            let replacement = format!("laplacian_{}(x, y, z)", field.name);
            out = out.replace(&lap_a, &replacement);
            out = out.replace(&lap_b, &replacement);
        }
    }

    out
}

fn float_literal(value: f64) -> String {
    let mut txt = format!("{value}");
    if !txt.contains('.') {
        txt.push_str(".0");
    }
    txt
}

fn replace_ident(input: &str, ident: &str, replacement: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut i = 0;

    while i < chars.len() {
        if !is_ident_start(chars[i]) {
            out.push(chars[i]);
            i += 1;
            continue;
        }

        let start = i;
        i += 1;
        while i < chars.len() && is_ident_continue(chars[i]) {
            i += 1;
        }
        let token: String = chars[start..i].iter().collect();

        if token == ident {
            out.push_str(replacement);
        } else {
            out.push_str(&token);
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
