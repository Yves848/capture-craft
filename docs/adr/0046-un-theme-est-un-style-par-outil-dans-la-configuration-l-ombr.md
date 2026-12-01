# ADR 0046 — Un thème est un style par outil, dans la configuration ; l'ombre des annotations : les versions 7

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : les styles enregistrés et les thèmes (issue #64) — le champ `themes` de la
  configuration et le thème en cours, `theme`, qui ouvrent sa version 7
  (`coeur/src/theme.rs`, `coeur/src/configuration.rs`) ; le champ `ombre` des annotations,
  qui ouvre la version 7 du document (`coeur/src/document.rs`, `coeur/src/rendu.rs`,
  `coeur/src/boite.rs`) ; l'éditeur, qui tient un style par outil et choisit le thème
  (`app/src/styles.rs`, `app/src/modele.rs`, `app/src/appli.rs`), la présentation en liste
  des menus de sa barre (`app/src/chrome.rs`, `app/src/appkit/mac.rs`), la fenêtre des
  réglages (`app/src/reglages.rs`). Prolonge l'[ADR 0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)
  et l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md).

## Contexte

Un manuel de vingt pages veut partout la même bulle, la même flèche, le même voile
(issue #64, [analyse de la notice](../analyse/notice.md), première recommandation). Snagit
le fait par ses styles enregistrés et ses thèmes ; CleanShot X ne le fait pas, et c'est ce
qui lui manque pour tenir une charte ([analyse de Snagit](../analyse/snagit.md), troisième
point fort).

Ce que fait l'éditeur aujourd'hui :

- **Il ne retient rien.** Chaque ouverture repart des mêmes réglages
  (`app/src/appli.rs:257`, `Reglages::default()`) : vingt captures, vingt fois la bulle à
  refaire.
- **Une couleur et une taille pour tous les outils** (`app/src/modele.rs:508`). Le voile d'un
  projecteur, le grossissement d'une loupe, la hauteur d'un texte et l'épaisseur d'une flèche
  sont la même `taille` ; une bulle bleue fait des flèches bleues.
- **Seule la bulle a une ombre** (`ombre`, version 5, qui demande un fond :
  `coeur/src/rendu.rs:633`). CleanShot X en pose une sous tous ses objets, au choix
  ([analyse](../analyse/cleanshot-x-application.md)) ; l'analyse de la notice la range avec
  les thèmes.
- **Les menus de la barre sont des palettes d'icônes**, le nom en bulle
  (`app/src/chrome.rs:594`, et `NSMenuPresentationStyle::Palette` sous macOS,
  `app/src/appkit/mac.rs:1038`) : le nom d'un thème ne s'y lirait pas.

Les deux formats sont fermés : la 0.7.0 a figé la version 6 de la configuration, la 0.10.0
la version 6 du document (AGENTS.md). Tout ajout ouvre leur version 7. La voie de
l'issue #68 ouvre aussi la version 7 de la configuration (`projet`, ADR 0045) : une version
que personne n'a publiée se partage, comme la 6 entre #34 et #35.

## Options pesées

**Ce qu'est un thème.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un style par outil** — sa couleur, sa taille, ses variantes, son ombre —, et l'éditeur tient le style de chaque outil | Une flèche rouge, une bulle bleue, un voile fort et un trait fin dans le même thème : ce que demande #64 | La couleur ne passe plus d'un outil à l'autre — le bleu choisi pour la flèche ne va plus au rectangle. Ce qu'on change sur une sélection doit aller à l'outil de chaque annotation choisie, pas à celui en main | **retenue** |
| Un instantané des réglages de l'éditeur : une couleur, une taille, les variantes | Rien ne change dans l'éditeur, et un thème n'est que `Reglages` écrit | Une bulle bleue et une flèche rouge demandent deux thèmes, et d'en changer à chaque outil ; le voile a la taille du trait | écartée : la plus tentante, la moins coûteuse, mais elle ne donne pas « la même bulle, la même flèche, le même voile » |
| Des styles rapides, à la Snagit : un style enregistré est un outil et ses réglages, choisi d'un clic dans une galerie | Plusieurs bulles à portée de main — avertir, informer | Un clic par annotation pour rester dans la charte ; l'outil pris seul retombe sur ses réglages, et la charte dépend de la mémoire de qui annote | écartée pour cette fois : plusieurs styles par outil pourront entrer dans un thème |

**Qui écrit le thème.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La configuration porte les thèmes et le thème en cours ; l'éditeur part du thème en cours et n'y écrit que sur demande** — *Enregistrer dans le thème*, *Nouveau thème* | Un seul fichier, qui se copie d'une machine à l'autre (ADR 0019) ; la charte ne bouge que quand on le dit | Deux fenêtres écrivent le même fichier : celle des réglages doit relire ce que l'éditeur y a mis, sans quoi son brouillon l'effacerait au réglage suivant | **retenue** |
| Ce qu'on change dans l'éditeur s'écrit de soi-même dans le thème en cours | Rien à enregistrer, comme CleanShot X retient les derniers réglages | Une flèche verte faite pour un cas à part change la flèche de toutes les pages suivantes, sans rien dire | écartée : une panne silencieuse dans l'outil qui sert à ne pas en avoir |
| Un fichier par thème, dans un dossier | Un thème se donne à quelqu'un seul | Un second format, un second dossier, et la règle de l'ADR 0019 rompue | écartée |

**L'ombre.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un booléen `ombre` sur la ligne, la flèche, le rectangle, l'ellipse, le crayon, le texte, l'étape et le tampon** ; le rendu la tire de ce que l'annotation dessine, estompée et tombée à proportion de son trait ou de sa taille | Une règle pour toutes ; le document dit ce qui se voit, et `ccraft` la rend aux mêmes octets | Le document passe en version 7, que la 0.10.0 refuse ; les proportions de l'ombre sont figées par cette version | **retenue** |
| Une ombre réglable : décalage, flou, couleur, opacité | Toutes les ombres possibles | Quatre champs à borner, et à montrer dans des menus déjà à deux clics (ADR 0041) ; personne ne les a demandés | écartée |
| Une ombre posée au rendu de l'image qui sort, hors du document, comme le filigrane | Pas de version du document | Le document ne dirait plus ce qui se dessine (ADR 0004, ADR 0005), et `ccraft` ne la rendrait pas | écartée |

Le surligneur n'en a pas — il multiplie : une ombre foncerait le texte qu'il éclaire —, ni le
masque, ni le projecteur, ni la loupe, qui a la sienne.

**Où se choisit le thème.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un menu *Thème* dans la barre de l'éditeur, devant les menus de l'outil**, ses thèmes nommés en liste — une présentation des menus nouvelle, dans les deux barres — ; les nommer et les retirer dans les réglages | Le geste se fait là où l'on annote, et s'applique aux annotations choisies comme tout réglage | Une présentation à réaliser deux fois, egui et AppKit ; un menu de plus dans la barre la plus chargée, qui sous l'allure de Windows ne tient plus à 1280 points qu'en le serrant contre les menus de l'outil | **retenue** |
| Dans les réglages seulement | Rien dans la barre | Changer de charte demande d'ouvrir une autre fenêtre : ce n'est plus « un geste » | écartée |
| Les thèmes en palette d'icônes, comme les autres menus | Rien de nouveau dans les barres | Tous les thèmes ont la même icône, et leur nom ne se lit qu'en bulle | écartée |

## Décision

Un thème est un style par outil. La configuration passe en version 7 : `themes`, vingt au
plus, chacun un nom et, pour chaque outil, ses champs ; `theme`, le nom de celui où s'ouvre
l'éditeur. Un champ absent prend la valeur du thème par défaut, *Capture-Craft*, que l'outil
fournit et qui ne s'écrit pas ; l'éditeur, lui, écrit tous les champs d'un thème qu'il
enregistre. L'éditeur tient un style par outil, part du thème en cours, et n'écrit un thème
que sur demande. Choisir un thème l'applique aussi aux annotations choisies, sauf aux masques.

Le document passe en version 7 : `ombre` sur la ligne, la flèche, le rectangle, l'ellipse,
le crayon, l'étape, le tampon, et sur le texte sans fond, où elle tombe sous les lettres.

## Conséquences

- **Ce que ça coûte** :
  - L'éditeur change d'usage : chaque outil garde sa couleur et sa taille. Le thème par
    défaut reprend les réglages d'avant — rouge, taille moyenne, sans ombre —, sauf le
    surligneur, jaune : il n'était rouge que parce que la couleur était commune.
  - Un réglage changé sur une sélection va au style de l'outil de chaque annotation choisie :
    la flèche choisie qu'on rend double rend doubles les flèches suivantes, comme avant
    (issue #43), sans toucher aux rectangles.
  - Appliquer un thème ne touche pas aux masques posés : passer un aplat en pixelisation
    l'affaiblirait sans le dire (ADR 0022). Le thème ne règle que les masques à venir.
  - Un champ absent suit le thème par défaut, qui peut changer d'une version à l'autre : un
    thème écrit à la main sans ce champ change avec lui. Ceux que l'éditeur enregistre sont
    complets, et ne bougent pas.
  - La fenêtre des réglages relit la configuration quand une autre fenêtre l'a changée.
  - Le menu *Thème* se tient devant les menus de l'outil, pas au bout de la barre : serré
    contre eux, il ne coûte qu'un écart de deux points. Au bout, la barre la plus chargée —
    une étape choisie — ne tenait plus à 1280 points sous l'allure de Windows, la largeur
    d'un écran de 1920 pixels à 150 % ; la place du chevron de chaque menu passe aussi de 12
    à 10 points pour qu'elle y tienne.
  - Choisir un thème laisse chaque annotation de sa sorte : un texte, quand le thème veut
    des bulles à l'outil texte, s'encadre sans recevoir de pointe.
  - La boîte d'une annotation ne compte pas son ombre de la version 7 : elle s'aligne,
    s'aimante et se désigne par ce qu'elle dessine.
  - Le document d'une annotation ombrée, et la configuration d'un thème, ne se lisent plus
    dans la 0.10.0, qui les refuse en entier et le dit ; sans ombre ni thème, ils gardent
    leur version.
  - La présentation en liste des menus sous macOS est faite de `NSMenuItem` ordinaires ;
    elle n'aura été éprouvée que par les tests du Mac, pas vue à l'écran.
- **Ce que ça ferme** : les noms des outils et de leurs champs entrent dans le format de la
  configuration, les proportions de l'ombre dans celui du document. En retirer un, ou changer
  l'allure de l'ombre, demandera une version.
- **Ce qui la remettrait en cause** :
  - Des essais où la couleur commune à tous les outils manque plus qu'elle ne gênait.
  - Une charte qui veut deux bulles — avertir, informer — dans un même thème : un outil y
    aurait alors plusieurs styles, à choisir d'un clic.

## Suites

- Le skill des agents n'emploie pas les thèmes : `ccraft` lit des documents, qui disent
  chaque couleur. Les lui faire lire viendra si un agent doit suivre la charte de quelqu'un.
