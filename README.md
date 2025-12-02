# dslc - DSL to GPU Compiler (MVP)

Mini compilateur DSL pour simulations 2D/3D avec generation de code WebGPU (WGSL) et CUDA.

## Commandes

```bash
cargo run -- parse examples/heat2d.dsl
cargo run -- check examples/heat2d.dsl
cargo run -- build --target webgpu --input examples/heat2d.dsl --out build/webgpu
cargo run -- build --target cuda --input examples/heat2d.dsl --out build/cuda
```

## Portee MVP

- Parser DSL (sim, grid, field, const, step)
- AST + validation semantique minimale
- Generation de kernels WGSL/CUDA
- Tests unitaires pour parser, semantique et codegen

## Limites connues

- DSL volontairement restreint au sous-ensemble MVP
- Generation d expressions orientee stencil et arithmetique simple
- Runtime host de lancement CUDA/WebGPU non complet
