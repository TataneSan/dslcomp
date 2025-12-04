use std::path::Path;

use crate::ir::IrProgram;

pub mod cuda;
pub mod wgsl;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    WebGpu,
    Cuda,
}

impl Target {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "webgpu" | "wgsl" => Some(Self::WebGpu),
            "cuda" => Some(Self::Cuda),
            _ => None,
        }
    }
}

pub fn emit(ir: &IrProgram, target: Target, out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create output directory {}: {e}", out_dir.display()))?;

    match target {
        Target::WebGpu => wgsl::emit(ir, out_dir),
        Target::Cuda => cuda::emit(ir, out_dir),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::{
        lowering::lower,
        parser::parse_program,
        semantic::validate,
    };

    use super::{emit, Target};

    const SAMPLE: &str = r#"
sim Heat2D {
  dim = 2
  dt = 0.001
  steps = 100
}

grid G {
  size = (32, 32)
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
    fn generates_webgpu_and_cuda_outputs() {
        let program = parse_program(SAMPLE).expect("parse should pass");
        validate(&program).expect("validation should pass");
        let ir = lower(&program).expect("lowering should pass");

        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be monotonic")
            .as_nanos();

        let wgsl_out = std::env::temp_dir().join(format!("dslc-wgsl-{suffix}"));
        let cuda_out = std::env::temp_dir().join(format!("dslc-cuda-{suffix}"));

        let wgsl_files = emit(&ir, Target::WebGpu, &wgsl_out).expect("wgsl emit should pass");
        let cuda_files = emit(&ir, Target::Cuda, &cuda_out).expect("cuda emit should pass");

        assert_eq!(wgsl_files.len(), 2);
        assert_eq!(cuda_files.len(), 2);
        assert!(wgsl_out.join("kernel.wgsl").exists());
        assert!(cuda_out.join("kernel.cu").exists());

        let _ = std::fs::remove_dir_all(wgsl_out);
        let _ = std::fs::remove_dir_all(cuda_out);
    }
}
