# Product

<!-- impeccable:product-schema 1 -->

Fiche produit pour le travail de design (skill Impeccable, issue #7). Tout ce qui suit vient
de la [spécification](docs/specification.md), qui fait foi, et de la
[synthèse](docs/analyse/synthese.md#réponses-du-brainstorming) ; cette fiche n'ajoute rien.
Elle a été écrite le 2026-11-19, sur le choix d'Yves de la tirer de la spécification.

## Platform

desktop

Une application de bureau pour macOS, Windows 11, et Linux, où la capture demande Hyprland. Son interface
est dessinée par egui ([ADR 0008](docs/adr/0008-l-interface-s-ecrit-avec-egui.md)), pas en
page web. Sous Windows et GNOME, elle prend l'allure du système : ses mesures, sa police, son
accent, ses dialogues ([ADR 0021](docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)).
Sous macOS, où cette imitation sonnait faux, le chrome est fait des contrôles d'AppKit, et
egui ne dessine que le contenu ([ADR 0024](docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)).
L'éditeur et la sélection font exception : des contrôles flottants, les mêmes sous les trois
systèmes, aux teintes et à l'accent du système
([ADR 0058](docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)).

## Users

Yves, analyste, développeur et architecte, sur un Mac et sur un PC Windows, avec des claviers
AZERTY. Il capture, annote et range des captures toutes les semaines, pour quatre usages sans
ordre entre eux : la preuve dans un ticket, le mode opératoire, le document d'analyse ou
d'architecture, la référence gardée sous les yeux.

## Product Purpose

Capturer l'écran, annoter, conserver et retrouver, avec le même outil sous Windows et sous
macOS. Il remplace CleanShot X sur l'un et Snagit sur l'autre. Les deux premiers usages
demandent un chemin court ; les deux suivants, de la tenue et de la mémoire.

## Positioning

Le chemin court — la zone s'annote à sa place sur l'écran figé, et Entrée la copie — posé sur la
mémoire et la cohérence de Snagit : une bibliothèque qui dure, des styles tenus. Le même
outil sur les deux systèmes, ce que Snagit, présent sur les deux, n'est pas.

## Operating Context

- Une capture s'annote d'abord sur l'écran figé, là où elle a été prise (issue #83) ; la vignette
  qui paraissait à la place reste un réglage.
- L'éditeur s'ouvre sur demande, depuis la bibliothèque, la vignette ou sur un fichier ; il
  annote, il ne retouche pas l'image.
- Ce qui sort de l'outil — presse-papiers, fichier exporté — part dans une issue GitLab ou
  GitHub, un courriel, une conversation, un document Markdown.
- Une capture annotée se rouvre, et ses annotations se modifient.

## Capabilities and Constraints

- Annotations prévues : flèche, ligne, rectangle, ellipse, texte, bulle, étape numérotée,
  surligneur, crayon, projecteur, masquage, découpe de bande. L'éditeur actuel en
  pose douze : flèche, ligne, rectangle, ellipse, crayon, surligneur, texte, bulle, masque,
  étape numérotée, projecteur, et la loupe, qui agrandit un détail (issue #44).
- Le rognage, par des poignées dans l'éditeur (issue #83) : le document garde l'image entière
  et dit ce qu'on en montre ; il se pose après les masques.
- Un cadre autour de la capture, enregistré avec elle : sept styles — sans cadre, filet,
  ombre, déchiré, relief, passe-partout (issue #18), et le fond dégradé (issue #44). Il se pose après les masques et ne lit
  pas l'image.
- Un masque détruit l'information : aplat opaque ou mosaïque, jamais un flou. La
  pixelisation, proposée à côté sous son nom, garde la teinte de la zone et ne promet pas
  de détruire ; rien de ce que couvrent un aplat ou une mosaïque ne passe à travers elle
  (issue #20, ADR 0022). Les zones se tracent en rectangle, en ellipse, au lasso ou à main
  levée, et la sélection prend les mêmes formes pour choisir plusieurs annotations.
- Un échec se voit : rien ne rend un résultat plausible et faux.
- Raccourcis : jamais la rangée des chiffres sans ⇧, jamais un symbole décalé, jamais
  Ctrl+Alt sous Windows. Les outils se choisissent par une lettre.
- Un seul rendu des annotations, celui du cœur
  ([ADR 0004](docs/adr/0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)) :
  l'éditeur affiche l'image qu'il rend.
- Pas de compte, pas de nuage, pas d'abonnement. Logiciel libre, `MIT OR Apache-2.0`.

## Brand Commitments

- Le nom : Capture-Craft. La commande : `ccraft`.
- L'interface et les textes sont en français, et tutoient.
- La police Inter est déjà embarquée pour le texte des annotations
  ([ADR 0006](docs/adr/0006-le-texte-des-annotations.md)).
- Les icônes sont dessinées pour Capture-Craft, pas prises d'une bibliothèque, et s'animent
  au survol (issue #7, choix d'Yves du 2026-11-19 ;
  [ADR 0009](docs/adr/0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md)).
- L'allure est celle du système, au niveau de ses propres applications : sur un Mac celle de
  macOS 26, sur un PC celle de Windows 11, sous Linux celle de GNOME, avec leur thème et la
  couleur d'accentuation choisie dans leurs réglages (issue #16 ; choix d'Yves du
  2026-11-19 : l'accent du système, les icônes dessinées gardées). L'originalité se met
  dans les icônes et leur geste, pas dans le chrome. Sur le Mac, le chrome est celui
  d'AppKit, SF Symbols compris (choix d'Yves du 2026-11-20, après l'essai de la 0.2.0 :
  « vrais contrôles natifs »).
- L'éditeur et la sélection vont vers la présentation de l'outil de capture d'Omarchy, la même
  sous les trois systèmes (issue #83, validée par Yves sur le Mac le 2026-12-19 ;
  [ADR 0058](docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)) : des boutons séparés sur la toile, un seul plein, un pointillé autour
  de ce qui sera copié. L'accent reste celui du système. Sur l'écran figé, ces contrôles sont
  translucides ([ADR 0060](docs/adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)).

## Evidence on Hand

- `essai/capture.png` et `essai/capture.json` : une capture d'essai annotée, synthétique —
  « rien de réel ».
- Aucun logo, aucune icône d'application, aucune capture d'utilisateur réel.

## Product Principles

1. Le même outil partout, chez lui partout : mêmes fonctions et mêmes gestes sous macOS et
   sous Windows. L'éditeur et la sélection y ont la même forme ; le reste, l'allure de chacun.
2. Le chemin court d'abord : sortir l'image annotée — la copier, l'exporter — se fait d'un
   geste.
3. L'image de l'utilisateur prime : l'interface s'efface devant la capture.
4. Un échec se voit, et se nomme.
5. Ce qui sort est aplati ; ce qui se garde se rouvre.
