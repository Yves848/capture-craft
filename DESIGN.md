---
name: Capture-Craft
description: L'application de bureau Capture-Craft — toute de nuit, la même sous macOS, Windows et Linux quel que soit leur thème, avec des icônes au trait d'un seul gris, la couleur gardée pour ce qui est choisi et pour les badges des listes, une seule action pleine par fenêtre, et l'accent du système pour ce qu'on capture.
colors:
  nuit-chrome: "#161a2a"
  nuit-toile: "#0b0e17"
  nuit-bloc: "#141826"
  nuit-fenetre: "#1e2438"
  nuit-champ: "#212536"
  nuit-groupe: "#272c3e"
  nuit-filet: "#282c3c"
  nuit-bord_champ: "#343a4e"
  nuit-bord: "#505466"
  nuit-texte: "#ffffff"
  nuit-texte_second: "#98a2bd"
  nuit-texte_eteint: "#59617a"
  nuit-icone: "#c3cbdf"
  nuit-accent: "#1679f6"
  nuit-accent_survol: "#2b86f8"
  nuit-accent_presse: "#0866ed"
  nuit-sur_accent: "#ffffff"
  nuit-principal-haut: "#3b93ff"
  nuit-principal-bas: "#1468ee"
  nuit-choisi: "#2d74dc"
  nuit-bord_du_choisi: "#3b93ff"
  nuit-lien: "#63bdff"
  nuit-reussite: "#61e8b5"
  nuit-erreur: "#ff8a8a"
  fond-haut: "#1d2338"
  fond-milieu: "#131726"
  fond-bas: "#10131f"
  panneau-haut: "#262d45"
  panneau-bas: "#1e2438"
  panneau-bord: "#646a84"
  badge-bleu: "#7cc4ff"
  badge-violet: "#c7a8ff"
  badge-sarcelle: "#6fe0d6"
  badge-menthe: "#7be3b4"
  badge-gris: "#b4bdd3"
  annotation-rouge: "#e5484d"
  annotation-orange: "#f76b15"
  annotation-jaune: "#ffd60a"
  annotation-vert: "#30a46c"
  annotation-bleu: "#0090ff"
  annotation-noir: "#111111"
  annotation-blanc: "#ffffff"
typography:
  macos-body:
    fontFamily: "SF Pro (SFNS, taille optique 17), Inter à défaut"
    fontSize: "13px"
    fontWeight: 400
  macos-heading:
    fontFamily: "SF Pro (SFNS, taille optique 17)"
    fontSize: "17px"
    fontWeight: 590
  windows-body:
    fontFamily: "Segoe UI Variable (taille optique 10,5), Segoe UI, Inter à défaut"
    fontSize: "14px"
    fontWeight: 400
  windows-heading:
    fontFamily: "Segoe UI Variable"
    fontSize: "20px"
    fontWeight: 600
  linux-body:
    fontFamily: "Inter"
    fontSize: "14.67px"
    fontWeight: 400
  linux-heading:
    fontFamily: "Inter Bold"
    fontSize: "20px"
    fontWeight: 700
rounded:
  touche: "5px"
  controle: "8px"
  bouton: "9px"
  rangee: "9px"
  image: "9px"
  pastille: "10px"
  menu: "10px"
  bloc: "12px"
  panneau: "13px"
  fenetre: "14px"
spacing:
  ecart-boutons: "2px"
  air-panneau: "5px"
  entre-panneaux: "8px"
  entre-actions: "10px"
  marge-flottante: "12px"
  entre-groupes: "15px"
  marge-page: "22px"
  marge-grille: "24px"
  rangee: "38px"
  pied: "40px"
  etat: "44px"
  tete: "52px"
components:
  bouton-d-outil:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-icone}"
    rounded: "{rounded.bouton}"
    width: "34px"
    height: "34px"
  bouton-d-outil-choisi:
    backgroundColor: "{colors.nuit-choisi}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.bouton}"
    width: "34px"
    height: "34px"
  bouton-d-outil-principal:
    backgroundColor: "{colors.nuit-principal-bas}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.bouton}"
    height: "34px"
  panneau-flottant:
    backgroundColor: "{colors.panneau-bas}"
    textColor: "{colors.nuit-icone}"
    rounded: "{rounded.panneau}"
    height: "44px"
    padding: "5px"
  pastille-sur-l-ecran:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.pastille}"
    height: "28px"
  bouton-principal:
    backgroundColor: "{colors.nuit-principal-bas}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.controle}"
    height: "30px"
  bouton-secondaire:
    backgroundColor: "{colors.nuit-groupe}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  badge:
    textColor: "{colors.badge-bleu}"
    rounded: "7px"
    size: "26px"
  rangee:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "38px"
  rangee-choisie:
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "38px"
  champ:
    backgroundColor: "{colors.nuit-champ}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  bloc:
    backgroundColor: "{colors.nuit-bloc}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.bloc}"
    padding: "9px 12px"
---

# Design System: Capture-Craft

<!-- impeccable:design-map -->
Name: Capture-Craft
Colors: primary: nuit-choisi #2d74dc; neutral: nuit-chrome #161a2a, nuit-toile #0b0e17, panneau-bas #1e2438; text: nuit-texte #ffffff, nuit-texte_second #98a2bd, nuit-icone #c3cbdf; annotation: annotation-rouge #e5484d (+34 more in the sidecar)
Fonts: SF Pro (macos-body, macos-heading); Segoe UI Variable (windows-body, windows-heading); Inter (linux-body); Inter Bold (linux-heading)
Spacing: ecart-boutons 2px, air-panneau 5px, entre-panneaux 8px, entre-actions 10px, marge-flottante 12px, entre-groupes 15px, marge-page 22px, marge-grille 24px, rangee 38px, pied 40px, etat 44px, tete 52px
Radius: touche 5px, controle 8px, bouton 9px, rangee 9px, image 9px, pastille 10px, menu 10px, bloc 12px, panneau 13px, fenetre 14px
North Star: « De nuit, partout »
Rules:
- The One Night Rule. L'application n'a qu'une palette, `Jetons::NUIT`.
- The Accent Marks The Capture Rule. L'accent du système cerne ce qu'on capture ou annote, rien d'autre.
- The Colour Helps Rule. Dans une barre, la couleur dit une chose, « ceci est choisi » ; ailleurs, un badge teinté aide à viser dans une liste.
- The Contrast Floor Rule. Tout texte vaut au moins 4,5:1 sur son fond.
- The Named Role Rule. Le code des fenêtres ne nomme aucune couleur : il les demande à `apparence::jetons`, et les mesures du système à `apparence::mesures`.
- The One Family Rule. La police du système, deux graisses, ses tailles.
- The Canvas Owns The Window Rule. Le chrome a une hauteur fixe ; tout le reste revient à la toile.
- The Floating Controls Rule. Une barre qui a une tête de fenêtre y vit, sans panneau ; ce qui se pose sur l'image flotte sur un panneau opaque, jamais d'un bord à l'autre.
- The Open Settings Rule. Ce que règle l'outil en main se voit et se prend d'un clic, à découvert ; un menu ne garde que ce qui ne tient pas, et les listes de noms.
- The One Filled Button Rule. Une seule action est pleine par fenêtre : Copier, dans l'éditeur et la bibliothèque ; Capturer une zone, sur l'accueil ; un dialogue, et un tiroir qui mène une tâche à son terme, ont la leur.
- The Drawn Icon Rule. Une icône nouvelle vient de Fluent, en trois tailles, par `scripts/icones/au-trait.py`, et se pose sur un pixel entier ; seul un échantillon de style se dessine dans `app/src/icones.rs` (ADR 0067).
- The Gesture Not Decoration Rule. Au survol, une icône s'éclaircit, du gris au blanc ; elle ne bouge pas, ne grandit pas, ne change pas de teinte.
- The True Pixel Rule. Un rendu se juge à un pixel par point.
Elevation:
- Panneau sur la toile : 0 8px 24px ; sur l'écran figé, 0 14px 44px et 0 2px 12px.
- Dialogue : la forme et l'ombre du système, aux couleurs de la nuit.
- Bandeau, menus : 0 4px 16px ; menus de Windows, 0 8px 16px.
- Capture : 0 18px 48px dans l'éditeur, ombre_capture ; 0 2px 8px dans une grille.
Don't:
- Don't nommer un bleu dans une fenêtre : celui des contrôles est dans `Jetons::NUIT`, celui du système dans `apparence::accent()`.
- Don't donner l'accent du système à un contrôle.
- Don't employer `erreur` pour du texte.
- Don't faire une version claire d'une fenêtre, ni suivre le thème du système.
- Don't imiter les contrôles d'un système : hors des dialogues, la forme est la même partout.
- Don't mettre une seconde action pleine dans une fenêtre, ni un fond ou un contour sous un bouton au repos.
- Don't teinter l'icône d'un outil : les teintes des badges sont pour les listes.
- Don't poser une bande d'un bord à l'autre sur l'image ou sur l'écran figé.
- Don't chercher la police d'un autre système.
- Don't mêler au jeu une icône du système, une police d'icônes ou un glyphe Unicode.
- Don't montrer une icône entre deux tailles, ni retoucher un masque à la main.
- Don't arrondir la capture ni la recadrer pour l'interface, dans l'éditeur.
Map: app/src/apparence.rs
Map: app/src/natif.rs
Map: app/src/flottant.rs
Map: app/src/composants.rs
Map: app/src/formulaire.rs
Map: app/src/chrome.rs
Map: app/src/icones.rs
Map: app/src/icones/masques.rs
Map: app/icones/README.md
Map: app/src/plateforme.rs
Map: app/src/appkit.rs
Map: app/src/appli.rs
Map: app/src/gestionnaire.rs
Map: app/src/reglages.rs
Map: app/src/carte.rs
Map: app/src/chaine.rs
Map: app/src/selection.rs
Map: docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md
Map: docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md
Map: docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md
Map: docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md
Map: docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md
Map: docs/adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md
Map: docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md
Full: .impeccable/design-full.md (read a section when you need its detail)
