# ADR 0025 — L'interface parle par des catalogues typés, et sa langue se décide au lancement

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : tout texte que l'application montre — `app/src`, chrome AppKit compris
  ([ADR 0024](0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)) — et le
  champ `langue` de la configuration
  ([ADR 0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)). Le cœur
  et `ccraft` ne sont pas concernés.

## Contexte

Les issues #26 et #27 demandent l'anglais à côté du français, avant la demande d'entrée au
lanceur d'ArtCraft — décision D4 d'Yves ([analyse de #13](../analyse/artcraft.md)) : des
relecteurs qui ne lisent pas l'interface ne la jugeront pas. Avant elles, l'interface
était écrite en français à même le code : un relevé des littéraux de `app/src` en compte
environ 450 qui ressemblent à une phrase, répartis dans une vingtaine de fichiers — dont
`capture/macos.rs`, `capture/windows.rs` et `appkit/mac.rs`, que la compilation sous Linux ne
voit pas. Ni egui ni eframe n'offrent de mécanisme de traduction.

Quatre pannes se taisent ici, et ce sont elles qui ont pesé :

- **le texte oublié** : une phrase restée en français dans une interface anglaise ne casse
  rien, ne se voit qu'en passant devant, et le plus souvent dans un message d'erreur rare ;
- **les textes d'AppKit** : sous macOS, le menu des champs de texte et celui de la barre
  d'outils sont traduits par le système d'après la langue que le processus a prise en
  démarrant, pas d'après la nôtre ;
- **les titres de fenêtre qui servent de clé** : `plateforme::poser_au_dessus_de_tout`
  (`app/src/plateforme.rs:274`) et `FindWindowW` (`app/src/plateforme.rs:640`) retrouvent
  une fenêtre par son titre ; un titre qui change en cours de route ne se retrouve plus ;
- **les messages déjà composés** : le `Partage` de la configuration compose sa raison
  d'illisibilité en la lisant (`app/src/configuration.rs:199`), la chaîne de capture ses
  avertissements au moment de la capture. Ils restent dans la langue où ils ont été écrits.

## Options pesées

**Comment les textes sont rangés**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un catalogue par langue en Rust : une `struct Textes` dont chaque langue est une `static`** (`app/src/textes/mod.rs:35`), les phrases à paramètres en fonctions | Un texte qui manque dans une langue ne compile pas ; un paramètre de trop ou de travers non plus ; l'accord et le pluriel s'écrivent dans la langue, en Rust, sans règle commune à plier ; aucune dépendance | Traduire, c'est écrire du Rust ; une langue de plus touche un fichier de 600 lignes et sa revue ; pas d'outil de traduction tiers | **retenue** |
| Fluent (`fluent-bundle`, `i18n-embed` et sa macro `fl!`) | Le format de Mozilla : des fichiers `.ftl` qu'un traducteur lit sans Rust, les pluriels du CLDR, et `fl!` vérifie à la compilation les clés et les paramètres contre la langue de repli | Une douzaine de paquets et leur amorçage ; la vérification ne porte que sur la langue de repli — une clé absente d'une autre langue retombe en silence sur elle, exactement la panne du texte oublié ; les arguments passent par des `FluentArgs` non typés | écartée : son avantage — des traducteurs qui ne codent pas — n'existe pas ici, et son coût est la panne qu'on veut fermer |
| Les catalogues de la suite ArtCraft : [`craft-i18n`](https://github.com/storytold/craft-i18n), des TSV `contexte⇥anglais⇥traduction` par langue et par application, lus par le crate `craft-i18n` de `craft-libs` | Les traducteurs bénévoles de la suite, des dizaines de langues à terme ; les termes communs aux applications ; la vérification des lignes par l'intégration continue de la suite | La phrase anglaise est la clé : la reformuler détache ses traductions. Les catalogues ne sont embarqués que si `CRAFT_I18N_DIR` désigne une copie du dépôt à la construction — sans elle, l'application sort en anglais seul, sans un mot. Les textes de Capture-Craft vivraient dans le dépôt d'un autre, chaque changement par une demande de fusion qu'un mainteneur accepte. `craft-libs` n'a publié aucune version, et `craft-i18n` tient icu en 2.3 pour toute l'application ([analyse des librairies](../analyse/artcraft-librairies.md#ce-que-montre-la-compilation)) | écartée pour l'instant — voir *Ce qui la remettrait en cause* |
| gettext (`.po`, la phrase française comme clé) | L'outillage le plus répandu, des éditeurs de `.po` partout | Une recherche à l'exécution sur la phrase source : la corriger en français détache sa traduction sans un mot ; `libintl` à embarquer sous Windows et macOS | écartée |

Deux options étaient tentantes. `craft-i18n`, parce que Capture-Craft vise la suite : y
entrer par ses catalogues, c'est hériter de ses traducteurs. Mais rien n'y oblige une
application tierce, et la panne qu'il ouvre — une construction sans la variable, en anglais
seul — est de celles qu'on voit seulement chez l'utilisateur. Fluent, ensuite : c'est l'outil
fait pour ça, et `fl!` donne une vraie vérification à la compilation. Elle s'arrête à la
langue de repli, et c'est justement l'anglais incomplet qu'elle laisserait passer.

Le compilateur ne voit pas, lui, une phrase restée **hors** des catalogues. Une garde le
fait : un test relit chaque source de `app/src`, macOS et Windows compris, et refuse tout
littéral qui ressemble à une phrase hors de `app/src/textes`, sauf ceux qu'une liste déclare
un par un — noms de fichiers sur le disque, clés du registre, noms propres
(`app/src/textes/garde.rs:338`).

**Quand la langue se décide**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une fois, au lancement, avant le premier texte** (`app/src/main.rs:54`) | Une fenêtre parle une seule langue, AppKit compris ; un titre de fenêtre ne change pas sous les pieds de qui le cherche ; un message composé tôt est dans la bonne langue | Changer de langue demande de relancer l'application — les réglages le disent | **retenue** |
| À chaud, dès qu'on la change dans les réglages | egui redessine chaque image : ses textes changeraient aussitôt | Le chrome AppKit, le menu de la barre et les titres sont posés une fois et seraient à reconstruire ; les textes d'AppKit resteraient dans la langue du démarrage ; les messages déjà composés aussi — une fenêtre en deux langues, que rien ne signale | écartée |

**Laquelle**

Le choix des réglages s'il y en a un et que l'application le parle ; sinon la première langue
du système, dans l'ordre de l'utilisateur, que l'application parle ; sinon l'anglais
(`app/src/langue.rs:87`). Prendre la première langue *parlée* plutôt que la première tout
court respecte l'utilisateur qui met l'allemand puis le français : il a le français, pas
l'anglais. Le repli est l'anglais, pas le français source, parce qu'il est la langue la plus
partagée par qui ne parle aucune des deux.

## Décision

Tout texte de l'interface s'obtient par `crate::langue::tr()` dans un catalogue typé, un par
langue, que le compilateur oblige à être complet et qu'une garde protège des phrases écrites
ailleurs. La langue se résout une fois, au lancement — choix de la configuration, sinon
première langue du système parlée, sinon anglais — et ne change plus jusqu'au lancement
suivant.

## Conséquences

- **Ce que ça coûte** :
  - un texte de l'interface ne s'écrit plus à même le code : il passe par les deux catalogues,
    `fr.rs` et `en.rs`, dans le même changement ;
  - un message composé avant l'installation de la langue reste en français, la langue source,
    et rien ne le signale. D'où l'ordre de `main` : la langue d'abord, lue à part
    (`configuration::langue_choisie`), le `Partage` ensuite ;
  - changer de langue demande de relancer l'application ;
  - la garde se trompe dans les deux sens. Une phrase d'un seul mot en minuscules lui
    échappe, et un nom de fichier lui ressemble ; la liste des chaînes permises se lit en
    revue.
- **Ce qui reste en français** :
  - les messages du cœur et de `ccraft` : l'[ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)
    garde le cœur sans système, et il ne sait pas quelle langue l'application a prise ;
  - une erreur du cœur, quand elle remonte dans l'interface anglaise, s'y lit en français.
    C'est une dizaine de messages, la plupart dans la lecture d'un document.
- **La configuration** :
  - la langue choisie est un champ `langue` facultatif, un code de deux ou trois lettres
    minuscules. Il ouvre la version 2 du format de la configuration, comme l'[ADR 0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)
    le prévoit pour tout réglage ajouté ;
  - la configuration s'écrit dans la plus ancienne version qui la contient, comme le
    document ([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)).
    Tant qu'on ne choisit pas de langue, elle reste en version 1, et une version précédente
    de l'outil continue de la lire, filigrane compris ;
  - un code bien formé que cette version ne parle pas — venu d'une version plus récente —
    n'est pas un refus : l'application suit le système, et les réglages le disent. La règle
    « l'inconnu se refuse » protège le filigrane, dont l'absence ne se voit pas ; une langue
    qui manque, elle, se voit.
- **macOS** :
  - l'`Info.plist` déclare les deux langues de l'application et l'anglais comme région de
    développement. Les textes d'AppKit suivent alors la langue du système quand elle en est
    une, l'anglais sinon : les mêmes règles que les nôtres ;
  - un choix fait dans nos réglages, différent de la langue du système, ne gagne pas les
    textes d'AppKit — le menu des champs de texte reste dans la langue du système ;
  - la langue que macOS règle pour la seule application (Réglages Système › Général ›
    Langue et région › Applications) gagne les deux, puisqu'elle passe en tête des langues
    du système.
- **Ce que ça ferme** :
  - les traductions faites hors du code, par un outil ou une plateforme de traduction ;
  - le changement de langue à chaud.

  Revenir sur l'un ou l'autre demanderait un nouvel ADR.
- **Ce qui la remettrait en cause** :
  - des traducteurs qui ne codent pas, ou des langues assez nombreuses pour que la revue des
    catalogues en Rust devienne le goulet : Fluent redeviendrait le bon outil, avec une
    vérification de complétude à écrire pour chaque langue ;
  - l'entrée dans la suite ArtCraft, si elle demande `craft-i18n`, ou si ses traducteurs
    proposent d'autres langues. Le catalogue anglais, `app/src/textes/en.rs`, donne alors la
    colonne des clés ;

  - un besoin de changer de langue sans relancer.

## Suites

- Le site décrit encore l'interface en français seulement : son guide anglais est à reprendre
  à la sortie de la version qui porte ce changement.
- Faire suivre aux textes d'AppKit un choix fait dans nos réglages : régler `AppleLanguages`
  pour l'application au lancement, à essayer sur un Mac avant d'en décider.
