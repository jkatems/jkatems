# Manuel d'apprentissage Jkatems

Etat du manuel: 2026-06-28.

Ce manuel apprend Jkatems par la pratique. Il suit ce qui fonctionne actuellement dans le compilateur, sans vendre comme fini ce qui est encore dans la roadmap.

## 1. Installer et verifier l'environnement

Il faut avoir:

- Rust et Cargo ;
- LLVM ;
- clang ;
- lld.

Dans le dossier du projet:

```bash
cargo test
```

Puis compile un premier exemple:

```bash
cargo run -- build examples/llvm_scalar_v0.jk
target/jkatems/llvm_scalar_v0
```

Si la commande `build` reussit, le compilateur sait produire un executable natif.

## 2. Comprendre un programme Jkatems

Un programme Jkatems utilise l'extension `.jk`.

Exemple:

```jk
module examples.first

fun main() -> Int32 {
    print("Bonjour Jkatems")
    return 0
}
```

Points importants:

- `module` nomme le fichier ;
- `fun main() -> Int32` declare le point d'entree ;
- `print(...)` affiche une valeur ;
- `return 0` termine le programme avec un code de succes.

Pour tester un fichier:

```bash
cargo run -- check mon_fichier.jk
cargo run -- build mon_fichier.jk
```

## 3. Variables

La forme generale est:

```jk
nom: Type = valeur
```

Exemple:

```jk
fun main() -> Int32 {
    age: Int32 = 23
    ready: Bool = true
    message: String = "ok"

    print(age)
    print(ready)
    print(message)
    return 0
}
```

Dans la version actuelle, une variable locale doit avoir une valeur initiale.

## 4. Types utiles

Commence avec ces types:

- `Bool` pour `true` ou `false` ;
- `String` pour du texte ;
- `Int32` pour les entiers habituels ;
- `Float64` pour les nombres flottants ;
- `Tensor<Int32, shape=[...]>` pour les tenseurs entiers ;
- `Tensor<Float64, shape=[...]>` pour les tenseurs flottants.

Exemple:

```jk
fun main() -> Int32 {
    count: Int32 = 42
    score: Float64 = 3.5
    ok: Bool = true

    print(count)
    print(score)
    print(ok)
    return 0
}
```

## 5. Fonctions

Une fonction declare ses parametres et son type de retour:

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

Ici:

- `add` prend deux `Int32` ;
- elle retourne un `Int32` ;
- `main` appelle `add`.

## 6. Conditions

```jk
fun main() -> Int32 {
    score: Int32 = 80

    if score >= 50 {
        print("reussi")
    } else {
        print("echoue")
    }

    return 0
}
```

La condition doit produire un `Bool`.

## 7. Boucle while

```jk
fun main() -> Int32 {
    i: Int32 = 0
    one: Int32 = 1

    while i < 3 {
        print(i)
        i = i + one
    }

    return 0
}
```

Utilise `while` quand tu ne sais pas forcement combien de tours seront executes.

## 8. Boucle for

```jk
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1

    for (i: Int32 = 0; i < 5; i = i + one) {
        total = total + i
    }

    print(total)
    return 0
}
```

La boucle `for` a trois parties:

```text
initialisation ; condition ; mise a jour
```

## 9. break et continue

`continue` saute au tour suivant.

`break` quitte la boucle.

```jk
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1
    skip: Int32 = 2
    stop: Int32 = 5

    for (i: Int32 = 0; i < 8; i = i + one) {
        if i == skip {
            continue
        }

        if i == stop {
            break
        }

        total = total + i
    }

    print(total)
    return 0
}
```

## 10. Afficher avec print

`print` accepte plusieurs types:

```jk
fun main() -> Int32 {
    print(42)
    print(true)
    print(false)
    print(3.5)
    print("texte")
    return 0
}
```

Pour les Tensors, `print` affiche d'abord l'entete, puis les elements.

## 11. Lire une entree utilisateur avec read

`read` lit une valeur depuis le terminal. Le type lu vient de la variable dans laquelle tu stockes le resultat.

Exemple:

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

Compile et lance l'exemple officiel:

```bash
cargo run -- build examples/llvm_read_v0.jk
target/jkatems/llvm_read_v0
```

Tu peux aussi simuler une saisie:

```bash
printf '12\n3.5\n1\nJkatems\n' | target/jkatems/llvm_read_v0
```

Notes V0:

- `input("texte")` est accepte comme alias de `read("texte")` ;
- `Bool` se lit avec `0` pour `false` et `1` pour `true` ;
- `String` lit un mot sans espace, limite a 255 caracteres ;
- une lecture invalide affiche une erreur runtime et termine le programme.

## 12. Creer un Tensor

Un Tensor doit avoir un type explicite avec une shape:

```jk
fun main() -> Int32 {
    values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    print(values)
    return 0
}
```

La shape `[2, 2]` demande 4 valeurs.

Si tu ecris seulement 3 valeurs, le compilateur doit refuser:

```jk
values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3)
```

## 13. Faire un matmul

`matmul` fait un produit matriciel dense 2D:

```jk
fun main() -> Int32 {
    a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
    product: Tensor<Int32, shape=[2, 2]> = matmul(a, b)

    print(product)
    return 0
}
```

Resultat attendu:

```text
Tensor<Int32, shape=[2, 2]>
19
22
43
50
```

Regle importante:

```text
[m, k] x [k, n] -> [m, n]
```

Donc les dimensions internes doivent correspondre.

## 14. Utiliser relu

`relu` remplace les valeurs negatives par zero.

```jk
fun main() -> Int32 {
    values: Tensor<Int32, shape=[2, 2]> = tensor(-1, 2, -3, 4)
    activated: Tensor<Int32, shape=[2, 2]> = relu(values)

    print(activated)
    return 0
}
```

Resultat:

```text
Tensor<Int32, shape=[2, 2]>
0
2
0
4
```

## 15. Utiliser softmax

`softmax` fonctionne actuellement sur `Float32` et `Float64`.

```jk
fun main() -> Int32 {
    logits: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 1.0)
    probabilities: Tensor<Float64, shape=[1, 2]> = softmax(logits)

    print(probabilities)
    return 0
}
```

Resultat approximatif:

```text
Tensor<Float64, shape=[1, 2]>
0.268941
0.731059
```

## 16. Passer un Tensor entre fonctions

Tu peux retourner un Tensor depuis une fonction:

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

En interne, le compilateur utilise une ABI Tensor:

- parametre Tensor par pointeur vers descripteur ;
- retour Tensor par pointeur de sortie cache ;
- les parametres Tensor sont empruntes par la fonction appelee ;
- les retours Tensor sont possedes par l'appelant ;
- donnees Tensor allouees par `jkt_tensor_alloc` dans le runtime separe ;
- chaque allocation Tensor possede un compteur de references runtime cache ;
- copie par `jkt_tensor_copy`, avec validation runtime de compatibilite ;
- assignation locale `b = a` par `jkt_tensor_assign`, ce qui partage le buffer de `a` avec compteur de references ;
- liberation par `jkt_tensor_release` avant les retours, avec decrement du compteur et liberation effective quand il tombe a zero.
- arena CPU V0: les buffers liberes sont caches et reutilises pour les prochaines allocations Tensor de meme taille.
- le backend cree une arena par fonction et alloue les buffers Tensor locaux dans cette arena.
- echec d'allocation Tensor: erreur runtime puis `exit(1)`.

Tu n'as pas besoin d'ecrire `malloc`, `free` ou les appels `jkt_*` dans le code `.jk`: le compilateur les genere.

Les affichages `print(Tensor)` et les kernels `matmul`, `relu`, `softmax` passent aussi par le runtime separe.
Le runtime expose aussi une petite API de version/diagnostic: `jkt_runtime_version` et `jkt_runtime_diagnostics`.
Les diagnostics runtime incluent maintenant un resume memoire Tensor avec allocations vivantes, bytes vivants, totaux alloc/free, retains, releases, copies et assignations.
Ils incluent aussi un resume `tensor_arena` avec blocs caches, bytes caches, allocations systeme et reutilisations.
Pour ce jalon, declare les Tensor possedes avant les `if`, `while` et `for`. Les declarations Tensor directement dans une branche ou un corps de boucle sont rejetees par l'analyse statique de lifetime V0.

## 17. SparseTensor

Le type `SparseTensor` existe, mais il est encore dense-backed.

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

Ce qu'il faut retenir:

- le pattern `"coo"` est conserve ;
- l'affichage indique `SparseTensor` ;
- les donnees ne sont pas encore stockees dans un vrai format COO/CSR compact.

## 18. Ecrire un model

Un `model` regroupe des poids et des fonctions.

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

Sortie:

```text
Tensor<Int32, shape=[1, 2]>
23
34
```

Ce que fait le compilateur actuellement:

- il transforme `Tiny.forward` en fonction statique ;
- il place `weights` comme variable locale capturee dans la fonction ;
- il ne cree pas encore d'instance persistante de `Tiny`.

## 19. Ecrire une class

Une classe simple peut contenir des champs et des methodes.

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

Sortie:

```text
Tensor<Int32, shape=[1, 2]>
8
15
```

Limite importante:

- `Linear.apply` est une methode statique V0 ;
- pas encore de constructeur ;
- pas encore de `self` ;
- pas encore d'objet instancie.

## 20. Lire les erreurs

Le compilateur a trois grandes phases visibles:

```bash
cargo run -- tokens fichier.jk
cargo run -- ast fichier.jk
cargo run -- check fichier.jk
```

Utilise:

- `tokens` si tu soupconnes un probleme lexical ;
- `ast` si la syntaxe ne se parse pas ;
- `check` pour les erreurs semantiques ;
- `llvm-ir` pour inspecter l'IR LLVM produit ;
- `build` pour produire l'executable.

## 21. Utiliser le manifeste

Le fichier `jkatems.toml` sert au package manager V0.

Exemple:

```toml
[package]
name = "mon_paquet"
version = "0.1.0"
source = "."
backend = "llvm-ir"

[dependencies]
ai_core = "../ai_core"
```

Validation:

```bash
cargo run -- package check jkatems.toml
```

Aujourd'hui, seules les dependances locales sont supportees.

## 22. Parcours conseille

Pour apprendre dans le bon ordre:

1. Lis et compile `examples/llvm_scalar_v0.jk`.
2. Passe a `examples/llvm_if_v0.jk`.
3. Teste `examples/llvm_while_v0.jk`.
4. Teste `examples/llvm_for_v0.jk`.
5. Teste `examples/llvm_break_continue_v0.jk`.
6. Teste `examples/llvm_read_v0.jk`.
7. Teste `examples/llvm_print_string_tensor_v0.jk`.
8. Teste `examples/llvm_tensor_abi_v0.jk`.
9. Teste `examples/llvm_tensor_kernels_v0.jk`.
10. Teste `examples/llvm_sparse_tensor_v0.jk`.
11. Teste `examples/llvm_model_forward_v0.jk`.
12. Teste `examples/llvm_class_method_v0.jk`.

Commande type:

```bash
cargo run -- build examples/llvm_tensor_kernels_v0.jk
target/jkatems/llvm_tensor_kernels_v0
```

## 23. Projet pratique final

Voici un petit programme qui utilise le coeur IA actuel:

```jk
module examples.practice

model Tiny {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

    fun forward(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        product: Tensor<Int32, shape=[1, 2]> = matmul(x, weights)
        return relu(product)
    }
}

fun main() -> Int32 {
    input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    output: Tensor<Int32, shape=[1, 2]> = Tiny.forward(input)

    print("resultat")
    print(output)
    return 0
}
```

Ce programme montre:

- un `model` ;
- un Tensor d'entree ;
- un `matmul` ;
- un `relu` ;
- un retour Tensor ;
- un affichage final.

## 24. Ce qu'il ne faut pas encore utiliser comme si c'etait fini

Ces sujets sont dans la direction du langage, mais pas encore complets:

- GPU ;
- LSP ;
- vrai runtime IA ;
- systeme complet d'erreurs runtime au-dela de lecture/allocation ;
- chargement de modele depuis fichier ;
- sauvegarde de modele ;
- inference avec poids persistants ;
- classes avec instances ;
- `self` ;
- constructeurs ;
- heritage execute ;
- SparseTensor CSR/COO reel ;
- shapes dynamiques ;
- package manager avec registre distant.

## 25. Resume

Jkatems est deja capable d'executer un noyau IA CPU simple:

```text
read -> Tensor -> matmul -> relu/softmax -> print
```

Il sait aussi lire des valeurs utilisateur, passer des Tensor entre fonctions et abaisser des `model`/`class` simples en fonctions statiques. La prochaine grande etape sera de rendre le runtime IA plus mature: memoire avancee, modeles persistants, sparse reel, optimisations, puis GPU.
