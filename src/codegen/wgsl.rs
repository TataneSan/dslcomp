use std::path::Path;

use crate::ir::{IndexExpr, IrBinOp, IrExpr, IrProgram};

pub fn emit(ir: &IrProgram, out_dir: &Path) -> Result<Vec<String>, String> {
    if ir.sim.dim != 2 && ir.sim.dim != 3 {
        return Err("WGSL backend currently supports only 2D/3D simulations".to_string());
    }

    let mut code = String::new();
    code.push_str("struct Params {\n");
    code.push_str("  nx: u32,\n");
    code.push_str("  ny: u32,\n");
    if ir.sim.dim == 3 {
        code.push_str("  nz: u32,\n");
    }
    code.push_str("  dt: f32,\n");
    code.push_str("};\n\n");

    for (idx, field) in ir.fields.iter().enumerate() {
        code.push_str(&format!(
            "@group(0) @binding({idx}) var<storage, read_write> {}: array<{}>;\n",
            field.name,
            field.scalar.as_wgsl()
        ));
    }
    code.push_str(&format!(
        "@group(0) @binding({}) var<uniform> params: Params;\n\n",
        ir.fields.len()
    ));

    if ir.sim.dim == 2 {
        code.push_str("fn idx2(x: u32, y: u32) -> u32 {\n  return y * params.nx + x;\n}\n\n");
    } else {
        code.push_str(
            "fn idx3(x: u32, y: u32, z: u32) -> u32 {\n  return (z * params.ny + y) * params.nx + x;\n}\n\n",
        );
    }
    code.push_str("fn clampi(v: i32, lo: i32, hi: i32) -> i32 {\n  return min(max(v, lo), hi);\n}\n\n");

    for field in &ir.fields {
        let ty = field.scalar.as_wgsl();
        if ir.sim.dim == 2 {
            code.push_str(&format!(
                "fn laplacian_{name}(x: u32, y: u32) -> {ty} {{\n  let xi = i32(x);\n  let yi = i32(y);\n  let xm = u32(clampi(xi - 1, 0, i32(params.nx) - 1));\n  let xp = u32(clampi(xi + 1, 0, i32(params.nx) - 1));\n  let ym = u32(clampi(yi - 1, 0, i32(params.ny) - 1));\n  let yp = u32(clampi(yi + 1, 0, i32(params.ny) - 1));\n\n  let c = {name}[idx2(x, y)];\n  let l = {name}[idx2(xm, y)];\n  let r = {name}[idx2(xp, y)];\n  let d = {name}[idx2(x, ym)];\n  let u = {name}[idx2(x, yp)];\n  return l + r + d + u - {four} * c;\n}}\n\n",
                name = field.name,
                four = literal_for_type(4.0, ty)
            ));
        } else {
            code.push_str(&format!(
                "fn laplacian_{name}(x: u32, y: u32, z: u32) -> {ty} {{\n  let xi = i32(x);\n  let yi = i32(y);\n  let zi = i32(z);\n  let xm = u32(clampi(xi - 1, 0, i32(params.nx) - 1));\n  let xp = u32(clampi(xi + 1, 0, i32(params.nx) - 1));\n  let ym = u32(clampi(yi - 1, 0, i32(params.ny) - 1));\n  let yp = u32(clampi(yi + 1, 0, i32(params.ny) - 1));\n  let zm = u32(clampi(zi - 1, 0, i32(params.nz) - 1));\n  let zp = u32(clampi(zi + 1, 0, i32(params.nz) - 1));\n\n  let c = {name}[idx3(x, y, z)];\n  let x0 = {name}[idx3(xm, y, z)];\n  let x1 = {name}[idx3(xp, y, z)];\n  let y0 = {name}[idx3(x, ym, z)];\n  let y1 = {name}[idx3(x, yp, z)];\n  let z0 = {name}[idx3(x, y, zm)];\n  let z1 = {name}[idx3(x, y, zp)];\n  return x0 + x1 + y0 + y1 + z0 + z1 - {six} * c;\n}}\n\n",
                name = field.name,
                six = literal_for_type(6.0, ty)
            ));
        }
    }

    for step in &ir.kernels {
        code.push_str(&format!(
            "@compute @workgroup_size(8, 8, 1)\nfn step_{}(@builtin(global_invocation_id) gid: vec3<u32>) {{\n",
            step.name
        ));

        if ir.sim.dim == 2 {
            code.push_str(
                "  let x = gid.x;\n  let y = gid.y;\n  if (x >= params.nx || y >= params.ny) { return; }\n\n",
            );
        } else {
            code.push_str(
                "  let x = gid.x;\n  let y = gid.y;\n  let z = gid.z;\n  if (x >= params.nx || y >= params.ny || z >= params.nz) { return; }\n\n",
            );
        }

        for (idx, op) in step.ops.iter().enumerate() {
            let out_idx = format!("out_idx_{idx}");
            code.push_str(&format!(
                "  let {out_idx} = {};\n",
                render_index_expr(&op.dst_indices, ir)
            ));
            code.push_str(&format!(
                "  {}[{out_idx}] = {};\n",
                op.dst_field,
                render_expr(&op.expr, ir)
            ));
        }

        code.push_str("}\n\n");
    }

    let shader_path = out_dir.join("kernel.wgsl");
    std::fs::write(&shader_path, code)
        .map_err(|e| format!("failed to write {}: {e}", shader_path.display()))?;

    let entries: Vec<String> = ir
        .kernels
        .iter()
        .map(|s| format!("\"step_{}\"", s.name))
        .collect();
    let metadata = format!(
        "{{\n  \"target\": \"webgpu\",\n  \"entry_points\": [{}],\n  \"workgroup\": [8, 8, 1],\n  \"dim\": {}\n}}\n",
        entries.join(", "),
        ir.sim.dim
    );
    let meta_path = out_dir.join("pipeline.json");
    std::fs::write(&meta_path, metadata)
        .map_err(|e| format!("failed to write {}: {e}", meta_path.display()))?;

    Ok(vec![
        shader_path.display().to_string(),
        meta_path.display().to_string(),
    ])
}

fn render_expr(expr: &IrExpr, ir: &IrProgram) -> String {
    match expr {
        IrExpr::Const(v) => float_literal(*v),
        IrExpr::Dt => "params.dt".to_string(),
        IrExpr::Field { field, indices } => {
            format!("{}[{}]", field, render_index_expr(indices, ir))
        }
        IrExpr::Laplacian { field, indices } => {
            let coords = indices
                .iter()
                .enumerate()
                .map(|(axis, idx)| render_coord_expr(idx, axis, ir))
                .collect::<Vec<_>>();
            format!("laplacian_{}({})", field, coords.join(", "))
        }
        IrExpr::UnaryMinus(inner) => format!("(-{})", render_expr(inner, ir)),
        IrExpr::Binary { op, left, right } => format!(
            "({} {} {})",
            render_expr(left, ir),
            render_bin_op(*op),
            render_expr(right, ir)
        ),
        IrExpr::Call { name, args } => {
            let args = args
                .iter()
                .map(|arg| render_expr(arg, ir))
                .collect::<Vec<_>>();
            format!("{}({})", name, args.join(", "))
        }
    }
}

fn render_index_expr(indices: &[IndexExpr], ir: &IrProgram) -> String {
    let coords = indices
        .iter()
        .enumerate()
        .map(|(axis, idx)| render_coord_expr(idx, axis, ir))
        .collect::<Vec<_>>();

    if ir.sim.dim == 2 {
        format!("idx2({}, {})", coords[0], coords[1])
    } else {
        format!("idx3({}, {}, {})", coords[0], coords[1], coords[2])
    }
}

fn render_coord_expr(index: &IndexExpr, axis: usize, ir: &IrProgram) -> String {
    let axis_extent = axis_param(axis, ir.sim.dim);
    match index {
        IndexExpr::Coord(name) => name.clone(),
        IndexExpr::Offset { coord, delta } => {
            if *delta >= 0 {
                format!(
                    "u32(clampi(i32({coord}) + {delta}, 0, i32({axis_extent}) - 1))"
                )
            } else {
                format!(
                    "u32(clampi(i32({coord}) - {}, 0, i32({axis_extent}) - 1))",
                    -delta
                )
            }
        }
        IndexExpr::Const(value) => {
            format!("u32(clampi({value}, 0, i32({axis_extent}) - 1))")
        }
    }
}

fn axis_param(axis: usize, dim: usize) -> &'static str {
    match (dim, axis) {
        (2, 0) => "params.nx",
        (2, 1) => "params.ny",
        (3, 0) => "params.nx",
        (3, 1) => "params.ny",
        (3, 2) => "params.nz",
        _ => "params.nx",
    }
}

fn render_bin_op(op: IrBinOp) -> &'static str {
    match op {
        IrBinOp::Add => "+",
        IrBinOp::Sub => "-",
        IrBinOp::Mul => "*",
        IrBinOp::Div => "/",
    }
}

fn float_literal(value: f64) -> String {
    let mut txt = format!("{value}");
    if !txt.contains('.') {
        txt.push_str(".0");
    }
    txt
}

fn literal_for_type(value: f64, _ty: &str) -> String {
    float_literal(value)
}
