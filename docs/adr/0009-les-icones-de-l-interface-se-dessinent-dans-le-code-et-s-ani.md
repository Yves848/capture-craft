# ADR 0009 — Les icônes de l'interface se dessinent dans le code, et s'animent au survol

- **Date** : 2026-11-19
- **Statut** : accepté, amendé par ADR 0063 (les icônes des boutons flottants, des images) et ADR 0067 (un jeu extérieur, sans geste au survol)
- **Portée** : toutes les icônes de l'application — l'éditeur d'abord (`app/src/icones.rs`),
  puis la sélection, la vignette, les épingles et la bibliothèque, quand elles viendront.

## Contexte

L'éditeur de l'issue #6 n'a que des boutons de texte : « Ouvrir… », « Enregistrer »,
« Flèche », « Ligne »… sur deux rangées. Yves, dans l'issue #7, le 2026-11-19 : « Je veux des
icônes (pas les glyphs qu'on voit partout). Idéalement, animé sur le Hover de la souris. »
Les glyphes Unicode (`↗`, `▭`, `✎`) sont donc exclus par la demande elle-même.

L'éditeur est en egui ([ADR 0008](0008-l-interface-s-ecrit-avec-egui.md)) : egui n'a pas de
jeu d'icônes ; il affiche du texte, des images, et ce qu'on trace avec son `Painter`. Le
`Cargo.lock` ne porte ni `resvg` ni `egui_extras` : afficher un SVG est une dépendance à
ajouter.

Deux voies ont été présentées à Yves, qui a choisi le 2026-11-19.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Dessiner chaque icône dans le code**, au trait, avec le `Painter` d'egui | Un jeu propre à Capture-Craft ; chaque partie d'une icône est une coordonnée, donc un geste au survol — la flèche s'allonge, le rectangle s'étire, le masque se pixellise ; net à toute densité d'écran ; aucune dépendance, aucune licence de plus | Le dessin est à faire, et à tenir : 23 icônes, 646 lignes dans `app/src/icones.rs` à leur première version ; une icône nouvelle s'écrit en Rust | **retenue** |
| Une bibliothèque connue — Phosphor ou Lucide, en police ou en SVG | Un dessin éprouvé, cohérent, des centaines d'icônes prêtes : la voie que prendrait une équipe pressée, et la plus sûre pour la qualité du trait | Ce sont les icônes « qu'on voit partout », que l'issue écarte ; le survol n'anime que l'icône entière — zoom, rotation, couleur —, pas ses parties ; une dépendance et une licence de plus à déclarer, et `resvg` pour les SVG | écartée — elle répond à « des icônes », pas à « pas celles qu'on voit partout, animées » |

## Décision

Les icônes de Capture-Craft se dessinent dans le code, au trait, avec le `Painter` d'egui, sur
une grille de 20 unités au trait de 1,5 ; chacune prend l'avancement du survol, de 0 à 1, et
celles des outils, du fichier et de l'historique y font un geste. Aucune police d'icônes,
aucune bibliothèque d'icônes, aucun glyphe Unicode ne s'y substitue.

## Conséquences

- **Ce que ça coûte** : chaque icône nouvelle — la sélection, la vignette, les épingles en
  demanderont — se dessine en Rust, sur la grille, avec son geste ; un dessin venu d'un
  graphiste se retranscrit en coordonnées, il ne s'importe pas.
- **Ce que ça coûte aussi** : la qualité du trait n'est garantie par aucune bibliothèque
  éprouvée. Deux tests de `app/src/icones.rs` tiennent le jeu : chaque icône reste dans son
  carré tout au long de son geste, et chaque icône animée change entre le repos et le survol.
  Ils ne disent rien de la beauté : celle-là se juge à l'œil, sur les captures.
- **Ce que ça ferme** : un thème d'icônes interchangeable, et l'emprunt rapide d'une icône
  manquante à une bibliothèque.
- **Ce qui la remettrait en cause** : un jeu qui ne tient plus — des icônes qui se
  multiplient au point que leur dessin coûte plus que ce que le geste rapporte, ou un trait
  qu'Yves juge, à l'essai, en dessous d'une bibliothèque.
