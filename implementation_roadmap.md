# Roadmap d'implementation Jkatems

Etat: 2026-07-03.

Ce fichier suit les grands chantiers restants dans l'ordre de realisation. Il sert a avancer point par point sans melanger les sujets.

## 1. Runtime IA separe

Objectif:
- creer une couche `jkatems_runtime` separee du generateur LLVM ;
- sortir progressivement `malloc`, `free`, `printf`, `scanf` et les erreurs runtime du code LLVM genere directement ;
- exposer des fonctions runtime stables prefixees `jkt_*`.

Sous-etapes:

- [x] Creer un runtime separe linke avec les executables Jkatems.
- [x] Ajouter `jkt_runtime_error`.
- [x] Ajouter `jkt_tensor_alloc` et `jkt_tensor_free`.
- [x] Ajouter les fonctions runtime d'affichage scalaire/String.
- [x] Ajouter les fonctions runtime de lecture utilisateur.
- [x] Deplacer `print(Tensor)` complet cote runtime.
- [x] Deplacer les kernels Tensor CPU cote runtime ou definir une ABI claire pour les appeler depuis le runtime.
- [x] Ajouter une API runtime de version et diagnostics.

Etat actuel:
- point 1 termine pour la V0 actuelle: runtime C separe pour allocation Tensor, liberation Tensor, affichage scalaire/String, lecture utilisateur, erreurs runtime, `print(Tensor)`, kernels CPU `matmul`, `relu`, `softmax`, version et diagnostics runtime.
- le backend LLVM garde l'orchestration des descripteurs et appelle les fonctions runtime `jkt_*`.

## 2. Gestion memoire serieuse

Objectif:
- definir ownership Tensor ;
- eviter doubles liberation et fuites ;
- preparer reutilisation de buffers.

Sous-etapes:

- [x] Definir ownership local V0: chaque Tensor local possede son buffer `data`.
- [x] Centraliser les copies Tensor via `jkt_tensor_copy`.
- [x] Centraliser la liberation Tensor via `jkt_tensor_release`, avec mise a `null` du champ `data`.
- [x] Ajouter un socle reference counting runtime pour les allocations Tensor.
- [x] Connecter le reference counting aux alias Tensor locaux via assignation `x = y`.
- [x] Definir l'ownership interprocedural V0: parametres Tensor empruntes, retours Tensor possedes par l'appelant.
- [x] Verifier les arguments Tensor contre la signature appelee pendant le lowering IR.
- [x] Verifier les retours Tensor contre la signature courante et permettre `return tensor(...)`.
- [x] Ajouter diagnostics runtime memoire Tensor: allocations vivantes, bytes vivants, totaux alloc/free.
- [x] Ajouter diagnostics statiques de lifetime V0: rejet des Tensor possedes dans branches/boucles non dominees.
- [ ] Ajouter analyse statique de lifetime avancee: chemins de controle complets, moves/borrows et alias interproceduraux avances.
- [ ] Ajouter tests de branches/retours avec Tensor.

## 3. Arena CPU et reutilisation de buffers

Objectif:
- reduire les allocations ;
- reutiliser les buffers temporaires.

Sous-etapes:

- [x] Ajouter arena CPU V0 dans `jkatems_runtime`.
- [x] Ajouter API `jkt_arena_create/reset/destroy`.
- [x] Connecter les allocations Tensor au cache arena CPU exact-size.
- [x] Mesurer allocations, frees, bytes vivants, blocs caches et reutilisations.
- [x] Ajouter arena V0 par fonction dans le LLVM genere.
- [x] Ajouter planification avancee de reutilisation de buffers temporaires V0: liberation anticipee des temporaires Tensor imbriques apres derniere utilisation locale.
- [ ] Ajouter planification globale multi-blocs pour reutiliser des buffers entre regions de controle plus complexes.

## 4. Shapes dynamiques

Objectif:
- permettre des dimensions connues a l'execution.

Sous-etapes:

- [x] Rendre `shape` et `strides` materialises localement dans le LLVM genere au lieu de constantes globales.
- [x] Ajouter verification runtime des dimensions dans les kernels.
- [x] Adapter `matmul`, `relu`, `softmax` aux validations runtime de shape.
- [x] Garder `print(Tensor)` base sur le descripteur runtime.
- [x] Definir syntaxe source V0 pour dimensions dynamiques locales: `shape=[batch, 784]`.
- [x] Autoriser des dimensions non litterales dans `shape=[...]` et propager `element_count` runtime.
- [x] Ajouter verification runtime du nombre d'elements pour `tensor(...)`.
- [x] Verifier statiquement que les dimensions nommees locales existent et sont entieres.
- [x] Verifier au runtime que les dimensions dynamiques sont strictement positives.
- [ ] Etendre la verification statique des dimensions nommees a toutes les positions de type.
- [x] Etendre les shapes dynamiques aux signatures de fonctions simples: compatibilite positionnelle des dimensions dynamiques.
- [ ] Etendre les shapes dynamiques aux modeles/classes avec instances et champs persistants.

## 5. SparseTensor CSR/COO reel

Objectif:
- remplacer le dense-backed V0 par de vrais formats sparse.

Sous-etapes:

- [x] Definir descripteurs COO et CSR V0: `indices`, `indptr`, `nnz` ajoutes a l'ABI Tensor.
- [x] Ajouter constructeurs sparse reels: `sparse_coo(...)` et `sparse_csr(...)`.
- [x] Garder `sparse_tensor(...)` comme fallback debug dense-backed.
- [x] Ajouter conversion dense <-> sparse: `to_sparse_coo`, `to_sparse_csr`, `to_dense`.
- [x] Ajouter kernel sparse/dense V0: `matmul(sparse, dense)` pour SparseTensor a gauche.
- [x] Ajouter kernel `relu(sparse)` V0 sur valeurs compactes.
- [x] Ajouter kernels sparse/dense plus larges: sparse a droite et sparse/sparse.
- [x] Ajouter kernel `softmax(sparse)` V0 sur valeurs compactes.

## 6. Instances model et class

Objectif:
- passer des fonctions statiques `Tiny.forward` a de vraies instances.

Sous-etapes:

- [x] Ajouter representation IR des instances.
- [x] Ajouter structs LLVM V0 pour les champs.
- [x] Ajouter constructeur implicite local `Type()`.
- [x] Adapter appels `objet.methode(...)`.
- [x] Ajouter allocation/destruction heap d'instance via runtime objet.
- [x] Ajouter refcount objet runtime V0.
- [x] Generer destructeurs LLVM par type pour liberer les champs Tensor/Object.
- [x] Ajouter des champs Tensor heap-safe: descripteur, shape, strides et data alloues runtime.
- [x] Ajouter ownership interprocedural V0 des instances: retour possede, retour de parametre emprunte avec retain, appelant proprietaire.
- [ ] Ajouter preuve statique avancee de l'ownership objet sur tous les chemins de controle.

## 7. self, constructeurs, heritage, dispatch dynamique

Objectif:
- construire le modele objet executable.

Sous-etapes:

- [x] Ajouter `self`.
- [x] Ajouter constructeurs implicites V0.
- [x] Ajouter constructeurs utilisateur V0 avec `fun init(...) -> Void`.
- [x] Ajouter assignation de champs `self.field = valeur`.
- [x] Ajouter heritage runtime V0 par layout de champs parent en prefixe du struct enfant.
- [x] Ajouter dispatch statique V0 vers `Type.methode(self, ...)`.
- [x] Ajouter dispatch dynamique V0 par suivi du type concret dans l'IR.
- [x] Ajouter vtables runtime V0 et dispatch par slot quand le type concret est inconnu statiquement.
- [x] Ajouter verification semantique des overrides: parametres et retour exacts.
- [x] Ajouter regles d'heritage V0: parent declare, pas de cycle, pas de masquage de champ herite.
- [x] Ajouter appel parent `super.methode(...)`.
- [ ] Ajouter slots mutables objet plus robustes pour reassociations complexes en branches/boucles.

## 8. Poids de modele persistants

Objectif:
- charger et sauvegarder des modeles.

Sous-etapes:

- [x] Definir format `.jkm` V0.
- [x] Ajouter `load_model`.
- [x] Ajouter `save_model`.
- [x] Serialiser Tensor dense et SparseTensor avec dtype, storage, shape, strides, pattern, indices, indptr et nnz.
- [x] Charger les poids une seule fois par fichier via cache runtime.
- [ ] Ajouter versionnement riche/checksum du format `.jkm`.
- [ ] Sauvegarder/restaurer les champs scalaires et objets imbriques.
- [ ] Stabiliser les shapes dynamiques dans les champs persistants.

Etat V0:
- le backend LLVM genere les appels `jkt_model_save_begin`, `jkt_model_save_tensor`, `jkt_model_save_end` et `jkt_model_load_tensor_cached` ;
- `load_model(path)` exige un contexte type: `layer: Linear = load_model("linear.jkm")` ;
- le runtime reparcourt un fichier `.jkm` une seule fois par processus puis copie les poids depuis son cache.

## 9. Optimisations IR avancees

Objectif:
- optimiser avant LLVM.

Sous-etapes:

- [x] Ajouter une couche de passes IR avant LLVM.
- [x] Constant folding V0: arithmetique scalaire, booleens et identites simples.
- [x] Dead code elimination V0: suppression du code apres `return`/`break`/`continue` et expressions scalaires pures inutiles.
- [x] Inlining simple: fonctions scalaires pures avec un seul `return`.
- [x] Copy elimination V0: assignations triviales `x = x`.
- [x] Reutilisation de buffers V0: fusion `relu(matmul(...))` evite le temporaire intermediaire.
- [x] Fusion IA `softmax(relu(matmul(...)))`.
- [x] Annotation `@fuse` propagee dans l'IR et utilisee par `--opt=safe` pour declencher explicitement les fusions Tensor.
- [x] Optimisations conditionnelles: ne pas transformer les fonctions sans motif Tensor/IA.
- [x] Niveaux `--opt=none|safe|ai|aggressive`.
- [x] Rejet automatique des optimisations IA sans fusion ou sans reduction de noeuds IR, allocations et temporaires.
- [x] Desactivation de l'optimisation sur `classic/*` dans `compare`.
- [x] Mesure avant/apres via `jkatems benchmark`.
- [x] Comparaison no-opt vs opt via `jkatems compare`.
- [x] Suites `compare classic|numeric|ai|ai-opt|ai-size|all` avec `size`, `no_opt_ms`, `opt_ms`, gains temps/memoire, allocations, bytes, copies, temporaires, noeuds IR et fusions.
- [x] Suite `ai-opt` pour observer charges IA repetees, fusion `matmul+relu`, softmax et poids charges une seule fois.
- [x] Suite `ai-size` pour verifier `matmul+relu` par taille: `small=64x64`, `medium=256x256`, `large=512x512`, `xlarge=1024x1024`; elle n'est pas incluse dans `all`.
- [x] Comparaison des suites contre references C/Rust via `jkatems compare <suite> c|rust [runs]`.
- [x] Mode fichier `compare <fichier.jk>` en no-opt vs opt.
- [ ] DCE globale par analyse d'usages futurs.
- [ ] Elimination generale de copies Tensor.
- [ ] Inlining de fonctions Tensor simples avec analyse d'ownership.
- [ ] Dominance LLVM correcte pour temporaires Tensor crees dans une boucle.
- [ ] Compteurs dynamiques runtime pour allocations effectives par execution.
- [ ] Benchmarks par taille `small=64x64`, `medium=256x256`, `large=512x512/1024x1024` via generateur dedie.

## 10. Fusion de kernels

Objectif:
- reduire temporaires et appels.

Sous-etapes:

- [x] Detecter `relu(matmul(...))`.
- [x] Ajouter `IrTensorOp::MatmulRelu`.
- [x] Generer le kernel fusionne CPU `jkt_tensor_matmul_relu`.
- [x] Mesurer via `jkatems benchmark`.
- [x] Activer annotation `@fuse` pour les fusions Tensor explicites en `--opt=safe`.
- [ ] Ajouter annotation `@no_fuse`.
- [ ] Fusionner d'autres motifs: `matmul+add`, `relu+softmax` quand mathematiquement acceptable.

## 11. LSP

Objectif:
- proposer diagnostics et aide IDE.

Sous-etapes:

- [x] Exposer API compiler par fichier via `src/analysis.rs`.
- [x] Analyser un fichier sans build LLVM/executable.
- [x] Retourner diagnostics lexer/parser/semantique avec positions ligne/colonne.
- [x] Ajouter symboles de fonctions, variables, constantes, params, modeles/classes.
- [x] Ajouter hover pour variables, fonctions et builtins.
- [x] Ajouter completion de mots-cles, builtins et symboles visibles.
- [x] Ajouter go-to definition pour symboles connus du fichier.
- [x] Ajouter serveur `tower-lsp` avec `initialize`, `didOpen`, `didChange`, diagnostics, hover, completion, definition et document symbols.
- [x] Ajouter commande `jkatems lsp`.
- [x] Ajouter extension VS Code V0 dans `editors/vscode-jkatems` pour `.jk` et `.jkatems`.
- [ ] Ameliorer l'incrementalite fine: analyse par regions au lieu de document complet.
- [ ] Ajouter workspace symbols multi-fichiers et resolution d'import/package.

## 12. Backend GPU

Objectif:
- executer Tensor sur GPU apres stabilisation CPU.

Sous-etapes:

- [ ] Ajouter abstraction `Device`.
- [ ] Ajouter transferts CPU/GPU.
- [ ] Choisir cible initiale CUDA, WebGPU ou MLIR.
- [ ] Ajouter kernels GPU minimaux.

## 13. Package manager avance

Objectif:
- depasser le manifeste local simple.

Sous-etapes:

- [x] Ajouter resolution de versions via registry local.
- [x] Ajouter `jkatems.lock`.
- [x] Ajouter cache local `.jkatems/cache`.
- [x] Ajouter registry local `.jkatems/registry`.
- [x] Ajouter commandes `package add/build/publish`.
- [ ] Ajouter registry distant.
- [ ] Ajouter resolution semver avancee avec intervalles de versions.
- [ ] Ajouter authentification/signature de packages.
