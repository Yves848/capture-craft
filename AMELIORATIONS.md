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
réellement disputable. Sont tranchés : la licence (ADR 0003), le découpage et le rendu
(ADR 0004), le format du document (ADR 0005). Restent : la boîte à outils graphique, le
chemin de capture sous macOS, le moteur de reconnaissance de texte.

### A-7 — Décider la signature des exécutables

**Type :** Décision · **Priorité :** Basse · **Provenance :** A-6 · **Dépend de :** A-3

À trancher avant le premier exécutable distribué, pas avant : sans signature, macOS bloque le
lancement et Windows avertit. Détachée d'A-6 — elle conditionne la distribution de binaires,
pas la visibilité du dépôt, et il n'existe encore aucun binaire.

### A-9 — Rendu partiel pour l'éditeur

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** ADR 0004 · **Dépend de :** A-3

Le cœur ne sait rendre qu'une image entière : 165 ms de dessin pour 5120 × 2880 pixels,
mesuré sur le P720. Un éditeur fluide lui demandera une zone, à l'échelle affichée. À écrire
avec l'éditeur, pas avant : c'est lui qui dira quelle zone et quelle échelle.

### A-10 — Confirmer le format éditable

**Type :** Décision · **Priorité :** Moyenne · **Provenance :** brainstorming du 2026-11-18,
ADR 0005

La question 8 du brainstorming — une capture annotée se rouvre-t-elle ? — n'a pas été posée
en séance. L'ADR 0005 la tient pour acquise. Si la réponse est non, le document n'a plus
d'objet.

### A-12 — Construire la version testable macOS de l'application

**Type :** Décision · **Priorité :** Moyenne · **Provenance :** demande d'Yves du
2026-11-18 · **Dépend de :** A-3

La version testable de chaque demande de fusion se construit sur le P720, par croisement :
zig lie l'exécutable macOS sans le SDK d'Apple, en ne fournissant que `libSystem`. Cela
suffit à `ccraft`, et ne suffira plus à l'application : ses fenêtres, sa capture et son
presse-papiers lieront des frameworks d'Apple, que zig ne fournit pas. Le SDK d'Apple, lui,
ne s'emploie d'après sa licence que sur un ordinateur Apple. À décider quand le premier
framework entrera : un runner GitLab sur le Mac, ou une construction à la main sur le Mac.
Ce jour-là, le job `version-testable` échouera à l'édition de liens — bruyamment.

## En cours

### A-2 — Prototype jetable sur les deux machines

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1, issue #2

Écrit dans [`prototype/`](prototype/README.md) et contrôlé sous Linux. **En attente des essais
sur le Mac et sur le PC** : son mode d'emploi dit quoi lancer, quoi regarder et quoi rendre
dans l'issue #2. Tant que ces essais n'ont pas eu lieu, il n'a rien éprouvé de ce pour quoi il
existe — capture, fenêtres de sélection, glisser-déposer n'ont jamais été exécutés.

Relu le 2026-11-18 contre les sources des bibliothèques appelées, avant les essais : trois
défauts corrigés, qui auraient faussé le verdict — détail dans son mode d'emploi. **L'issue #2
reste ouverte jusqu'aux essais**, et cette entrée en cours avec elle : les deux rapports s'y
déposent en commentaire.

### A-11 — Finir les annotations du cœur

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #5

Six annotations manquaient au cœur : texte, bulle, étape numérotée, projecteur, rognage,
découpe de bande. Aucune n'attend l'ADR 0002. **Le texte est fait** : une police embarquée,
Inter, façonnée par `harfrust` — [ADR 0006](docs/adr/0006-le-texte-des-annotations.md) — ;
les nouveaux types entrent dans la version 1 du format, ouverte jusqu'au premier exécutable
distribué — [ADR 0007](docs/adr/0007-la-version-1-du-format-reste-ouverte.md). Restent la
bulle et l'étape numérotée, qui s'appuieront sur le texte ; puis le projecteur, le rognage et
la découpe de bande, dont la place par rapport aux masques est à trancher avant le code —
proposé dans l'issue : en dernier, sur l'image déjà annotée et masquée.

## Fait

### A-8 — Écrire le cœur de l'outil

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #4

Fait le 2026-11-18. Espace de travail Cargo à la racine : `coeur/` (`ccraft-coeur`) et
`cli/` (`ccraft`). Le cœur lit et écrit le document de l'ADR 0005, dessine les sept
annotations qui ne demandent ni police ni reconnaissance de texte — ligne, flèche,
rectangle, ellipse, crayon, surligneur, masque — et aplatit le tout. Les masques ne lisent
pas l'image qu'ils couvrent. `ccraft nouveau` et `ccraft rendre`. Les contrôles d'A-5 sont
reportés sur ce code, et `scripts/verifier.sh` refuse toute dépendance système dans le cœur.
Chaque garde a été vue échouer. Ne sont pas faits : texte, bulle, étape numérotée,
projecteur, rognage, découpe de bande — le texte attend une police embarquée.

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
