# Documentation des actions

## 2026-06-28 01:19:43 WAT - Initialisation du compilateur Jkatems V0

Contexte:
- Lecture de `configuration.md` et des fichiers `.md` du dossier `doc/`.
- Specification retenue comme source principale: `doc/specification_langage_jkatems_corrigee.md`.
- Langage cible: Jkatems, fichiers source `.jk`, implementation en Rust.

Actions realisees:
- Renommage du paquet Cargo de `langage` vers `jkatems`.
- Remplacement du `Hello, world!` par une CLI `jkatems`.
- Ajout du module de diagnostics avec erreurs et avertissements localises.
- Ajout du lexer pour commentaires `#`, commentaires `#! ... !#`, annotations, mots-cles, types, litteraux et operateurs.
- Ajout de l'AST V0: modules, imports, variables, constantes, fonctions, modeles, blocs, conditions, boucles, try/catch, profile, expressions et types generiques.
- Ajout du parser base sur la grammaire EBNF V0.
- Ajout de l'analyse semantique V0: types explicites, bornes numeriques, constantes non reassignees, fonctions typees, `Tensor` avec `shape` obligatoire, `SparseTensor` avec `pattern`, validation de `matmul`, annotations connues.
- Ajout de l'exemple `examples/matmul_v0.jk`.
- Ajout de tests unitaires pour lexer, parser et analyse semantique.

Commandes de verification executees:
- `cargo test` : 9 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- check examples/matmul_v0.jk` : exemple valide.
- `cargo run -- tokens examples/matmul_v0.jk` : tokens affiches correctement.

Limites connues:
- Pas encore de backend binaire, LLVM, MLIR ou C.
- Pas encore d'execution CPU runtime.
- Pas encore de gestionnaire de paquets.
- Les classes classiques sont mentionnees dans la specification mais leur syntaxe exacte n'est pas encore definie.
- Les appels de couches IA comme `layer(x)` sont acceptes prudemment quand leur type est inconnu, mais pas encore resolus comme un vrai graphe IA.

Prochaine action recommandee:
- Ajouter une IR Jkatems minimale pour `matmul`, `relu`, `softmax`, puis un backend CPU interprete ou un generateur C simple pour prouver le pipeline complet.

## 2026-06-28 01:40:17 WAT - Classes simples, manifeste local et cible LLVM IR

Contexte:
- Le proprietaire du projet a confirme que la syntaxe des classes classiques est definie dans `doc/specification_langage_jkatems_corrigee.md`.
- Le gestionnaire de paquets V0 doit utiliser un manifeste local simple.
- Le backend cible pour la performance du langage est LLVM IR.

Actions realisees:
- Ajout du mot-cle `class` au lexer.
- Ajout de `ClassDecl` et `ClassMember` dans l'AST.
- Ajout du parser pour `class Nom () { ... }` et `class Nom (Parent) { ... }`.
- Ajout de l'analyse semantique des classes: unicite, parent connu, parent different de soi-meme, membres sans doublons.
- Ajout de `examples/class_v0.jk`.
- Ajout du parseur de manifeste local `jkatems.toml`.
- Ajout de la commande `jkatems package check [jkatems.toml]`.
- Ajout du manifeste local du projet `jkatems.toml`.
- Mise a jour de la specification pour acter `llvm-ir` et le manifeste local V0.

Commandes de verification executees:
- `cargo test` : 16 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- check examples/class_v0.jk` : exemple classe valide.
- `cargo run -- check examples/matmul_v0.jk` : exemple matmul toujours valide.
- `cargo run -- package check` : manifeste local valide.

Decision technique:
- Le backend LLVM IR devient la cible officielle du pipeline V0.
- Le manifeste local V0 ne depend d'aucun registre distant.

Prochaine action recommandee:
- Ajouter une IR Jkatems minimale puis un generateur LLVM IR pour un sous-ensemble executable: `main`, entiers, flottants, `return`, operations arithmetiques et appels de base.

## 2026-06-28 01:53:13 WAT - IR Jkatems minimale et generation LLVM IR

Contexte:
- Le proprietaire du projet a demande de continuer vers LLVM IR et de documenter les actions.
- Le backend cible officiel reste LLVM IR pour la performance.

Actions realisees:
- Ajout du module `src/ir.rs`.
- Ajout d'une IR Jkatems scalaire: module, fonctions, parametres, statements, expressions typees.
- Ajout du lowering AST valide -> IR Jkatems.
- Ajout de diagnostics lorsque le programme utilise un element hors perimetre LLVM V0.
- Ajout du module `src/llvm.rs`.
- Ajout d'un generateur LLVM IR textuel pour fonctions top-level scalaires.
- Ajout de la commande CLI `jkatems llvm-ir <fichier.jk> [sortie.ll]`.
- Ajout de l'exemple `examples/llvm_scalar_v0.jk`.
- Mise a jour de la specification avec la section IR/LLVM V0.

Sous-ensemble supporte:
- fonctions top-level ;
- variables locales avec initialiseur ;
- assignations locales ;
- `return` ;
- appels directs entre fonctions Jkatems top-level ;
- operations arithmetiques, comparaisons, `and`, `or` ;
- types scalaires compatibles LLVM V0.

Commandes de verification executees:
- `cargo test` : 21 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- check examples/matmul_v0.jk` : exemple tenseur toujours valide.
- `cargo run -- check examples/class_v0.jk` : exemple classe toujours valide.
- `cargo run -- package check` : manifeste local toujours valide.
- `cargo run -- llvm-ir examples/llvm_scalar_v0.jk /tmp/jkatems_llvm_scalar_v0.ll` : generation LLVM IR reussie.
- Lecture du fichier `/tmp/jkatems_llvm_scalar_v0.ll` : IR generee lisible et structuree.
- `clang -Wno-override-module -c /tmp/jkatems_llvm_scalar_v0.ll -o /tmp/jkatems_llvm_scalar_v0.o` : compilation objet reussie.

Limites connues:
- `llvm-as` n'est pas disponible dans l'environnement local de test.
- `clang -Werror` echoue uniquement a cause de l'absence de target triple explicite ; la V0 garde l'IR portable et ne fige pas encore de cible machine.
- Pas encore de lowering LLVM pour tenseurs, classes, modeles, boucles, branches, `profile`, chaines ou runtime IA.

Prochaine action recommandee:
- Ajouter le controle de flux LLVM V0: `if`, blocs basiques, comparaisons branchees, puis `while`.

## 2026-06-28 02:20:01 WAT - Build executable avec LLVM/Clang/Lld

Contexte:
- LLVM, llvm-devel, Clang et Lld ont ete installes localement pour permettre les tests complets et la production d'executables.
- Outils detectes: `clang`, `llvm-as`, `lld`, `ld.lld`.
- Version locale observee: LLVM/Clang 22.1.8.

Actions realisees:
- Ajout du module `src/toolchain.rs`.
- Ajout de la commande CLI `jkatems build <fichier.jk> [sortie]`.
- Generation automatique des artefacts dans `target/jkatems/` quand aucune sortie n'est fournie.
- Ecriture du LLVM IR `.ll`.
- Assemblage `.ll -> .bc` avec `llvm-as`.
- Compilation/linkage `.ll -> executable` avec `clang -fuse-ld=lld`.
- Mise a jour de la specification pour documenter `jkatems build`.

Commandes de verification executees:
- `cargo test` : 21 tests passes.
- `cargo run -- build examples/llvm_scalar_v0.jk` : executable genere.
- Artefacts generes:
  - `target/jkatems/llvm_scalar_v0`
  - `target/jkatems/llvm_scalar_v0.ll`
  - `target/jkatems/llvm_scalar_v0.bc`
- `target/jkatems/llvm_scalar_v0` : code de sortie 42, attendu car `main` retourne `score(40, 1)`.

Limites connues:
- `jkatems build` est limite au sous-ensemble LLVM IR scalaire V0.
- Les programmes avec `print`, chaines, tenseurs, classes, modeles, boucles ou branches ne sont pas encore executables via ce backend.

Prochaine action recommandee:
- Ajouter les branches LLVM pour `if/else`, afin de pouvoir produire des executables avec controle de flux.

## 2026-06-28 02:27:34 WAT - Support LLVM IR pour if/else

Contexte:
- Le backend produisait deja des executables scalaires simples.
- Le prochain jalon recommande etait le controle de flux `if/else`.

Actions realisees:
- Ajout de `IrStmt::If` dans l'IR Jkatems.
- Ajout du lowering AST `if/else` vers IR.
- Ajout de scopes de branche copies pour eviter la fuite des variables locales declarees dans une branche.
- Ajout de la generation LLVM avec blocs `if.then`, `if.else` et `if.end`.
- Ajout de branches conditionnelles LLVM `br i1`.
- Ajout d'une detection de terminaison: une fonction peut maintenant retourner via deux branches `if/else`.
- Ajout de l'exemple `examples/llvm_if_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour `if/else`.
- Mise a jour de la specification pour inclure `if/else` dans le sous-ensemble LLVM IR V0.

Commandes de verification executees:
- `cargo test` : 23 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_if_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_scalar_v0.jk` : executable scalaire toujours genere.
- `target/jkatems/llvm_if_v0` : code de sortie 42.
- `target/jkatems/llvm_scalar_v0` : code de sortie 42.
- `llvm-as target/jkatems/llvm_if_v0.ll -o /tmp/jkatems_llvm_if_v0.bc` : IR acceptee par LLVM.

Limites connues:
- Les branches supportent les variables scalaires locales et les retours, mais pas encore les phi nodes pour exposer une variable declaree dans une branche hors de cette branche.
- `for` et `while` restent non supportes par le backend LLVM.
- Les tenseurs, classes, modeles, chaines et `print` restent hors backend executable.

Prochaine action recommandee:
- Ajouter `while` dans l'IR et LLVM, ou commencer un runtime minimal pour `print(Int32)`. Le choix le plus utile pour tester les executables est `print(Int32)`.

## 2026-06-28 02:35:05 WAT - Runtime minimal print(Int32)

Contexte:
- Les executables etaient testables via code de sortie, mais pas encore via sortie standard.
- Le prochain jalon recommande etait un runtime minimal `print(Int32)`.

Actions realisees:
- Ajout de `IrExprKind::PrintInt32` dans l'IR.
- Ajout du lowering du builtin `print(value)` vers `PrintInt32` quand `value` est `Int32`.
- Ajout d'un diagnostic si le backend LLVM recoit un `print` non compatible avec `Int32`.
- Ajout d'une chaine de format globale LLVM `"%d\n"`.
- Ajout de la declaration LLVM `declare i32 @printf(ptr, ...)`.
- Generation d'un appel `printf` pour `print(Int32)`.
- Ajout de l'exemple `examples/llvm_print_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour `print(Int32)`.
- Mise a jour de la specification pour documenter le runtime minimal.

Commandes de verification executees:
- `cargo test` : 25 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_print_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_if_v0.jk` : executable if/else toujours genere.
- `cargo run -- build examples/llvm_scalar_v0.jk` : executable scalaire toujours genere.
- `target/jkatems/llvm_print_v0` : affiche `42` et retourne 0.
- `target/jkatems/llvm_if_v0` : code de sortie 42.
- `target/jkatems/llvm_scalar_v0` : code de sortie 42.
- `llvm-as target/jkatems/llvm_print_v0.ll -o /tmp/jkatems_llvm_print_v0.bc` : IR acceptee par LLVM.

Limites connues:
- Seul `print(Int32)` est executable.
- `print(String)`, `print(Float32)`, `print(Tensor<...>)` et les chaines Jkatems attendent un runtime plus complet.
- Le backend declare `printf`, donc les executables dependent encore de la libc via `clang`.

Prochaine action recommandee:
- Ajouter `while` dans l'IR/LLVM, ou etendre le runtime a `print(Bool)` et `print(Float64)`. Pour continuer le controle de flux, `while` est le meilleur prochain jalon.

## 2026-06-28 02:48:50 WAT - Support LLVM IR pour while

Contexte:
- Le backend supportait deja fonctions scalaires, `if/else` et `print(Int32)`.
- Le jalon recommande etait l'ajout de `while` pour permettre des programmes executables plus utiles.

Actions realisees:
- Ajout de `IrStmt::While` dans l'IR Jkatems.
- Ajout du lowering AST `while condition { ... }` vers IR.
- Validation IR de condition `Bool`.
- Generation LLVM des blocs `while.cond`, `while.body` et `while.end`.
- Generation de la branche conditionnelle `br i1`.
- Conservation de la semantique de scope: les declarations internes au corps de boucle ne sortent pas de la boucle.
- Ajout de l'exemple `examples/llvm_while_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour `while`.
- Mise a jour de la specification pour inclure `while` dans le sous-ensemble LLVM IR V0.

Commandes de verification executees:
- `cargo test` : 27 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_while_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_print_v0.jk` : executable print toujours genere.
- `cargo run -- build examples/llvm_if_v0.jk` : executable if/else toujours genere.
- `cargo run -- build examples/llvm_scalar_v0.jk` : executable scalaire toujours genere.
- `target/jkatems/llvm_while_v0` : affiche `10` et retourne 0.
- `target/jkatems/llvm_print_v0` : affiche `42` et retourne 0.
- `target/jkatems/llvm_if_v0` : code de sortie 42.
- `target/jkatems/llvm_scalar_v0` : code de sortie 42.
- `llvm-as target/jkatems/llvm_while_v0.ll -o /tmp/jkatems_llvm_while_v0.bc` : IR acceptee par LLVM.

Limites connues:
- `for` reste hors backend LLVM.
- Les declarations dans le corps de boucle ne sont pas visibles apres la boucle.
- Les phi nodes ne sont pas encore generes ; les variables modifiees dans la boucle sont mises a jour via `alloca`/`load`/`store`.

Prochaine action recommandee:
- Ajouter `for` en lowering vers une structure de boucle LLVM, ou commencer les operations runtime plus riches comme `print(Bool)` et `print(Float64)`.

## 2026-06-28 14:28:55 WAT - Runtime print scalaire et support for

Contexte:
- Le proprietaire du projet a demande d'enrichir le runtime `print` avec `Bool` et flottants, et d'avancer directement avec `for`.
- Le backend LLVM supportait deja fonctions scalaires, `if/else`, `while` et `print(Int32)`.

Actions realisees:
- Remplacement de `IrExprKind::PrintInt32` par `IrExprKind::Print`.
- Ajout du support runtime LLVM pour `print(Bool)`.
- Ajout du support runtime LLVM pour `print(Float32)` et `print(Float64)`.
- Generalisation de `print` pour les entiers signes et non signes supportes par l'IR.
- Ajout des formats LLVM/printf pour entiers, flottants et booleens.
- Ajout des conversions LLVM necessaires: `sext`, `zext`, `fpext` et `select` pour `Bool`.
- Ajout de `IrStmt::For` dans l'IR Jkatems.
- Ajout du lowering AST `for (init; condition; update) { ... }` vers IR.
- Ajout de la generation LLVM des blocs `for.cond`, `for.body`, `for.update` et `for.end`.
- Ajout des exemples `examples/llvm_print_scalars_v0.jk` et `examples/llvm_for_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour `print` enrichi et `for`.
- Mise a jour de la specification.

Commandes de verification executees:
- `cargo test` : 31 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_print_scalars_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_for_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_while_v0.jk` : regression while valide.
- `cargo run -- build examples/llvm_print_v0.jk` : regression print Int32 valide.
- `cargo run -- build examples/llvm_if_v0.jk` : regression if/else valide.
- `target/jkatems/llvm_print_scalars_v0` : affiche `42`, `true`, `false`, `3.500000`, `1.250000`.
- `target/jkatems/llvm_for_v0` : affiche `10`.
- `llvm-as target/jkatems/llvm_print_scalars_v0.ll -o /tmp/jkatems_llvm_print_scalars_v0.bc` : IR acceptee par LLVM.
- `llvm-as target/jkatems/llvm_for_v0.ll -o /tmp/jkatems_llvm_for_v0.bc` : IR acceptee par LLVM.

Limites connues:
- `print(String)` et `print(Tensor<...>)` restent hors runtime.
- `Float32` est imprime via extension en `Float64`, ce qui suit les conventions varargs de `printf`.
- Le `for` LLVM V0 supporte une initialisation typee, une condition `Bool` et une assignation d'iteration, mais pas encore `break`/`continue`.

Prochaine action recommandee:
- Ajouter `break`/`continue`, ou commencer le backend tensoriel CPU minimal pour `Tensor<Int8/Float32>` et `matmul`.

## 2026-06-28 14:56:42 WAT - Print String/Tensor, break/continue et runtime Tensor CPU V0

Contexte:
- Le proprietaire du projet a demande de completer `print` avec `String` et `Tensor`, puis d'ajouter `break`/`continue` et d'enchainer avec un runtime tensoriel CPU.
- Le backend LLVM supportait deja les fonctions scalaires, `if/else`, `while`, `for` et `print` scalaire.

Actions realisees:
- Ajout des mots-cles `break` et `continue` au lexer, parser, AST, analyse semantique, IR et backend LLVM.
- Ajout d'un diagnostic semantique si `break` ou `continue` est utilise hors `for`/`while`.
- Generation LLVM des branches de `break` vers le bloc de fin de boucle et de `continue` vers le bloc de continuation (`while.cond` ou `for.update`).
- Ajout du type IR `String` et du lowering des litteraux chaine vers des constantes globales LLVM privees.
- Ajout de `print(String)` via `printf("%s\n", value)` avec chaine de format constante.
- Ajout du type IR `Tensor` et des metadonnees `TensorInfo`/`TensorElement` pour le backend CPU.
- Ajout du constructeur executable V0 `tensor(...)` dans un contexte typé: `x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)`.
- Allocation CPU locale des tenseurs denses sous forme de tableaux LLVM `[N x T]` et stockage des elements via `getelementptr` + `store`.
- Ajout de `print(Tensor)` pour les tenseurs locaux: affichage de l'entete `Tensor<Element, shape=[...]>`, puis des elements.
- Ajout des exemples `examples/llvm_print_string_tensor_v0.jk` et `examples/llvm_break_continue_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour `String`, `Tensor`, `break` et `continue`.
- Mise a jour de la specification.

Commandes de verification executees:
- `cargo test` : 36 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_print_string_tensor_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_break_continue_v0.jk` : executable genere.
- `target/jkatems/llvm_print_string_tensor_v0` : affiche `tensor demo`, `Tensor<Int32, shape=[2, 2]>`, puis `1`, `2`, `3`, `4`.
- `target/jkatems/llvm_break_continue_v0` : affiche `8`.

Limites connues:
- Le runtime tensoriel CPU V0 couvre les tenseurs denses locaux initialises par `tensor(...)`.
- `Tensor` en parametre ou retour de fonction n'a pas encore de convention ABI dediee.
- `matmul`, `relu`, `softmax`, `SparseTensor`, `model`, `class` et `profile` ne sont pas encore abaisses en LLVM executable.
- `print(Tensor)` affiche une representation simple ligne par ligne, pas encore un format matriciel multi-dimensionnel riche.

Prochaine action recommandee:
- Ajouter les operations CPU sur Tensor, en priorite `matmul` dense 2D pour `Int32`/`Float32`, puis definir une convention runtime stable pour passer des tenseurs entre fonctions.

## 2026-06-28 15:19:32 WAT - ABI Tensor, kernels CPU et SparseTensor V0

Contexte:
- Le proprietaire du projet a demande d'attaquer l'ABI Tensor entre fonctions, `matmul` executable, `relu`, `softmax` et `SparseTensor`.
- Le runtime precedent savait creer et imprimer des tenseurs locaux, mais ne savait pas encore les passer entre fonctions ni executer les kernels IA.

Actions realisees:
- Ajout de metadonnees Tensor dans `IrExpr`, `IrParam`, `IrFunction` et les signatures de fonctions.
- Mise en place d'une ABI Tensor LLVM V0:
  - les parametres Tensor sont passes comme `ptr` vers un buffer dense ;
  - les fonctions qui retournent un Tensor recoivent un pointeur de sortie cache `%__jkatems.ret` ;
  - les retours Tensor copient le buffer source vers ce pointeur de sortie.
- Ajout du lowering des expressions Tensor non constructeurs: appels de fonctions retournant Tensor, `matmul`, `relu`, `softmax`.
- Ajout du kernel CPU dense executable `matmul` pour tenseurs 2D de meme element.
- Ajout du kernel CPU dense executable `relu` pour entiers signes/non signes et flottants.
- Ajout du kernel CPU dense executable `softmax` pour `Tensor<Float32>` et `Tensor<Float64>`.
- Ajout de `SparseTensor` dans le backend LLVM V0 avec stockage dense-backed: le pattern est conserve pour le type/debug, mais les kernels utilisent encore un buffer dense.
- Ajout du constructeur `sparse_tensor(...)` pour `SparseTensor<..., shape=[...], pattern="...">`.
- Ajout de `-lm` dans le lien clang/lld pour permettre `softmax` via `exp`.
- Ajout des exemples `examples/llvm_tensor_abi_v0.jk`, `examples/llvm_tensor_kernels_v0.jk` et `examples/llvm_sparse_tensor_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour ABI Tensor, kernels Tensor et SparseTensor.
- Mise a jour de la specification.

Commandes de verification executees:
- `cargo test` : 40 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_tensor_abi_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_tensor_kernels_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_sparse_tensor_v0.jk` : executable genere.
- `target/jkatems/llvm_tensor_abi_v0` : affiche le Tensor recopie via fonction.
- `target/jkatems/llvm_tensor_kernels_v0` : affiche `matmul` = `19, 22, 43, 50`, `relu` = `0, 2, 0, 4`, `softmax` = `0.268941, 0.731059`.
- `target/jkatems/llvm_sparse_tensor_v0` : affiche le `SparseTensor` et son produit dense-backed.

Limites connues:
- `SparseTensor` est dense-backed en V0: pas encore de representation CSR/COO compacte ni acceleration sparse reelle.
- `matmul` est genere de maniere statique selon les shapes connues; les optimisations dependront ensuite de LLVM et de futurs passes.
- `softmax` utilise `exp` via la lib math systeme (`-lm`).
- Les tensors ne sont pas encore alloues via un runtime memoire dedie; ils restent dans des buffers LLVM locaux ou des buffers de sortie d'appel.

Prochaine action recommandee:
- Ajouter une vraie representation runtime Tensor/SparseTensor avec descripteur `(ptr, shape, strides, dtype)`, puis optimiser `matmul` en boucles LLVM et formats sparse CSR/COO.

## 2026-06-28 15:30:11 WAT - Descripteur runtime Tensor LLVM V0 et cap des prochains chantiers

Contexte:
- Le proprietaire du projet a demande de continuer vers une gestion plus complete sans oublier lowering des classes/modeles, runtime IA complet, gestion memoire, optimisations, LSP, GPU et package manager avance.
- Le jalon precedent utilisait deja une ABI Tensor par pointeur, mais ce pointeur visait encore directement le buffer de donnees.

Actions realisees:
- Ajout d'un type LLVM runtime `%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }`.
- Le pointeur Tensor ABI designe maintenant un descripteur, pas seulement un tableau.
- Champs du descripteur:
  - `data`: pointeur vers le buffer dense courant ;
  - `shape`: pointeur vers une constante `[rank x i64]` ;
  - `strides`: pointeur vers une constante row-major `[rank x i64]` ;
  - `pattern`: pointeur vers le pattern sparse, ou `null` pour Dense ;
  - `rank`, `element_count`, `dtype`, `storage`.
- Materialisation automatique du descripteur pour les Tensor locaux, temporaires, retours caches et appels Tensor.
- Adaptation de `print(Tensor)`, `matmul`, `relu`, `softmax` et copies Tensor pour charger `desc.data` avant les acces aux elements.
- Ajout de tests LLVM pour verrouiller la presence du descripteur, des shapes, strides, dtype et storage.

Commandes de verification executees:
- `cargo test` : 40 tests passes.
- `cargo run -- build examples/llvm_tensor_abi_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_tensor_kernels_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_sparse_tensor_v0.jk` : executable genere.
- `target/jkatems/llvm_tensor_abi_v0` : sortie Tensor correcte.
- `target/jkatems/llvm_tensor_kernels_v0` : sorties `matmul`, `relu`, `softmax` correctes.
- `target/jkatems/llvm_sparse_tensor_v0` : sortie SparseTensor et matmul dense-backed corrects.

Limites connues:
- Le descripteur est materialise en LLVM, mais les allocations restent locales (`alloca`) et les shapes restent connues a la compilation.
- Il n'y a pas encore d'allocateur runtime, de reference counting, de lifetime analysis ou de reutilisation de buffers.
- `SparseTensor` garde encore des donnees dense-backed.

Roadmap immediate sans oublier les chantiers demandes:
- Lowering classes/modeles: representer `class`/`model` en IR, abaisser les champs Tensor et les methodes `forward`.
- Runtime IA complet: descripteur runtime stable, allocation/liberation, chargement modele/tensor, erreurs runtime.
- Gestion memoire serieuse: ownership Tensor, buffers reutilisables, arena CPU, diagnostics de lifetime.
- Optimisations: passes IR pour fusion `matmul+relu`, elimination de copies, reutilisation de buffers, emission de boucles LLVM au lieu de deroulement statique.
- LSP: diagnostics parse/semantique par fichier, symboles, completion minimale, go-to definition.
- GPU: garder l'IR Tensor portable, puis ajouter une cible WebGPU/CUDA apres stabilisation CPU.
- Package manager avance: resolution locale, lockfile, profils de build, dependances versionnees, cache local.

Prochaine action recommandee:
- Continuer par la gestion memoire runtime Tensor: separer `desc` et allocation de donnees dans une petite ABI runtime, puis abaisser `model.forward` sur cette base.

## 2026-06-28 15:43:14 WAT - Memoire Tensor heap et lowering model/class V0

Contexte:
- Le proprietaire du projet a demande de faire les deux prochains jalons: gestion memoire runtime Tensor plus serieuse et lowering des `model`/`class`.
- Le jalon precedent avait deja un descripteur `%jkatems.tensor.desc`, mais les donnees Tensor restaient encore materialisees comme buffers locaux.

Actions realisees:
- Ajout des declarations LLVM `malloc` et `free`.
- Allocation du champ `data` des Tensor via `malloc(element_count * sizeof(element))`.
- Conservation du descripteur Tensor en local LLVM, avec `data`, `shape`, `strides`, `pattern`, `rank`, `element_count`, `dtype` et `storage`.
- Ajout d'un suivi simple d'ownership des buffers Tensor possedes par une fonction.
- Liberation des buffers Tensor possedes avant `return`, y compris pour les retours scalaires, `Void` et retours Tensor via pointeur cache.
- Correction du cleanup pour que les branches de controle gardent les informations necessaires pendant la generation LLVM.
- Ajout du lowering IR des fonctions de `model` en noms qualifies, par exemple `Tiny.forward`.
- Ajout du lowering IR des fonctions de `class` en noms qualifies, par exemple `Linear.apply`.
- Capture V0 des champs `model`/`class` avec initialiseur sous forme de `let` locaux au debut de la methode abaissee.
- Support des appels qualifies `Tiny.forward(input)` et `Linear.apply(input)`.
- Ajout des exemples `examples/llvm_model_forward_v0.jk` et `examples/llvm_class_method_v0.jk`.
- Ajout de tests unitaires IR et LLVM pour verrouiller le lowering `model`/`class` et l'allocation heap Tensor.
- Mise a jour de la specification.

Commandes de verification executees:
- `cargo test` : 42 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_model_forward_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_class_method_v0.jk` : executable genere.
- `target/jkatems/llvm_model_forward_v0` : affiche `Tensor<Int32, shape=[1, 2]>`, puis `23`, `34`.
- `target/jkatems/llvm_class_method_v0` : affiche `Tensor<Int32, shape=[1, 2]>`, puis `8`, `15`.

Limites connues:
- Les donnees Tensor sont maintenant sur heap, mais il n'y a pas encore de reference counting, arena, reutilisation de buffers ou analyse de duree de vie globale.
- Les descripteurs Tensor restent locaux a la fonction.
- Le lowering `model`/`class` est statique: pas encore d'instances, constructeurs, `self`, heritage execute, mutation d'etat ou dispatch dynamique.
- Les champs captures sont recalcules dans la methode; il n'y a pas encore d'etat persistant de modele.
- `SparseTensor` reste dense-backed.

Niveau atteint:
- Le langage sait maintenant compiler et executer un mini pipeline IA CPU avec Tensor, ABI entre fonctions, `matmul`, `relu`, `softmax`, `SparseTensor` dense-backed, `model.forward` statique et methode `class` statique.
- La base LLVM est assez solide pour attaquer un vrai runtime IA separe, puis les optimisations de copies et buffers.

Prochaine action recommandee:
- Introduire une petite couche runtime Tensor explicite cote Rust/C/LLVM pour allocation, erreurs runtime et reutilisation de buffers, puis transformer le lowering `model` vers des instances persistantes avec poids charges une seule fois.

## 2026-06-28 21:33:40 WAT - Finalisation V0 read/input et erreurs runtime minimales

Contexte:
- Le proprietaire du projet a demande de finaliser l'etat actuel et a ajoute la syntaxe des entrees utilisateur dans la specification.
- Les grands chantiers restants ont ete relus: runtime IA complet, memoire avancee, sparse reel, instances, optimisations, LSP, GPU et package manager avance.

Actions realisees:
- Ajout du builtin `read("prompt")` pour les entrees utilisateur.
- Conservation de `input("prompt")` comme alias V0.
- Typage contextuel de `read`: le type lu vient de la declaration, par exemple `age: Int32 = read("age: ")`.
- Support runtime LLVM de `read` via `printf` pour le prompt et `scanf` pour la lecture.
- Support de lecture pour `Bool`, entiers signes/non signes, `Float32`, `Float64` et `String`.
- Ajout d'une erreur runtime en cas de lecture invalide.
- Ajout d'une erreur runtime en cas d'echec `malloc` lors de l'allocation d'un buffer Tensor.
- Ajout de `examples/llvm_read_v0.jk`.
- Ajout de tests IR et LLVM pour `read`.
- Mise a jour de `doc.md`, `manuel.md` et de la specification corrigee.

Commandes de verification executees:
- `cargo test` : 44 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_read_v0.jk` : executable genere.
- `printf '12\n3.5\n1\nJkatems\n' | target/jkatems/llvm_read_v0` : affiche les prompts puis `12`, `3.500000`, `true`, `Jkatems`.

Limites conservees volontairement:
- A cette etape, le runtime IA complet n'etait pas encore separe; le jalon suivant a amorce `jkatems_runtime`.
- La gestion memoire avancee, reference counting, arena et reutilisation de buffers restent a faire.
- Les formats sparse CSR/COO reels, shapes dynamiques, instances `model`/`class`, `self`, constructeurs, heritage runtime, dispatch dynamique, poids persistants, optimisations avancees, LSP, GPU et package manager avance restent des chantiers majeurs.

Niveau atteint:
- La V0 executable dispose maintenant des entrees/sorties de base, du coeur Tensor CPU, de l'ABI Tensor, des kernels IA minimaux, du lowering model/class statique et d'erreurs runtime minimales pour lecture et allocation.

## 2026-06-28 23:01:26 WAT - Roadmap grands chantiers et socle jkatems_runtime

Contexte:
- Le proprietaire du projet a demande de noter les chantiers restants dans un fichier `.md`, puis de commencer par le premier point: runtime IA separe.

Actions realisees:
- Ajout de `implementation_roadmap.md` avec les chantiers ordonnes du runtime jusqu'au package manager avance.
- Ajout de `runtime/jkatems_runtime.c`.
- Ajout des fonctions runtime `jkt_runtime_error`, `jkt_tensor_alloc`, `jkt_tensor_free`.
- Ajout des fonctions runtime `jkt_print_bool`, `jkt_print_i64`, `jkt_print_u64`, `jkt_print_f64`, `jkt_print_string`.
- Ajout des fonctions runtime `jkt_read_*` pour Bool, entiers, flottants et String.
- Modification de la toolchain pour lier `runtime/jkatems_runtime.c` avec chaque executable.
- Modification du backend LLVM: il declare et appelle maintenant les fonctions `jkt_*` au lieu de declarer directement `printf`, `scanf`, `malloc`, `free` ou `exit`.
- Conservation des kernels Tensor `matmul`, `relu`, `softmax` dans le backend LLVM pour cette tranche.
- Mise a jour de `doc.md`, `manuel.md` et de la specification corrigee.

Commandes de verification executees:
- `cargo test` : 44 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_read_v0.jk` : executable genere et lie avec le runtime.
- `cargo run -- build examples/llvm_tensor_kernels_v0.jk` : executable genere et lie avec le runtime.
- `cargo run -- build examples/llvm_model_forward_v0.jk` : executable genere et lie avec le runtime.
- `printf '12\n3.5\n1\nJkatems\n' | target/jkatems/llvm_read_v0` : sorties correctes.
- `target/jkatems/llvm_tensor_kernels_v0` : sorties Tensor/kernels correctes.
- `target/jkatems/llvm_model_forward_v0` : sortie `model.forward` correcte.

Limites connues:
- Le runtime IA separe etait amorce a cette etape, mais pas encore complet.
- `print(Tensor)` et les kernels Tensor ont ete deplaces dans `jkatems_runtime` au jalon suivant.
- Reference counting, arena CPU, shapes dynamiques, sparse reel, instances, optimisations, LSP, GPU et package manager avance restent les prochains chantiers.

## 2026-06-30 22:19:52 WAT - Gestion memoire Tensor V0

Contexte:
- Demarrage du point 2 de la roadmap: gestion memoire serieuse.

Actions realisees:
- Ajout de `jkt_tensor_copy` dans `runtime/jkatems_runtime.c`.
- Ajout de validations runtime pour les copies Tensor: pointeurs non nuls, dtype, storage, rank, shape et nombre d'elements compatibles.
- Ajout de `jkt_tensor_release`, qui libere le buffer `data` d'un descripteur Tensor puis remet `data` a `null`.
- Modification du backend LLVM: les copies Tensor utilisent maintenant `jkt_tensor_copy` au lieu de boucles LLVM element par element.
- Modification du backend LLVM: le nettoyage des tensors possedes utilise maintenant `jkt_tensor_release` au lieu de liberer directement le pointeur `data`.
- Mise a jour de `implementation_roadmap.md`, `doc.md`, `manuel.md` et de la specification corrigee.

Limites connues:
- Cette tranche pose un ownership local V0, mais pas encore de reference counting interprocedural.
- Pas encore d'arena CPU, de reutilisation de buffers, de diagnostic statique de lifetime ou d'elimination de copies.

## 2026-06-30 22:25:39 WAT - Reference counting Tensor runtime

Contexte:
- Suite du point 2: renforcer la gestion memoire Tensor apres `jkt_tensor_copy` et `jkt_tensor_release`.

Actions realisees:
- Ajout d'un en-tete runtime cache pour chaque allocation Tensor.
- `jkt_tensor_alloc` reserve maintenant l'en-tete et initialise `ref_count` a 1.
- `jkt_tensor_release` decremente le compteur et libere effectivement le buffer uniquement quand le compteur tombe a zero.
- Ajout de `jkt_tensor_retain` pour incrementer le compteur de references.
- Ajout de `jkt_tensor_ref_count` pour diagnostics runtime.
- `jkt_tensor_free` verifie maintenant que le pointeur provient bien d'une allocation Tensor runtime.
- Le backend LLVM declare `jkt_tensor_retain` et `jkt_tensor_ref_count`.
- Mise a jour de la roadmap, de la documentation utilisateur, du manuel et de la specification corrigee.

Limites connues:
- Les tensors generes aujourd'hui restent majoritairement en copie profonde.
- Le refcount runtime est pret, mais l'ownership interprocedural complet, les alias Tensor et l'analyse de lifetime restent a connecter au niveau IR.

## 2026-06-30 22:33:22 WAT - Alias Tensor locaux et assignation refcountee

Contexte:
- Suite du point 2: connecter le reference counting runtime au lowering des alias Tensor locaux.

Actions realisees:
- Autorisation de l'assignation Tensor locale `x = y` dans le lowering IR.
- Ajout d'une information d'ownership dans le scope IR: Tensor local possede, parametre Tensor emprunte.
- Rejet explicite de l'assignation sur parametre Tensor emprunte pour eviter de relacher un buffer non possede.
- Ajout de `jkt_tensor_assign` dans le runtime.
- `jkt_tensor_assign` valide les descripteurs, retient la source, relache l'ancien buffer destination et partage ensuite le buffer source.
- Modification du backend LLVM pour emettre `jkt_tensor_assign` sur les assignations Tensor.
- Ajout de tests IR/LLVM pour `b = a`.
- Ajout de `examples/llvm_tensor_assignment_v0.jk`.

Limites connues:
- Les retours Tensor restent en copie profonde.
- Le reference counting n'est pas encore connecte a un ownership interprocedural complet ni a une analyse statique de lifetime.

## 2026-06-30 22:38:50 WAT - Diagnostics runtime memoire Tensor

Contexte:
- Suite du point 2: ajouter des diagnostics memoire exploitables pour verifier allocations, releases et preparation de l'arena CPU.

Actions realisees:
- Ajout de compteurs runtime Tensor: allocations totales, frees totaux, allocations vivantes, bytes vivants, bytes alloues/liberes.
- Ajout de compteurs d'operations: retains, releases, copies et assignations.
- Enrichissement de `jkt_runtime_diagnostics` avec une ligne `tensor_memory`.
- Ajout des fonctions runtime `jkt_tensor_live_allocations`, `jkt_tensor_live_bytes`, `jkt_tensor_total_allocation_count` et `jkt_tensor_total_free_count`.
- Declaration de ces fonctions dans le backend LLVM.
- Mise a jour de la roadmap, de la documentation utilisateur, du manuel et de la specification corrigee.

Limites connues:
- Ces diagnostics sont runtime, pas encore une analyse statique de lifetime.
- Les compteurs sont globaux au processus et non encore separes par arena, module ou thread.

## 2026-06-30 22:43:02 WAT - Analyse statique de lifetime Tensor V0

Contexte:
- Demarrage de l'analyse statique de lifetime du point 2.

Actions realisees:
- Ajout d'un suivi de portee lifetime dans le lowering IR.
- Rejet statique des Tensor possedes declares dans une branche `if/else`.
- Rejet statique des Tensor possedes declares dans un corps de boucle `while` ou `for`.
- Conservation des assignations Tensor dans branches/boucles quand le Tensor destination est declare avant la portee.
- Ajout de tests IR pour les declarations Tensor dans `if` et `for`.
- Mise a jour de `implementation_roadmap.md`, `doc.md`, `manuel.md` et de la specification corrigee.

Limites connues:
- Cette analyse V0 evite les descripteurs Tensor non domines par l'entree de fonction, mais ne prouve pas encore tous les chemins de controle.
- L'ownership interprocedural, les moves/borrows et les diagnostics par alias restent a faire.

## 2026-06-30 22:49:59 WAT - Ownership interprocedural Tensor V0

Contexte:
- Suite du point 2 avant arena CPU: finaliser le contrat d'ownership entre fonctions pour l'ABI Tensor V0.

Actions realisees:
- Definition du contrat V0: parametres Tensor empruntes par l'appelee, retours Tensor possedes par l'appelant.
- Verification des arguments Tensor contre la signature appelee dans le lowering IR.
- Verification des expressions `return` Tensor contre le Tensor de retour de la fonction courante.
- Support de `return tensor(...)` dans les fonctions retournant un Tensor.
- Conservation de la copie profonde via `jkt_tensor_copy` pour les retours Tensor, afin de ne pas sortir d'alias vers des buffers locaux.
- Ajout de tests IR/LLVM pour le retour Tensor construit localement.
- Ajout de `examples/llvm_tensor_return_literal_v0.jk`.

Limites connues:
- Le contrat interprocedural V0 ne modelise pas encore les moves/borrows avances.
- Les parametres Tensor restent empruntes et non assignables dans ce jalon.

## 2026-06-30 22:54:11 WAT - Arena CPU Tensor V0

Contexte:
- Demarrage du point 3: arena CPU et reutilisation de buffers.

Actions realisees:
- Ajout d'une arena CPU globale V0 dans `jkatems_runtime`.
- `jkt_tensor_release` met en cache les buffers Tensor dont le compteur tombe a zero.
- `jkt_tensor_alloc` reutilise un buffer cache de meme taille avant de demander une allocation systeme.
- Ajout des fonctions runtime `jkt_arena_create`, `jkt_arena_reset` et `jkt_arena_destroy`.
- Ajout de diagnostics `tensor_arena`: blocs caches, bytes caches, allocations systeme, frees systeme et reutilisations.
- Declaration de l'API arena dans le LLVM genere.
- Mise a jour de la roadmap, documentation, manuel et specification corrigee.

Limites connues:
- L'arena V0 est un cache exact-size global, pas encore une arena par fonction ou contexte d'execution.
- Il n'y a pas encore de planification avancee des buffers temporaires par analyse IR.

## 2026-06-30 23:00:06 WAT - Arena CPU par fonction dans le backend LLVM

Contexte:
- Suite du point 3: connecter l'arena CPU au code LLVM genere, pas seulement au runtime.

Actions realisees:
- Ajout de `jkt_tensor_alloc_in_arena` dans le runtime.
- Chaque allocation Tensor garde une reference vers son arena proprietaire.
- Le backend LLVM cree une arena par fonction avec `jkt_arena_create`.
- Les buffers Tensor locaux sont alloues via `jkt_tensor_alloc_in_arena`.
- Le cleanup de fonction relache les Tensor puis detruit l'arena avec `jkt_arena_destroy`.
- Les retours Tensor continuent d'utiliser le pointeur de sortie cache fourni par l'appelant.

Limites connues:
- La reutilisation reste exact-size et depend des releases avant de nouvelles allocations dans la meme fonction.
- Il n'y a pas encore de planification globale des buffers temporaires par analyse IR.

## 2026-06-29 15:18:38 WAT - Finalisation du point 1 runtime IA separe

Contexte:
- Le proprietaire du projet a demande de terminer ce qui avait ete commence sur le runtime IA separe.

Actions realisees:
- Deplacement de `print(Tensor)` dans `jkatems_runtime` via `jkt_tensor_print`.
- Deplacement des kernels CPU Tensor dans `jkatems_runtime`:
  - `jkt_tensor_matmul` ;
  - `jkt_tensor_relu` ;
  - `jkt_tensor_softmax`.
- Ajout de l'API runtime:
  - `jkt_runtime_version` ;
  - `jkt_runtime_diagnostics`.
- Le backend LLVM declare ces fonctions `jkt_*` et ne genere plus les boucles CPU des kernels Tensor.
- Mise a jour de `implementation_roadmap.md`, `doc.md`, `manuel.md`, `conseil.md` et de la specification.

Commandes de verification executees:
- `cargo test` : 44 tests passes.
- `cargo fmt --check` : valide.
- `cargo clippy --all-targets -- -D warnings` : valide.
- `cargo run -- build examples/llvm_tensor_kernels_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_sparse_tensor_v0.jk` : executable genere.
- `cargo run -- build examples/llvm_model_forward_v0.jk` : executable genere.
- `target/jkatems/llvm_tensor_kernels_v0` : sorties `matmul`, `relu`, `softmax` correctes via runtime.
- `target/jkatems/llvm_sparse_tensor_v0` : sortie SparseTensor et matmul dense-backed corrects via runtime.
- `target/jkatems/llvm_model_forward_v0` : sortie `model.forward` correcte.

Niveau atteint:
- Le point 1 de la roadmap, runtime IA separe V0, est termine.
- Le prochain point a traiter est la gestion memoire serieuse: ownership Tensor, reference counting ou move semantics, diagnostics de lifetime et prevention des doubles liberations/fuites.
