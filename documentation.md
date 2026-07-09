# Documentation du projet Jkatems

Derniere mise a jour: 2026-07-09.

Jkatems est un langage de programmation compile, ecrit en Rust, avec une cible LLVM IR et un runtime C separe. Le projet part d'une idee simple: rendre les calculs IA plus directs dans le langage, sans perdre la possibilite d'ecrire du code classique, de produire un executable natif et de mesurer les couts reels.

Cette page donne une vue claire de ce qui existe aujourd'hui, de la maniere dont le compilateur est organise, et de ce qu'il reste a construire.

## Etat actuel

Le compilateur sait aujourd'hui:

- lire des fichiers `.jk` ;
- produire tokens, AST, diagnostics et analyse semantique ;
- baisser le programme vers une IR interne ;
- appliquer des optimisations IR conditionnelles ;
- generer du LLVM IR ;
- produire un executable via LLVM, Clang et LLD ;
- appeler un runtime C pour les Tensors, objets, lectures, impressions et poids persistants.

Le langage couvre deja un sous-ensemble utilisable:

- variables locales typees ;
- fonctions top-level ;
- `if/else`, `while`, `for`, `break`, `continue` ;
- `read` et `print` ;
- Tensors denses ;
- SparseTensors COO/CSR ;
- `matmul`, `relu`, `softmax` ;
- passage de Tensor entre fonctions ;
- `model` et `class` ;
- `self`, constructeurs, heritage, override, appel parent et dispatch dynamique ;
- poids persistants `.jkm` ;
- package manager local ;
- serveur LSP V0 et extension VS Code.

## Architecture

Le projet est organise autour de quelques modules principaux:

- `src/lexer.rs`: transforme le texte source en tokens ;
- `src/parser.rs`: construit l'AST ;
- `src/semantic.rs`: valide les types, les shapes, les symboles et les regles objet ;
- `src/ir.rs`: definit l'IR Jkatems et le lowering depuis l'AST ;
- `src/optimizer.rs`: applique les optimisations IR ;
- `src/llvm.rs`: genere le LLVM IR ;
- `src/toolchain.rs`: appelle LLVM/Clang/LLD pour produire les executables ;
- `src/analysis.rs`: expose l'analyse reutilisable par le LSP ;
- `src/lsp.rs`: implemente le serveur LSP ;
- `src/manifest.rs` et `src/package.rs`: gerent le package manager ;
- `runtime/jkatems_runtime.c`: fournit les primitives runtime.

Le pipeline normal est:

```text
.jk -> lexer -> parser -> semantic -> IR -> optimizer -> LLVM IR -> executable
```

## Commandes CLI

Commandes principales:

```bash
jkatems --help
jkatems tokens fichier.jk
jkatems ast fichier.jk
jkatems check fichier.jk
jkatems llvm-ir fichier.jk
jkatems build fichier.jk
jkatems benchmark fichier.jk 10
jkatems compare --help
jkatems lsp
```

Commandes package:

```bash
jkatems package check jkatems.toml
jkatems package add nom 1.2.3 jkatems.toml
jkatems package add nom ../chemin/local jkatems.toml
jkatems package build jkatems.toml
jkatems package publish jkatems.toml
```

## Runtime IA

Le runtime est separe du compilateur. Il gere:

- allocation Tensor ;
- reference counting Tensor ;
- copies et assignations Tensor ;
- arena CPU et reutilisation de buffers ;
- shapes et strides dynamiques ;
- kernels denses `matmul`, `relu`, `softmax` ;
- SparseTensor COO/CSR ;
- conversions dense/sparse ;
- objets heap avec retain/release ;
- destructeurs de classes/modeles ;
- sauvegarde et chargement `.jkm` ;
- erreurs runtime pour allocation, lecture et dimensions incompatibles.

Le compilateur garde le code `.jk` lisible; les appels `jkt_*` sont generes automatiquement dans le LLVM IR.

## Optimisations

Les optimisations IR existent avec plusieurs niveaux:

```text
none       aucune optimisation
safe       optimisations prudentes
ai         optimisations orientees IA
aggressive transformations moins conservatrices
```

Les passes actuelles couvrent:

- constant folding ;
- dead code elimination simple ;
- copy elimination ;
- reuse de buffers ;
- inlining simple ;
- fusion `relu(matmul(...))` ;
- prise en compte de `@fuse`.

Les optimisations IA sont conditionnelles. Une transformation peut etre refusee si elle augmente les noeuds IR, les allocations ou les temporaires Tensor. L'objectif n'est pas de transformer pour transformer, mais de reduire le cout mesurable des calculs IA.

## Benchmark et compare

`compare` mesure les performances et la memoire. Il peut comparer:

- Jkatems sans optimisation contre Jkatems optimise ;
- Jkatems contre C ;
- Jkatems contre Rust ;
- un fichier `.jk` donne par l'utilisateur ;
- des suites predefinies.

Suites disponibles:

- `classic`: tri, recherche, boucles, recursion, allocations ;
- `numeric`: vector sum, dot product, matmul, relu, softmax ;
- `ai`: regression lineaire, perceptron, MLP simple, inference avec poids sauvegardes ;
- `ai-opt`: charges IA pensees pour observer les gains d'optimisation ;
- `ai-size`: tailles `small`, `medium`, `large`, `xlarge`.

Les colonnes avancees incluent notamment le temps, le RSS, les allocations, les bytes estimes, les copies Tensor, les temporaires Tensor, les noeuds IR et le nombre de fusions.

## Package manager

Le package manager est local pour l'instant. Il supporte:

- `jkatems.toml` ;
- dependances par chemin ;
- dependances versionnees ;
- resolution locale ;
- `jkatems.lock` ;
- cache `.jkatems/cache` ;
- registry locale `.jkatems/registry` ;
- commandes `package add`, `package build`, `package publish`.

La registry distante viendra plus tard. Le choix actuel garde le systeme testable sans reseau.

## LSP

Le serveur LSP expose les bases necessaires a un editeur:

- diagnostics syntaxiques et semantiques ;
- symboles de document ;
- go-to-definition local ;
- hover de types, signatures et shapes ;
- completion de mots-cles, builtins et symboles visibles.

Une extension VS Code V0 est fournie dans `editors/vscode-jkatems`.

## Validation actuelle

Le projet passe les controles suivants:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

Les tests couvrent le lexer, le parser, l'analyse semantique, l'IR, le backend LLVM, les optimisations, l'analyse LSP, le manifeste et le package manager.

## Historique condense

Le projet a avance par jalons:

- initialisation du compilateur, lexer, parser, AST et diagnostics ;
- manifeste local et cible LLVM IR ;
- generation LLVM et production d'executables ;
- controle de flux et `print` ;
- `read`, chaines, booleens et flottants ;
- Tensors CPU et ABI Tensor ;
- reference counting, arena CPU et diagnostics memoire ;
- shapes dynamiques ;
- SparseTensor COO/CSR ;
- classes, modeles, instances heap et dispatch dynamique ;
- poids persistants `.jkm` ;
- optimisations IR et fusion de kernels IA ;
- benchmark/compare avec C/Rust et mesures fines ;
- LSP V0 ;
- package manager local avance.

## Fonctions a venir

Les prochains travaux importants sont:

- registry distante pour publier et recuperer des packages hors machine locale ;
- contraintes semver completes, checksums, signatures et authentification ;
- workspaces multi-packages ;
- backend GPU ;
- fusion de kernels plus large, notamment MLP complet et matmul + relu + softmax ;
- optimisations interprocedurales plus profondes ;
- elimination de copies entre fonctions et objets ;
- gestion d'erreurs runtime recuperable, pas seulement abort propre ;
- format `.jkm` plus complet pour graphes objets imbriques ;
- standard library stable ;
- documentation de reference exhaustive ;
- distribution officielle de l'extension VS Code.

## Positionnement

Jkatems n'est pas encore un langage generaliste mature. C'est deja un prototype compile solide avec un vrai pipeline, un runtime IA CPU, des objets heap, des benchmarks et un debut d'ecosysteme. La base est maintenant assez complete pour publier le projet comme version de recherche/developpement et recueillir des retours techniques serieux.
