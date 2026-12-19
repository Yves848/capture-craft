# Proposition — Capture-Craft

- **Date :** 2026-11-18 (issue #1)
- **Statut :** le produit est décidé — brainstorming du 2026-11-18, dont les réponses sont
  dans la [synthèse](analyse/synthese.md#réponses-du-brainstorming) et les conséquences dans
  la [spécification](specification.md). **L'architecture reste une recommandation**, à
  éprouver par un prototype.
- **S'appuie sur :** la [synthèse](analyse/synthese.md), elle-même fondée sur les analyses de
  [CleanShot X](analyse/cleanshot-x.md) et de [Snagit](analyse/snagit.md).
- **Supposait retenues** les recommandations des
  [questions du brainstorming](analyse/synthese.md#questions-pour-le-brainstorming) : elles
  l'ont toutes été. Les passages que les réponses ont changés sont marqués *Décidé*.

## L'idée en une phrase

**Le chemin court de CleanShot X, posé sur la mémoire et la cohérence de Snagit — le même
outil sous Windows et sous macOS, sans compte, sans nuage, et pilotable par un script.**

## Ce que l'outil est, et ce qu'il refuse d'être

| Il est | Il refuse d'être |
|---|---|
| Un outil de capture d'images fixes, d'annotation et de conservation | Un enregistreur ou un monteur vidéo |
| Le même sur toutes les plateformes : fonctions, format, réglages | Deux applications sous un même nom |
| Local : des fichiers ordinaires dans un dossier | Un service, un compte, un abonnement |
| Pilotable : une ligne de commande qui rend un résultat | Une boîte fermée qu'on ne lance qu'à la main |
| Sobre : peu d'outils, de bons défauts, des styles tenus | Un éditeur d'images généraliste |

## Le parcours

```mermaid
flowchart LR
    R[Raccourci<br/>ou commande] --> G[Écrans gelés]
    G --> S[Sélection<br/>zone · fenêtre · écran · texte]
    S --> V[Vignette]
    S -->|mode texte| T[Texte dans le<br/>presse-papiers]
    V --> C[Copier · glisser-déposer]
    V --> P[Épingler]
    V --> E[Éditeur]
    V --> D[Destination]
    S --> B[(Bibliothèque)]
    E --> B
```

1. **Un raccourci gèle les écrans.** L'outil capture tous les écrans d'abord, puis affiche
   ces images figées : la sélection se fait sur ce qui était à l'écran à l'instant du
   raccourci. Un menu ouvert ou une infobulle sont saisis sans mode spécial.
2. **La sélection choisit le mode.** Zone par défaut ; une lettre bascule vers fenêtre, écran
   entier, texte ou dernière zone. Réticule, loupe et dimensions accompagnent le pointeur.
3. **La vignette apparaît**, et la capture est **déjà dans la bibliothèque**, avec sa
   provenance. De la vignette : copier, glisser-déposer, épingler, annoter, envoyer.
4. **L'éditeur ne s'ouvre que si on le demande** — ou si le préréglage utilisé le veut.

## Périmètre proposé

Trois paliers. L'ordre à l'intérieur du premier se discute ; la frontière entre les trois est
ce que le brainstorming doit confirmer.

***Décidé :* le socle ci-dessous est la première version.** Pour ce qui vient ensuite, la
[spécification](specification.md#4-périmètre) fait foi : elle garde « ensuite » la capture
défilante manuelle, les destinations et la capture sous Linux, et renvoie le reste —
habillage, mesure, assemblage — à plus tard, la séance ne l'ayant pas placé.

### Le socle — ce sans quoi l'outil ne remplace aucun des deux

| Fonction | Vient de | Remarque |
|---|---|---|
| Capture zone, fenêtre, écran entier, sur plusieurs écrans | les deux | |
| Écrans gelés, réticule, loupe, dimensions exactes | CleanShot X, Snagit | le gel remplace la capture de menus |
| Tout-en-un : un raccourci, le mode choisi dans la sélection | les deux | |
| Vignette : copier, enregistrer, glisser-déposer, épingler, annoter | CleanShot X | le glisser-déposer est le point technique le plus incertain |
| Image épinglée, opacité, mode traversé par les clics | CleanShot X | |
| Texte reconnu en mode de capture | CleanShot X | moteur du système, voir [Architecture](#architecture-proposée) |
| Éditeur : flèche, ligne, rectangle, ellipse, texte, bulle, étape, surligneur, crayon, projecteur, masquage, rognage, découpe de bande | les deux | |
| Styles enregistrés et thèmes | Snagit | un thème par défaut, soigné |
| Bibliothèque permanente, provenance automatique, recherche sur le texte reconnu | Snagit | des fichiers lisibles sans l'outil |
| Préréglages de capture, chacun avec son raccourci | Snagit | |
| Ligne de commande qui rend le chemin produit et un code de retour | ni l'un ni l'autre | |
| Masquage assisté : adresses IP, courriels, jetons, numéros, par motifs | Snagit | sur le texte reconnu |

### Ensuite — utile, et sans surprise technique une fois le socle en place

- Capture défilante **manuelle** : l'utilisateur fait défiler, l'outil assemble.
- Destinations décrites par l'utilisateur : dossier de projet, coffre Obsidian, issue GitLab,
  commande au choix.
- Collage en Markdown : l'image rangée au bon endroit, le lien dans le presse-papiers.
- Assemblage de plusieurs captures ; habillage (fond, marges, ombre).
- Outils de mesure — règle, distance entre deux éléments.
- La capture sous Linux — ***faite***, sous Hyprland ([ADR 0057](adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)).

### Plus tard, ou jamais — à décider quand le reste sera en main

- Enregistrement court en GIF ou MP4, sans montage.
- Capture défilante automatique.
- Déplacer les éléments d'une capture, éditer le texte de l'image, simplifier.
- Mode opératoire enregistré (*Step Capture*).
- Détection des visages pour le masquage.

**Hors périmètre, sans appel :** nuage propre, comptes, montage vidéo, transcription.

## Architecture proposée

### Le principe qui tient tout le reste

**Tout ce qui n'a pas besoin du système d'exploitation vit dans un cœur qui n'en dépend
pas.** Le modèle d'une capture annotée, son rendu, l'assemblage défilant, la détection des
motifs à masquer, la bibliothèque : du Rust pur, qui se compile et se teste à l'identique
sous Linux, Windows et macOS.

Ce n'est pas une élégance. La machine de développement est sous Linux ; ni CleanShot X ni
Snagit n'y tournent, et la capture d'écran de Windows et de macOS non plus. **Ce qui vit
dans le cœur est vérifiable ici ; ce qui vit dans la couche système ne l'est que sur tes
machines.** La frontière entre les deux est donc la frontière entre ce qui est prouvé et ce
qui est supposé — autant qu'elle passe le plus loin possible.

### Les pièces

```mermaid
flowchart TB
    subgraph Interfaces
        APP[Application<br/>sélection · vignette · épingles · éditeur · bibliothèque]
        CLI[Ligne de commande]
    end
    subgraph Coeur["Cœur — aucune dépendance système"]
        DOC[Document<br/>image · annotations · styles]
        RENDU[Rendu]
        BIB[Bibliothèque<br/>fichiers · index · recherche]
        ALGO[Assemblage défilant<br/>motifs à masquer]
    end
    subgraph Systeme["Couche système — un contrat, une réalisation par plateforme"]
        CAP[Capture · fenêtres]
        OCR[Texte reconnu]
        PP[Presse-papiers · glisser-déposer]
        RAC[Raccourcis · zone de notification]
        AUT[Autorisations]
    end
    APP --> Coeur
    CLI --> Coeur
    CLI -.->|demande une capture| APP
    APP --> Systeme
    Systeme --> MAC[macOS]
    Systeme --> WIN[Windows]
    Systeme --> LIN[Linux]
    Systeme --> FACT[Factice, pour les tests]
```

| Pièce | Rôle | Vérifiable sous Linux |
|---|---|---|
| **Cœur** | Modèle du document, rendu, styles et thèmes, assemblage, motifs à masquer, nommage des fichiers | oui, en entier |
| **Bibliothèque** | Fichiers, provenance, index reconstructible, recherche | oui, en entier |
| **Couche système** | Un contrat par capacité — capturer, lister les fenêtres, reconnaître du texte, presse-papiers, raccourcis, autorisations — et une réalisation par plateforme, plus une factice | le contrat et la factice ; **pas** les réalisations Windows et macOS |
| **Application** | Les fenêtres : sélection, vignette, épingles, éditeur, bibliothèque, réglages | oui, hors capture |
| **Ligne de commande** | Rendu, export, recherche, sans interface ; demande une capture à l'application quand il en faut une | oui |

### Un seul rendu

**Ce que l'éditeur affiche et ce que l'export écrit sortent du même code.** Le cœur dessine
le document ; l'éditeur affiche ce dessin et n'ajoute que ses poignées de sélection.

L'autre voie — laisser la boîte à outils graphique dessiner les annotations à l'écran, et
réécrire ce dessin pour l'export — fait vivre deux rendus côte à côte. Ils divergent d'un
pixel, puis d'une épaisseur de trait, sans qu'aucun test ne le voie : l'utilisateur annote
une image et en exporte une autre. Un seul rendu, sur processeur et sans carte graphique, se
teste par comparaison d'images et ferme cette panne par construction.

Deux conséquences assumées : le rendu sur processeur est plus lent qu'un rendu sur carte
graphique — il faudra ne redessiner que la partie visible, à l'échelle affichée — ; et la
police des annotations est **embarquée dans l'outil**, pour que le même document donne la
même image sur toutes les machines.

### Les choix structurants, et ma recommandation

Chacun deviendra un ADR une fois tranché ; l'[ADR 0002](adr/0002-architecture.md) les
recense. Ces recommandations viennent de la lecture de la documentation et du code des
bibliothèques, **pas d'un prototype** : la première suite à donner est précisément de les
éprouver (voir [Suites](#suites)).

#### 1. La boîte à outils graphique

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Avis |
|---|---|---|---|
| **egui / eframe** | Rust pur, un seul moteur de rendu sur les trois systèmes ; plusieurs fenêtres transparentes, sans bordure, au premier plan, traversables par les clics — les réglages existent dans son code, version 0.37.0 — ; le dessin libre sur une surface est son usage naturel ; une bibliothèque d'essais d'interface, `egui_kittest` | N'a pas l'allure d'une application du système ; mise en page de texte limitée ; accessibilité partielle | **recommandée** |
| **Tauri 2** (interface web) | La meilleure saisie de texte et la meilleure accessibilité ; empaquetage et mise à jour mûrs ; une interface soignée s'y écrit vite | Trois moteurs web différents à contenter ; le rendu des annotations se ferait en JavaScript, donc **deux rendus** — ou le cœur compilé en WebAssembly pour n'en garder qu'un ; un auteur d'outil de capture sous Tauri a mesuré 5 à 15 ms par aperçu de 100 × 100 pixels et conclu que le natif convenait mieux | écartée, mais c'est l'option tentante |
| **GPUI** | Rapide ; c'est le choix de Cap, enregistreur d'écran libre, qui a quitté Tauri pour lui | Pas de version publiée utilisable : on épingle une révision du dépôt de Zed, ou une bifurcation ; Cap documente des contournements pour le niveau des fenêtres et la barre de menus, et une première compilation de 11 minutes | écartée : une dépendance qu'on porte soi-même |
| **Slint, Iced** | Déclaratifs, propres | La surface de dessin libre y est le parent pauvre ; Iced n'a pas d'accessibilité et publie une fois l'an | écartées |
| **Une interface native par système** | La meilleure sensation sur chaque plateforme | Deux applications à écrire, dont aucune ne tourne sur la machine de développement : c'est Snagit | écartée : contredit l'objet du projet |

Tauri est l'option que quelqu'un de compétent aurait pu retenir. Ce qui la fait perdre ici
n'est pas la performance : c'est qu'elle met le rendu des annotations du mauvais côté de la
frontière, là où le cœur ne peut plus le garantir.

**Ce qui renverserait cette recommandation :** si le glisser-déposer depuis la vignette vers
une autre application, ou la saisie des accents par touches mortes, se révèlent inutilisables
sous egui. Ce sont les deux premières choses à éprouver. Pour le glisser-déposer, egui ne
fournit rien ; une bibliothèque à part, `drag`, se donne ce seul objet — je ne l'ai pas
essayée.

#### 2. La capture

| Système | Recommandation | Pourquoi pas l'alternative |
|---|---|---|
| **macOS** | ScreenCaptureKit, par les liaisons brutes `objc2-screen-capture-kit`, derrière notre propre contrat | `xcap`, la bibliothèque multiplateforme la plus répandue, repose encore sur une interface qu'Apple a déclarée obsolète dans macOS 15, et qu'un fil du forum développeurs d'Apple dit rendre une image grise sur macOS 27. `screencapturekit` est plus confortable mais exige Xcode et Swift pour se compiler : il ne se contrôle plus depuis Linux |
| **Windows** | Windows Graphics Capture, par `windows-capture` | La bordure jaune de capture ne se retire qu'à partir de Windows 11 ; sous Windows 10 il aurait fallu un second chemin, la duplication de bureau. ***Décidé :* Windows 11 seulement**, donc un seul chemin |
| **Linux** | Portail de bureau et PipeWire, plus tard. ***Décidé :* Hyprland et `grim`** ([ADR 0057](adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)) | Wayland ne donne ni coordonnées globales ni fenêtre au-dessus de tout : la sélection gelée ne s'y fait pas comme ailleurs |

Aucune bibliothèque multiplateforme ne fait le travail : on écrit un contrat à nous, et une
réalisation mince par système.

#### 3. Le texte reconnu

**Le moteur du système** : Vision sous macOS, `Windows.Media.Ocr` sous Windows. Rien à
embarquer, rien à télécharger, aucune licence qui expire — ce qui est arrivé à Snagit le
1ᵉʳ mai 2026.

Le prix : la qualité de reconnaissance diffère d'un système à l'autre, et c'est la seule
entorse à « le même outil partout ». Pour qu'elle ne se propage pas, **le texte est reconnu
une fois, à la capture, et conservé avec elle** : la recherche dans la bibliothèque donne
alors le même résultat sur toutes les machines. Sous Linux, il n'existe pas de moteur du
système — ***décidé :*** Tesseract, s'il est installé — ; le candidat en Rust pur, `ocrs`, se dit lui-même en aperçu et ne lit que l'alphabet
latin.

#### 4. Le format et la bibliothèque

- **Ce qui se voit et se partage** : un PNG aplati, au nom lisible, dans un dossier ordinaire.
- **Ce qui permet de reprendre l'édition** : l'image d'origine et la description des
  annotations, rangées à part.
- **L'index de recherche** se reconstruit à partir des fichiers. Il n'est jamais la source.

Le format éditable sera documenté dans le dépôt. Sa forme exacte — un fichier-conteneur, ou
des fichiers voisins — reste à trancher.

#### 5. La ligne de commande

Elle rend ce que le schéma d'URL de CleanShot X ne rend pas : le chemin du fichier produit,
une description en JSON, un code de retour.

Pour capturer, **elle demande à l'application déjà lancée**, et ne capture pas elle-même.
Sous macOS, l'autorisation d'enregistrer l'écran se donne à une application, pas à un
exécutable nu : depuis macOS 26.1, ces derniers n'apparaissent même plus dans la liste des
réglages. Rendu, export et recherche, eux, se passent d'application.

#### 6. Les raccourcis

Le problème n'est pas théorique : la bibliothèque de raccourcis globaux la plus répandue,
`global-hotkey`, traduit une même touche **par sa position sous macOS et par son étiquette
sous Windows**. Sur un clavier AZERTY, un raccourci défini une fois tombe donc sur deux
touches différentes selon le système.

Principes proposés :

- **Un seul raccourci global par défaut**, le tout-en-un. Les modes sont des lettres tapées
  *dans* la sélection, où l'outil reçoit des caractères et non des codes de touche : la
  disposition du clavier n'y pose plus de question.
- **Les autres raccourcis globaux appartiennent aux préréglages**, au choix de l'utilisateur.
- **Jamais la rangée des chiffres, jamais un symbole décalé, jamais Ctrl+Alt sous Windows** —
  c'est AltGr.
- **Des lettres à la même place en AZERTY et en QWERTY** — donc ni A, ni Q, ni Z, ni W, ni M.
  L'incohérence entre systèmes ne peut alors pas mordre.
- **Enregistrés par position, affichés par l'étiquette** du clavier actif.

Lettres proposées dans la sélection : **F** fenêtre, **E** écran, **T** texte, **D**
défilement, **P** épingler, **L** dernière zone, **Échap** annuler.

***Décidé :* le raccourci global par défaut est celui du système**, que CleanShot X et Snagit
reprennent déjà — ⌘⇧4 sous macOS, Impr. écran sous Windows. Rien à réapprendre, et les deux
tombent juste sur AZERTY : ⌘⇧4 porte déjà le ⇧ que le chiffre demande, et Impr. écran ne
dépend pas de la disposition. La touche F13, que j'avançais, est abandonnée. Reste à
vérifier : si ton clavier sous Windows est le Magic Keyboard, ce que Windows reçoit de sa
touche F13 — c'est elle qui occupe la place d'Impr. écran.

#### 7. Les dépendances à licence contraignante

Les deux bibliothèques de référence pour un GIF de qualité sont l'une sous AGPL (`gifski`),
l'autre sous GPL (`imagequant`). Elles n'interdisent rien à un outil personnel, et beaucoup à
un outil distribué sous une autre licence — et elles s'ajoutent d'une ligne. **La licence du
projet se décide avant la première dépendance**, et un contrôle des licences entre dans
`scripts/verifier.sh` dès qu'il y a du code.

***Décidé :* logiciel libre, sous `MIT OR Apache-2.0`**, sans dépendance à copyleft fort —
[ADR 0003](adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md). Les deux
bibliothèques ci-dessus sont donc écartées.

## Les pannes silencieuses à tenir en respect

Celles qui ne lèvent aucune erreur et produisent un résultat plausible. Chacune doit avoir
une garde avant que la fonction concernée soit dite terminée.

| # | La panne | Ce qu'elle produit | La garde |
|---|---|---|---|
| 1 | **Le fichier éditable garde l'image d'origine sous les masques** | On partage une capture masquée ; le destinataire retire le masque | Tout ce qui sort de l'outil est aplati. Le format éditable ne quitte pas la bibliothèque sans une demande explicite, avertie |
| 2 | **Un flou léger sur du texte se déchiffre** | Un secret « masqué » lisible | L'outil de masquage détruit l'information : aplat opaque, ou mosaïque à gros grain et motif aléatoire. Le flou décoratif porte un autre nom |
| 3 | **Capture sans autorisation, sous macOS** | Une image vide, grise ou du seul fond d'écran, sans erreur | Vérifier l'autorisation avant de capturer, et refuser plutôt que produire une image |
| 4 | **Chaque recompilation perd l'autorisation**, si l'application de développement n'est pas signée par une identité stable | Des essais qui échouent « sans raison » après chaque modification | Signer les versions de développement avec un certificat fixe, dès la première |
| 5 | **Écrans de densités différentes** | Sélection décalée, ou image rééchantillonnée donc floue | Une fenêtre de sélection par écran ; le découpage se fait en pixels physiques ; un essai sur deux écrans de densités différentes |
| 6 | **Écran HDR sous Windows** | Couleurs délavées | Capturer en virgule flottante et ramener soi-même à la plage standard |
| 7 | **Profil de couleur** d'un écran à gamut large | Couleurs décalées une fois l'image ouverte ailleurs | Embarquer le profil ou convertir en sRGB — à confirmer sur ton Mac |
| 8 | **Raccourci déjà pris** par une autre application | Il ne se déclenche jamais, rien ne le dit | Vérifier l'enregistrement de chaque raccourci et afficher l'échec |
| 9 | **Langue de reconnaissance absente**, sous Windows | Un texte vide | Annoncer la langue manquante plutôt que rendre une chaîne vide |
| 10 | **Image plus haute que la limite du moteur de reconnaissance** | Texte tronqué ou absent sur une capture défilante | Découper en tuiles |
| 11 | **Assemblage défilant faux mais plausible** | Lignes manquantes ou doublées, en-tête fixe répété | Mesurer la confiance de chaque raccord et signaler les douteux |
| 12 | **Police absente** | Saisie et dessin qui se traînent — constaté sur Satty, outil d'annotation en Rust | Police embarquée |
| 13 | **Bordure jaune de capture**, sous Windows 10 | Une bordure dans chaque capture | *Sans objet depuis le brainstorming :* seul Windows 11 est visé. Reste à demander explicitement son retrait, qui n'est pas le comportement par défaut |

**Aucune de ces pannes n'a été observée ici.** Elles viennent de la documentation des
systèmes, de rapports d'autres projets, ou du raisonnement sur le format. Les lignes 5 et 7
sont les moins étayées : pratique courante pour l'une, connaissance générale pour l'autre,
sans source relue pour cette proposition.

## Comment on saura que ça marche

C'est la question la plus dure du projet, et elle se pose avant la première ligne de code.

| Ce qu'on vérifie | Où | Comment |
|---|---|---|
| Cœur : modèle, rendu, assemblage, motifs | Linux | Tests unitaires ; comparaison d'images avec des références |
| Compilation pour Windows et macOS | Linux | Contrôle de types croisé — voir l'encadré |
| Interface, hors capture | Linux | Elle tourne ici ; `egui_kittest` existe pour l'essayer sans écran, sa portée réelle reste à éprouver |
| Capture, texte reconnu, presse-papiers, raccourcis, autorisations | **tes machines seulement** | Un auto-diagnostic embarqué |

**L'auto-diagnostic.** Plutôt que des essais à la main racontés de mémoire, une commande de
l'outil exerce chaque capacité du système et écrit un rapport : autorisations, écrans et
densités, une capture par écran avec ses dimensions et un contrôle qu'elle n'est pas
uniforme, un texte dessiné par le cœur puis relu par le moteur de reconnaissance, un
aller-retour par le presse-papiers, l'enregistrement de chaque raccourci. Le rapport se colle
dans une issue. Il ne remplace pas un essai, il le rend reproductible.

> **Contrôle croisé — résultat de la sonde du 2026-11-18.**
> Une bibliothèque vide, dépendant des candidats de cette proposition, a été soumise à
> `cargo check` depuis la machine de développement (Rust 1.99.1), pour trois cibles. Les trois
> passent, code de retour 0 :
>
> | Cible | Dépendances contrôlées |
> |---|---|
> | `x86_64-unknown-linux-gnu` | `eframe` 0.37.0, `tiny-skia` 0.12.0, `cosmic-text` 0.19.0, `arboard` 3.7.0, `image` 0.25.10 |
> | `x86_64-pc-windows-msvc` | les mêmes, plus `windows-capture` 2.0.1, `windows` 0.62.2 (reconnaissance de texte), `global-hotkey` 0.10.0, `tray-icon` 0.26.1 |
> | `aarch64-apple-darwin` | les mêmes, plus `objc2-screen-capture-kit` 0.3.2, `objc2-vision` 0.3.2, `global-hotkey` 0.10.0, `tray-icon` 0.26.1 |
>
> **Ce que la sonde établit :** ces bibliothèques, et le code qui les appellera, se
> contrôlent en types pour Windows et macOS sans quitter Linux. Une erreur de signature dans
> la couche système sera donc vue ici.
>
> **Ce qu'elle n'établit pas :** qu'un exécutable se *lie* pour ces cibles — il y faut un
> éditeur de liens et des bibliothèques système absents d'ici, et ce n'a pas été tenté — ;
> ni, surtout, que quoi que ce soit *fonctionne*. Aucune ligne de la sonde n'appelle ces
> bibliothèques.

**Ce qui restera hors de portée d'ici :** la sensation — latence du raccourci à la sélection,
fluidité du glisser-déposer —, c'est-à-dire exactement ce qui fait la valeur de CleanShot X.
Elle ne se jugera que sur tes machines, par toi.

## Suites

1. ~~Le brainstorming~~ — fait le 2026-11-18 ; ses
   [réponses](analyse/synthese.md#réponses-du-brainstorming) ont donné la
   [spécification](specification.md) et l'[ADR 0003](adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).
2. **Un prototype jetable**, sur tes deux machines, pour éprouver ce qui fonde la
   recommandation d'architecture : la sélection figée sur deux écrans de densités
   différentes, la capture par ScreenCaptureKit et Windows Graphics Capture, le
   glisser-déposer depuis une vignette, la saisie d'accents dans l'éditeur.
3. **Les décisions d'architecture**, consignées : l'[ADR 0002](adr/0002-architecture.md), et
   un ADR pour la boîte à outils graphique et pour le format éditable.

## Sources techniques

Relevées le 2026-11-18. Les versions citées viennent de crates.io à cette date.

- `xcap` et l'interface obsolète de macOS :
  <https://docs.rs/crate/xcap/0.9.10/source/src/macos/capture.rs>,
  <https://github.com/nashaofu/xcap/issues/253> ; image grise sur macOS 27 :
  <https://developer.apple.com/forums/thread/849969>
- Apple recommande ScreenCaptureKit : <https://developer.apple.com/forums/thread/760483>
- Autorisation perdue à chaque recompilation : <https://developer.apple.com/forums/thread/795739> ;
  exécutables nus absents des réglages : <https://developer.apple.com/forums/thread/807898>
- Invites répétées de macOS 15 :
  <https://tidbits.com/2024/09/23/how-to-avoid-sequoias-repetitive-screen-recording-permissions-prompts/>
- Bordure de capture sous Windows :
  <https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired>
- HDR délavé sous Windows :
  <https://discourse.gstreamer.org/t/d3d11screencapturesrc-and-d3d12screencapturesrc-hdr-capture-is-too-bright-oversaturated/2416>
- Cap, son passage de Tauri à GPUI et ce qu'il y a appris :
  <https://github.com/CapSoftware/Cap/blob/main/apps/desktop-gpui/README.md>
- Mesure d'un outil de capture sous Tauri :
  <https://blog-ximei-me.pages.dev/blog/en/2025/0908-tauri-shotcup-2>
- Raccourcis globaux, traduction par plateforme :
  <https://docs.rs/crate/global-hotkey/0.10.0/source/src/platform_impl/>
- Presse-papiers et transparence sous Windows :
  <https://docs.rs/crate/arboard/3.7.0/source/src/platform/windows.rs>
- Reconnaissance de texte en Rust pur : <https://github.com/robertknight/ocrs>
- Licences : <https://github.com/ImageOptim/gifski>, <https://github.com/ImageOptim/libimagequant>
- Police absente et lenteur : <https://github.com/Satty-org/Satty/issues/244>
