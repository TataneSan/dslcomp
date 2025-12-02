# 03 - Architecture du compilateur

## Vue globale

Pipeline cible:

1. Lexer/Parser -> AST
2. Analyse semantique + typage
3. Lowering AST -> IR haut niveau
4. Optimisations IR
5. Lowering vers IR backend (WGSL/CUDA)
6. Generation code + runtime metadata
7. Execution et profiling

## Composants

### Frontend

- Lexer: tokens, positions, erreurs lisibles
- Parser: LL(k) ou LALR(1) selon complexite finale
- AST: noeuds module, declaration, expression, stencil, step
- Diagnostic engine: messages actionnables avec span source

### Middle-end

- Symbol table + contraintes de types
- IR SSA simplifiee orientee kernels
- Analyse dependances (read/write sets)
- Transformation stencil -> acces memoire explicites
- Passes: CSE, constant folding, dead code elimination, algebraic simplification, kernel fusion

### Backend

- Lowering IR vers modele thread/block
- Mapping index logique -> index GPU
- Selection precision (`f32`, `f64` selon cible)
- Emetteur WGSL et CUDA C++

## Structure AST minimale

- `Program`
- `SimDecl`
- `GridDecl`
- `FieldDecl`
- `ConstDecl`
- `StepDecl`
- `Expr` (`Binary`, `Unary`, `Call`, `Index`, `Literal`, `Ident`)

## IR proposee

- Forme SSA pour simplifier optimisations
- Operations abstraites:
  - `load_field`, `store_field`
  - `stencil_laplacian`, `stencil_grad`
  - `math_*`
  - `select`, `clamp`
- Metadata:
  - shape, stride, halo, precision, access pattern

## Ordonnancement des passes

1. Name resolution
2. Type inference/check
3. Boundary-condition lowering
4. Stencil expansion
5. Algebraic optim
6. Memory/layout planning
7. Backend codegen

## Outils recommandes

- Language implementation: Rust (robuste, perf, enums pour AST/IR)
- Parser: `chumsky` ou `lalrpop`
- IR serialization: `serde` JSON pour debug
- Golden tests: snapshot AST/IR/codegen
