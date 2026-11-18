# Améliorations

## Comment il se tient

Une entrée par titre `### A-N — Titre`. Le numéro N n'est jamais réutilisé, même après
suppression. L'état d'une entrée est sa section : À faire, En cours, Fait. Sous le titre,
une ligne de métadonnées `**Clé :** valeur`, séparées par ` · ` — `Type`, `Priorité`,
`Échéance`, `Provenance`, `Dépend de` —, puis le texte libre.

## À faire

### A-3 — Décider l'architecture

**Type :** Décision · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-2

Écrire la décision de l'[ADR 0002](docs/adr/0002-architecture.md), et un ADR par choix
réellement disputable : boîte à outils graphique, format éditable. La licence est tranchée —
ADR 0003.

### A-7 — Décider la signature des exécutables

**Type :** Décision · **Priorité :** Basse · **Provenance :** A-6 · **Dépend de :** A-3

À trancher avant le premier exécutable distribué, pas avant : sans signature, macOS bloque le
lancement et Windows avertit. Détachée d'A-6 — elle conditionne la distribution de binaires,
pas la visibilité du dépôt, et il n'existe encore aucun binaire.

## En cours

### A-2 — Prototype jetable sur les deux machines

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1, issue #2

Écrit dans [`prototype/`](prototype/README.md) et contrôlé sous Linux. **En attente des essais
sur le Mac et sur le PC** : son mode d'emploi dit quoi lancer, quoi regarder et quoi rendre
dans l'issue #2. Tant que ces essais n'ont pas eu lieu, il n'a rien éprouvé de ce pour quoi il
existe — capture, fenêtres de sélection, glisser-déposer n'ont jamais été exécutés.

Relu le 2026-11-18 contre les sources des bibliothèques appelées, avant les essais : trois
défauts corrigés, qui auraient faussé le verdict — détail dans son mode d'emploi. L'issue #2
porte le prototype, et se ferme avec lui ; **cette entrée reste en cours jusqu'aux deux
rapports**, qui se déposent en commentaire de l'issue.

## Fait

### A-1 — Brainstorming de cadrage

**Type :** Décision · **Priorité :** Critique · **Provenance :** issue #1

Fait le 2026-11-18. Réponses dans la [synthèse](docs/analyse/synthese.md#réponses-du-brainstorming),
conséquences dans la [spécification](docs/specification.md) et l'[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).

### A-4 — Écrire la spécification

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-1

Fait le 2026-11-18 pour le produit. Son § 7 liste ce qui reste ouvert ; l'architecture y
entrera avec A-3.

### A-5 — Faire juger le code par `scripts/verifier.sh`

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1

Fait le 2026-11-18, avec le premier code — celui du prototype : tests, contrôle de types pour
Windows et macOS, licences de l'arbre de dépendances. Chaque garde a été vue échouer. Ces
contrôles portent sur `prototype/` : ils seront à reporter sur le code de l'outil quand il
existera.

### A-6 — Préparer la publication du dépôt

**Type :** Tâche · **Priorité :** Basse · **Provenance :** brainstorming du 2026-11-18, issue #3

Fait le 2026-11-18 : le dépôt est public, sous le nom `yves/capture-craft`. Relus avant la
bascule : les diffs de tout l'historique, les issues, les demandes de fusion et leurs
commentaires — aucun secret ; le projet n'avait ni variable d'intégration continue, ni clé de
déploiement, ni crochet. `.claude/forge.md` nomme la forge, qui est désormais l'adresse
publique du dépôt. `docs/historique/` — le journal brut des demandes — n'a jamais été suivi,
mais il existe sur la machine : `.gitignore` l'écarte désormais, pour qu'un `git add -A` ne
le publie pas. Le README dit sous quelle licence une contribution est reçue. Cette relecture a été faite par motifs et à l'œil, sans outil
spécialisé : aucun n'est installé sur la machine. La signature des exécutables devient A-7.
