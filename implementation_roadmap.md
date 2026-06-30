# Roadmap d'implementation Jkatems

Etat: 2026-06-29.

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

- [ ] Definir regles ownership/move/copy des Tensor.
- [ ] Ajouter reference counting ou ownership interprocedural.
- [ ] Ajouter diagnostics de lifetime.
- [ ] Ajouter tests de branches/retours avec Tensor.

## 3. Arena CPU et reutilisation de buffers

Objectif:
- reduire les allocations ;
- reutiliser les buffers temporaires.

Sous-etapes:

- [ ] Ajouter arena CPU dans `jkatems_runtime`.
- [ ] Ajouter API `jkt_arena_create/reset/destroy`.
- [ ] Connecter les temporaires Tensor a l'arena.
- [ ] Mesurer le nombre d'allocations.

## 4. Shapes dynamiques

Objectif:
- permettre des dimensions connues a l'execution.

Sous-etapes:

- [ ] Rendre `shape` et `strides` possiblement alloues runtime.
- [ ] Ajouter verification runtime des dimensions.
- [ ] Adapter `matmul`, `print`, `relu`, `softmax`.
- [ ] Definir syntaxe source pour dimensions dynamiques.

## 5. SparseTensor CSR/COO reel

Objectif:
- remplacer le dense-backed V0 par de vrais formats sparse.

Sous-etapes:

- [ ] Definir descripteurs COO et CSR.
- [ ] Ajouter constructeurs sparse reels.
- [ ] Ajouter conversion dense <-> sparse.
- [ ] Ajouter kernels sparse/dense.

## 6. Instances model et class

Objectif:
- passer des fonctions statiques `Tiny.forward` a de vraies instances.

Sous-etapes:

- [ ] Ajouter representation IR des instances.
- [ ] Ajouter champs persistants.
- [ ] Ajouter allocation/destruction d'instance.
- [ ] Adapter appels `objet.methode(...)`.

## 7. self, constructeurs, heritage, dispatch dynamique

Objectif:
- construire le modele objet executable.

Sous-etapes:

- [ ] Ajouter `self`.
- [ ] Ajouter constructeurs.
- [ ] Ajouter heritage runtime.
- [ ] Ajouter dispatch statique puis dynamique.

## 8. Poids de modele persistants

Objectif:
- charger et sauvegarder des modeles.

Sous-etapes:

- [ ] Definir format `.jkm`.
- [ ] Ajouter `load_model`.
- [ ] Ajouter `save_model`.
- [ ] Charger les poids une seule fois.

## 9. Optimisations IR avancees

Objectif:
- optimiser avant LLVM.

Sous-etapes:

- [ ] Constant folding.
- [ ] Dead code elimination.
- [ ] Inlining simple.
- [ ] Elimination de copies Tensor.
- [ ] Reutilisation de buffers.

## 10. Fusion de kernels

Objectif:
- reduire temporaires et appels.

Sous-etapes:

- [ ] Detecter `relu(matmul(...))`.
- [ ] Activer `@fuse`.
- [ ] Generer kernels fusionnes CPU.
- [ ] Mesurer les gains.

## 11. LSP

Objectif:
- proposer diagnostics et aide IDE.

Sous-etapes:

- [ ] Exposer API compiler par fichier.
- [ ] Ajouter diagnostics incrementaux.
- [ ] Ajouter symboles, hover, completion.
- [ ] Ajouter go-to definition.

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

- [ ] Ajouter resolution de versions.
- [ ] Ajouter `jkatems.lock`.
- [ ] Ajouter cache local.
- [ ] Ajouter registre local/distant.
- [ ] Ajouter commandes `package add/build/publish`.
