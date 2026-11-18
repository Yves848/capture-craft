# Améliorations

## Comment il se tient

Une entrée par titre `### A-N — Titre`. Le numéro N n'est jamais réutilisé, même après
suppression. L'état d'une entrée est sa section : À faire, En cours, Fait. Sous le titre,
une ligne de métadonnées `**Clé :** valeur`, séparées par ` · ` — `Type`, `Priorité`,
`Échéance`, `Provenance`, `Dépend de` —, puis le texte libre.

## À faire

### A-1 — Brainstorming de cadrage

**Type :** Décision · **Priorité :** Critique · **Provenance :** issue #1

Trancher les questions posées en fin de [synthèse](docs/analyse/synthese.md#questions-pour-le-brainstorming)
et les deux qu'ajoute la [proposition](docs/proposition.md#suites) : sur quoi tourne Windows,
et sous quelle licence l'outil vit. Tout le reste en dépend.

### A-2 — Prototype jetable sur les deux machines

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-1

Éprouver ce qui fonde la recommandation d'architecture et n'a été que lu : sélection gelée sur
deux écrans de densités différentes, capture par ScreenCaptureKit et Windows Graphics Capture,
glisser-déposer depuis une vignette, saisie d'accents par touches mortes dans l'éditeur.

### A-3 — Décider l'architecture

**Type :** Décision · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-1, A-2

Écrire la décision de l'[ADR 0002](docs/adr/0002-architecture.md), et un ADR par choix
réellement disputable : boîte à outils graphique, format éditable, licence.

### A-4 — Écrire la spécification

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-1

`docs/specification.md` ne fait que renvoyer aux documents préparatoires. La réécrire à partir
de ce que le brainstorming aura tranché.

### A-5 — Faire juger le code par `scripts/verifier.sh`

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-3

Dès le premier code : compilation, tests, contrôle de types pour les cibles Windows et macOS,
contrôle des licences des dépendances — puis passer `MARQUEUR_CONTROLES_A_ECRIRE` à 0.

## En cours

## Fait
