# Conseil technique

## 2026-06-28 01:19:43 WAT - Reunion de validation V0

Objectif:
- Transformer le squelette Rust initial en premier noyau de compilateur pour le langage Jkatems, en respectant les specifications du dossier `doc/` et `configuration.md`.

Positions du conseil:

- Senior developpeur:
  - Valide un noyau modulaire Rust au lieu d'un fichier unique.
  - Priorite donnee a `lexer -> parser -> AST -> analyse semantique`.
  - Refuse de commencer par GPU/LLVM tant que le langage source n'est pas valide de facon fiable.

- QA:
  - Demande des tests automatises des cas critiques: commentaires, annotations, fonctions, modeles, `matmul`, overflow `Int8`, `Tensor` sans `shape`.
  - Valide l'ajout de tests unitaires executables avec `cargo test`.

- Expert cybersecurite:
  - Valide l'absence de dependances externes dans ce premier noyau pour reduire la surface d'attaque.
  - Valide le refus des fichiers qui ne finissent pas par `.jk`.
  - Demande des diagnostics clairs au lieu de panics utilisateur.

- Expert IA:
  - Valide la priorite aux types `Tensor`, `SparseTensor`, `Dense`, `Int8`, `Float32`.
  - Valide la verification des dimensions de `matmul` comme premier controle IA utile.
  - Note que le graphe IA et les optimisations memoire devront arriver apres l'IR.

- Economiste:
  - Valide une approche MVP sobre qui evite de depenser du temps sur IDE, GPU ou paquetage avant preuve technique.
  - Demande que les futurs benchmarks prouvent temps, memoire et cout approximatif.

- Gestionnaire:
  - Valide une livraison incrementale documentee.
  - Demande que chaque prochaine etape garde une limite claire et mesurable.

- Developpeur:
  - Valide une CLI simple: `check`, `tokens`, `ast`.
  - Valide l'exemple `examples/matmul_v0.jk` comme cas manuel reproductible.

- Passionne de la tech:
  - Valide le nom Jkatems et l'extension `.jk`.
  - Souligne l'importance d'une syntaxe lisible et proche de la specification.

- Proprietaire de datacenters:
  - Valide le focus sobriete: validation des formes de tenseurs avant execution.
  - Demande de futurs profils memoire/temps avant toute promesse de gain energetique.

Decision validee:
- Construire maintenant le compilateur V0 en Rust avec lexer, parser, AST, analyse semantique et CLI.
- Reporter backend, runtime CPU, LLVM, GPU, LSP et gestionnaire de paquets apres stabilisation du noyau.

Risques identifies:
- La specification mentionne les classes classiques, mais sans grammaire officielle.
- La specification demande un gestionnaire de paquets en V0, mais sans format `.jkp` defini.
- La cible "binaire directement si possible ou sinon LLVM IR" doit etre tranchee apres une IR minimale.

Questions ouvertes a poser au proprietaire du projet:
- Quelle syntaxe officielle adopter pour les classes classiques ?
- Le gestionnaire de paquets V0 doit-il etre un manifeste local simple ou un registre complet ?
- Le prochain backend doit-il etre un interpreteur CPU de l'IR, un generateur C, ou LLVM IR ?

## 2026-06-28 21:33:40 WAT - Validation finalisation V0 read/input et erreurs runtime minimales

Objectif:
- Ajouter les entrees utilisateur et finaliser proprement le jalon V0 actuel.

Positions du conseil:

- Senior developpeur:
  - Valide `read("prompt")` comme builtin type par la variable de destination.
  - Valide `input("prompt")` comme alias temporaire.
  - Valide les erreurs runtime minimales pour lecture invalide et allocation Tensor impossible.

- QA:
  - Valide l'exemple executable `examples/llvm_read_v0.jk`.
  - Valide le passage de 44 tests unitaires.

- Expert cybersecurite:
  - Valide que les formats `scanf` et `printf` restent constants.
  - Demande de ne pas accepter de format utilisateur brut.

- Expert IA:
  - Valide que les entrees utilisateur sont utiles pour tester des pipelines IA locaux.
  - Rappelle que le runtime IA complet, poids persistants et sparse reel restent separes du jalon.

- Gestionnaire:
  - Valide la finalisation V0 documentee.
  - Refuse de marquer GPU, LSP, instances et package manager avance comme termines tant qu'ils ne sont pas implementes.

Decision validee:
- `read`/`input` font partie du runtime LLVM V0.
- Les erreurs runtime minimales lecture/allocation sont acceptees.
- Les grands chantiers restants restent documentes comme non finalises.

## 2026-06-28 23:01:26 WAT - Validation socle runtime separe

Objectif:
- Commencer le premier grand chantier: runtime IA separe.

Positions du conseil:

- Senior developpeur:
  - Valide la creation de `runtime/jkatems_runtime.c`.
  - Valide le prefixe public `jkt_*`.
  - Valide que la toolchain lie le runtime avec chaque executable.

- QA:
  - Valide que les tests restent a 44 passes.
  - Valide les builds et executions `llvm_read_v0`, `llvm_tensor_kernels_v0` et `llvm_model_forward_v0`.

- Expert cybersecurite:
  - Valide la centralisation des erreurs runtime dans `jkt_runtime_error`.
  - Valide la disparition de `printf`, `scanf`, `malloc`, `free` et `exit` du LLVM genere directement.

- Expert IA:
  - Valide cette tranche comme base pour deplacer ensuite les kernels Tensor dans le runtime.
  - Demande de ne pas passer a GPU avant stabilisation de l'ABI runtime CPU.

Decision validee:
- Le runtime separe est officiellement amorce.
- Les fonctions de lecture, affichage scalaire/String, allocation Tensor et liberation Tensor passent par `jkatems_runtime`.
- A cette etape, le point 1 n'etait pas encore complet tant que `print(Tensor)` complet et les kernels Tensor n'etaient pas deplaces ou relies par une ABI runtime claire.

## 2026-06-29 15:18:38 WAT - Validation finale du point 1 runtime IA separe

Objectif:
- Terminer le premier point de la roadmap: runtime IA separe V0.

Positions du conseil:

- Senior developpeur:
  - Valide `jkt_tensor_print`, `jkt_tensor_matmul`, `jkt_tensor_relu` et `jkt_tensor_softmax`.
  - Valide que le backend LLVM orchestre les descripteurs et appelle le runtime au lieu de generer les kernels inline.
  - Valide `jkt_runtime_version` et `jkt_runtime_diagnostics` comme premiere API runtime publique.

- QA:
  - Valide 44 tests unitaires passes.
  - Valide les executables `llvm_tensor_kernels_v0`, `llvm_sparse_tensor_v0` et `llvm_model_forward_v0`.

- Expert cybersecurite:
  - Valide la centralisation des erreurs runtime dans `jkt_runtime_error`.
  - Demande que les prochains ajouts gardent des formats d'I/O constants et pas de format utilisateur brut.

- Expert IA:
  - Valide que `matmul`, `relu`, `softmax` et `print(Tensor)` sont maintenant derriere l'ABI runtime.
  - Place ownership/refcount/arena comme prochaine priorite avant GPU.

Decision validee:
- Le point 1, runtime IA separe V0, est termine.
- Le prochain point est la gestion memoire serieuse.
