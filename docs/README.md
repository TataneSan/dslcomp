# Plan - Compilateur DSL vers GPU

Ce dossier contient un plan complet pour creer un mini langage de simulation 2D/3D compile vers WebGPU et CUDA.

## Fichiers

- `01_objectifs_scope.md`: vision, objectifs, contraintes et definition du succes.
- `02_langage_dsl.md`: specification du mini langage (syntaxe, types, semantique).
- `03_architecture_compilateur.md`: parser, AST, passes, IR et pipeline de compilation.
- `04_backend_webgpu_cuda.md`: generation de code pour WebGPU/WGSL et CUDA.
- `05_validation_numerique.md`: strategie de validation scientifique et numerique.
- `06_roadmap_execution.md`: roadmap par phases, jalons, equipe et planning.
- `07_risques_et_qualite.md`: risques, mitigation, tests, observabilite et gouvernance.

## Resultat attendu

A la fin de la roadmap, le projet doit fournir:

1. Un DSL stable pour modeles de simulation 2D/3D.
2. Un compilateur avec optimisation et generation multi-backend.
3. Une suite de validation numerique reproductible.
4. Un outillage DX (CLI, logs, benchs, docs, exemples).
