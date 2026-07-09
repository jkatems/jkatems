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

## 2026-06-30 22:19:52 WAT - Validation tranche gestion memoire Tensor V0

Objectif:
- Poser la premiere base concrete du point 2: ownership local Tensor, copie runtime et liberation runtime sur descripteur.

Positions du conseil:

- Senior developpeur:
  - Valide le passage des copies Tensor vers `jkt_tensor_copy`.
  - Valide que le backend LLVM ne duplique plus la logique de copie element par element.

- QA:
  - Demande de conserver des tests sur retours Tensor, print Tensor et lowering model/class pour verifier les appels `jkt_tensor_copy` et `jkt_tensor_release`.

- Expert cybersecurite:
  - Valide la verification runtime des pointeurs et de la compatibilite des descripteurs avant copie.
  - Demande que les prochains ajouts gardent des erreurs runtime explicites pour allocation, shape et ownership.

- Expert IA:
  - Valide cette tranche comme prerequis avant arena CPU, reutilisation de buffers et fusion de kernels.
  - Rappelle que le reference counting interprocedural reste necessaire avant des instances model/class persistantes.

Decision validee:
- Le point 2 est amorce avec ownership local V0.
- Les sous-points restants du chantier memoire sont reference counting/ownership interprocedural, diagnostics de lifetime, arena CPU et reutilisation de buffers.

## 2026-06-30 22:25:39 WAT - Validation reference counting runtime

Objectif:
- Ajouter un socle de reference counting Tensor sans changer le layout public du descripteur `%jkatems.tensor.desc`.

Positions du conseil:

- Senior developpeur:
  - Valide l'en-tete runtime cache devant `data`, car le LLVM et les kernels continuent a recevoir un pointeur brut vers les elements.
  - Valide `jkt_tensor_retain`, `jkt_tensor_release` et `jkt_tensor_ref_count` comme primitives suffisantes pour brancher plus tard les alias Tensor.

- QA:
  - Demande de verifier les exemples ABI Tensor et kernels Tensor, car ils exercent allocation, copie, release et linkage C.

- Expert cybersecurite:
  - Valide la verification du pointeur Tensor par magic runtime avant liberation.
  - Demande de garder des messages d'erreur runtime explicites pour pointeur invalide, double liberation et saturation du compteur.

- Expert IA:
  - Valide le refcount runtime comme prerequis pour modeles persistants, poids partages et futures optimisations d'elimination de copies.

Decision validee:
- Le refcount runtime Tensor est ajoute.
- L'ownership interprocedural complet reste a implementer dans l'IR et le lowering.

## 2026-06-30 22:33:22 WAT - Validation alias Tensor locaux

Objectif:
- Brancher le reference counting runtime sur les assignations Tensor locales.

Positions du conseil:

- Senior developpeur:
  - Valide `jkt_tensor_assign` comme primitive d'alias local refcompte.
  - Valide le choix de garder les retours Tensor en copie profonde tant que l'ownership interprocedural n'est pas termine.

- QA:
  - Valide l'ajout de tests IR/LLVM pour `b = a`.
  - Demande un exemple executable dedie pour verifier le linkage runtime.

- Expert cybersecurite:
  - Valide le rejet des assignations sur parametres Tensor empruntes pour eviter une liberation non possedee.
  - Demande de conserver les validations runtime de compatibilite avant chaque partage de buffer.

- Expert IA:
  - Valide les alias locaux comme base pour poids partages, modeles persistants et elimination future de copies.

Decision validee:
- Les assignations Tensor locales compatibles utilisent maintenant le reference counting.
- Les parametres Tensor restent empruntes et non assignables dans ce jalon.

## 2026-06-30 22:38:50 WAT - Validation diagnostics memoire runtime

Objectif:
- Ajouter une visibilite runtime sur les allocations Tensor pour detecter fuites et preparer arena/reutilisation de buffers.

Positions du conseil:

- Senior developpeur:
  - Valide les compteurs globaux comme premier niveau de diagnostics memoire.
  - Demande de ne pas les confondre avec une analyse statique de lifetime.

- QA:
  - Valide l'exposition de `live_allocations`, `live_bytes`, `total_allocations` et `total_frees` pour futurs tests d'integration.

- Expert cybersecurite:
  - Valide que les diagnostics n'exposent pas de pointeurs memoire bruts.
  - Demande que les erreurs d'allocation et de pointeur invalide restent centralisees dans `jkt_runtime_error`.

- Expert IA:
  - Valide ces compteurs comme prerequis pour mesurer l'impact de l'arena CPU et de l'elimination de copies.

Decision validee:
- Les diagnostics runtime memoire Tensor sont ajoutes.
- L'analyse statique de lifetime et les diagnostics par portee restent a faire.

## 2026-06-30 22:43:02 WAT - Validation analyse statique de lifetime V0

Objectif:
- Ajouter un premier garde-fou statique pour empecher les Tensor possedes dont le descripteur ne domine pas le cleanup LLVM.

Positions du conseil:

- Senior developpeur:
  - Valide le rejet des declarations Tensor dans branches et corps de boucle pour la V0.
  - Valide la strategie alternative: declarer le Tensor avant la portee puis utiliser une assignation Tensor refcomptee dans la portee.

- QA:
  - Valide les tests dedies pour `if` et `for`.
  - Demande de garder les exemples Tensor existants executables.

- Expert cybersecurite:
  - Valide l'erreur statique avant generation LLVM plutot qu'un comportement runtime indefini.

- Expert IA:
  - Valide cette restriction temporaire comme acceptable avant l'arena CPU et les optimisations de copies.

Decision validee:
- L'analyse statique de lifetime Tensor V0 est ajoutee.
- Les moves/borrows, l'analyse interprocedurale et les chemins de controle complets restent a concevoir.

## 2026-06-30 22:49:59 WAT - Validation ownership interprocedural V0

Objectif:
- Definir et verifier le contrat d'ownership Tensor entre fonctions avant de passer a l'arena CPU.

Positions du conseil:

- Senior developpeur:
  - Valide le contrat V0: parametres Tensor empruntes, retours Tensor possedes par l'appelant.
  - Valide la copie profonde des retours Tensor comme choix conservateur tant que les moves ne sont pas modelises.

- QA:
  - Valide les tests pour `return tensor(...)` et la verification LLVM du pointeur de sortie cache.
  - Demande de garder un exemple executable dedie.

- Expert cybersecurite:
  - Valide la verification statique des arguments Tensor contre les signatures appelees.
  - Valide l'absence d'alias sortant vers un buffer local relache.

- Expert IA:
  - Valide ce contrat comme base suffisante pour demarrer arena CPU et reutilisation de buffers.

Decision validee:
- L'ownership interprocedural Tensor V0 est ajoute.
- Les moves/borrows avances restent hors perimetre de ce jalon.

## 2026-06-30 22:54:11 WAT - Validation arena CPU Tensor V0

Objectif:
- Ajouter une premiere reutilisation de buffers Tensor avant les optimisations IR avancees.

Positions du conseil:

- Senior developpeur:
  - Valide le cache exact-size global comme arena CPU V0 pragmatique.
  - Demande de separer cette base runtime d'une future planification de buffers par fonction.

- QA:
  - Valide les diagnostics `tensor_arena` pour mesurer les reutilisations.
  - Demande de reexecuter les exemples Tensor ABI, assignation, retour Tensor et kernels.

- Expert cybersecurite:
  - Valide que l'arena ne change pas l'ABI publique du descripteur Tensor.
  - Demande de conserver la validation des pointeurs par magic runtime.

- Expert IA:
  - Valide cette arena V0 comme base pour fusion de kernels et elimination future de copies.

Decision validee:
- L'arena CPU Tensor V0 est ajoutee.
- Les prochaines etapes sont arena par contexte, planification de buffers temporaires et optimisations IR.

## 2026-06-30 23:00:06 WAT - Validation arena CPU par fonction

Objectif:
- Connecter l'arena CPU au backend LLVM genere.

Positions du conseil:

- Senior developpeur:
  - Valide l'arena par fonction comme prochaine couche apres le cache global exact-size.
  - Valide la destruction apres cleanup local des Tensor.

- QA:
  - Valide les tests LLVM qui verifient les declarations arena et `jkt_tensor_alloc_in_arena`.
  - Demande de revalider les exemples Tensor ABI, assignation, retour Tensor et kernels.

- Expert cybersecurite:
  - Valide que les buffers savent quelle arena les possede, ce qui evite de les remettre dans un mauvais cache.

- Expert IA:
  - Valide ce branchement comme base avant la planification de buffers et la fusion de kernels.

Decision validee:
- Les Tensor locaux sont maintenant alloues dans une arena de fonction.
- La planification avancee de reutilisation de buffers reste a faire.

## 2026-07-01 00:00:00 WAT - Validation planification locale des temporaires Tensor V0

Objectif:
- Relacher plus tot les buffers Tensor intermediaires pour permettre leur reutilisation par l'arena de fonction.

Positions du conseil:

- Senior developpeur:
  - Valide l'approche locale: identifier les expressions Tensor temporaires et les relacher apres leur dernier consommateur immediat.
  - Demande de garder la planification globale multi-blocs pour un jalon d'optimisation separe.

- QA:
  - Valide le test LLVM sur `relu(matmul(a, b))`, qui verifie l'ordre `matmul`, `relu`, puis release du temporaire.
  - Demande de conserver un exemple executable avec diagnostics runtime.

- Expert cybersecurite:
  - Valide que les variables Tensor locales et les parametres empruntes ne sont pas liberes par erreur.
  - Valide que la liberation passe toujours par `jkt_tensor_release`, donc par le refcount et l'arena.

- Expert IA:
  - Valide ce jalon comme base utile avant l'elimination de copies et la fusion de kernels.

Decision validee:
- La planification locale des buffers temporaires Tensor V0 est ajoutee.
- Les prochaines optimisations memoire seront la planification globale multi-blocs, l'elimination de copies et la fusion de kernels.

## 2026-07-01 00:00:00 WAT - Validation shapes dynamiques V0 runtime

Objectif:
- Preparer le backend aux dimensions calculees a l'execution en sortant `shape` et `strides` des constantes globales LLVM.

Positions du conseil:

- Senior developpeur:
  - Valide la migration vers des tableaux locaux LLVM pour `shape` et `strides`.
  - Demande de garder la syntaxe source dynamique comme jalon separe pour eviter de melanger parser, type system et runtime dans un seul changement fragile.

- QA:
  - Valide le test LLVM qui verifie l'absence des anciennes constantes `.tensor.shape.` et `.tensor.strides.`.
  - Demande de reexecuter les exemples Tensor kernels.

- Expert cybersecurite:
  - Valide les nouvelles verifications runtime dans `matmul`, `relu` et `softmax`.
  - Demande de continuer a refuser les pointeurs/descripteurs Tensor incomplets.

- Expert IA:
  - Valide cette etape comme base necessaire avant shapes variables, sparse reel et kernels fusionnes.

Decision validee:
- Les shapes dynamiques V0 runtime sont ajoutees.
- Il reste a definir et implementer la syntaxe source des dimensions non litterales.

## 2026-07-01 00:00:00 WAT - Validation dimensions nommees locales dans `shape`

Objectif:
- Ajouter une syntaxe source executable pour les dimensions dynamiques locales.

Positions du conseil:

- Senior developpeur:
  - Valide `shape=[batch, 2]` comme syntaxe V0 pragmatique.
  - Demande de limiter d'abord le support robuste aux Tensor locaux avant les signatures publiques.

- QA:
  - Valide l'exemple executable `examples/llvm_dynamic_shape_v0.jk`.
  - Demande de conserver le test LLVM qui verifie le chargement de `batch` et le calcul runtime de la taille.

- Expert cybersecurite:
  - Valide le controle runtime `jkt_tensor_require_element_count` avant ecriture du literal Tensor.
  - Demande de renforcer ensuite la validation statique des dimensions nommees.

- Expert IA:
  - Valide cette base pour batch dynamique local et futurs pipelines inference.

Decision validee:
- Les dimensions nommees locales dans `shape=[...]` sont supportees pour les Tensor locaux.
- Les prochaines couches sont les signatures dynamiques, les contraintes de dimensions et les shapes runtime plus generales.

## 2026-07-01 00:00:00 WAT - Validation durcissement des dimensions dynamiques locales

Objectif:
- Eviter les dimensions dynamiques silencieusement invalides avant allocation Tensor.

Positions du conseil:

- Senior developpeur:
  - Valide la verification statique existence/type entier dans le scope local.
  - Valide la verification runtime de positivite, car la valeur peut changer a l'execution.

- QA:
  - Valide les tests pour dimension non declaree et non entiere.
  - Demande de conserver l'exemple executable `llvm_dynamic_shape_v0`.

- Expert cybersecurite:
  - Valide le remplacement du fallback silencieux par `jkt_tensor_require_positive_dimension`.
  - Valide le rejet runtime des dimensions nulles ou negatives.

- Expert IA:
  - Valide cette base pour batches dynamiques locaux.

Decision validee:
- Les shapes dynamiques locales sont maintenant controlees statiquement et au runtime.
- La prochaine extension logique est le passage de shapes dynamiques entre fonctions.

## 2026-07-01 00:00:00 WAT - Validation signatures avec shapes dynamiques

Objectif:
- Permettre le passage de Tensor a shape dynamique entre fonctions simples.

Positions du conseil:

- Senior developpeur:
  - Valide la compatibilite positionnelle des dimensions dynamiques comme compromis V0.
  - Demande de ne pas surcharger cette etape avec un systeme complet de contraintes symboliques.

- QA:
  - Valide l'exemple executable `llvm_dynamic_shape_signature_v0`.
  - Valide les tests semantique, IR et LLVM dedies.

- Expert cybersecurite:
  - Valide que les dimensions restent verifiees positives au runtime dans l'appelant.

- Expert IA:
  - Valide le passage de batch dynamique entre fonctions comme base utile pour inference.

Decision validee:
- Les fonctions simples supportent maintenant les Tensor a shapes dynamiques.
- Les contraintes symboliques avancees et les modeles/classes restent hors de ce jalon.

## 2026-07-02 00:00:00 WAT - Validation SparseTensor COO/CSR compact V0

Objectif:
- Remplacer le stockage sparse dense-backed par un format compact V0 executable.

Positions du conseil:

- Senior developpeur:
  - Valide l'extension ABI en ajoutant les champs sparse a la fin du descripteur.
  - Valide la strategie de compactage runtime apres remplissage dense temporaire comme migration progressive.

- QA:
  - Valide les exemples COO et CSR executables.
  - Demande de garder les conversions dense/sparse explicites pour un jalon separe.

- Expert cybersecurite:
  - Valide la copie profonde des metadonnees sparse pour eviter le partage non refcompte des indices.

- Expert IA:
  - Valide `matmul(sparse, dense)` comme premier kernel utile.

Decision validee:
- SparseTensor COO/CSR compact V0 est ajoute.

## 2026-07-03 00:00:00 WAT - SparseTensor reel CSR/COO et fallback debug

Decision:
- Utiliser `sparse_coo(...)` et `sparse_csr(...)` pour les vrais constructeurs compacts.
- Garder `sparse_tensor(...)` comme fallback debug dense-backed.

Etat:
- Conversions disponibles: `to_sparse_coo`, `to_sparse_csr`, `to_dense`.
- Kernels specialises disponibles: `matmul(sparse, dense)` et `relu(sparse)`.
- Restent a faire: `matmul(dense, sparse)`, `matmul(sparse, sparse)` et `softmax(sparse)`.
- Les prochains travaux sparse sont conversions dense/sparse, sparse a droite et sparse/sparse.
