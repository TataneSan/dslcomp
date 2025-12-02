# 06 - Roadmap d execution

## Hypotheses planning

- Equipe type: 4 personnes
  - 1 frontend langage (parser/AST)
  - 1 middle-end optimisations/IR
  - 1 backend GPU
  - 1 runtime + QA numerique
- Duree cible MVP: 16 semaines

## Phases

### Phase 0 (S1-S2) - Cadrage technique

- Finaliser spec DSL MVP
- Definir IR et invariants
- Choisir stack technique (Rust + toolchain)
- Mettre en place CI, format, tests snapshots

Livrables:

- RFC DSL v0
- RFC IR v0
- Repo outille

### Phase 1 (S3-S6) - Frontend compilateur

- Lexer/parser + diagnostics
- AST + typage statique
- Tests syntaxe/semantique

Livrables:

- CLI `dslc parse` / `dslc check`
- 20+ exemples DSL valides/invalides

### Phase 2 (S7-S10) - IR et optimisations

- Lowering AST->IR
- Passes CSE, folding, DCE
- Lowering stencil et BC

Livrables:

- CLI `dslc ir --dump`
- Suite de tests invariants IR

### Phase 3 (S11-S13) - Codegen WebGPU + CUDA

- Emetteur WGSL
- Emetteur CUDA
- Runtime de lancement minimal

Livrables:

- CLI `dslc build --target webgpu|cuda`
- Execution heat2d sur les deux cibles

### Phase 4 (S14-S16) - Validation et perfs

- Differential tests CPU/GPU
- Profiling et tuning workgroup/block
- Stabilisation API et docs

Livrables:

- MVP release
- Rapport validation numerique
- Benchmarks baseline

## Jalons go/no-go

1. Fin S6: frontend stable et erreurs lisibles
2. Fin S10: IR optimisee sans regression semantique
3. Fin S13: kernels fonctionnels sur WebGPU + CUDA
4. Fin S16: validation numerique et perf acceptables

## Backlog V1 (post-MVP)

- Solveurs iteratifs avances
- Auto-tuner plus evolue
- Support maillage semi-structure
- API Python pour adoption scientifique
