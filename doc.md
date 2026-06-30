# Documentation du langage Jkatems

Etat documenté: 2026-06-28.

Ce document décrit ce qui existe actuellement dans le langage Jkatems et dans son compilateur Rust. Il ne remplace pas la specification longue du dossier `doc/`, mais donne une reference claire et directe de l'etat actuel.

## 1. Vision

Jkatems est un langage compilé pour l'intelligence artificielle sobre. Son fichier source utilise l'extension `.jk`.

Objectifs principaux:

- produire des executables natifs performants ;
- cibler l'inference IA en priorite ;
- offrir des types IA natifs comme `Tensor`, `SparseTensor` et `model` ;
- garder une syntaxe simple ;
- reduire le cout memoire, calcul et energie ;
- commencer par une execution CPU/LLVM avant GPU.

## 2. Etat actuel du compilateur

Le compilateur est ecrit en Rust. Le pipeline actuel est:

```text
source .jk
  -> lexer
  -> parser
  -> AST
  -> analyse semantique
  -> IR Jkatems
  -> LLVM IR textuel
  -> bitcode LLVM
  -> executable natif via clang/lld
```

Commandes disponibles:

```bash
cargo run -- check examples/llvm_scalar_v0.jk
cargo run -- tokens examples/llvm_scalar_v0.jk
cargo run -- ast examples/llvm_scalar_v0.jk
cargo run -- llvm-ir examples/llvm_scalar_v0.jk
cargo run -- build examples/llvm_scalar_v0.jk
cargo run -- package check jkatems.toml
```

La commande `build` genere par defaut les artefacts dans `target/jkatems/`:

- executable ;
- fichier `.ll` LLVM IR ;
- fichier `.bc` bitcode LLVM.

## 3. Structure d'un fichier `.jk`

Un fichier peut commencer par une declaration de module:

```jk
module examples.demo
```

Ensuite, il peut contenir:

- des fonctions `fun` ;
- des declarations `model` ;
- des declarations `class` ;
- des variables et constantes selon le contexte.

Exemple minimal:

```jk
module examples.hello

fun main() -> Int32 {
    print("hello")
    return 0
}
```

## 4. Commentaires

Commentaire sur une ligne:

```jk
# commentaire
```

Commentaire multi-lignes:

```jk
#!
commentaire
sur plusieurs lignes
!#
```

## 5. Types supportes

Types primitifs actuellement utiles dans le backend LLVM V0:

| Type | Support actuel |
|---|---|
| `Bool` | oui |
| `String` | oui |
| `Int8` | oui |
| `Int16` | oui |
| `Int32` | oui |
| `Int64` | oui |
| `UInt8` | oui |
| `UInt16` | oui |
| `UInt32` | oui |
| `UInt64` | oui |
| `Float32` | oui |
| `Float64` | oui |
| `Void` | oui |

Types IA actuellement supportes dans le backend LLVM V0:

| Type | Support actuel |
|---|---|
| `Tensor<Element, shape=[...]>` | oui, dense CPU |
| `SparseTensor<Element, shape=[...], pattern="...">` | oui, mais dense-backed |
| `model` | lowering statique de fonctions |
| `class` | lowering statique de fonctions |

Certains types de la vision, comme `Float16`, `Float8`, `Layer`, `Device`, `Graph`, `Optimizer`, restent prevus mais pas encore executables dans le backend actuel.

## 6. Variables et constantes

Declaration de variable:

```jk
age: Int32 = 23
ready: Bool = true
message: String = "ok"
```

Declaration de constante:

```jk
const MAX_BATCH: Int32 = 64
```

Dans le sous-ensemble LLVM V0, les variables locales doivent avoir un initialiseur. Une declaration locale sans valeur est refusee pour garder le lowering simple et deterministe.

## 7. Fonctions

Syntaxe:

```jk
fun add(a: Int32, b: Int32) -> Int32 {
    return a + b
}
```

Fonction sans valeur:

```jk
fun log(message: String) -> Void {
    print(message)
}
```

Le backend LLVM V0 supporte:

- parametres scalaires ;
- parametres `Tensor` ;
- retours scalaires ;
- retours `Tensor` via pointeur de sortie cache ;
- appels directs entre fonctions.

Exemple Tensor entre fonctions:

```jk
fun passthrough(x: Tensor<Int32, shape=[2, 2]>) -> Tensor<Int32, shape=[2, 2]> {
    return x
}

fun main() -> Int32 {
    values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    copied: Tensor<Int32, shape=[2, 2]> = passthrough(values)
    print(copied)
    return 0
}
```

## 8. Expressions et operations

Operations supportees:

- arithmetique: `+`, `-`, `*`, `/`, `%` ;
- comparaisons: `==`, `!=`, `<`, `>`, `<=`, `>=` ;
- logique: `and`, `or` ;
- unaire: `+`, `-`.

Les conversions implicites dangereuses ne sont pas un objectif. Les types doivent rester explicites, surtout pour les Tensors.

## 9. Conditions

```jk
fun max(a: Int32, b: Int32) -> Int32 {
    if a > b {
        return a
    } else {
        return b
    }
}
```

Les conditions doivent etre de type `Bool`.

## 10. Boucles

Boucle `while`:

```jk
fun main() -> Int32 {
    i: Int32 = 0
    one: Int32 = 1
    while i < 3 {
        i = i + one
    }
    return i
}
```

Boucle `for`:

```jk
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1
    for (i: Int32 = 0; i < 5; i = i + one) {
        total = total + i
    }
    return total
}
```

`break` et `continue` sont supportes dans `while` et `for`.

## 11. Runtime `print`

`print` est une fonction builtin.

Types supportes:

- `Bool` ;
- entiers signes et non signes ;
- `Float32` ;
- `Float64` ;
- `String` ;
- `Tensor` ;
- `SparseTensor`.

Exemple:

```jk
fun main() -> Int32 {
    print(42)
    print(true)
    print(3.5)
    print("ok")
    return 0
}
```

`print(Tensor)` affiche un format de debug:

```text
Tensor<Int32, shape=[2, 2]>
1
2
3
4
```

## 12. Entrees utilisateur `read`

`read` est un builtin d'entree utilisateur. Il s'utilise principalement dans une declaration de variable, car le type lu vient du type de la variable.

Syntaxe recommandee:

```jk
age: Int32 = read("age: ")
score: Float64 = read("score: ")
enabled: Bool = read("enabled 0/1: ")
name: String = read("name: ")
```

`input` est accepte comme alias V0:

```jk
name: String = input("name: ")
```

Types supportes par le backend LLVM V0:

- `Bool`, lu comme entier `0` ou `1` ;
- entiers signes et non signes ;
- `Float32` ;
- `Float64` ;
- `String`, lu comme un mot sans espace, limite a 255 caracteres.

Le backend appelle le runtime separe `jkatems_runtime`: le prompt et la lecture passent par les fonctions `jkt_read_*`. Si la lecture echoue, l'executable affiche `runtime error: lecture utilisateur invalide` et termine avec `exit(1)`.

Exemple complet:

```jk
fun main() -> Int32 {
    age: Int32 = read("age: ")
    name: String = read("name: ")

    print(age)
    print(name)
    return 0
}
```

## 13. Tensor dense

Declaration:

```jk
values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
```

Regles actuelles:

- la shape est statique ;
- le nombre d'elements du constructeur doit correspondre a la shape ;
- le type element doit etre compatible ;
- les donnees sont stockees en row-major ;
- le backend utilise un descripteur `%jkatems.tensor.desc`.

Descripteur runtime LLVM V0:

```text
{ data, shape, strides, pattern, rank, element_count, dtype, storage }
```

Gestion memoire actuelle:

- le champ `data` est alloue via `jkt_tensor_alloc` dans `jkatems_runtime` ;
- chaque allocation Tensor possede un en-tete runtime cache avec `ref_count` et taille allouee ;
- un echec d'allocation affiche `runtime error: allocation Tensor impossible` puis termine avec `exit(1)` ;
- les copies entre descripteurs Tensor passent par `jkt_tensor_copy`, qui valide dtype, storage, rank, shape et taille avant `memcpy` ;
- `jkt_tensor_retain` incremente le compteur de references d'un buffer Tensor ;
- les buffers possedes par une fonction sont liberes via `jkt_tensor_release` avant `return` ;
- `jkt_tensor_release` decremente le compteur de references, libere le buffer quand il tombe a zero, puis remet `data` a `null` ;
- `jkt_tensor_ref_count` expose le compteur pour diagnostics runtime ;
- `jkt_tensor_live_allocations`, `jkt_tensor_live_bytes`, `jkt_tensor_total_allocation_count` et `jkt_tensor_total_free_count` exposent les compteurs memoire Tensor ;
- `jkt_runtime_diagnostics` affiche aussi un resume `tensor_memory` avec allocations vivantes, bytes vivants, totaux alloc/free, retains, releases, copies et assignations ;
- l'arena CPU V0 garde en cache les buffers Tensor liberes par `jkt_tensor_release` et les reutilise pour les prochaines allocations de meme taille ;
- le backend LLVM cree une arena par fonction avec `jkt_arena_create`, alloue les buffers Tensor via `jkt_tensor_alloc_in_arena`, puis detruit l'arena apres le cleanup local ;
- `jkt_runtime_diagnostics` affiche aussi `tensor_arena` avec blocs caches, bytes caches, allocations systeme, frees systeme et reutilisations ;
- `jkt_arena_create`, `jkt_arena_reset` et `jkt_arena_destroy` existent comme API runtime V0 ; `NULL` cible l'arena CPU globale par defaut ;
- l'assignation locale `x = y` entre Tensor compatibles appelle `jkt_tensor_assign`, partage le buffer de `y` et incremente son compteur de references ;
- l'ownership interprocedural V0 considere les parametres Tensor comme empruntes par la fonction appelee ;
- les arguments Tensor sont verifies contre la signature appelee pendant le lowering IR ;
- les retours Tensor sont possedes par l'appelant via pointeur de sortie cache ;
- les retours Tensor restent en copie profonde via `jkt_tensor_copy` pour ne pas retourner un alias vers un buffer local relache au retour ;
- `return tensor(...)`, `return variable_tensor` et `return operation_tensor` utilisent le type Tensor de retour comme contexte de verification ;
- l'analyse statique de lifetime V0 rejette les Tensor possedes declares dans une branche `if/else` ou un corps de boucle, car leur descripteur ne domine pas encore tous les chemins de nettoyage LLVM ;
- pour modifier un Tensor dans une branche ou une boucle, declare-le avant la portee puis utilise une assignation Tensor compatible dans la portee ;
- le descripteur reste local a la fonction ;
- il n'y a pas encore de moves/borrows avances, d'analyse de lifetime avancee ou de planification avancee de buffers.

## 14. Kernels Tensor CPU

Kernels executables actuellement supportes:

- `matmul(a, b)` pour produit dense 2D ;
- `relu(x)` ;
- `softmax(x)` pour `Tensor<Float32>` et `Tensor<Float64>`.

Ces kernels sont appeles via `jkatems_runtime` (`jkt_tensor_matmul`, `jkt_tensor_relu`, `jkt_tensor_softmax`). Le LLVM genere les descripteurs et appelle le runtime.

Exemple:

```jk
fun main() -> Int32 {
    a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
    product: Tensor<Int32, shape=[2, 2]> = matmul(a, b)

    signed_values: Tensor<Int32, shape=[2, 2]> = tensor(-1, 2, -3, 4)
    activated: Tensor<Int32, shape=[2, 2]> = relu(signed_values)

    logits: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 1.0)
    probabilities: Tensor<Float64, shape=[1, 2]> = softmax(logits)

    print(product)
    print(activated)
    print(probabilities)
    return 0
}
```

`softmax` utilise `exp` et le lien ajoute `-lm`.

## 15. SparseTensor

Syntaxe actuelle:

```jk
sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_tensor(1, 0, 0, 2)
```

Etat actuel:

- le type `SparseTensor` est reconnu ;
- le pattern est conserve dans les metadonnees et l'affichage ;
- le stockage reste dense-backed ;
- CSR/COO reel et acceleration sparse ne sont pas encore implementes.

Exemple:

```jk
fun main() -> Int32 {
    sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_tensor(1, 0, 0, 2)
    dense: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
    product: Tensor<Int32, shape=[2, 2]> = matmul(sparse, dense)

    print(sparse)
    print(product)
    return 0
}
```

## 16. Models

Syntaxe:

```jk
model Tiny {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

    fun forward(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, weights)
    }
}

fun main() -> Int32 {
    input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    output: Tensor<Int32, shape=[1, 2]> = Tiny.forward(input)
    print(output)
    return 0
}
```

Etat actuel:

- les fonctions de `model` sont abaissees en fonctions qualifiees statiques ;
- `Tiny.forward` devient une fonction LLVM ;
- les champs avec initialiseur sont captures comme variables locales au debut de la methode ;
- `forward` n'a pas encore de traitement special au-dela du nom et de l'appel.

Limites:

- pas encore d'instance persistante ;
- pas encore de `self` ;
- pas encore de chargement de poids une seule fois ;
- pas encore de mutation d'etat de modele.

## 17. Classes

Syntaxe:

```jk
class Linear () {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(2, 0, 0, 3)

    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, weights)
    }
}

fun main() -> Int32 {
    input: Tensor<Int32, shape=[1, 2]> = tensor(4, 5)
    output: Tensor<Int32, shape=[1, 2]> = Linear.apply(input)
    print(output)
    return 0
}
```

Etat actuel:

- les methodes de classe sont abaissees en fonctions qualifiees statiques ;
- les champs avec initialiseur sont captures localement ;
- les parents de classe sont valides semantiquement s'ils sont declares.

Limites:

- pas encore d'instances ;
- pas encore de constructeurs ;
- pas encore de `self` ;
- pas encore d'heritage runtime ;
- pas encore de dispatch dynamique.

## 18. Manifeste local

Le gestionnaire de paquet V0 est volontairement simple.

Exemple `jkatems.toml`:

```toml
[package]
name = "demo"
version = "0.1.0"
source = "."
backend = "llvm-ir"

[dependencies]
ai_core = "../ai_core"
```

Regles:

- `package.name` obligatoire ;
- `package.version` obligatoire au format `MAJOR.MINOR.PATCH` ;
- `package.source` optionnel, valeur par defaut `.` ;
- backend supporte: `llvm-ir` ;
- dependances locales uniquement.

Validation:

```bash
cargo run -- package check jkatems.toml
```

## 19. Toolchain requise

Pour compiler jusqu'a l'executable:

- Rust et Cargo ;
- LLVM ;
- `llvm-as` ;
- `clang` ;
- `lld`.

La commande:

```bash
cargo run -- build examples/llvm_model_forward_v0.jk
```

produit:

```text
target/jkatems/llvm_model_forward_v0
target/jkatems/llvm_model_forward_v0.ll
target/jkatems/llvm_model_forward_v0.bc
```

Depuis le jalon runtime separe, la toolchain lie aussi `runtime/jkatems_runtime.c` avec chaque executable.

API runtime publique V0:

- `jkt_runtime_version` ;
- `jkt_runtime_diagnostics` ;
- `jkt_runtime_error` ;
- `jkt_arena_create` / `jkt_arena_reset` / `jkt_arena_destroy` ;
- `jkt_tensor_alloc` / `jkt_tensor_alloc_in_arena` / `jkt_tensor_free` / `jkt_tensor_retain` / `jkt_tensor_release` / `jkt_tensor_ref_count` / `jkt_tensor_live_allocations` / `jkt_tensor_live_bytes` / `jkt_tensor_total_allocation_count` / `jkt_tensor_total_free_count` / `jkt_tensor_copy` / `jkt_tensor_assign` ;
- `jkt_tensor_print` ;
- `jkt_tensor_matmul` / `jkt_tensor_relu` / `jkt_tensor_softmax` ;
- `jkt_print_*` ;
- `jkt_read_*`.

## 20. Tests et validation actuels

Etat actuel verifie:

- `cargo test`: 44 tests passent ;
- `cargo fmt --check`: valide ;
- `cargo clippy --all-targets -- -D warnings`: valide ;
- exemples LLVM V0 compilables et executables.

Exemples importants:

- `examples/llvm_scalar_v0.jk` ;
- `examples/llvm_if_v0.jk` ;
- `examples/llvm_while_v0.jk` ;
- `examples/llvm_for_v0.jk` ;
- `examples/llvm_break_continue_v0.jk` ;
- `examples/llvm_read_v0.jk` ;
- `examples/llvm_print_string_tensor_v0.jk` ;
- `examples/llvm_tensor_abi_v0.jk` ;
- `examples/llvm_tensor_kernels_v0.jk` ;
- `examples/llvm_sparse_tensor_v0.jk` ;
- `examples/llvm_model_forward_v0.jk` ;
- `examples/llvm_class_method_v0.jk`.

## 21. Limites actuelles

Ce qui a ete partiellement traite dans la finalisation V0:

- entrees utilisateur via `read`/`input` pour scalaires et `String` ;
- erreur runtime pour echec de lecture utilisateur ;
- erreur runtime pour echec d'allocation Tensor.
- runtime separe `jkatems_runtime` termine pour la V0: print/read/allocation/liberation, `print(Tensor)`, kernels Tensor CPU, version et diagnostics.

Ce qui manque encore:

- runtime IA avance: chargement modele/tensor, formats sparse reels, gestion memoire avancee et diagnostics riches restent a faire ;
- gestion des erreurs runtime plus large que lecture/allocation ;
- reference counting ou ownership interprocedural ;
- arena CPU et reutilisation de buffers ;
- shapes dynamiques ;
- vrais formats sparse CSR/COO ;
- instances `model` et `class` ;
- `self`, constructeurs, heritage runtime, dispatch dynamique ;
- poids de modele persistants ;
- optimisations IR avancees ;
- fusion de kernels ;
- elimination de copies ;
- LSP ;
- backend GPU ;
- package manager avance avec lockfile, versions et cache.

## 22. Niveau atteint

Jkatems sait aujourd'hui compiler et executer un sous-ensemble concret:

- programmes `.jk` ;
- fonctions ;
- conditions ;
- boucles ;
- `break` et `continue` ;
- print multi-types ;
- entrees utilisateur `read`/`input` pour scalaires et `String` ;
- Tensor dense CPU ;
- ABI Tensor entre fonctions ;
- `matmul`, `relu`, `softmax` ;
- SparseTensor dense-backed ;
- model/class statiques ;
- erreurs runtime V0 pour lecture invalide et allocation Tensor impossible ;
- runtime separe C lie aux executables pour I/O, allocation Tensor, `print(Tensor)` et kernels Tensor CPU ;
- API runtime V0 avec version et diagnostics ;
- generation LLVM IR, bitcode et executable natif.

Le langage est donc au stade V0 executable IA CPU. La prochaine phase logique est de transformer cette base en runtime IA plus robuste: allocation controlee, poids persistants, instances de modeles, formats sparse reels et optimisations.
