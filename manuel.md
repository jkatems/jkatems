# Manuel d'apprentissage Jkatems

Derniere mise a jour: 2026-07-09.

Ce manuel sert a apprendre Jkatems dans l'etat actuel du compilateur. Il ne decrit pas une idee abstraite du langage: il decrit ce qui est deja implemente, testable et utilisable avec les commandes du depot.

Jkatems est un langage compile vers LLVM IR, pense pour ecrire du code classique et du code IA avec des Tensors, des modeles, de la persistance de poids, des optimisations IR et un outillage de developpement.

## 1. Installer l'environnement

Il faut avoir Rust, Cargo, LLVM, Clang et LLD.

Dans le dossier du projet:

```bash
cargo test
cargo run -- --help
```

Pour compiler un premier programme:

```bash
cargo run -- build examples/llvm_scalar_v0.jk
target/jkatems/llvm_scalar_v0
```

Si l'executable est produit, le pipeline lexer -> parser -> analyse semantique -> IR -> LLVM -> binaire fonctionne.

## 2. Premier programme

Un fichier Jkatems utilise l'extension `.jk`.

```jk
module examples.first

fun main() -> Int32 {
    print("Bonjour Jkatems")
    return 0
}
```

Les commandes utiles au debut:

```bash
cargo run -- tokens fichier.jk
cargo run -- ast fichier.jk
cargo run -- check fichier.jk
cargo run -- llvm-ir fichier.jk
cargo run -- build fichier.jk
```

`check` verifie le programme sans produire d'executable. `build` compile vers un binaire natif.

## 3. Variables et types

Une variable locale s'ecrit avec un type explicite:

```jk
fun main() -> Int32 {
    age: Int32 = 23
    score: Float64 = 3.5
    ok: Bool = true
    message: String = "pret"

    print(age)
    print(score)
    print(ok)
    print(message)
    return 0
}
```

Les types courants sont `Bool`, `String`, `Int32`, `Int64`, `Float32`, `Float64`, `Tensor<..., shape=[...]>` et `SparseTensor<..., shape=[...], pattern="...">`.

Une variable locale doit actuellement etre initialisee au moment de sa declaration.

## 4. Fonctions

```jk
fun add(a: Int32, b: Int32) -> Int32 {
    return a + b
}

fun main() -> Int32 {
    result: Int32 = add(20, 22)
    print(result)
    return 0
}
```

Les parametres et le retour sont types. Les Tensors peuvent aussi etre passes entre fonctions: le compilateur utilise une ABI par descripteur et gere la memoire cote runtime.

## 5. Conditions et boucles

```jk
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1

    for (i: Int32 = 0; i < 10; i = i + one) {
        if i == 5 {
            continue
        }

        if i == 8 {
            break
        }

        total = total + i
    }

    print(total)
    return 0
}
```

Jkatems supporte `if/else`, `while`, `for`, `break` et `continue` dans le backend LLVM actuel.

## 6. Lire et afficher

`print` accepte les entiers, flottants, booleens, chaines, Tensors et SparseTensors.

`read` lit une valeur depuis l'entree standard selon le type attendu:

```jk
fun main() -> Int32 {
    age: Int32 = read("age: ")
    score: Float64 = read("score: ")
    enabled: Bool = read("enabled 0/1: ")
    name: String = read("name: ")

    print(age)
    print(score)
    print(enabled)
    print(name)
    return 0
}
```

`input("texte")` est accepte comme alias de `read("texte")`. Pour `Bool`, `0` signifie `false` et `1` signifie `true`.

## 7. Tensors denses

Un Tensor a un type d'element et une shape.

```jk
fun main() -> Int32 {
    a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
    c: Tensor<Int32, shape=[2, 2]> = matmul(a, b)

    print(c)
    return 0
}
```

Kernels CPU disponibles:

- `matmul(a, b)` pour le produit matriciel 2D ;
- `relu(x)` pour l'activation ReLU ;
- `softmax(x)` pour les probabilites sur Tensor flottant ;
- `print(x)` pour inspecter un Tensor.

Les shapes peuvent etre statiques ou dynamiques:

```jk
fun echo(n: Int64, x: Tensor<Int32, shape=[n, 2]>) -> Tensor<Int32, shape=[n, 2]> {
    return x
}
```

Le runtime verifie les dimensions quand elles ne sont pas toutes connues a la compilation.

## 8. SparseTensor CSR et COO

Jkatems supporte maintenant des formats sparse reels, avec fallback dense-backed pour le debug.

```jk
fun main() -> Int32 {
    values: SparseTensor<Int32, shape=[2, 2], pattern="coo"> =
        sparse_coo(1, 0, 0, 2)

    dense: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
    product: Tensor<Int32, shape=[2, 2]> = matmul(values, dense)

    print(product)
    return 0
}
```

Le runtime sait representer COO/CSR, convertir dense/sparse, appliquer `relu` sur du sparse, faire du `matmul` sparse/dense ou sparse/sparse et imprimer les informations de stockage.

## 9. Modeles, classes et objets heap

`model` et `class` produisent des instances runtime sur le heap. Les champs Tensor sont stockes de maniere heap-safe et liberes par le destructeur genere.

```jk
class Linear () {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(2, 0, 0, 3)

    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, self.weights)
    }
}

fun main() -> Int32 {
    layer: Linear = Linear()
    input: Tensor<Int32, shape=[1, 2]> = tensor(4, 5)
    output: Tensor<Int32, shape=[1, 2]> = layer.apply(input)

    print(output)
    return 0
}
```

Le langage supporte `self`, les constructeurs, l'heritage, les overrides compatibles, l'appel parent et le dispatch dynamique via vtables runtime.

## 10. Poids persistants

Les poids peuvent etre sauvegardes dans un fichier `.jkm` puis recharges.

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

    print(loaded.apply(input))
    return 0
}
```

Le format `.jkm` V0 stocke dtype, shape, strides, type de stockage sparse, pattern sparse, indices, indptr et valeurs. Le runtime garde un cache pour eviter de relire le meme fichier inutilement.

## 11. Memoire runtime

Le runtime separe gere:

- allocation et liberation Tensor ;
- reference counting Tensor ;
- assignation Tensor refcountee ;
- arena CPU pour reutiliser des buffers ;
- objets heap avec retain/release ;
- destructeurs generes pour les champs Tensor et Object ;
- erreurs runtime pour allocation, lecture invalide et shapes incompatibles.

Le code `.jk` ne manipule pas directement `malloc` ou `free`. Le compilateur genere les appels runtime necessaires.

## 12. Optimisations IR

Le compilateur applique des passes avant LLVM:

- constant folding ;
- dead code elimination simple ;
- copy elimination ;
- inlining simple ;
- reutilisation de buffers ;
- fusion IA conditionnelle.

Les modes disponibles sont:

```bash
--opt=none
--opt=safe
--opt=ai
--opt=aggressive
```

`safe` et `ai` refusent une optimisation si elle ne reduit pas les signaux importants: noeuds IR, allocations ou temporaires Tensor. Les passes IA ne sont pas appliquees aux benchmarks classiques.

Pour demander explicitement une fusion dans une fonction:

```jk
@fuse
fun main() -> Int32 {
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    w: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    out: Tensor<Int32, shape=[1, 2]> = relu(matmul(x, w))
    print(out)
    return 0
}
```

Le motif `relu(matmul(x, w))` peut etre baisse vers un kernel unique.

## 13. Benchmark et compare

`compare` sert a mesurer Jkatems seul, ou Jkatems face a C/Rust.

```bash
cargo run -- compare classic 30
cargo run -- compare numeric 30
cargo run -- compare ai 30
cargo run -- compare ai-opt 30 --opt=ai
cargo run -- compare ai-size 1 --size=medium --opt=ai
cargo run -- compare numeric c 30
cargo run -- compare ai rust 30
cargo run -- compare examples/llvm_ir_optimization_v0.jk
cargo run -- compare --help
```

Suites disponibles:

- `classic`: tri, recherche, boucles, recursion, allocations ;
- `numeric`: somme de vecteur, dot product, matmul, relu, softmax ;
- `ai`: regression lineaire, perceptron, MLP simple, inference avec poids sauvegardes ;
- `ai-opt`: charges IA construites pour mesurer la fusion et la reutilisation ;
- `ai-size`: tailles `small=64x64`, `medium=256x256`, `large=512x512`, `xlarge=1024x1024`.

Le mode optimisation compare Jkatems sans optimisation contre Jkatems optimise avec des colonnes comme `no_opt_ms`, `opt_ms`, `gain_time%`, `no_opt_rss`, `opt_rss`, `gain_mem%`, `allocs_before`, `allocs_after`, `temporary_tensors_before`, `temporary_tensors_after`, `ir_nodes_before`, `ir_nodes_after` et `fusion_count`.

## 14. Package manager

Un package utilise `jkatems.toml`.

```toml
[package]
name = "mon_paquet"
version = "0.1.0"
source = "."
backend = "llvm-ir"

[dependencies]
ai_core = "../ai_core"
tensor_ops = "1.2.3"
```

Commandes:

```bash
cargo run -- package check jkatems.toml
cargo run -- package add tensor_ops 1.2.3 jkatems.toml
cargo run -- package add ai_core ../ai_core jkatems.toml
cargo run -- package build jkatems.toml
cargo run -- package publish jkatems.toml
```

Le package manager local resout les dependances par chemin ou version, ecrit `jkatems.lock`, remplit `.jkatems/cache` et publie dans `.jkatems/registry/<nom>/<version>`.

## 15. LSP et VS Code

Le serveur LSP se lance avec:

```bash
cargo run -- lsp
```

Il expose diagnostics, symboles, go-to-definition, hover et completion. L'extension VS Code V0 se trouve dans:

```text
editors/vscode-jkatems
```

Elle associe les fichiers `.jk` et `.jkatems`, puis demarre `jkatems lsp`.

## 16. Parcours conseille

Compile ces exemples dans l'ordre:

```bash
cargo run -- build examples/llvm_scalar_v0.jk
cargo run -- build examples/llvm_if_v0.jk
cargo run -- build examples/llvm_while_v0.jk
cargo run -- build examples/llvm_for_v0.jk
cargo run -- build examples/llvm_break_continue_v0.jk
cargo run -- build examples/llvm_read_v0.jk
cargo run -- build examples/llvm_print_string_tensor_v0.jk
cargo run -- build examples/llvm_tensor_kernels_v0.jk
cargo run -- build examples/llvm_sparse_real_csr_coo_v0.jk
cargo run -- build examples/llvm_model_class_instance_v0.jk
cargo run -- build examples/llvm_model_persistence_v0.jk
cargo run -- build examples/llvm_kernel_fusion_fuse_v0.jk
```

## 17. Fonctions a venir

Ce qui reste a faire pour passer d'une base solide a un langage plus mature:

- registry distante pour le package manager ;
- contraintes semver avancees, checksums, signatures et authentification ;
- workspaces multi-packages ;
- backend GPU ;
- fusion de kernels plus globale: chaines MLP, matmul + relu + softmax, elimination de copies inter-fonctions ;
- optimisations IR interprocedurales plus agressives ;
- gestion d'erreurs runtime plus riche et recuperable ;
- sauvegarde `.jkm` complete des graphes objets imbriques ;
- shapes dynamiques encore plus generales dans les champs persistants et les modeles ;
- standard library stable ;
- installation publiee de l'extension VS Code ;
- documentation de reference exhaustive de la grammaire.

## 18. Resume

Aujourd'hui, Jkatems sait compiler des programmes `.jk` vers des executables natifs, manipuler des Tensors CPU, executer des noyaux IA simples, utiliser des classes/modeles avec instances heap, sauvegarder des poids, mesurer ses optimisations et fournir un debut d'outillage IDE. Le langage n'est pas encore un ecosysteme complet, mais le coeur compile/runtime/IA existe et peut deja etre teste de bout en bout.
