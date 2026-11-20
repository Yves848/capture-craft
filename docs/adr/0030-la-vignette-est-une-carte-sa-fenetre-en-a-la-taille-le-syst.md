# ADR 0030 — La vignette est une carte : sa fenêtre en a la taille, le système en arrondit les coins et en porte l'ombre

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : la vignette qui suit une capture (issue #39) — `app/src/carte.rs`, la forme de
  la fenêtre principale dans `app/src/plateforme.rs` (`en_carte`), son entrée dans
  `app/src/chaine.rs`. Ajoute un appel au système à ceux que l'[ADR 0021](0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)
  énumère ; ne change pas sa décision.

## Contexte

Retour d'Yves sur la 0.5.0 : « Visuellement, on ne s'est pas rapproché de CleanShot X. »
La vignette, vue après chaque capture, était un panneau sombre à angles droits : l'image,
une rangée de quatre icônes, une légende permanente. Celle de CleanShot X est l'image
elle-même, en carte aux coins arrondis et à l'ombre portée ; ses actions ne paraissent qu'au
survol, et elle entre en glissant depuis le bord de l'écran.

La vignette vit dans la fenêtre principale, celle de l'accueil, rendue sans bordure et
au-dessus de tout le temps qu'elle dure. egui y dessine tout. Une carte aux coins arrondis
et à l'ombre suppose que la fenêtre laisse voir ce qui est derrière elle, aux coins et sous
l'ombre.

eframe rend par wgpu. Il ne rend une fenêtre transparente que si la surface du système le
permet (`egui-wgpu`, `winit.rs`, choix du `CompositeAlphaMode`). C'est le cas sous macOS. Sous
Windows, la chaîne d'échange de DirectX 12 attachée à une fenêtre n'offre qu'un mode opaque,
sans DirectComposition, qu'egui-wgpu n'emploie pas. Rien de cela ne peut se voir depuis la
machine de développement : le PC n'y est pas joignable.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La fenêtre a la taille de la carte ; le système en arrondit les coins et en porte l'ombre** : DWM sous Windows 11, le calque de la vue sous macOS | Les coins et l'ombre mêmes du système, comme ses autres fenêtres ; aucune transparence demandée à wgpu ; sous Windows, l'appel existait déjà | Les coins de macOS et de Windows ne sont pas les mêmes (12 points, continus ; 8 pixels) ; sous macOS, l'ombre se recalcule à la demande, et la fenêtre doit retrouver sa forme ordinaire pour l'accueil ; sous Linux, angles droits | **retenue** |
| Une fenêtre transparente, plus grande que la carte, egui dessinant les coins et l'ombre | Un seul dessin, le même partout | Sous Windows, la transparence n'est pas garantie : la marge de l'ombre deviendrait un cadre noir, sans que rien ne le signale ; la fenêtre prend les clics de toute sa marge | écartée : elle échoue en silence là où on ne peut pas regarder |
| La vignette dans une fenêtre à elle, transparente | L'accueil n'est plus touché | Le glisser part de la fenêtre principale (`plateforme::glisser_fichier`) ; une fenêtre fille se retrouve par son titre, comme la bibliothèque. Et la transparence de Windows reste le même problème | écartée : elle déplace la difficulté sans la lever |

## Décision

La fenêtre de la vignette a exactement la taille de la carte. egui y dessine l'image, le voile
du survol, ses boutons et le message ; il ne dessine ni coin ni ombre. Le système les pose :
- **Windows 11** : DWM arrondit les coins de la fenêtre sans bordure et lui donne son ombre
  (`DWMWCP_ROUND`).
- **macOS** : le calque de la vue arrondit les coins (12 points, courbe continue) et coupe ce
  qui dépasse. Il porte un liseré d'un pixel. La fenêtre, rendue non opaque, prend l'ombre de
  cette forme, que macOS recalcule pendant les trois passes qui suivent la pose de la carte.
  L'accueil rend à la fenêtre sa forme ordinaire : opaque, à angles droits, sans liseré.
- **Linux** : la carte garde ses angles droits.

La carte entre en glissant, en 0,24 s, depuis le bord de son côté, juste hors de l'écran, en
déplaçant la fenêtre. Elle ne le fait que si son chemin ne passe sur aucun autre écran : elle
s'y montrerait avant d'entrer. Sinon, ou si le système demande de réduire les animations,
elle paraît à sa place.

## Conséquences

- **Ce que ça coûte** :
  - Une capture plus petite que la carte minimale (208 × 132 points) s'y centre, sur le fond
    de la fenêtre : la carte garde la place de ses boutons.
  - La légende — dimensions, nom du fichier — n'est plus lisible en permanence ; les
    dimensions se lisent au survol. Le nom se retrouve dans la bibliothèque.
  - Pas d'infobulle sur la carte : dans une fenêtre de sa taille, elle la couvrirait. Le
    raccourci de *Copier* et la consigne de glisser deviennent les étiquettes d'accessibilité.
  - Deux appels de plus à AppKit sur la fenêtre principale, à chaque passe : ils ne refont
    rien quand la forme est déjà la bonne.
- **Ce qui reste incertain** :
  - Rien de tout cela n'a été vu sur l'écran du Mac ni sur celui du PC : la forme de la
    vue est vérifiée sur le Mac par un essai AppKit, sur une fenêtre jamais montrée ; l'ombre
    et l'entrée ne l'ont jamais été.
  - Que macOS calcule l'ombre d'une fenêtre dont le contenu est un calque Metal, coupé par le
    calque de sa vue : c'est l'usage d'AppKit, pas une chose vue ici.
- **Ce qui la remettrait en cause** :
  - Une ombre absente ou carrée sous macOS, aux essais d'Yves : on passerait à une fenêtre
    transparente sous macOS seulement, egui dessinant l'ombre.
  - Une transparence fiable sous Windows dans egui-wgpu : l'ombre et les coins pourraient
    alors être les mêmes partout.

## Suites

- Les vignettes empilées (issue #40) reprennent cette carte.
- Amendée par l'[ADR 0033](0033-chaque-vignette-est-une-fenetre-fille-retrouvee-par-son-titre.md) :
  chaque carte vit dans une fenêtre fille, retrouvée par son titre ; la fenêtre principale ne
  porte plus que l'accueil.
