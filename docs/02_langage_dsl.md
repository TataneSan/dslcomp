# 02 - Specification du mini langage DSL

## Principes de design

- Declaratif pour la physique, explicite pour la discretisation.
- Deterministe et statiquement type.
- Syntaxe compacte proche pseudo-code scientifique.

## Elements de langage

### 1) Module

- `sim`: metadonnees de simulation (dimension, pas de temps)
- `grid`: definition de la grille 2D/3D
- `field`: champs scalaires/vectoriels
- `const`: constantes physiques
- `step`: equation d evolution

### 2) Types

- Scalaires: `i32`, `u32`, `f32`, `f64`, `bool`
- Vecteurs: `vec2<f32>`, `vec3<f32>`, `vec4<f32>`
- Matrices: `mat2`, `mat3`, `mat4` (V1)
- Tableaux indexables sur grille: `field<f32, 2>`, `field<vec3<f32>, 3>`

### 3) Expressions

- Arithmetique standard `+ - * /`
- Fonctions intrinseques: `sin`, `cos`, `sqrt`, `exp`, `dot`, `length`
- Acces voisinage: `u[x+1, y]`, `u[x, y, z-1]`
- Operateurs de stencil: `laplacian(u)`, `grad(u)`, `div(v)`

### 4) Controle

- Pas de boucles arbitraires au niveau DSL (controle dans runtime/compilateur)
- Conditions restreintes: `if` branchless quand possible (select/predicate)
- Reduction limitee (MVP) pour stabilite de compilation

## Exemple DSL (MVP)

```dsl
sim Heat2D {
  dim = 2
  dt = 0.001
  steps = 1000
}

grid G {
  size = (512, 512)
  spacing = (dx, dy)
}

field T: field<f32, 2> on G
const alpha: f32 = 0.01

step evolve {
  T_next[x, y] = T[x, y] + dt * alpha * laplacian(T)[x, y]
}
```

## Regles semantiques

- Dimensions compatibles obligees (erreur compile sinon)
- Un champ ecrit une fois par step (SSA logique)
- Lecture hors bornes interdite sauf via condition limite explicite
- Unites physiques (option V1) validees par un systeme de dimensions

## Erreurs compile attendues

- Type mismatch (`vec3` + `f32`)
- Acces grille hors dimension declaree
- Cycles de dependance entre champs dans un meme step
- Usage de fonction non supportee sur backend cible
