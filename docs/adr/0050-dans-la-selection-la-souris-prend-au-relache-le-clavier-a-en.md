# ADR 0050 — Dans la sélection, la souris prend au relâché, le clavier à Entrée ; F prend l'écran entier, W la fenêtre

- **Date** : 2026-12-01
- **Statut** : proposé, complété par ADR 0058 (les poignées d'une zone posée), amendé par ADR 0060 (la zone prise s'annote sur place) et ADR 0064 (Espace déplace une zone)
- **Portée** : la sélection (issue #59) — ses modes et ses lettres (`Mode`,
  `app/src/selection.rs`), le moment où une zone se prend (`vue`), la dernière zone et le
  rapport ou la taille fixés (`DerniereZone`, `Contrainte`, gardés par `Chaine`,
  `app/src/chaine.rs`), et le calcul des zones contraintes (`zone_au_rapport`,
  `zone_de_taille`, `deplacer`, `app/src/capture/geometrie.rs`). Revient sur la lettre **F**
  de l'issue #9 ; complète l'[ADR 0043](0043-le-menu-de-l-icone-lance-chaque-capture-et-chaque-prereglage.md),
  qui avait écarté « pour l'instant » un mode écran dans la sélection.

## Contexte

La sélection connaissait trois modes — zone, fenêtre, texte. Une zone se prenait au relâché
du tracé, le geste de ⇧⌘4 sous macOS, référence du testeur depuis l'issue #9
([ADR 0013](0013-la-capture-d-une-fenetre-se-decoupe-dans-l-ecran-fige.md)). **F** et
**Espace** passaient en mode fenêtre, **T** en mode texte ; la spécification proposait **E**
pour l'écran et **L** pour la dernière zone, sans les arrêter (§ 6 et § 7).

L'issue #59 demande quatre gestes de plus : l'écran entier, par une lettre et par un bouton ;
la dernière zone, sur le même écran ; un carré quand ⇧ est tenue pendant le tracé, un rapport
ou une taille fixés depuis la barre ; les flèches qui déplacent la zone d'un pixel, de dix avec
⇧. Les quatre ne sont pas compatibles avec la règle d'avant :

- **Une zone ramenée par L ne peut pas partir aussitôt** si les flèches doivent la déplacer.
  Il faut donc qu'une zone puisse attendre — et dire laquelle attend, et ce qui la prend.
- **L'écran entier veut une lettre.** E, proposée, laissait F à la fenêtre ; Yves retient F,
  pour *full screen*, sur le modèle de CleanShot X. La fenêtre garde Espace, le geste de macOS,
  et prend W. W n'est pas à la même place en AZERTY et en QWERTY, ce qu'un raccourci global
  évite ; dans la sélection, l'outil lit le caractère tapé, pas la position de la touche
  (`docs/proposition.md`, § 6) : la lettre est celle qu'on lit sur le clavier.
- **⇧ a déjà un sens en mode texte** : tenue au relâché, le texte lu tient sur une seule ligne
  (issue #35, [ADR 0039](0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)).
- **Le clavier ne va qu'à une fenêtre** : sous Windows et X11, à la fenêtre de sélection qui a
  le focus, pas forcément à celle de l'écran où est le pointeur, ni à celle où L a posé la zone.

## Options pesées

**Quand une zone se prend**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Ce que la souris pose part au relâché ; ce que le clavier pose attend Entrée** — L pose la zone, les flèches la déplacent, Entrée ou un clic dedans la prend, un tracé ailleurs la remplace | Le geste courant reste d'un seul trait, comme ⇧⌘4 et comme avant. Le clavier, qui n'a pas de relâché, a sa touche pour finir | Deux règles à apprendre ; la consigne de la barre change quand une zone attend. Une zone tracée ne s'ajuste pas aux flèches : il faut la reprendre par L à la capture suivante | **retenue** |
| Toute zone attend Entrée, tracée ou ramenée — la zone ajustable de CleanShot X | Une seule règle ; une zone tracée s'ajuste avant de partir | Une touche de plus à chaque capture, pour le cas le plus courant ; l'habitude prise depuis #9 cassée. Sans poignées pour redimensionner, ajuster se résume à déplacer | écartée |
| L prend la dernière zone aussitôt | Un seul geste | Les flèches de l'issue n'ont plus rien à déplacer ; la zone part sans qu'on l'ait vue, même quand ce qu'on voulait a bougé de quelques pixels | écartée |

**La lettre de l'écran entier**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **F l'écran, Espace et W la fenêtre** | F comme *full screen*, celle de l'outil que prend Yves pour modèle ; W comme *window* ; Espace garde le geste de macOS | F menait à la fenêtre depuis #9 : l'habitude prise aux essais est cassée, et l'aide du site le dit encore jusqu'à la prochaine version | **retenue** |
| E l'écran, F reste la fenêtre — la proposition de la spécification | Rien de ce qui est appris ne change | Ne suit pas l'outil que Yves prend pour modèle ; F ne dit pas *fenêtre* en anglais, ni E *screen* | écartée par Yves |

**Combien de temps durent la dernière zone et la contrainte**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le temps de l'application, en mémoire** | Aucun format touché ; une zone ne se retrouve que sur le même écran — même nom, même cadre, même taille d'image —, et L le dit quand il n'y en a pas | Perdues à chaque relance de l'application | **retenue** |
| Dans la configuration | Survivent aux relances | Un champ de plus au format de la configuration, donc sa version suivante, pour une zone dont l'écran a pu changer d'ici la relance | écartée pour l'instant |

## Décision

**Dans la sélection, ce que la souris pose se prend au relâché ; ce que le clavier pose
attend Entrée.** Un tracé, un clic sur une fenêtre, un clic sur un écran, un clic avec une
taille imposée capturent au relâché, comme avant. **L** pose la dernière zone capturée, si
elle est sur un écran encore là, à l'identique ; les flèches la déplacent d'un pixel, de dix
avec ⇧, sans sortir de l'écran ; **Entrée**, ou un clic dedans, la prend — un glisser dedans la
déplace puis la prend au relâché ; un tracé ailleurs la remplace ; **Échap** annule tout.

**Les lettres** : **F** l'écran entier, **Espace** et **W** la fenêtre, **T** le texte — la même
lettre ramène à la zone —, **L** la dernière zone ; **C** reste à la couleur sous la loupe
(issue #66). En mode écran, un clic prend l'écran sous le pointeur, et **Entrée** celui du
pointeur. Aucune lettre de la rangée des chiffres, aucune sous AltGr.

**⇧ fait un carré en mode zone seulement** ; en mode texte, elle garde son sens. **Un rapport
ou une taille** se fixe dans la barre : le tracé tient le rapport, à l'intérieur de l'écran ;
une taille se prend d'un clic, centrée sous le pointeur, et rognée par l'écran s'il est plus
petit — la zone fantôme le dit.

**Une touche agit sur l'état partagé des écrans**, pas sur la seule fenêtre qui a le clavier :
une décision dit sur quel écran elle porte — celui de la zone posée, ou du pointeur pour
l'écran entier.

**La dernière zone et la contrainte vivent le temps de l'application.** Une zone tracée ou lue
devient la dernière ; une fenêtre, l'écran entier ou une annulation ne la changent pas. La
contrainte est reprise d'une sélection à l'autre dès qu'une sélection aboutit.

## Conséquences

- **Ce que ça coûte** :
  - Deux règles de prise au lieu d'une ; la barre dit, à chaque instant, ce qu'Entrée ferait.
  - F ne mène plus à la fenêtre : qui l'a apprise aux essais de #9 tombera sur l'écran entier.
    Les textes du site qui le disent changent à la prochaine version publiée.
  - La dernière zone et la contrainte se perdent à chaque relance.
  - Une zone tracée ne se règle pas avant de partir ; pour la régler, on la reprend par L.
- **Ce que ça ferme** : E reste libre, mais la proposition « E écran » de la spécification
  tombe. Une lettre nouvelle de la sélection suit la même règle : une lettre qui dit son mode,
  hors rangée des chiffres et hors AltGr.
- **Ce qui reste incertain** : rien n'a été vu sur le PC ni sur le Mac — la lettre lue sur un
  clavier AZERTY belge sous Windows, la répétition des flèches tenues, une zone posée sur un
  autre écran que celui qui a le clavier.
- **Ce qui la remettrait en cause** : un usage où l'on ajuste la plupart des zones tracées —
  il faudrait alors qu'un tracé attende lui aussi, avec des poignées ; un usage où la dernière
  zone sert d'un jour à l'autre — elle entrerait alors dans la configuration.
