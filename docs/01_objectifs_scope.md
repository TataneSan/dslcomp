# 01 - Objectifs et Scope

## Vision

Construire un compilateur qui transforme un DSL de simulation physique 2D/3D en kernels GPU executes sur:

- WebGPU (navigateur / desktop via WGSL)
- CUDA (NVIDIA, HPC / workstation)

Le DSL doit permettre de decrire des equations, conditions limites, maillages/grilles et schemas numeriques sans ecrire du code GPU bas niveau.

## Objectifs produit

1. Productivite: ecrire une simulation en DSL avec 5x moins de code qu en CUDA direct.
2. Performance: atteindre 60-85% des perfs d une implementation CUDA manuelle sur cas cibles.
3. Portabilite: une meme specification DSL executee sur WebGPU et CUDA.
4. Confiance numerique: erreurs bornees et validation automatique contre references.

## Scope fonctionnel (MVP -> V1)

### MVP

- Grille reguliere 2D/3D (stencil, diffusion, advection simple)
- Types scalaire/vectoriels (`f32`, `f64`, `vec2`, `vec3`, `vec4`)
- Steps explicites (Euler, RK2)
- Backend WebGPU + CUDA
- Runtime minimal pour allocation buffers, dispatch, collecte resultats

### V1

- Solveurs lineaires iteratifs (Jacobi, Gauss-Seidel, CG de base)
- Conditions limites plus riches (Dirichlet/Neumann/Periodique)
- AD basique pour gradient de parametres (optionnel)
- Multi-kernel fusion et auto-tuning simple

## Hors scope initial

- Support Vulkan/Metal/HIP natif
- Maillage non structure complexe
- Multi-GPU distribue
- DSL generaliste (on reste simulation numerique)

## KPI de succes

- Temps compile <= 3s pour un programme DSL moyen (MVP)
- Ecart max relatif <= 1e-4 (f32) vs reference CPU double precision
- Regression performance < 10% entre releases
- 90% de couverture sur passes critiques (parser, typing, lowering)
