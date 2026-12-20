# ADR 0058 — L'éditeur et la sélection ont la même forme sous les trois systèmes, les teintes du système

- **Date** : 2026-12-19
- **Statut** : accepté, amendé par ADR 0060 (l'annotation sur l'écran figé), ADR 0063 (des icônes en couleurs), ADR 0064 (la barre contre la zone), ADR 0065 (un panneau de nuit) et ADR 0067 (la barre dans la tête de la fenêtre)
- **Portée** : la barre, l'état et les messages de l'éditeur (`app/src/appli.rs`,
  `app/src/chrome.rs`), la sélection (`app/src/selection.rs`), et les contrôles qu'ils
  partagent (`app/src/flottant.rs`). Revient, **pour ces deux endroits seulement**, sur
  l'[ADR 0021](0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md) (l'allure de
  chaque système) et l'[ADR 0024](0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)
  (AppKit sous macOS) ; complète l'[ADR 0041](0041-la-barre-de-l-editeur-tient-sur-une-rangee-les-reglages-de-l.md)
  et l'[ADR 0050](0050-dans-la-selection-la-souris-prend-au-relache-le-clavier-a-en.md).

## Contexte

L'issue #83 demande que l'interface aille vers celle de l'outil de capture d'Omarchy, sur
Linux, Windows et macOS, et donne une image pour référence. On y voit des boutons séparés,
chacun avec son bord, posés sur la toile sans bande derrière ; un seul bouton plein, à la
couleur d'accent ; un cadre pointillé à poignées autour de ce qui est capturé ; une pastille
d'information au bas de l'écran.

Le dépôt avait décidé l'inverse. L'ADR 0021 donne à chaque système son allure, et l'ADR 0024
fait le chrome du Mac en contrôles d'AppKit, parce qu'une imitation de macOS par egui sonnait
faux. Une seule référence pour trois systèmes ne tient pas dans ces deux décisions : une
`NSToolbar` ne montre pas de boutons séparés et bordés, et l'allure de Windows n'a pas celle
de GNOME.

Deux faits bornent la demande :

- l'orange de l'image est l'accent du thème d'Omarchy, pas une couleur de l'outil ;
- l'image ne montre que la capture et son annotation. Elle ne dit rien de la bibliothèque, des
  réglages ni de l'accueil.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une forme commune pour l'éditeur et la sélection, dessinée par egui partout, aux teintes, à la police et à l'accent du système** ; le reste garde l'allure de chaque système | Ce que montre l'image, sur les trois systèmes, là où on capture et annote ; l'accent reste celui de l'utilisateur ; une seule réalisation de la barre de l'éditeur | Sur le Mac, l'éditeur perd la barre d'AppKit : le verre, les SF Symbols, le menu de débordement du système. L'éditeur et la bibliothèque n'ont plus la même barre | **retenue** |
| La référence traduite dans les contrôles de chaque système : `NSToolbar` sous macOS, Fluent sous Windows | Les ADR 0021 et 0024 intacts, et le Mac garde ses vrais contrôles | Ne ressemble pas à l'image : ni boutons séparés, ni toile sans bande. L'issue juge par comparaison avec elle | écartée : c'était la plus tentante, et elle ne répond pas à la demande |
| La forme commune dans toutes les fenêtres | Une application d'un seul tenant | Refait la bibliothèque, les réglages et l'accueil sans modèle : l'image n'en dit rien, et leur allure native n'est pas mise en cause | écartée pour l'instant |
| Les couleurs d'Omarchy avec la forme, orange compris | La copie la plus proche de l'image | Nomme une couleur que l'outil d'Omarchy prend lui-même à son thème ; défait « l'accent du système », choix d'Yves depuis l'issue #16 | écartée |
| Annoter en plein écran, sur l'écran figé, comme l'outil d'Omarchy | Le même parcours, pas seulement la même apparence | Change ce que fait l'application : la vignette, et le tiroir de la bibliothèque dans l'éditeur. L'issue porte sur l'interface visuelle | écartée : une autre demande |

## Décision

**L'éditeur et la sélection ont la même forme sous les trois systèmes : des contrôles
flottants, chacun avec son fond et son bord, posés sans bande sur la toile ou sur l'écran
figé. Leurs teintes, leur police et leur accent sont ceux du système.**

- **Un seul contrôle est plein de l'accent** : « Copier ». L'outil en main se montre par un
  fond plus marqué et un bord franc, sous Windows aussi.
- **Ce qui sera copié est cerné d'un pointillé de l'accent**, hors de l'image.
- **L'état et les messages sont des pastilles** au bas de la toile.
- **Dans la sélection**, les modes sont en haut et la consigne en bas ; elle s'efface devant le
  geste.
- **Une zone posée s'étire par huit poignées**, et reste posée. Le tracé à la souris part
  toujours au relâché (ADR 0050).
- La bibliothèque, les réglages, l'accueil, la vignette et les dialogues gardent l'allure du
  système, et AppKit sous macOS.

## Conséquences

- **Ce que ça coûte** :
  - Sur le Mac, la barre de l'éditeur est de nouveau dessinée, un mois après que son
    imitation a sonné faux. La différence tient à l'intention : elle n'imite plus macOS, elle a
    sa forme. L'essai dira si cela suffit.
  - Le titre du document et le point « non enregistré » restent dans la barre de titre d'AppKit ;
    la barre des outils est dessous, en une rangée de plus qu'avant.
  - Ce que `app/src/appkit/mac.rs` sait faire des menus de barre ne sert plus à aucune fenêtre.
    Il reste, gardé par ses essais, tant que la version n'a pas été jugée sur le Mac.
  - Un contrôle nouveau de l'éditeur se dessine une fois, mais le test de contraste de
    `flottant.rs` porte sur les six jeux de teintes.
- **Ce que ça ferme** :
  - L'outil en main plein d'accent sous Windows, et les capsules sous macOS, dans l'éditeur.
  - « Copier et fermer » n'est plus un bouton d'accent : deux boutons pleins ne désignent plus
    l'action principale.
- **Ce qui reste absent** : des poignées autour de l'image dans l'éditeur. Celles de l'outil
  d'Omarchy recadrent, et Capture-Craft ne recadre pas une capture ouverte ; des poignées qui ne
  tirent rien mentiraient.
- **Ce qui la remettrait en cause** :
  - Un essai sur le Mac où la barre dessinée sonne faux : on reviendrait à la deuxième option
    pour macOS.
  - Une bibliothèque qui paraîtrait étrangère à l'éditeur : on pèserait la troisième.
