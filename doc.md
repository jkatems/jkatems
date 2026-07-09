# Documentation du langage Jkatems

Etat documente: 2026-07-03.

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
| `SparseTensor<Element, shape=[...], pattern="coo"|"csr">` | oui, stockage compact V0 |
| `model` | instances locales V0 avec `self` |
| `class` | instances locales V0, constructeurs `init`, heritage et dispatch V0 |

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
- le backend LLVM relache maintenant les temporaires Tensor imbriques apres leur derniere utilisation locale, par exemple le resultat intermediaire de `matmul(a, b)` dans `relu(matmul(a, b))` ;
- `shape` et `strides` sont materialises dans des tableaux locaux du LLVM genere, pas dans des constantes globales, ce qui prepare les dimensions calculees a l'execution ;
- les dimensions nommees locales sont acceptees dans `shape=[...]`, par exemple `Tensor<Int32, shape=[batch, 2]>` ;
- une dimension nommee doit etre declaree avant le Tensor et porter un type entier ;
- les dimensions dynamiques sont verifiees positives au runtime avant allocation ;
- les signatures de fonctions simples peuvent utiliser une dimension dynamique, par exemple `fun echo(batch: Int64, x: Tensor<Int32, shape=[batch, 2]>)` ;
- a l'appel, les dimensions dynamiques sont comparees par position: un appelant peut utiliser un nom local different si les dimensions statiques restantes sont compatibles ;
- `element_count` et la taille d'allocation Tensor sont calcules au runtime quand la shape contient une dimension nommee ;
- `tensor(...)` verifie au runtime que le nombre de valeurs correspond au produit des dimensions du descripteur ;
- `matmul`, `relu` et `softmax` verifient leurs dimensions au runtime a partir du descripteur Tensor ;
- `jkt_runtime_diagnostics` affiche aussi `tensor_arena` avec blocs caches, bytes caches, allocations systeme, frees systeme et reutilisations ;
- `jkt_arena_create`, `jkt_arena_reset` et `jkt_arena_destroy` existent comme API runtime V0 ; `NULL` cible l'arena CPU globale par defaut ;
- l'assignation locale `x = y` entre Tensor compatibles appelle `jkt_tensor_assign`, partage le buffer de `y` et incremente son compteur de references ;
- l'ownership interprocedural V0 considere les parametres Tensor comme empruntes par la fonction appelee ;
- les arguments Tensor sont verifies contre la signature appelee pendant le lowering IR ;
- les retours Tensor sont possedes par l'appelant via pointeur de sortie cache ;
- les instances `model`/`class` sont allouees via `jkt_object_alloc` ;
- chaque objet heap possede un en-tete runtime avec type, taille, refcount et destructeur ;
- `jkt_object_retain` et `jkt_object_release` gerent le compteur de references objet ;
- `jkt_object_release` appelle le destructeur de type quand le compteur tombe a zero ;
- le backend LLVM genere un destructeur par type pour liberer les champs `Tensor` et `Object` ;
- `jkt_runtime_diagnostics` affiche aussi `object_memory` avec allocations objet vivantes, bytes vivants, totaux alloc/free, retains et releases ;
- les retours Tensor restent en copie profonde via `jkt_tensor_copy` pour ne pas retourner un alias vers un buffer local relache au retour ;
- `return tensor(...)`, `return variable_tensor` et `return operation_tensor` utilisent le type Tensor de retour comme contexte de verification ;
- l'analyse statique de lifetime V0 rejette les Tensor possedes declares dans une branche `if/else` ou un corps de boucle, car leur descripteur ne domine pas encore tous les chemins de nettoyage LLVM ;
- pour modifier un Tensor dans une branche ou une boucle, declare-le avant la portee puis utilise une assignation Tensor compatible dans la portee ;
- le descripteur reste local a la fonction ;
- il n'y a pas encore de moves/borrows avances, d'analyse de lifetime avancee ou de planification globale multi-blocs de buffers.
- les dimensions dynamiques dans les modeles/classes avec instances ne sont pas encore stabilisees.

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
coo: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_coo(1, 0, 0, 2)
csr: SparseTensor<Int32, shape=[2, 2], pattern="csr"> = sparse_csr(1, 0, 0, 2)
```

Etat actuel:

- le type `SparseTensor` est reconnu ;
- les patterns executables sont `"coo"` et `"csr"` ;
- `sparse_coo(...)` construit un stockage COO compact ;
- `sparse_csr(...)` construit un stockage CSR compact ;
- `sparse_tensor(...)` reste disponible comme fallback debug dense-backed ;
- le descripteur Tensor contient maintenant `indices`, `indptr` et `nnz` ;
- `matmul(sparse, dense)`, `matmul(dense, sparse)` et `matmul(sparse, sparse)` utilisent les stockages compacts avec sortie dense ;
- `relu(sparse)` conserve le format sparse et applique le kernel sur les valeurs non nulles ;
- `softmax(sparse)` conserve le format sparse et normalise les valeurs explicitement stockees ;
- `to_sparse_coo(tensor)`, `to_sparse_csr(tensor)` et `to_dense(sparse)` assurent les conversions V0.

Exemple:

```jk
fun main() -> Int32 {
    sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_coo(1, 0, 0, 2)
    dense: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
    product: Tensor<Int32, shape=[2, 2]> = matmul(sparse, dense)

    print(sparse)
    print(product)
    return 0
}
```

Exemple CSR:

```jk
fun main() -> Int32 {
    sparse: SparseTensor<Int32, shape=[2, 2], pattern="csr"> = sparse_csr(1, 0, 0, 2)
    dense: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
    product: Tensor<Int32, shape=[2, 2]> = matmul(sparse, dense)
    print(product)
    return 0
}
```

Exemple de conversion:

```jk
fun main() -> Int32 {
    dense: Tensor<Int32, shape=[2, 2]> = tensor(1, 0, 0, 2)
    sparse: SparseTensor<Int32, shape=[2, 2], pattern="csr"> = to_sparse_csr(dense)
    restored: Tensor<Int32, shape=[2, 2]> = to_dense(sparse)
    print(restored)
    return 0
}
```

## 16. Models

Syntaxe:

```jk
model Tiny {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

    fun forward(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, self.weights)
    }
}

fun main() -> Int32 {
    input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    tiny: Tiny = Tiny()
    output: Tensor<Int32, shape=[1, 2]> = tiny.forward(input)
    print(output)
    return 0
}
```

Etat actuel:

- `Tiny()` construit une instance locale V0 ;
- les champs du `model` sont stockes dans un struct LLVM `%jkatems.obj.Tiny` ;
- `self.weights` lit le champ depuis l'instance ;
- `tiny.forward(x)` est abaisse en appel `Tiny.forward(self, x)` ;
- `Tiny.forward(x)` reste accepte comme raccourci statique qui construit un `self` implicite ;
- les champs Tensor des instances peuvent etre sauvegardes et recharges via le format `.jkm`.

Limites:

- pas encore de mutation d'etat de modele.

## 16.1. Poids de modele persistants

La persistance de modele V0 utilise des fichiers `.jkm`.

Syntaxe:

```jk
model Linear {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, self.weights)
    }
}

fun main() -> Int32 {
    layer: Linear = Linear()
    input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)

    save_model(layer, "target/jkatems/linear_weights.jkm")

    loaded: Linear = load_model("target/jkatems/linear_weights.jkm")
    output: Tensor<Int32, shape=[1, 2]> = loaded.apply(input)
    print(output)
    return 0
}
```

Contrat V0:

- `save_model(instance, path)` sauvegarde les champs `Tensor` et `SparseTensor` de l'instance ;
- `load_model(path)` exige un contexte type explicite, par exemple `loaded: Linear = load_model("linear.jkm")` ;
- le runtime construit d'abord l'instance avec les initialiseurs normaux, puis remplace les champs Tensor par les poids du fichier ;
- le fichier `.jkm` contient: magic `JKM1`, type de modele, nom de champ, dtype, storage, rank, `shape`, `strides`, donnees Tensor, `indices`, `indptr` et `nnz` pour le sparse ;
- le runtime garde un cache par chemin charge: deux appels `load_model("linear.jkm")` dans le meme processus ne reparsent pas le fichier ;
- les champs non Tensor restent initialises par le constructeur normal.

Exemple executable:

```bash
cargo run -- build examples/llvm_model_persistence_v0.jk
target/jkatems/llvm_model_persistence_v0
```

Limites V0:

- pas encore de versionnement riche du schema `.jkm` ;
- pas encore de verification cryptographique ou checksum ;
- pas encore de sauvegarde des champs scalaires/objets imbriques ;
- les shapes dynamiques dans les champs persistants restent a stabiliser.

## 17. Classes

Syntaxe:

```jk
class Linear () {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(2, 0, 0, 3)

    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, self.weights)
    }
}

fun main() -> Int32 {
    input: Tensor<Int32, shape=[1, 2]> = tensor(4, 5)
    layer: Linear = Linear()
    output: Tensor<Int32, shape=[1, 2]> = layer.apply(input)
    print(output)
    return 0
}
```

Etat actuel:

- `Linear()` construit une instance locale V0 ;
- les champs de classe sont stockes dans un struct LLVM `%jkatems.obj.Linear` ;
- `self` est disponible dans les methodes ;
- `layer.apply(x)` devient `Linear.apply(self, x)` ;
- `Linear.apply(x)` reste accepte comme appel statique avec instance implicite ;
- les champs sont persistants dans l'instance locale ;
- les parents de classe sont valides semantiquement s'ils sont declares ;
- les champs peuvent etre lus avec `self.nom` et, par compatibilite V0, directement par `nom` dans une methode.

Constructeur utilisateur:

```jk
class Counter () {
    value: Int32 = 0

    fun init(value: Int32) -> Void {
        self.value = value
    }

    fun add(x: Int32) -> Int32 {
        return self.value + x
    }
}

fun main() -> Int32 {
    counter: Counter = Counter(10)
    print(counter.add(5))
    return 0
}
```

Heritage et dispatch V0:

```jk
class Base () {
    value: Int32 = 1

    fun apply(x: Int32) -> Int32 {
        return self.value + x
    }
}

class Child (Base) {
    bonus: Int32 = 0

    fun init(value: Int32, bonus: Int32) -> Void {
        self.value = value
        self.bonus = bonus
    }

    fun apply(x: Int32) -> Int32 {
        return self.value + self.bonus + x
    }
}

fun main() -> Int32 {
    base: Base = Child(10, 3)
    print(base.apply(5))
    return 0
}
```

Dans cette V0, les champs herites sont places au debut du struct LLVM enfant. Chaque objet heap stocke aussi un pointeur de vtable cache. Si une fonction declare retourner `Base` mais retourne concretement `Child`, `base.apply(...)` charge la vtable runtime de l'objet et appelle le slot `apply`, donc `Child.apply`.

Regles d'heritage V0:

- heritage simple: une classe a au plus un parent ;
- une classe ne peut pas heriter d'elle-meme ni former un cycle ;
- le parent doit etre une classe declaree ;
- le masquage de champs herites est interdit ;
- un override doit garder exactement les memes parametres et le meme type de retour ;
- `super.methode(...)` appelle directement l'implementation du parent avec le meme `self`.

Limites:

- les instances sont allouees sur le heap runtime avec refcount et destructeur de type ;
- les objets locaux sont liberes automatiquement au cleanup de fonction ;
- vtables runtime V0 pour les methodes de classes/modeles ;
- dispatch dynamique V0 par slot de vtable pour les appels `objet.methode(...)` ;
- les champs Tensor des objets utilisent des descripteurs heap-safe: descripteur, `shape`, `strides` et buffer `data` sont alloues cote runtime et liberes par le destructeur d'objet.

## 18. Package manager avance local

Le package manager local supporte maintenant manifest, dependances versionnees, lockfile, cache local et registry local.

Exemple `jkatems.toml`:

```toml
[package]
name = "demo"
version = "0.1.0"
source = "."
backend = "llvm-ir"

[dependencies]
ai_core = "../ai_core"
tensor_ops = "1.2.3"
```

Regles:

- `package.name` obligatoire ;
- `package.version` obligatoire au format `MAJOR.MINOR.PATCH` ;
- `package.source` optionnel, valeur par defaut `.` ;
- backend supporte: `llvm-ir` ;
- dependance locale: `nom = "../chemin"` ;
- dependance versionnee: `nom = "MAJOR.MINOR.PATCH"`.

Organisation locale:

```text
jkatems.lock
.jkatems/
  registry/<nom>/<version>/
  cache/<nom>/<version>/
```

Une dependance versionnee est resolue depuis le cache local si elle existe, sinon depuis le registry local, puis copiee dans le cache.

Commandes:

```bash
cargo run -- package check jkatems.toml
cargo run -- package add tensor_ops 1.2.3 jkatems.toml
cargo run -- package add local_ai ../local_ai jkatems.toml
cargo run -- package build jkatems.toml
cargo run -- package publish jkatems.toml
```

`package build` resout les dependances, ecrit `jkatems.lock`, verifie les fichiers `.jk` du dossier source et compile les fichiers qui contiennent `fun main`.

`package publish` copie le manifest et le dossier source dans le registry local du package.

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
- `jkt_object_alloc` / `jkt_object_retain` / `jkt_object_release` / `jkt_object_ref_count` / `jkt_object_live_allocations` / `jkt_object_live_bytes` ;
- `jkt_tensor_alloc` / `jkt_tensor_alloc_in_arena` / `jkt_tensor_free` / `jkt_tensor_retain` / `jkt_tensor_release` / `jkt_tensor_ref_count` / `jkt_tensor_live_allocations` / `jkt_tensor_live_bytes` / `jkt_tensor_total_allocation_count` / `jkt_tensor_total_free_count` / `jkt_tensor_copy` / `jkt_tensor_assign` ;
- `jkt_tensor_print` ;
- `jkt_tensor_matmul` / `jkt_tensor_relu` / `jkt_tensor_softmax` ;
- `jkt_print_*` ;
- `jkt_read_*`.

## 20. Optimisations IR et benchmarks

Le compilateur execute maintenant une couche de passes IR avant l'emission LLVM.

Passes V0:

- constant folding sur expressions scalaires ;
- suppression du code apres `return`, `break` ou `continue` ;
- suppression d'expressions scalaires pures inutiles ;
- elimination de copies triviales `x = x` ;
- inlining simple des fonctions scalaires pures composees d'un seul `return` ;
- fusion `relu(matmul(a, b))` vers `IrTensorOp::MatmulRelu` ;
- fusion `softmax(relu(matmul(a, b)))` vers `IrTensorOp::MatmulReluSoftmax` ;
- annotation `@fuse` propagee dans l'IR et utilisee par `--opt=safe` pour autoriser explicitement les fusions Tensor dans une fonction.

La fusion Tensor genere un appel runtime:

```llvm
call void @jkt_tensor_matmul_relu(...)
```

Exemple:

```jkatems
@fuse
fun main() -> Int32 {
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    w: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    out: Tensor<Int32, shape=[1, 2]> = relu(matmul(x, w))
    print(out)
    return 0
}
```

En `--opt=ai`, la fusion est automatique quand le motif IA est detecte. En `--opt=safe`, `@fuse` sert de demande explicite: sans annotation, le motif reste non fusionne; avec annotation, le compilateur genere le kernel unique et reduit le tenseur temporaire intermediaire.

Commandes:

```bash
cargo run -- benchmark examples/llvm_ir_optimization_v0.jk 3
cargo run -- benchmark examples/llvm_kernel_fusion_fuse_v0.jk 3
cargo run -- compare examples/llvm_ir_optimization_v0.jk
cargo run -- compare classic 3
cargo run -- compare numeric 3
cargo run -- compare ai 3
cargo run -- compare ai-opt 30
cargo run -- compare ai-size 1 --size=small --opt=ai
cargo run -- compare ai-size 1 --size=medium --opt=ai
cargo run -- compare ai-size 1 --size=large --opt=ai
cargo run -- compare ai-size 1 --size=xlarge --opt=ai
cargo run -- compare all 3
cargo run -- compare numeric c 3
cargo run -- compare ai rust 3
cargo run -- compare --help
cargo run -- compare ai-opt 3 --opt=none
cargo run -- compare ai-opt 3 --opt=ai
cargo run -- compare ai-opt 3 --opt=aggressive
```

`benchmark` compile une version base sans optimisations IR et une version optimisee, execute les deux, puis affiche le temps moyen et les statistiques IR.

`compare` mesure maintenant Jkatems sans optimisation IR contre Jkatems optimise. Les suites disponibles sont:

- `classic`: tri scalaire, recherche, boucles, recursion, allocations heap ;
- `numeric`: somme de vecteur, dot product, matmul, relu, softmax ;
- `ai`: regression lineaire, petit perceptron, MLP simple, inference avec poids sauvegardes.
- `ai-opt`: charges IA repetees pour observer fusion `matmul+relu`, softmax et inference avec poids charges une seule fois ;
- `ai-size`: benchmark IA genere par taille pour `matmul+relu` dense, avec `small=64x64`, `medium=256x256`, `large=512x512`, `xlarge=1024x1024`.

La sortie est tabulaire:

```text
benchmark,size,no_opt_ms,opt_ms,gain_time%,no_opt_rss,opt_rss,gain_mem%,allocs_before,allocs_after,total_bytes_before,total_bytes_after,tensor_copies_before,tensor_copies_after,temporary_tensors_before,temporary_tensors_after,ir_nodes_before,ir_nodes_after,fusion_count
```

`size` vaut `micro` pour les benchmarks historiques, `custom` pour un fichier `.jk` fourni directement, ou `small`/`medium`/`large`/`xlarge` pour `ai-size`. `ai-size` n'est pas inclus dans `all` afin d'eviter de lancer involontairement les gros cas 512x512 et 1024x1024.

`no_opt_ms` et `opt_ms` sont les temps moyens d'execution. `no_opt_rss` et `opt_rss` sont les RSS maximales mesurees via `/usr/bin/time` quand disponible. `allocs_before` et `allocs_after` comptent les sites d'appels runtime d'allocation dans le LLVM genere. `total_bytes_*` estime les bytes Tensor statiques manipules par les temporaires, `tensor_copies_*` compte les appels runtime `jkt_tensor_copy`, `temporary_tensors_*` compte les temporaires Tensor IR, `ir_nodes_*` compte les noeuds IR, et `fusion_count` compte les fusions appliquees.

`jkatems compare --help` affiche les modes, options, colonnes CSV et exemples. `jkatems --help` liste toutes les commandes principales du compilateur avec leur usage bref.

Les passes IR sont conditionnelles: une fonction sans motif Tensor/IA (`matmul`, `relu`, `softmax`, persistance modele) n'est plus modifiee par les optimisations. Cela evite de toucher aux benchmarks classiques ou scalaires quand la passe ne peut pas reduire le cout IA.

Niveaux d'optimisation:

- `--opt=none`: aucune optimisation, les colonnes opt restent identiques a no-opt ;
- `--opt=safe`: applique les fusions Tensor seulement dans les fonctions annotees `@fuse`, puis garde uniquement celles qui reduisent les metriques structurelles ;
- `--opt=ai`: niveau par defaut, meme garde-fou que `safe` pour les passes IA actuelles ;
- `--opt=aggressive`: conserve les optimisations meme si le garde-fou structurel echoue, utile pour experimentation.

En `safe`/`ai`, une optimisation est refusee si `fusion_count == 0`, ou si `ir_nodes_after >= ir_nodes_before`, ou si `allocs_after >= allocs_before`, ou si `temporary_tensors_after >= temporary_tensors_before`.

Fusions IA actuelles:

- `relu(matmul(a, b))` -> `matmul_relu(a, b)` ;
- `softmax(relu(matmul(a, b)))` -> `matmul_relu_softmax(a, b)`.

Avec une cible `c` ou `rust`, les suites basculent en comparaison Jkatems contre reference C/Rust:

```bash
jkatems compare numeric c 30
jkatems compare ai rust 30
jkatems compare all c 3
```

La sortie devient:

```text
suite,benchmark,size,language,avg_ms,rss_kb,output_hash,status
```

`status` vaut `OK` si la sortie normalisee correspond, `DIFFERENT` en cas d'ecart, ou `SKIP` si aucun equivalent C/Rust n'est disponible. Le mode historique `compare <fichier.jk> c|rust [runs]` reste disponible pour comparer un fichier au benchmark de reference C/Rust integre.

Limites V0:

- la DCE ne fait pas encore d'analyse globale d'usages futurs ;
- l'elimination de copies Tensor generale reste a faire ;
- les tailles `small/medium/large` 64x64, 256x256, 512x512/1024x1024 restent a ajouter comme generateur de benchmarks, car les gros literals Tensor ne doivent pas etre ecrits a la main ;
- le benchmark `classic/allocations` utilise 20 allocations distinctes cote Jkatems, car les objets alloues dans une boucle exposent encore une limite de domination LLVM dans le destructeur genere ;
- les benchmarks `ai-opt` sont deplies cote Jkatems, car les temporaires Tensor crees dans une boucle exposent encore une limite de domination LLVM pendant le cleanup ;
- `allocs_before/after` sont des sites d'allocation LLVM, pas encore des compteurs dynamiques par execution ;
- les micro-benchmarks tres courts peuvent etre domines par le cout de lancement de processus.

## 21. Tests et validation actuels

Etat actuel verifie:

- `cargo test`: 67 tests passent ;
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
- `examples/llvm_sparse_tensor_csr_v0.jk` ;
- `examples/llvm_model_forward_v0.jk` ;
- `examples/llvm_model_persistence_v0.jk` ;
- `examples/llvm_ir_optimization_v0.jk` ;
- `examples/llvm_class_method_v0.jk`.

## 22. Limites actuelles

Ce qui a ete traite ou partiellement traite dans la finalisation V0:

- entrees utilisateur via `read`/`input` pour scalaires et `String` ;
- erreur runtime pour echec de lecture utilisateur ;
- erreur runtime pour echec d'allocation Tensor ;
- runtime separe `jkatems_runtime` termine pour la V0: print/read/allocation/liberation, `print(Tensor)`, kernels Tensor CPU, version et diagnostics.
- reference counting Tensor V0, arena CPU V0, reutilisation de temporaires V0 ;
- shapes dynamiques locales et dans signatures simples ;
- vrais formats SparseTensor COO/CSR V0 ;
- instances heap `model` et `class`, `self`, constructeurs `init`, heritage, dispatch V0 et retours interproceduraux d'instances.

Ce qui manque encore:

- registry distante avec telechargement reseau ;
- resolution semver avancee, checksums, signatures et authentification package ;
- backend GPU ;
- optimisations IR interprocedurales plus globales ;
- fusion de kernels IA au-dela du motif V0 `matmul+relu` ;
- elimination de copies entre fonctions, objets et graphes IA complets ;
- gestion d'erreurs runtime recuperable au lieu d'un arret immediat ;
- shapes dynamiques dans les champs persistants de modeles/classes ;
- sauvegarde `.jkm` complete des objets imbriques ;
- standard library stable.

## 23. Outillage LSP V0

Jkatems expose maintenant une API d'analyse reutilisable dans `src/analysis.rs`.

Fonctions principales:

- `analyze_source(source)`: diagnostics lexer/parser/semantique + symboles ;
- `hover_at(source, offset)`: type ou signature sous le curseur ;
- `definition_at(source, offset)`: definition locale d'un symbole ;
- `completions_at(source, offset)`: mots-cles, builtins et symboles visibles ;
- `offset_at_position(source, line, character)`: conversion position LSP vers offset.

Cette API analyse un fichier sans lancer LLVM, sans build et sans executable.

Le serveur LSP se lance avec:

```bash
cargo run -- lsp
```

Fonctions LSP V0:

- diagnostics a `didOpen` et `didChange` ;
- erreurs syntaxiques, erreurs de type, variables non declarees, shapes Tensor incompatibles via le pipeline existant ;
- document symbols ;
- hover ;
- completion ;
- go-to-definition local ;
- association VS Code pour `.jk` et `.jkatems`.

L'extension VS Code V0 est dans:

```text
editors/vscode-jkatems
```

Elle demarre `jkatems lsp`. Par defaut elle cherche `target/debug/jkatems` dans le workspace, puis `jkatems` dans le `PATH`. Le chemin peut etre force avec `jkatems.serverPath`.

## 24. Niveau atteint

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
- SparseTensor COO/CSR compact avec fallback debug dense-backed ;
- instances heap `model`/`class`, `self`, constructeurs `init`, heritage et dispatch V0 ;
- poids de modele persistants `.jkm` avec `save_model`, `load_model` et cache runtime par fichier ;
- optimisations IR V0, fusion `matmul+relu`, benchmark avant/apres et suites `compare` C/Rust avec temps et memoire ;
- API d'analyse et LSP V0 pour diagnostics, symboles, hover, completion et go-to-definition ;
- erreurs runtime V0 pour lecture invalide et allocation Tensor impossible ;
- runtime separe C lie aux executables pour I/O, allocation Tensor, allocation objet heap, `print(Tensor)` et kernels Tensor CPU ;
- API runtime V0 avec version et diagnostics ;
- generation LLVM IR, bitcode et executable natif.

Le langage est donc au stade V0 executable IA CPU avancee avec persistance de poids, optimisations IR, fusion kernel V0, LSP V0 et package manager local avance. La prochaine phase logique est GPU, registry distant, puis optimisations IR V1 plus globales.

## 25. Fonctions a venir

Pour la suite du langage, les chantiers importants sont:

- registry distante pour publier et recuperer des packages hors machine locale ;
- workspaces multi-packages ;
- contraintes semver completes, checksums, signatures et authentification ;
- backend GPU avec abstraction `Device`, transferts CPU/GPU et premiers kernels ;
- fusion de kernels plus large: MLP complet, `matmul+relu+softmax`, fusion entre layers ;
- optimisations IR interprocedurales et elimination de copies entre appels ;
- gestion d'erreurs runtime plus expressive et recuperable ;
- format `.jkm` etendu aux graphes objets imbriques ;
- standard library stable ;
- documentation de reference complete de la grammaire et du runtime ;
- distribution officielle de l'extension VS Code.
