# ADR 0024 — Sous macOS, le chrome est fait de contrôles AppKit, egui garde le contenu

- **Date** : 2026-11-20
- **Statut** : proposé, revu en partie par ADR 0041 (la barre des réglages), ADR 0058 (la barre de l'éditeur) et ADR 0066 (la bibliothèque et l'accueil dessinés)
- **Portée** : l'application sous macOS — `app/src/chrome.rs` (la description du chrome,
  commune), `app/src/appkit.rs` (sa réalisation en AppKit), et chaque fenêtre qui y passe.
  Revient sur l'[ADR 0021](0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)
  **pour macOS seulement**, et sur l'[ADR 0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md)
  pour les icônes de ce chrome. Windows et GNOME gardent l'allure dessinée de l'ADR 0021.

## Contexte

L'ADR 0021 imitait chaque système avec egui : capsules de verre dessinées, mesures et
couleurs relevées sur macOS 27. Elle nommait ce qui la remettrait en cause : « des essais
d'Yves où l'imitation sonne faux ». C'est arrivé le 2026-11-20, sur la 0.2.0 : **sur le Mac**,
tout sonne faux — la fenêtre et sa barre de titre, les boutons et les barres d'outils, le
texte, les polices et les icônes, les couleurs et l'impression d'ensemble. Le PC n'est pas
mis en cause.

Ce qu'aucun relevé ne rattrape : egui rastérise lui-même son texte, sans le rendu de Core
Text ; ses capsules n'ont ni le verre de macOS 26 ni ses reflets ; ses contrôles ne
réagissent pas comme ceux du système (survol, pression, menu de débordement d'une barre
trop étroite, accessibilité). Une imitation plus fine resterait une imitation, et chaque
version de macOS la rendrait un peu plus fausse.

egui reste indispensable ailleurs : la toile de l'éditeur, la grille de la bibliothèque, la
vignette et la sélection sont du contenu, dessiné par l'application dans tous les systèmes,
et testé ainsi ([ADR 0008](0008-l-interface-s-ecrit-avec-egui.md)).

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Les contrôles d'AppKit posés dans les fenêtres d'egui** : `NSToolbar` à la place de la barre dessinée, barre des réglages en accessoire de barre de titre, `NSAlert` en feuille, vues AppKit au-dessus de la vue d'egui là où toute la fenêtre est du chrome ; egui décrit ce chrome à chaque passe, `appkit.rs` le réalise et rend les clics | Les contrôles mêmes de macOS — verre, SF Symbols, Core Text, débordement, accessibilité — sans toucher à la vie des fenêtres ni au contenu ; l'état reste dans le code Rust, unique pour les trois systèmes | Deux réalisations du même chrome à tenir (egui ailleurs, AppKit sous macOS) ; du code `objc2` qui ne se compile que pour macOS et ne se voit que sur le Mac ; la barre latérale reste dessinée, faute de pouvoir loger la vue d'egui dans un `NSSplitView` | **retenue** |
| Une coquille AppKit entière : fenêtres créées par AppKit (`NSSplitViewController`, vraie barre latérale, vraie fenêtre de réglages), egui rendu dans une seule `NSView` par fenêtre | La fidélité complète, barre latérale de verre comprise | Remplacer, sous macOS seulement, ce que font eframe et winit : la vie des fenêtres de `chaine.rs` et toute la saisie transmise à egui (clavier, méthode de saisie, trackpad, glisser-déposer) — deux applications à tenir au lieu d'une | écartée pour l'instant : la plus fidèle, mais elle double la partie la plus fragile du code. À reprendre si la barre latérale dessinée sonne encore faux |
| Le chrome en Swift (AppKit ou SwiftUI), lié au Rust par une interface C | Du code AppKit naturel, les formulaires de SwiftUI pour les réglages | Une deuxième langue, une frontière C à tenir à la main, une étape de construction qui n'existe que sur le Mac ; le dépôt parle déjà à AppKit en Rust, par `objc2` ([ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)) | écartée |
| Corriger l'imitation point par point (ADR 0021) | Un seul code de chrome pour les trois systèmes | Ne répond pas à l'essai : ce qui sonne faux tient au rendu d'egui lui-même, pas à des valeurs | écartée par l'essai d'Yves |

## Décision

Sous macOS, tout ce qu'une application du système montre en contrôles AppKit — barres
d'outils, barres de réglages, champs de recherche, boutons, alertes, et les fenêtres qui
n'ont pas de contenu — est fait de contrôles AppKit, avec les SF Symbols pour icônes ; egui
ne dessine que le contenu. Le chrome se décrit une fois, en données (`chrome.rs`) : egui le
dessine sous Windows et GNOME, AppKit le réalise sous macOS, et les clics reviennent par la
même voie.

## Conséquences

- **Ce que ça coûte** :
  - Tout contrôle nouveau d'une barre se décrit dans `chrome.rs`, puis se réalise deux fois.
  - Une icône du chrome de macOS est un SF Symbol. Ce qu'aucun symbole ne dit (les styles de
    cadre, les épaisseurs) garde l'icône dessinée, rastérisée en image modèle (*template*) —
    sans le geste au survol de l'ADR 0009. Un nom de symbole inconnu du système ne donne
    aucune erreur, le bouton retombe sur l'icône dessinée sans que personne le voie : un
    test, sur le Mac, demande chaque symbole au système.
  - Ce code ne se compile que pour macOS : `cargo check --target aarch64-apple-darwin` le
    vérifie depuis le P720 ; il ne s'exécute que sur le Mac. AppKit n'y fait de fenêtre que
    sur le fil principal, où libtest ne lance aucun test : les essais du chrome relancent
    leur propre exécutable, et tournent avant `main`, sur des fenêtres jamais montrées.
    `scripts/construire-sur-mac.sh` les passe avant chaque version testable. Ce qu'ils ne
    voient pas, c'est l'écran : l'allure se juge à l'essai.
  - egui ne donne pas la fenêtre de macOS de ses fenêtres différées : `appkit.rs` la
    reconnaît à son titre. Introuvable, le chrome retombe sur le dessin d'egui plutôt que de
    laisser une fenêtre sans barre, ou une fermeture attendre une alerte jamais posée.
- **Ce que ça ferme** :
  - L'aperçu des allures hors du Mac (`CAPTURE_CRAFT_SYSTEME=macos`) montre encore le chrome
    dessiné de l'ADR 0021, qui n'est plus celui du Mac : il n'y vaut plus que pour le
    contenu, et pour le repli quand la fenêtre de macOS reste introuvable.
  - Les icônes animées au survol, dans le chrome de macOS.
- **Ce qui la remettrait en cause** :
  - La barre latérale, la vignette ou la sélection, restées dessinées, qui sonneraient faux à
    côté du chrome d'AppKit : on pèserait alors la coquille AppKit entière.
  - Une version d'eframe ou de winit qui monterait autrement la fenêtre de macOS (la barre
    d'outils et les accessoires s'y attachent).

## Suites

- Cette étape : l'éditeur (barre d'outils, barre des réglages, alerte « Enregistrer ? »,
  titre du document), la bibliothèque (barre d'outils et recherche), l'accueil.
- Ensuite, dans cet ordre : la fenêtre des réglages en formulaire AppKit ; la barre des menus
  (ses raccourcis disputent le clavier à egui, ⌘C dans un texte en cours de saisie) ; le
  bandeau de la sélection en panneau du système.
