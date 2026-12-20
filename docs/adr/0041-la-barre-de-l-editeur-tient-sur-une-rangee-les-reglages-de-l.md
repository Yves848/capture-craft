# ADR 0041 — La barre de l'éditeur tient sur une rangée : les réglages de l'outil en menus, les outils repliés faute de place

- **Date** : 2026-11-21
- **Statut** : proposé, revu en partie par ADR 0058 (la forme de la barre, AppKit sous macOS), ADR 0065 (deux rangées) et ADR 0067 (les réglages à découvert)
- **Portée** : la barre de l'éditeur, dans ses deux réalisations — la description
  (`app/src/chrome.rs`, `app/src/appli.rs`), le dessin d'egui (`app/src/composants.rs`), la
  réalisation en AppKit (`app/src/appkit/mac.rs`). Revient sur l'[ADR 0024](0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)
  pour sa « barre des réglages en accessoire de barre de titre » ; le reste de l'ADR 0024
  tient.

## Contexte

Jusqu'à la 0.8.0, l'éditeur avait deux barres : la barre d'outils (fichier, historique, les
treize outils, exporter, copier), puis dessous une rangée des réglages de l'outil choisi —
couleurs, épaisseur, styles, numéro d'étape, disposition des annotations choisies — en
contrôles segmentés et pastilles toujours visibles. Sous macOS, cette rangée était un
accessoire de barre de titre (`NSTitlebarAccessoryViewController`) ; ailleurs, un second
panneau d'egui (`hauteur_reglages`, 36 à 40 points).

L'issue #50 demande l'organisation de la barre de CleanShot X : une seule rangée, les outils
puis les réglages de l'outil en menus déroulants, dont le bouton montre la valeur en cours
(la couleur, le style).

Ramener les réglages dans la rangée des outils ne tient pas tel quel. Mesuré par
`la_barre_tient_dans_la_fenetre_la_plus_etroite` (`app/src/appli.rs`), sur la barre la plus
chargée — une étape choisie, outil Sélection : quatre menus, plus Supprimer —, à la largeur
minimale de la fenêtre : même avec les réglages déjà rangés en menus, il manquait 375 points
sous l'allure de macOS dessinée (fenêtre de 920), 322 sous celle de Windows (860), 317 sous
celle de GNOME (840). Les mêmes réglages en contrôles toujours visibles en prennent plusieurs
fois plus.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une rangée : les réglages de l'outil en menus à sections** (Couleur, Style, Taille ou Texte, Disposition), le bouton de chaque menu montrant la valeur en cours ; dans la barre dessinée, la palette des outils se replie en un menu « Outil » quand la fenêtre est trop étroite ; sous macOS, `NSMenuToolbarItem` et le débordement de `NSToolbar` | L'organisation demandée par #50 ; une barre de moins en hauteur ; un modèle de réglage (`Reglage` dans une `Section` d'un `Menu`) que les deux réalisations partagent | Deux clics au lieu d'un pour changer une couleur ou un style ; la palette des outils n'est plus à un clic dans une fenêtre étroite ; un repli qui se décide d'une passe sur l'autre | **retenue** |
| Garder les deux rangées, et donner à la rangée des réglages l'allure de CleanShot | Rien à reprendre au modèle ni à l'accessoire d'AppKit ; chaque réglage reste à un clic, ce qui compte pour la couleur, changée souvent | Ne répond pas à #50, qui porte sur l'organisation, pas sur l'allure ; garde une rangée de 36 à 40 points prise à l'image | écartée : la plus économe, mais elle répond à une autre demande |
| Une rangée, les réglages en contrôles toujours visibles à droite des outils | Chaque réglage à un clic, dans une seule barre | Ne tient pas : déjà 317 à 375 points de trop avec des menus, plusieurs fois plus en segments et pastilles | écartée par la mesure |
| Une rangée de menus, et une largeur minimale relevée jusqu'à ce que tout tienne | Pas de repli : les outils toujours à un clic | Une fenêtre d'au moins 1 180 à 1 300 points selon l'allure : plus de fenêtre à côté d'une autre sur un écran de 1 440 | écartée : elle fait payer la place de l'écran à toutes les tailles pour un cas étroit |

La quatrième était la plus tentante : un nombre à changer dans `apparence.rs`, et aucun
comportement nouveau à éprouver. Elle a été écartée parce que la largeur minimale est celle
que la fenêtre impose à l'écran entier, à chaque usage, alors que le repli ne coûte qu'à la
fenêtre étroite qui le cause.

## Décision

La barre de l'éditeur tient sur une rangée : les réglages de l'outil choisi y sont des menus
(`Element::Menu`), faits de sections titrées, et le bouton de chaque menu montre la valeur en
cours. Quand la fenêtre est trop étroite, la barre dessinée par egui replie ses groupes
`repliable` — la palette des outils — en un menu ; la barre d'AppKit laisse ce travail au
débordement de `NSToolbar`.

## Conséquences

- **Ce que ça coûte** :
  - Changer une couleur, un style, une taille demande deux clics. Le bouton du menu en montre
    la valeur, pour qu'on n'ait pas à l'ouvrir pour la lire.
  - Un réglage nouveau se décrit en section d'un menu existant, ou en menu nouveau : de la
    largeur en plus. `la_barre_tient_dans_la_fenetre_la_plus_etroite` mesure la barre la
    plus chargée sous les trois allures, et vérifie qu'à 1 280 points les outils restent une
    palette sous Windows et GNOME ; un menu de trop le fait échouer.
  - Le repli se décide sur la place mesurée à la passe précédente : la barre qui change de
    forme demande une passe de plus (`request_discard`) et n'est jamais montrée débordante.
    Repliée, elle calcule ce que lui coûterait de se déplier — la différence entre une
    palette et un menu ne dépend que des mesures —, et se replie et se déplie au même seuil :
    la forme ne bat pas d'une passe à l'autre. Un groupe repliable doit donc avoir une
    largeur que les mesures donnent seules.
  - Sous macOS, un compteur (numéro de l'étape suivante, écart de la répartition) n'est pas
    dans son menu, mais à côté de son bouton, en article de barre : le contrôle à pas qu'avait
    la rangée des réglages, déjà éprouvé. Un compteur dans une vue d'article de menu n'a pas
    été essayé. Sous Windows et GNOME, il est dans le menu, qui reste ouvert pendant qu'on le
    règle.
  - Changer d'outil change les menus : sous macOS, leurs articles sont retirés et posés à
    leur place dans la barre (`insertItemWithItemIdentifier:atIndex:`), sans refaire la
    barre ; chaque barre porte un identifiant à elle, AppKit portant ces changements sur
    toutes les barres d'un même identifiant.
- **Ce que ça ferme** :
  - La rangée des réglages, dans les deux réalisations : `Rangee`, l'accessoire de barre de
    titre de l'ADR 0024 et le second panneau d'egui disparaissent.
  - Les réglages visibles d'un coup d'œil tous ensemble : on en voit la valeur au bouton, pas
    les choix.
- **Ce qui la remettrait en cause** :
  - Des essais où deux clics pour la couleur se révèlent trop lents : on sortirait la couleur
    du menu, en pastilles dans la rangée, au prix de la largeur.
  - Un outil dont les réglages ne tiennent plus dans un menu lisible — le texte en a déjà
    deux, Style et Texte.

## Suites

- Les essais d'Yves, sur le Mac et le PC, jugent l'allure des menus et du repli : sous
  macOS, les essais d'AppKit vérifient les clics et la mise à jour des menus sur des fenêtres
  jamais montrées, personne n'a encore vu la barre à l'écran.
