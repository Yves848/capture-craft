# ADR 0017 — Le format passe en version 2, et un document s'écrit dans la plus ancienne version qui le contient

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : le numéro de version du format du document — ce que l'outil écrit, ce qu'il
  lit, et quand une version se fige. Précise l'[ADR 0005](0005-le-document-d-une-capture-annotee.md)
  et prolonge l'[ADR 0007](0007-la-version-1-du-format-reste-ouverte.md), dont les décisions
  ne changent pas.

## Contexte

La version 0.1.0 de l'outil est publiée depuis le 2026-11-19 — tag `v0.1.0`, release
« Capture-Craft 0.1.0 » sur la forge. Elle a figé la version 1 du format
([ADR 0007](0007-la-version-1-du-format-reste-ouverte.md),
[ADR 0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)) : tout
nouveau type d'annotation fait désormais passer le format à la version suivante.

L'issue #17 ajoute le premier, `etape`, l'étape numérotée. Le code ne connaît qu'une version :
`VERSION`, « la version du format que ce code écrit, et la seule qu'il lit »
(`coeur/src/document.rs:21`), refuse toute autre version à la lecture
(`coeur/src/document.rs:217`), et la porte dans un champ public de `Document`
(`coeur/src/document.rs:27`) que `Document::nouveau` remplit et que `valider` contrôle.

La 0.1.0 refuse, en entier, tout document dont la version n'est pas 1 : l'éditeur ne l'ouvre
pas, la fenêtre de la bibliothèque le signale comme illisible
(`app/src/bibliotheque.rs:356`). Ce que l'outil écrit à partir de maintenant décide donc de
ce que la 0.1.0 pourra encore relire — sur une machine restée à la 0.1.0, ou dans un
dossier Images partagé entre deux machines.

Restent trois questions : quelle version l'outil écrit, ce qu'un lecteur fait d'un document
qui emploie ce que sa version n'a pas, et quand la version 2 se fige. L'issue #18, en cours,
ajoutera sans doute elle aussi au format — le cadre de l'image.

## Options pesées

**Quelle version l'outil écrit**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La plus ancienne version qui contient tout ce que le document emploie, déduite à l'écriture** | Un document sans étape reste en version 1, lisible par la 0.1.0 — celui de `ccraft nouveau`, une capture rangée par la chaîne, un document repris pour déplacer une flèche. La version dit ce qu'il faut savoir lire pour rendre le document, et rien d'autre | Chaque ajout au format déclare la version qui l'a introduit. Un document dont on retire la dernière étape se réécrit en version 1 | **retenue** |
| La plus récente que l'outil connaît, toujours | La règle de la plupart des formats : une constante, rien à déduire, et la version dit quel outil a écrit | Tout document que touche une construction récente — même sans étape, même pour déplacer une flèche — devient illisible par la 0.1.0. La bibliothèque d'une machine revenue à la 0.1.0 se remplit de documents refusés, sans que rien ne les distingue de ceux qui emploient vraiment du nouveau | écartée : une perte sans contrepartie |
| Un champ `version` dans le document en mémoire, que le code qui ajoute une étape relève | Le code actuel le permet tel quel | Deux vérités sur le même fait. L'éditeur construit ses aperçus en ajoutant une annotation à une copie du document : chaque chemin devrait penser à relever la version, et un oubli rend un document que `valider` refuse, ou qui s'écrit dans une version qui ne le contient pas | écartée : un état dupliqué qui peut mentir |

La seconde était la tentante : c'est l'usage, elle tient en une constante, et elle a servi
jusqu'ici. Elle est écartée parce que l'outil a désormais des lecteurs plus anciens que lui,
et qu'elle les priverait de documents qu'ils savent rendre.

**Un document qui emploie ce que sa version n'a pas** — un document en version 1 qui contient
une étape — est refusé, en nommant l'annotation et la version qu'elle demande. Le rendre
serait tolérer ce que la 0.1.0 refuse pour « type inconnu » : le même document se rendrait
ici et pas là, l'inverse de ce que la version promet. Un document qui déclare une version
plus récente que ce qu'il emploie reste lisible.

**Quand la version 2 se fige** : à la publication de la prochaine version de l'outil, comme
la version 1 à la 0.1.0. Les raisons de l'ADR 0007 valent toujours : d'ici là, un document
en version 2 n'est lu que par les constructions d'essai d'Yves. L'issue #18, ou toute autre,
ajoute donc à la version 2 sans en ouvrir une troisième.

## Décision

Le cœur lit les versions 1 et 2 du format, et écrit chaque document dans la plus ancienne
version qui contient tout ce qu'il emploie, déduite de son contenu au moment de l'écrire —
le document en mémoire n'a pas de champ de version. Un document qui emploie ce que sa version
déclarée n'a pas est refusé. La version 2 reçoit l'étape numérotée, et tout ajout jusqu'à la
prochaine version publiée de l'outil, qui la fige.

## Conséquences

- **Ce que ça coûte** : chaque type d'annotation, et demain chaque champ nouveau, déclare la
  version qui l'a introduit (`Annotation::version_requise`). Le `match` qui le dit n'a pas de
  cas par défaut : un type ajouté ne compile pas tant que sa version n'est pas écrite. Un
  champ ajouté à un type existant n'a pas cette garde ; l'oublier écrit un document trop
  ancien, que la version précédente de l'outil refuse pour « champ inconnu » plutôt que
  « trop récent » — un refus quand même, jamais un rendu faux.
- **Ce que ça ferme** : le numéro de version ne dit plus quel outil a écrit le document. Le
  jour où il faudrait le savoir — contourner le défaut d'une version — il faudra un autre
  champ.
- **Ce qui la remettrait en cause** : un changement de sens plutôt qu'un ajout — une autre
  police, un autre dessin d'un type existant. La version la plus ancienne qui « contient »
  un texte ne suffirait plus à dire comment le dessiner : le lecteur devrait garder l'ancien
  dessin pour les anciennes versions. C'est un nouvel ADR.

## Suites

- [Le format du document](../format-document.md) dit quelles versions existent, ce que
  chacune ajoute, et que la version 2 est ouverte.
- À la prochaine version publiée, la version 2 se fige ([publier une version](../publier-une-version.md)).
- La 0.2.0 a figé la version 2. L'[ADR 0034](0034-la-fleche-courbe-passe-par-son-milieu-le-texte-encadre-a-son-fond-version-3.md)
  ouvre la version 3, selon la même règle : la flèche courbe ou à double pointe, le texte sur
  un fond.
