# 04 - Backends WebGPU et CUDA

## Objectif

Generer des kernels performants et equivalentes numeriquement pour deux cibles:

- WebGPU: WGSL + API de dispatch
- CUDA: `.cu` + nvcc + runtime host

## Backend WebGPU

### Mapping

- 2D/3D grid -> `@builtin(global_invocation_id)`
- Workgroup size initial: `(8,8,1)` ou `(16,16,1)` auto-tunable
- Buffers storage pour fields, uniforms pour constantes

### Contraintes WGSL

- Pas de recursion, pas d allocation dynamique
- `f64` limite selon hardware/browser: fallback `f32`
- Controle strict des types et alignements

### Sorties du compilateur

- `kernel.wgsl`
- `pipeline.json` (bindings, workgroup, dimensions)
- `runner.ts` ou `runner.rs` selon runtime choisi

## Backend CUDA

### Mapping

- grid/block: heuristiques sur dimensions data
- Usage shared memory pour stencil local
- Vectorisation la ou possible

### Sorties du compilateur

- `kernel.cu`
- `launcher.cpp` (allocation, copies, lancement)
- `compile.sh` / integration CMake

## Strategie d equivalence WebGPU vs CUDA

1. Meme IR source et memes passes numeriques
2. Differences de precision explicites dans metadata
3. Tests de non-regression sur kernels references

## Optimisations backend

- Kernel fusion pour limiter traffic memoire
- Tiling/shared memory (CUDA)
- Coalescing et elimination branches divergentes
- Precompute constantes invariantes
- Auto-tuning: tailles de block/workgroup sur bancs de test
