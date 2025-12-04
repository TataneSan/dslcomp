use std::env;
use std::path::PathBuf;

use dslc::codegen::{emit, Target};
use dslc::ir_optimizer;
use dslc::lowering::lower;
use dslc::optimizer;
use dslc::parser::parse_program;
use dslc::semantic::validate;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return Err(usage());
    }

    match args[1].as_str() {
        "parse" => {
            if args.len() != 3 {
                return Err("usage: dslc parse <input.dsl>".to_string());
            }
            let source = std::fs::read_to_string(&args[2])
                .map_err(|e| format!("failed to read {}: {e}", args[2]))?;
            let program = parse_program(&source).map_err(format_diagnostics)?;
            println!("{:#?}", program);
            Ok(())
        }
        "check" => {
            if args.len() != 3 {
                return Err("usage: dslc check <input.dsl>".to_string());
            }
            let source = std::fs::read_to_string(&args[2])
                .map_err(|e| format!("failed to read {}: {e}", args[2]))?;
            let mut program = parse_program(&source).map_err(format_diagnostics)?;
            validate(&program).map_err(format_diagnostics)?;
            optimizer::optimize(&mut program);
            lower(&program).map_err(format_diagnostics)?;
            println!("OK: semantic and lowering checks passed");
            Ok(())
        }
        "ir" => {
            if args.len() != 3 {
                return Err("usage: dslc ir <input.dsl>".to_string());
            }
            let source = std::fs::read_to_string(&args[2])
                .map_err(|e| format!("failed to read {}: {e}", args[2]))?;
            let mut program = parse_program(&source).map_err(format_diagnostics)?;
            validate(&program).map_err(format_diagnostics)?;
            optimizer::optimize(&mut program);
            let mut ir = lower(&program).map_err(format_diagnostics)?;
            ir_optimizer::optimize(&mut ir);
            println!("{:#?}", ir);
            Ok(())
        }
        "build" => build_command(&args[2..]),
        _ => Err(usage()),
    }
}

fn build_command(args: &[String]) -> Result<(), String> {
    let mut target = None;
    let mut input = None;
    let mut out = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --target".to_string())?;
                target = Target::parse(val);
                if target.is_none() {
                    return Err(format!("unsupported target: {val}"));
                }
                i += 2;
            }
            "--input" | "-i" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --input".to_string())?;
                input = Some(PathBuf::from(val));
                i += 2;
            }
            "--out" | "-o" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --out".to_string())?;
                out = Some(PathBuf::from(val));
                i += 2;
            }
            unknown => {
                return Err(format!(
                    "unknown argument to build: {unknown}\nusage: dslc build --target <webgpu|cuda> --input <input.dsl> --out <dir>"
                ));
            }
        }
    }

    let target = target.ok_or_else(|| "build requires --target <webgpu|cuda>".to_string())?;
    let input = input.ok_or_else(|| "build requires --input <input.dsl>".to_string())?;
    let out = out.unwrap_or_else(|| PathBuf::from("build"));

    let source = std::fs::read_to_string(&input)
        .map_err(|e| format!("failed to read {}: {e}", input.display()))?;
    let mut program = parse_program(&source).map_err(format_diagnostics)?;
    validate(&program).map_err(format_diagnostics)?;
    optimizer::optimize(&mut program);

    let mut ir = lower(&program).map_err(format_diagnostics)?;
    ir_optimizer::optimize(&mut ir);

    let files = emit(&ir, target, &out)?;
    println!("generated files:");
    for file in files {
        println!("- {file}");
    }
    Ok(())
}

fn format_diagnostics(diags: Vec<dslc::diagnostic::Diagnostic>) -> String {
    diags
        .into_iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn usage() -> String {
    "usage:\n  dslc parse <input.dsl>\n  dslc check <input.dsl>\n  dslc ir <input.dsl>\n  dslc build --target <webgpu|cuda> --input <input.dsl> --out <dir>".to_string()
}
