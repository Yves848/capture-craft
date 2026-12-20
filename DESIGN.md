---
name: Capture-Craft
description: L'application de bureau Capture-Craft — toute de nuit, la même sous macOS, Windows et Linux quel que soit leur thème, avec des tuiles à peine teintées, des icônes d'objets en volume, une seule action pleine par fenêtre, et l'accent du système gardé pour ce qu'on capture.
colors:
  nuit-chrome: "#161a2a"
  nuit-toile: "#101422"
  nuit-bloc: "#1d2131"
  nuit-fenetre: "#1b2032"
  nuit-champ: "#262b3c"
  nuit-groupe: "#262b3c"
  nuit-filet: "#373a48"
  nuit-bord_champ: "#3f4455"
  nuit-bord: "#505466"
  nuit-texte: "#ffffff"
  nuit-texte_second: "#bfc7db"
  nuit-texte_eteint: "#6b7288"
  nuit-accent: "#1679f6"
  nuit-accent_survol: "#2b86f8"
  nuit-accent_presse: "#0866ed"
  nuit-sur_accent: "#ffffff"
  nuit-principal-haut: "#248cff"
  nuit-principal-bas: "#0866ed"
  nuit-choisi: "#1f75e0"
  nuit-bord_du_choisi: "#63bdff"
  nuit-lien: "#63bdff"
  nuit-reussite: "#61e8b5"
  nuit-erreur: "#ff8a8a"
  tuile-bleu: "#63bdff"
  tuile-violet: "#c7a8ff"
  tuile-menthe: "#61e8b5"
  tuile-sarcelle: "#63e8de"
  tuile-gris: "#bfc7db"
  tuile-orange: "#ffb547"
  tuile-rouge: "#ff8a8a"
  tuile-jaune: "#ffe066"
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
  apercu: "8px"
  tuile: "10px"
  rangee: "10px"
  pastille: "10px"
  menu: "10px"
  bloc: "12px"
  fenetre: "14px"
  panneau: "15px"
spacing:
  ecart-tuiles: "5px"
  air-panneau: "8px"
  marge-flottante: "12px"
  entre-rangees: "13px"
  marge-fenetre: "14px"
  entre-groupes: "15px"
  marge-page: "22px"
  rangee: "40px"
  pied: "44px"
  tete-macos: "54px"
  tete: "62px"
components:
  flottant-panneau:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.panneau}"
    padding: "8px"
  flottant-bouton:
    backgroundColor: "#262a39"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.tuile}"
    width: "38px"
    height: "38px"
  flottant-bouton-choisi:
    backgroundColor: "#1a437c"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.tuile}"
    width: "38px"
    height: "38px"
  flottant-bouton-principal:
    backgroundColor: "{colors.nuit-accent}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.tuile}"
    height: "38px"
  flottant-pastille:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.pastille}"
    height: "30px"
  bouton-principal:
    backgroundColor: "{colors.nuit-accent}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.controle}"
    height: "30px"
  bouton-secondaire:
    backgroundColor: "{colors.nuit-groupe}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  rangee:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "40px"
  rangee-choisie:
    backgroundColor: "#193968"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "40px"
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
Colors: primary: nuit-accent #1679f6; neutral: nuit-chrome #161a2a, nuit-toile #101422, nuit-bloc #1d2131; text: nuit-texte #ffffff, nuit-texte_second #bfc7db; annotation: annotation-rouge #e5484d (+31 more in the sidecar)
Fonts: SF Pro (macos-body, macos-heading); Segoe UI Variable (windows-body, windows-heading); Inter (linux-body); Inter Bold (linux-heading)
Spacing: ecart-tuiles 5px, air-panneau 8px, marge-flottante 12px, entre-rangees 13px, marge-fenetre 14px, entre-groupes 15px, marge-page 22px, rangee 40px, pied 44px, tete-macos 54px, tete 62px
Radius: touche 5px, controle 8px, apercu 8px, tuile 10px, rangee 10px, pastille 10px, menu 10px, bloc 12px, fenetre 14px, panneau 15px
North Star: « De nuit, partout »
Rules:
- The One Night Rule. L'application n'a qu'une palette, `Jetons::NUIT`.
- The Accent Marks The Capture Rule. L'accent du système cerne ce qu'on capture ou annote, rien d'autre.
- The Colour Helps Rule. La couleur d'une tuile est celle de son icône, dont elle ne prend qu'un voile : elle aide à viser, elle ne dit rien à elle seule.
- The Contrast Floor Rule. Tout texte vaut au moins 4,5:1 sur son fond.
- The Named Role Rule. Le code des fenêtres ne nomme aucune couleur : il les demande à `apparence::jetons`, et les mesures du système à `apparence::mesures`.
- The One Family Rule. La police du système, deux graisses, ses tailles.
- The Canvas Owns The Window Rule. Le chrome a une hauteur fixe ; tout le reste revient à la toile.
- The Floating Controls Rule. L'éditeur et la sélection n'ont pas de bande d'un bord à l'autre : un panneau de nuit flotte sur la toile ou sur l'écran figé, et porte des tuiles sans contour.
- The One Filled Button Rule. Un seul contrôle est plein par fenêtre, l'action principale : Copier, dans l'éditeur et la bibliothèque.
- The Drawn Icon Rule. Une icône nouvelle se dessine dans `app/src/icones.rs`, sur la grille de 20, au trait de 1,5, avec son geste si elle désigne une action (ADR 0009).
- The Gesture Not Decoration Rule. Au survol, une icône au trait fait le geste de son outil ; elle ne tourne pas, ne zoome pas, ne change pas de couleur pour elle-même.
Elevation:
- Panneau flottant : 0 2px 12px ; sur l'écran figé, 0 14px 44px en plus.
- Dialogue : la forme et l'ombre du système, aux couleurs de la nuit.
- Bandeau, menus : 0 4px 16px ; menus de Windows, 0 8px 16px.
- Capture : 0 6px 26px, ombre_capture.
Don't:
- Don't nommer un bleu dans une fenêtre : celui des contrôles est dans `Jetons::NUIT`, celui du système dans `apparence::accent()`.
- Don't donner l'accent du système à un contrôle.
- Don't employer `erreur` pour du texte.
- Don't faire une version claire d'une fenêtre, ni suivre le thème du système.
- Don't imiter les contrôles d'un système : hors des dialogues, la forme est la même partout.
- Don't mettre un second bouton plein dans une fenêtre, ni un contour autour de chaque tuile.
- Don't remettre une bande d'un bord à l'autre dans l'éditeur ou la sélection.
- Don't chercher la police d'un autre système.
- Don't remplacer une icône dessinée par une icône du système, une police d'icônes ou un glyphe Unicode.
- Don't arrondir la capture ni la recadrer pour l'interface, dans l'éditeur.
Map: app/src/apparence.rs
Map: app/src/natif.rs
Map: app/src/flottant.rs
Map: app/src/composants.rs
Map: app/src/formulaire.rs
Map: app/src/chrome.rs
Map: app/src/icones.rs
Map: app/src/icones/images.rs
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
Full: .impeccable/design-full.md (read a section when you need its detail)
