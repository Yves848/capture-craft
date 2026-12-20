---
name: Capture-Craft
description: L'éditeur d'annotation de Capture-Craft — un panneau flottant bleu nuit à tuiles teintées, le même sous les trois systèmes et les deux thèmes, pour l'éditeur et la sélection ; l'allure et l'accent de chaque système pour le reste, avec des icônes dessinées qui font le geste de leur outil.
colors:
  macos-clair-chrome: "#ffffff"
  macos-clair-toile: "#f6f6f6"
  macos-clair-filet: "#e6e6e6"
  macos-clair-texte: "#272727"
  macos-clair-texte_second: "#808080"
  macos-clair-plateau: "#fbfbfb"
  macos-clair-bord_plateau: "#d6d6d6"
  macos-clair-actif: "#cccccc"
  macos-clair-accent: "#007aff"
  macos-clair-bouton: "#e8e8e8"
  macos-clair-fenetre: "#fbfbfb"
  macos-sombre-chrome: "#1e1e1e"
  macos-sombre-toile: "#282828"
  macos-sombre-filet: "#343434"
  macos-sombre-texte: "#dddddd"
  macos-sombre-texte_second: "#9a9a9a"
  macos-sombre-plateau: "#1c1c1c"
  macos-sombre-bord_plateau: "#333333"
  macos-sombre-actif: "#464646"
  macos-sombre-accent: "#007aff"
  macos-sombre-bouton: "#2e2e2e"
  macos-sombre-fenetre: "#1c1c1c"
  windows-clair-chrome: "#f3f3f3"
  windows-clair-toile: "#eeeeee"
  windows-clair-filet: "#e5e5e5"
  windows-clair-texte: "#1a1a1a"
  windows-clair-texte_second: "#5c5c5c"
  windows-clair-accent: "#0067c0"
  windows-clair-bouton: "#fbfbfb"
  windows-clair-bord_bouton_bas: "#cccccc"
  windows-clair-fenetre: "#ffffff"
  windows-clair-pied_dialogue: "#f3f3f3"
  windows-sombre-chrome: "#202020"
  windows-sombre-toile: "#1c1c1c"
  windows-sombre-filet: "#323232"
  windows-sombre-texte: "#ffffff"
  windows-sombre-texte_second: "#cccccc"
  windows-sombre-accent: "#4cc2ff"
  windows-sombre-sur_accent: "#000000"
  windows-sombre-bouton: "#2d2d2d"
  windows-sombre-fenetre: "#2c2c2c"
  linux-clair-chrome: "#ffffff"
  linux-clair-toile: "#fafafb"
  linux-clair-filet: "#e0e0e1"
  linux-clair-texte: "#333338"
  linux-clair-texte_second: "#75757a"
  linux-clair-actif: "#dbdbdc"
  linux-clair-accent: "#3584e4"
  linux-clair-bouton: "#ebebec"
  linux-sombre-chrome: "#2e2e32"
  linux-sombre-toile: "#222226"
  linux-sombre-filet: "#1d1d21"
  linux-sombre-texte: "#ffffff"
  linux-sombre-texte_second: "#a1a1a3"
  linux-sombre-actif: "#4d4d51"
  linux-sombre-accent: "#3584e4"
  linux-sombre-bouton: "#434347"
  linux-sombre-fenetre: "#36363a"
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
  macos-controle: "7px"
  macos-capsule: "50%"
  macos-menu: "10px"
  macos-fenetre: "22px"
  windows-controle: "4px"
  windows-menu: "8px"
  windows-fenetre: "8px"
  linux-controle: "6px"
  linux-menu: "12px"
  linux-fenetre: "12px"
spacing:
  macos-barre-outils: "52px"
  macos-marge-barre: "8px"
  windows-barre-outils: "48px"
  windows-marge-barre: "10px"
  windows-ecart: "4px"
  linux-barre-outils: "47px"
  linux-marge-barre: "6px"
  linux-ecart: "6px"
components:
  macos-plateau:
    backgroundColor: "{colors.macos-clair-plateau}"
    rounded: "{rounded.macos-capsule}"
    height: "36px"
  macos-outil-actif:
    backgroundColor: "{colors.macos-clair-actif}"
    textColor: "{colors.macos-clair-texte}"
    rounded: "{rounded.macos-capsule}"
    width: "36px"
    height: "28px"
  macos-bouton-principal-de-barre:
    backgroundColor: "{colors.macos-clair-accent}"
    textColor: "#ffffff"
    rounded: "{rounded.macos-capsule}"
    height: "36px"
  windows-bouton-icone:
    backgroundColor: "transparent"
    textColor: "{colors.windows-clair-texte}"
    rounded: "{rounded.windows-controle}"
    width: "36px"
    height: "32px"
  windows-outil-actif:
    backgroundColor: "{colors.windows-clair-accent}"
    textColor: "#ffffff"
    rounded: "{rounded.windows-controle}"
  windows-bouton:
    backgroundColor: "{colors.windows-clair-bouton}"
    textColor: "{colors.windows-clair-texte}"
    rounded: "{rounded.windows-controle}"
    height: "32px"
  linux-bouton-icone:
    backgroundColor: "transparent"
    textColor: "{colors.linux-clair-texte}"
    rounded: "{rounded.linux-controle}"
    width: "34px"
    height: "34px"
  linux-outil-actif:
    backgroundColor: "{colors.linux-clair-actif}"
    textColor: "{colors.linux-clair-texte}"
    rounded: "{rounded.linux-controle}"
  flottant-panneau:
    backgroundColor: "#161a2a"
    textColor: "#ffffff"
    rounded: "15px"
    padding: "8px"
  flottant-bouton:
    backgroundColor: "#262b3c"
    textColor: "#ffffff"
    rounded: "10px"
    width: "38px"
    height: "38px"
  flottant-bouton-principal:
    backgroundColor: "#1679f6"
    textColor: "#ffffff"
    rounded: "10px"
    height: "38px"
  flottant-pastille:
    backgroundColor: "#161a2a"
    textColor: "#ffffff"
    rounded: "10px"
    height: "30px"
---

# Design System: Capture-Craft

<!-- impeccable:design-map -->
Name: Capture-Craft
Colors: primary: macos-clair-accent #007aff; neutral: macos-clair-chrome #ffffff; text: macos-clair-texte #272727; annotation: annotation-rouge #e5484d; primary: macos-sombre-accent #007aff (+60 more in the sidecar)
Fonts: SF Pro (SFNS (macos-body, macos-heading); Segoe UI Variable (taille optique 10 (windows-body); Segoe UI Variable (windows-heading); Inter (linux-body); Inter Bold (linux-heading)
Spacing: macos-barre-outils 52px, macos-marge-barre 8px, windows-barre-outils 48px, windows-marge-barre 10px, windows-ecart 4px, linux-barre-outils 47px, linux-marge-barre 6px, linux-ecart 6px
Radius: macos-controle 7px, macos-capsule 50%, macos-menu 10px, macos-fenetre 22px, windows-controle 4px, windows-menu 8px, windows-fenetre 8px, linux-controle 6px, linux-menu 12px, linux-fenetre 12px
North Star: « Chez soi »
Rules:
- The System Accent Rule. L'accent est celui du système, et c'est la seule couleur
- The Colour Helps Rule. Sur un bouton flottant, la couleur est celle de l'icône, et sa tuile n'en
- The Contrast Floor Rule. Toute paire texte/fond vaut au moins 4,5:1, dans les six jeux.
- The Named Role Rule. Le code des fenêtres ne nomme aucune couleur ni aucune mesure : il
- The One Family Rule. La police du système, deux graisses, ses tailles.
- The Canvas Owns The Window Rule. Le chrome a une hauteur fixe ; tout le reste revient à
- The Floating Controls Rule. L'éditeur et la sélection n'ont pas de bande : un panneau de nuit flotte, à tuiles sans contour.
- The One Filled Button Rule. Un seul contrôle est plein par fenêtre : Copier, écrit en toutes lettres.
- The Drawn Icon Rule. Une icône nouvelle se dessine dans `app/src/icones.rs`, sur la
- The Gesture Not Decoration Rule. Au survol, une icône au trait fait le geste de son outil ; elle
Elevation:
- Dialogue :
- Bandeau :
- Capture : ombre_capture, avec un filet extérieur d'un pixel.
Don't:
- Don't nommer un bleu : l'accent est celui du système, et celui des contrôles flottants est dans `Jetons::NUIT`.
- Don't employer `erreur` pour du texte.
- Don't poser l'allure d'un système sur un autre, hors de l'éditeur et de la sélection : pas de
- Don't chercher la police d'un autre système.
- Don't remplacer une icône dessinée par une icône du système, une police d'icônes ou un
- Don't arrondir la capture ni la recadrer pour l'interface.
Map: app/src/apparence.rs
Map: app/src/natif.rs
Map: app/src/composants.rs
Map: app/src/flottant.rs
Map: app/src/icones.rs
Map: app/src/icones/images.rs
Map: app/icones/README.md
Map: app/src/plateforme.rs
Map: app/src/appli.rs
Map: docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md
Map: docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md
Map: docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md
Map: docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md
Map: docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md
Full: .impeccable/design-full.md (read a section when you need its detail)
