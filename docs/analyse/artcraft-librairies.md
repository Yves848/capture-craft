# Les librairies d'ArtCraft — construire Capture-Craft avec ?

- **Date :** 2026-11-20 (issue #24)
- **Relevé :** le 2026-11-20, sur `storytold/craft-libs` au commit
  [`e6dbc97`](https://github.com/storytold/craft-libs/tree/e6dbc97ca3744931fe58235d5eff126b2b696098),
  la tête de `main` ce jour-là ; sur les forks d'egui (`storytold/egui`, commit `6d518fc`) et de
  winit (`storytold/winit`, commit `a517b38`) que ce commit épingle ; sur
  `storytold/craft-extensions`. Les compilations ont été faites dans une copie jetable de
  Capture-Craft au commit `3cc4f4c`, hors du dépôt : rien n'a changé dans l'application.
- **Statut :** analyse faite. Trois décisions reviennent à Yves : voir [ce qu'il reste à
  décider](#ce-quil-reste-à-décider).

## En bref

1. **Il n'existe pas de bibliothèque de composants qui uniformise les applications de la
   suite.** ArtCraft partage un dépôt de 199 crates Rust, `craft-libs`, fait pour l'essentiel
   de formats de fichiers. L'interface y tient en un crate, `craft-ui` : des contrôles egui sans
   allure propre. Thèmes, icônes et polices restent dans chaque application ; les huit que
   compare l'audit d'ArtCraft lui-même ont huit thèmes. La « 3D » se limite à des formats et à
   une couche pour la carte graphique : rien qui serve une capture d'écran.
2. **Construire l'interface sur `craft-ui` : non.** Il ne compile pas avec l'egui de
   crates.io. Le prendre, c'est faire tourner toute l'interface de Capture-Craft — fenêtres,
   saisie, rendu — sur les forks d'egui et de winit d'ArtCraft, épinglés à un commit : aucune
   version n'est publiée, la `v0.1.0` qu'annonce le README n'existe pas. Et il n'apporte rien
   que l'application n'ait : ses icônes se dessinent dans le code
   ([ADR 0009](../adr/0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md)),
   son allure suit chaque système
   ([ADR 0021](../adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)).
3. **Deux crates montrent deux faiblesses réelles de l'application.** `craft-dialogs` :
   Capture-Craft ouvre ses dialogues de fichiers en bloquant la boucle d'événements, ce qui
   peut faire tomber une application sous macOS. `craft-atomic` : Capture-Craft écrit ses
   fichiers sans les forcer jusqu'au disque. Ma recommandation : corriger les deux dans
   l'application, sur le principe de ces crates, sans en dépendre (A-23, A-24).
4. **Les forks sont à garder en réserve pour A-16**, les accents par touches mortes : celui
   de winit porte des correctifs de la saisie sous macOS et Windows. À n'essayer que si les
   essais d'Yves montrent un défaut.

## Ce qu'ArtCraft partage

### `craft-libs`

Un monodépôt Cargo de 199 crates, sous `MIT OR Apache-2.0`, que chaque application de la suite
prend par Git. Le README le dit sans détour : `craft-ui` fournit de petits composants egui
« with application-supplied styles » ; « complete themes, localization and command handling
remain in each application. No icons, fonts or application engines are bundled. » Le seul
élément de thème partagé, `WidgetPalette`, applique cinq couleurs aux cinq états des contrôles
d'egui ; l'[audit des thèmes](https://github.com/storytold/craft-libs/blob/e6dbc97ca3744931fe58235d5eff126b2b696098/docs/theme-infrastructure.md)
d'ArtCraft compare les huit thèmes de PhotoCraft, VectorCraft, DesignCraft, WordCraft, PdfCraft,
LightCraft, FilmCraft et EffectCraft, et conclut qu'il n'y en a pas un qui puisse remplacer les
autres.

Les crates qui touchent à une application comme Capture-Craft :

| Crate | Ce qu'il fait | Ce qu'a Capture-Craft | Pour Capture-Craft |
|---|---|---|---|
| `craft-ui` | Boutons-icônes, onglets, barres d'outils qui se replient, panneaux ancrables, réglages d'impression, `WidgetPalette` | Ses contrôles aux trois allures (`app/src/composants.rs`, ADR 0021), ses icônes animées (ADR 0009) | non — et il impose les forks |
| `craft-window` | Décide qui dessine le cadre de la fenêtre, le système ou l'application, de la même façon dans toute la suite | macOS : la barre fondue, le même résultat ; Windows : le cadre du système, teinté, quand la suite dessine le sien (`app/src/plateforme.rs`) | non |
| `craft-dialogs` | Dialogues de fichiers qui ne bloquent jamais la boucle d'événements | Quatre `rfd::FileDialog` bloquants | **le principe** (A-23) |
| `craft-atomic` | Écriture atomique et durable, nouvelles tentatives quand Windows tient le fichier | Fichier voisin puis renommage, sans passage par le disque | **le principe** (A-24) |
| `craft-i18n` | Traductions sur catalogues, pluriels, nombres de chaque région | Interface en français, textes écrits dans le code | seulement si l'anglais est décidé — D4 de l'[analyse de #13](artcraft.md#ce-quil-reste-à-décider) |
| `craft-platform` | Sous Linux, suit le thème du bureau par le portail XDG | Lit GNOME par `gsettings` au lancement (`app/src/natif.rs`) | non : Linux n'a pas encore la capture |
| `craft-geom` | Géométrie du rognage : redressement, proportions, poignées | Écrit sans elle (issue #83) : une zone droite en pixels entiers, sans redressement | à regarder si le redressement est demandé |
| `craft-keymap`, `craft-menu`, `craft-quit`, `craft-settings`, `craft-ipc` | Raccourcis de l'application, barre des menus de macOS, fermeture, réglages en TOML, dialogue entre applications de la suite | Un raccourci global, une icône de notification, une configuration en un seul JSON ([ADR 0019](../adr/0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)) | non |

Les quelque 180 autres crates lisent et écrivent des formats : PSD, PDF, DOCX, DWG, EXR, images
RAW, audio, vidéo, courrier. Capture-Craft ne lit et n'écrit que du PNG. La gestion des couleurs
(`craft-cms`) ne lui manque pas non plus : la capture demande déjà le sRGB à ScreenCaptureKit,
quel que soit l'écran (`app/src/capture/macos.rs`).

### La 3D

`craft-mesh` (STL, OBJ, glTF, FBX…), `craft-usd`, `craft-materialx`, `craft-prc`,
`craft-texture`, `craft-gpu` et ses fournisseurs : des formats et une abstraction de la carte
graphique, pour TextureCraft et MaterialCraft. Rien pour une capture d'écran.

### Les thèmes installables

[`craft-extensions`](https://github.com/storytold/craft-extensions) prévoit des thèmes, des
modules et des ressources partagés par toutes les applications de la suite. Son README le dit
« provisional and early » : aucune application ni le lanceur ne s'en servent, et l'API
changera. Il n'y a rien à adopter.

## Ce que montre la compilation

Méthode : une copie de Capture-Craft au commit `3cc4f4c`, où `app/Cargo.toml` reçoit neuf
crates de `craft-libs` épinglés au commit `e6dbc97` — `craft-ui`, `-dialogs`, `-atomic`,
`-window`, `-platform`, `-geom`, `-i18n`, `-keymap`, `-quit`. Puis `cargo check` de
l'application pour Linux, Windows et macOS (Apple Silicon), et `cargo test --workspace` sous
Linux. Compiler n'est pas lancer : rien n'a tourné à l'écran, ni sur le Mac ni sur le PC.

| Essai | Résultat |
|---|---|
| Les neuf crates, l'egui de crates.io | `craft-ui` ne compile pas, sur aucun des trois systèmes : cinq erreurs, toutes sur des API qu'a seul le fork d'egui — `egui::ime_context`, `IMEOutput::new`, `IMEOutput.owner`, `Style::right_to_left` |
| Huit crates, sans `craft-ui`, l'egui de crates.io | compile sur les trois systèmes |
| Les neuf crates, les forks d'egui et de winit en `[patch.crates-io]` à la racine | compile sur les trois systèmes, code de l'application compris, sans retouche ; les 307 tests du dépôt passent sous Linux |
| La résolution des versions | `craft-i18n` exige icu `~2.3` ; le `Cargo.lock` a icu 2.4, que tire eframe par `url`. Cargo ne redescend pas seul : il faut refaire le verrou, et icu reste ensuite tenu en 2.3 pour toute l'application |
| Les licences | 23 paquets de plus, tous sous des licences qu'admettent déjà `scripts/verifier.sh` et `distribution/about.toml` : MIT, Apache-2.0, ISC, Unicode-3.0 |
| Les doublons | `rfd` deux fois : la 0.17 par `craft-dialogs`, la 0.18 par l'application |

### Ce que coûte le fork

`craft-ui` contredit ici le plan de migration de `craft-libs` lui-même : « craft-ui's production
manifest must remain compatible with stock egui 0.37.0 », pour qu'une API propre au fork — il
cite `Style::right_to_left` — ne fuie pas dans un crate partagé
([`docs/egui-037-migration-plan.md`](https://github.com/storytold/craft-libs/blob/e6dbc97ca3744931fe58235d5eff126b2b696098/docs/egui-037-migration-plan.md),
§ 5.2). Au commit relevé, elle a fui.

Un `[patch]` ne passe pas d'une dépendance à l'application qui la prend : c'est à la racine de
Capture-Craft qu'il faudrait remplacer egui, eframe, egui-winit, egui-wgpu et winit par les
forks. On ne confierait donc pas aux forks les seuls contrôles empruntés, mais toute la fenêtre,
la saisie et le rendu de l'application.

Ces forks sont tenus avec soin : chacun a sa table de correctifs, avec leur source et la
condition de leur retrait. Mais ils bougent. Le fork d'egui annonce lui-même des « local
migration follow-ups (not yet committed) », et son propre manifeste prend winit sur une
branche du compte d'un contributeur, `aiongg/winit`, là où `craft-libs` l'épingle sur
`storytold/winit`.

### Pas de version à épingler

Le README de `craft-libs` présente une première version, `v0.1.0`, et donne le manifeste qui la
prend par son tag. Au 2026-11-20, le dépôt n'a **aucun tag** (`git ls-remote`), **aucune
release** (l'API de GitHub rend une liste vide), et la page de la release `v0.1.0` répond 404.
Le manifeste du README ne se résout pas. Reste à épingler un commit de `main`, qui a reçu plus
de 600 fusions du 13 au 20 novembre, dont sept sur `craft-ui`. Cette version annoncée visait
d'ailleurs egui 0.36 ; `main`, comme Capture-Craft, est en 0.37.

## Ce qui vaut d'être pris : deux principes

### Les dialogues de fichiers (A-23)

Capture-Craft ouvre ses dialogues par `rfd::FileDialog`, qui bloque, sans fenêtre parente,
au milieu du traitement d'une image d'egui : Ouvrir, Enregistrer et Exporter
(`app/src/appli.rs:295`, `:316`, `:400`), le logo du filigrane (`app/src/reglages.rs:233`).
Sous macOS, l'appel fait tourner la boucle modale d'AppKit à l'intérieur du gestionnaire
d'événements de winit.

Le [README de `craft-dialogs`](https://github.com/storytold/craft-libs/blob/e6dbc97ca3744931fe58235d5eff126b2b696098/crates/dialogs/README.md)
dit la suite. Un événement qui arrive pendant ce temps — un fichier glissé du Finder et tenu
au-dessus de la fenêtre, le panneau qu'on redimensionne — entre une seconde fois dans le
gestionnaire. winit panique, la panique ne peut pas traverser AppKit, et l'application
s'arrête net. La garde qui panique est bien dans le winit 0.30.13 de Capture-Craft
(`src/platform_impl/macos/event_handler.rs:135`) — et aussi dans le fork d'ArtCraft : c'est la
façon d'ouvrir le dialogue qui évite la panne, pas winit.

- **Mesuré depuis, le 2026-12-18 : la panne ne se produit pas** avec le winit 0.30.13 de
  Capture-Craft, sous macOS 27. Un banc a ouvert le vrai `NSOpenPanel` au milieu d'un événement
  de winit, puis a envoyé à la fenêtre le survol d'un fichier. winit l'a mis en file, pour le
  seul mode par défaut de la boucle, que le panneau modal ne sert pas ; il l'a livré une fois le
  dialogue fermé, sans paniquer. Le survol était envoyé par programme : un vrai glisser depuis
  le Finder n'a pas été essayé.
- **Ce qui restait vrai :** l'application se figeait tant que le dialogue était ouvert, et il
  n'était attaché à aucune fenêtre. C'est ce qu'A-23 corrige.
- **Ce qu'on aurait perdu :** les annotations non enregistrées.
- **Le geste qui la déclencherait** n'a rien d'exotique : l'éditeur accepte les images qu'on
  y glisse (`app/src/appli.rs:600`).

Le remède proposé alors : ne jamais ouvrir de dialogue au milieu du traitement d'un événement. On le
demande, il s'ouvre sans boucle modale, la réponse se lit à une image suivante. C'est ce que
fait `craft-dialogs`. Le `rfd` que l'application a déjà le permet aussi : ses dialogues
asynchrones s'ouvrent sous macOS en feuille, par `beginSheetModalForWindow`, sans boucle
modale. Il faut leur donner la fenêtre parente : sans elle, `rfd` prend la fenêtre principale
de l'application — dans une application qui garde des fenêtres cachées, pas forcément la
bonne —, et retombe sur la boucle modale s'il n'en trouve aucune. Ma recommandation :
confirmer la panne sur le Mac, puis passer les quatre dialogues à ce modèle, avec le `rfd` de
l'application. `craft-dialogs` reste la référence de la
file d'attente et des réponses différées, et un recours si la version maison accroche.

**Fait, autrement sur un point** (`app/src/dialogues.rs`) : huit dialogues, et non quatre. Sous
macOS, AppKit est appelé directement, sans `rfd` : un dialogue demandé par le menu de l'icône ou
une carte n'a pas de fenêtre où s'attacher, et `rfd` en aurait pris une au hasard.

### L'écriture sur le disque (A-24)

Toutes les écritures de l'application passent par `fichiers::ecrire`
(`app/src/fichiers.rs:260`) : bibliothèque, documents, exports, configuration. Elle écrit dans
un fichier voisin puis le renomme, si bien qu'une écriture interrompue ne remplace pas le bon
fichier par un fichier à moitié écrit. Il lui manque deux choses que
[`craft-atomic`](https://github.com/storytold/craft-libs/blob/e6dbc97ca3744931fe58235d5eff126b2b696098/crates/atomic/README.md)
fait :

- **Forcer le contenu jusqu'au disque avant de renommer.** Sans cela, une coupure de courant
  ou un arrêt du système juste après un enregistrement peut laisser, sous le bon nom, un
  fichier vide ou faux — sans que rien ne l'ait signalé. C'est la panne silencieuse de cette
  analyse. `ccraft` le fait déjà, par `File::sync_all` (`cli/src/main.rs:212`) ; sous macOS, la
  bibliothèque standard de Rust y emploie `F_FULLFSYNC`, qui vide aussi le cache du disque.
  L'application ne le fait pas.
- **Réessayer le renommage sous Windows.** Un antivirus, l'indexeur ou OneDrive — le dossier
  Images de Windows 11 y est souvent synchronisé — tiennent un instant le fichier qu'on vient
  d'écrire, et le renommage échoue en « accès refusé ». Cette panne-là se voit : l'éditeur dit
  « Impossible d'enregistrer » et garde le document.

Le remède tient dans `fichiers::ecrire`, sans dépendance : `sync_all` avant le renommage,
comme `ccraft`, et quelques nouvelles tentatives sur un refus d'accès sous Windows.

## Les forks et les accents (A-16)

ADR 0008 fait des accents par touches mortes, s'ils sont inutilisables sous egui, une raison de
quitter egui. Leur essai est dû depuis l'issue #6 (A-16). Les forks d'ArtCraft offrent une
voie intermédiaire, à ne prendre que si l'essai échoue :

- le fork de winit corrige le passage du texte sous macOS (W6 : le texte composé,
  `NSTextInputClient` ; W7 ; W22 : les accents par appui long) et sous Windows (W18, W19) ;
- celui d'egui n'interrompt plus la composition quand on redonne le focus au champ qui l'a
  déjà (E6), et supprime exactement ce que la méthode de saisie remplace (E21).

Aucun ne parle des touches mortes d'un clavier AZERTY : c'est une piste, pas une réponse. Si
l'essai d'A-16 échoue, la prochaine étape serait une version testable à part, sur les forks,
avant de rouvrir l'ADR 0008. L'application compile et passe ses tests sur ces forks sans
retouche.

## Ce qu'il reste à décider

Toutes reviennent à Yves. Ma recommandation suit chacune.

| | Décision | Recommandation |
|---|---|---|
| **D1** | Construire l'interface sur `craft-ui` et les forks d'ArtCraft | **Non.** La suite n'a pas d'allure commune à rejoindre, et rien de ce que le lanceur exige d'une application tierce ne porte sur l'interface ([analyse de #13](artcraft.md#ce-que-le-lanceur-exige-dune-application-tierce)). À revoir si `craft-libs` publie des versions que l'egui de crates.io compile |
| **D2** | Corriger les dialogues et l'écriture (A-23, A-24) | **Oui, dans l'application**, sur le principe de `craft-dialogs` et de `craft-atomic`, sans les prendre comme dépendances. A-23 après confirmation sur le Mac |
| **D3** | Les forks pour les accents (A-16) | **Pas avant l'essai.** S'il échoue, une version testable sur les forks, avant toute autre voie |

## Ce que cette analyse n'a pas fait

- **Rien n'a été lancé à l'écran** : les compilations et les tests vont jusqu'au code, pas
  jusqu'au comportement. Les forks n'ont pas été essayés sur la saisie des accents.
- **La panne des dialogues n'est pas reproduite.** Elle est décrite par ArtCraft ; un banc sur
  le Mac, le 2026-12-18, ne l'a pas produite ([A-23](#les-dialogues-de-fichiers-a-23)).
- **Le code de `craft-ui` n'a pas été jugé** au-delà de ses README, de ses documents et de sa
  compilation.
- **Aucun contact avec ArtCraft**, ni au sujet du tag absent, ni à celui de l'API du fork qui
  a fui dans `craft-ui`.
