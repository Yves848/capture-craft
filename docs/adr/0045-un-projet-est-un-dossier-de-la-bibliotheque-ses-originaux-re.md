# ADR 0045 — Un projet est un dossier de la bibliothèque, ses originaux restent sous .originaux

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : la disposition de la bibliothèque sur disque, que complète cette décision —
  `coeur/src/bibliotheque.rs`, `app/src/bibliotheque.rs` —, le projet des nouvelles captures
  dans la configuration (`projet`, version 7), et tout ce qui lit la bibliothèque : la
  fenêtre et le tiroir, le menu de l'icône, le skill (`skills/capture-craft/references/bibliotheque.md`).
  Complète l'[ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md).

## Contexte

La bibliothèque range par mois : `Capture-Craft/2026-11/`, l'original et le document sous
`.originaux/2026-11/` (ADR 0011). Qui travaille pour plusieurs clients ou plusieurs dossiers y
mêle tout, et retrouve ses captures par la date. L'issue #68 cite Screenpresso, qui range par
espace de travail, et pose deux conditions : **décider d'abord entre des dossiers et des
étiquettes**, et garder une bibliothèque **lisible sans l'outil** (spécification, § 5.6).

Quatre faits pèsent :

- **Ce qui se voit est ce qui se partage.** L'ADR 0011 a mis l'original à l'écart pour qu'un
  dossier montré par le Finder ou l'Explorateur ne contienne que des images aplaties
  (exigences 2 et 3). Elle a écarté les originaux dans les blocs du PNG parce qu'ils auraient
  voyagé avec chaque copie, sans que rien le montre.
- **Un projet se remet en entier.** On copie, compresse ou synchronise le dossier d'un client
  pour le lui remettre ou l'archiver. Copier un dossier emporte tout ce qu'il contient, ses
  dossiers cachés compris : le Finder et l'Explorateur ne les montrent pas, ils les copient.
- **Le document désigne son original par son seul nom** (`Emplacement::fichier_d_origine`) :
  une capture qui change de dossier sans changer de nom n'a pas à réécrire son document.
- **La configuration refuse ce qu'elle ne connaît pas** (ADR 0019) : un réglage nouveau ouvre
  sa version 7, que la 0.10.0 refuse en entier, en le disant.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un dossier par projet à la racine, à côté des mois ; l'original et le document sous `.originaux/<projet>/`** | Le Finder montre les projets ; le dossier d'un projet ne contient que des images aplaties, et se remet tel quel. Les captures sans projet ne bougent pas | Un projet renommé ou supprimé dans le Finder sépare ses images de leurs originaux, restés sous l'ancien nom | **retenue** |
| Un dossier par projet qui porte son propre `.originaux` : une petite bibliothèque | Les règles de l'ADR 0011 restent relatives et ne changent pas ; renommer, déplacer ou supprimer le projet dans le Finder emporte tout ensemble | Copier, compresser ou synchroniser le dossier du projet — le geste même qui le remet à quelqu'un — emporte les originaux, sous les masques, sans que rien le montre | écartée : la panne des blocs PNG de l'ADR 0011, au niveau du dossier |
| Des étiquettes dans le document (`etiquettes`, un champ du format) | Une capture dans plusieurs projets ; rien ne se déplace | Le Finder n'en voit rien : l'étiquette vit dans un JSON caché, et le dossier qu'on ouvre pour glisser une capture vers Teams reste rangé par mois. Une version 7 du document, que la 0.10.0 refuse | écartée : la bibliothèque n'est rangée que vue par l'outil |
| Les étiquettes du système (étiquettes du Finder) | Visibles dans le Finder | Rien d'équivalent sur une image PNG sous Windows ; perdues par bien des copies | écartée : § 5.1, le même outil partout |
| Le projet sous le mois (`2026-11/Client A/`) | Aucun dossier de plus à la racine | Un projet éparpillé sur ses mois : ni parcouru ni remis d'un seul dossier | écartée |

La deuxième option était la plus tentante : elle règle le seul vrai défaut de la retenue,
le lien qui casse quand on renomme un projet dans le Finder. Elle est écartée pour la raison
qui a fait l'ADR 0011 : la panne qu'elle évite se voit dans l'outil, celle qu'elle crée ne
se voit nulle part.

## Décision

Un projet est un dossier à la racine de la bibliothèque, à côté des dossiers de mois, qui
contient ses propres mois ; l'original et le document d'une capture rangée dans un projet
vont sous `.originaux/<projet>/<mois>/`, au même nom que son image ; le texte qu'on y a lu
(ADR 0048) les y suit. Les captures sans projet restent où l'ADR 0011 les met : rien ne
migre.

```text
Capture-Craft/
  2026-11/                                  sans projet, comme avant
    2026-11-19 14.02.11 Safari.png
  Client A/                                 un projet : rien que des images aplaties
    2026-11/
      2026-11-20 09.15.42 Teams.png
  .originaux/
    2026-11/
      2026-11-19 14.02.11 Safari.png
      2026-11-19 14.02.11 Safari.json
    Client A/
      2026-11/
        2026-11-20 09.15.42 Teams.png
        2026-11-20 09.15.42 Teams.json
        2026-11-20 09.15.42 Teams.txt
```

- **Ce qui est un projet** : tout dossier de la racine qui n'est pas un mois et dont le nom
  ne commence pas par un point — un dossier fait dans le Finder en est un. Un projet que
  l'outil crée a un nom nettoyé comme celui d'une application (ADR 0011) ; il refuse un nom
  en forme de mois, `AAAA-MM`, qui se lirait comme tel, et les noms que Windows réserve —
  `CON`, `PRN`, `AUX`, `NUL`, `COM1` à `COM9`, `LPT1` à `LPT9`.
- **Où vont les nouvelles captures** : dans le *projet en cours*, que choisissent le menu de
  l'icône et la fenêtre de la bibliothèque, et que garde le champ `projet` de la
  configuration — absent, sans projet. Si son dossier a disparu, la capture suivante le
  recrée : une capture ne se perd pas.
- **Changer une capture de projet** déplace ses fichiers sans changer leur nom :
  l'original, le texte lu, le document, puis l'image visible — la visible en dernier, comme
  pour la corbeille (ADR 0014). Un échec remet en place ce qui a déjà bougé ; un nom déjà
  pris à l'arrivée refuse le déplacement. La capture ouverte dans l'éditeur ne se déplace pas :
  l'enregistrer referait, à l'ancienne place, une image et un document sans leur original.

## Conséquences

- **Ce que ça coûte** : un projet renommé ou supprimé dans le Finder laisse ses originaux
  sous l'ancien nom, dans le dossier caché. L'outil les montre parmi les originaux sans image,
  de quoi les restaurer ou les jeter (ADR 0014) ; les images renommées s'ouvrent comme des
  images quelconques, leurs annotations figées. L'outil ne renomme pas encore un projet.
- **Une capture n'est que dans un seul projet.** La ranger dans un second demande de la
  dupliquer.
- **La configuration passe en version 7** dès qu'un projet est en cours : la 0.10.0 la
  refuse en entier, filigrane compris, et le dit. Sans projet en cours, elle reste dans sa
  version d'avant.
- **Ce que ça ferme** : la disposition s'étend, elle ne change pas, et les noms de l'ADR 0011
  restent un contrat. Un script qui lit `.originaux/*/*.json` ne voit pas les documents des
  projets, sous `.originaux/*/*/*.json` : le skill le dit.
- **Ce qui la remettrait en cause** : le besoin d'une capture dans plusieurs projets à la
  fois — des étiquettes, alors, en plus des dossiers et sans les remplacer ; ou un outil de
  synchronisation qui remettrait un projet en séparant son dossier de `.originaux`.

## Suites

- Renommer un projet dans l'outil, ses originaux avec lui.
- Un projet par préréglage : un raccourci par client.
- Le tiroir de l'éditeur filtré par projet ; il montre aujourd'hui toutes les captures, et
  sa recherche trouve le nom du projet.
