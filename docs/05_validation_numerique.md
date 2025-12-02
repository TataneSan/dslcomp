# 05 - Validation numerique

## Objectif

Garantir que les sorties GPU respectent des criteres scientifiques et restent stables a travers les optimisations.

## Strategie de reference

- Impl CPU reference en double precision (`f64`) pour chaque modele cible
- Jeux de cas analytiques quand possible (heat equation, wave simple)
- Benchmarks reproductibles (seed, hardware, version driver)

## Metriques

- Erreur absolue max
- Erreur relative L2
- Conservation (masse/energie selon modele)
- Stabilite temporelle (drift sur long run)

## Politique de tolerance

- `f32`: erreur relative <= `1e-4` (MVP)
- `f64` CUDA (si active): erreur relative <= `1e-8`
- Derive conservation <= `0.5%` apres N steps (selon probleme)

## Pyramid de tests

1. Unit tests: parser, typing, passes IR
2. Property tests: invariants AST/IR (pas de type invalide apres pass)
3. Differential tests: GPU vs CPU reference
4. Perf tests: budget latence compile + execution
5. Soak tests: longues iterations pour detecter instabilites

## Detecteurs automatiques

- Regression gate CI sur metriques numeriques
- Alertes en cas de depassement tolerance
- Snapshot des champs pour comparaison diff visuelle

## Rapport de validation

Chaque release produit:

- tableau erreurs par scenario
- performance par backend
- diff vs release precedente
- anomalies ouvertes / corrigees
