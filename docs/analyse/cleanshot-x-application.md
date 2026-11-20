# Analyse — CleanShot X, d'après l'application installée

- **Date de l'analyse :** 2026-11-20
- **Version regardée :** 5.0.2 (`pl.maketheweb.cleanshotx`), celle installée sur le Mac d'Yves ;
  exécutable universel x86_64 et arm64, SHA-256 `d11e2cbd…6177df6c`.
- **Complète :** l'[analyse de CleanShot X](cleanshot-x.md), écrite le 2026-11-18 depuis les
  pages publiques et sans l'application. Celle-ci lit l'application elle-même : elle lève une
  partie de ce que la première laissait [non vérifié](cleanshot-x.md#non-vérifié), et trouve ce
  que les pages publiques ne disent pas.

## Méthode, et ce qu'elle ne montre pas

L'application a été copiée du Mac sur le P720 et lue avec REA 6.10.1 : sections et chaînes du
binaire par rizin 0.9.1, nibs décodés, `Info.plist` du paquet et de ses extensions. S'y
ajoutent les **noms** des réglages qu'écrit CleanShot X sur le Mac, et la valeur de quelques
réglages sans rien de personnel. La clé de licence et l'identifiant anonyme n'ont pas été lus.

Rien n'a été décompilé, et rien n'est repris : ni code, ni image, ni texte au-delà des
libellés cités pour nommer une fonction. On lit **ce que l'outil fait**, pas comment il le fait.

Preuves REA de la session : sections `ev_2e03508b…`, chaînes `ev_a5c9a02f…`, nibs
`ev_bf662242…`. Elles ne sont pas versionnées : un inventaire des chaînes d'un logiciel
propriétaire n'a pas sa place dans ce dépôt.

**Ce que cette lecture ne montre pas :**

- **les chaînes de 15 octets ou moins** : Swift les code dans les instructions, pas dans la
  table des chaînes. Échappent ainsi les noms des langues de reconnaissance, les éléments du
  gabarit de nom, les commandes courtes du schéma d'URL, les touches d'outil de l'éditeur, les
  raccourcis d'usine ;
- **l'écran** : l'interface est en SwiftUI, hors des nibs. On a les libellés, pas leur place ;
- **l'exécution** : une chaîne présente dans le binaire ne prouve pas qu'un chemin y mène. Rien
  n'a été vu tourner.

## Ce qui sort du « Non vérifié »

| Question | Réponse | D'où |
|---|---|---|
| Raccourcis globaux | Enregistrés par **code de touche physique** et modificateurs. Sur le Mac d'Yves : ⇧⌘3 plein écran, ⇧⌘4 zone, ⇧⌘5 tout-en-un. L'accueil propose de reprendre ceux du système et signale ceux qu'on n'a pas désactivés ; un raccourci réservé par macOS ou déjà pris est refusé | réglages `LAVAtake*` ; « Use System Default Shortcuts », « It looks like you haven't disabled Screenshots shortcuts. », « Shortcut is reserved for macOS » ; lecture des `kHISymbolicHotKey*` du système |
| Raccourcis d'usine | **Toujours non lus** : trop courts pour la table des chaînes | — |
| Lettres du tout-en-un | **A** zone, **F** plein écran, **Espace** ou **W** fenêtre, **O** texte, **S** défilante, **R** vidéo | « Capture Area (A) », « Capture Fullscreen (F) », « Capture Window (Space/W) », « Capture Text (O) », « Scrolling Capture (S) », « Record Screen (R) » |
| Gabarit de nom de fichier | Une fenêtre où l'on glisse **13 éléments** dans un champ à jetons, avec du texte libre ; un compteur qui s'incrémente ; l'heure en UTC au choix ; la suppression des caractères interdits ; un aperçu. Option : demander le nom à chaque capture. Les noms des 13 éléments restent non lus | nib `NameTemplateWindow` ; « Auto-increment next number: », « Use UTC time zone », « Remove illegal characters », « Ask for name after every capture » |
| Emplacement d'enregistrement | Un seul réglage vaut pour la vignette, les actions d'après capture et tout *Enregistrer* ; ou bien demander à chaque fois | réglage `exportPath` ; « Set the default save location used when saving from the Quick Access Overlay, After Capture, and other Save actions across the app. », « Ask for destination » |
| Touches d'outil de l'éditeur | **Toujours non lues** | — |

## Ce que les pages publiques ne disaient pas

### La capture

- **Écran figé** et **mode réticule**. La loupe n'existe qu'en mode réticule (« To enable
  magnifier, you must enable Crosshair Mode first. »).
- **Mémoire de la dernière sélection**, reprise de la zone précédente, **retardateur** à durée
  réglable. Le curseur se capture en option, en plein écran et avec le retardateur seulement.
- **L'écran actif**, celui du pointeur, reçoit les fenêtres de l'outil.
- **Fenêtre** : ombre au choix, fond transparent ou papier peint, marge, rayon des coins
  (« Tip: You need to disable shadow as well if you don't want any padding. »).
- **Icônes du bureau masquées** pendant la capture, derrière un papier peint choisi, mis à jour
  à chaque changement de bureau (Spaces).
- **PixelSnap**, une autre application de l'éditeur, sert à « sélectionner les objets » : ce
  n'est pas une fonction de CleanShot X.

### Ce qui sort d'une capture

- **Rétina** : réduire les captures à 1×, ou ajouter le suffixe `@2x` au nom (« This option
  improves compatibility with displaying Retina screenshots in third-party apps. »).
- **Un filet d'un pixel** autour de chaque capture, en réglage global.
- **Format et qualité** : PNG, JPEG, WebP, HEIC ; une qualité « Optimized for sharing ».
- **Le presse-papiers** reçoit **le fichier et l'image** par défaut (« File & Image
  (default) »), ou le fichier et le lien. Un réglage dépanne quand le collage vers un
  gestionnaire de presse-papiers ou une application échoue.
- Cinq sons de capture au choix.

### Les actions d'après capture et les raccourcis composés

- On coche **ce qui se passe après chaque capture** : vignette, copie, enregistrement,
  éditeur, téléversement, épingle. La liste est réglée **à part pour les images et pour les
  vidéos** ; une action au moins doit rester cochée.
- **Six raccourcis composés** enchaînent la zone et une action : copier, enregistrer, annoter,
  épingler, téléverser, envoyer à Raycast. Ils **passent outre** les actions d'après capture.

C'est, sous une forme figée, ce que la spécification appelle les *préréglages de capture*.

### La vignette

- **Taille** réglable, **côté de l'écran** gauche ou droit, **fermeture automatique** après un
  délai, fermeture **après un glisser** ou un téléversement, déplacement vers l'écran actif.
- **Plusieurs vignettes** s'empilent. On peut toutes les enregistrer, toutes les fermer, les
  masquer un instant, et **rouvrir la dernière fermée**.
- **Espace** ouvre un aperçu Quick Look ; un **clic droit**, un menu ; un double-clic sur
  une vidéo, son éditeur. Le menu *Partager* de macOS, l'envoi par courriel et l'impression
  sont accessibles depuis la vignette.

### Le texte reconnu

- **Deux raccourcis** : texte avec les sauts de ligne, et texte sans eux.
- Une **langue principale**, ou la **détection automatique**. Le moteur est Vision, celui
  du système : « Initializing text recognition. This may take up to a minute » au premier
  usage.
- Les **codes QR** se lisent par le même geste (Vision, codes-barres).

### L'image épinglée

- **Verrou**, qui laisse passer les clics ; **coins arrondis**, **bordure** et **ombre** au
  choix.
- **Masquer toutes les épingles** d'un geste.
- On épingle aussi un fichier quelconque, et une image d'une autre application, par son menu
  *Partager*.

### L'éditeur

- **Flèche** : quatre styles — droite, courbe, double, « fancy » — et un sens à inverser.
- **Texte** : sept styles — simple, contour, encadré, arrondi, arrondi encadré, à chasse fixe,
  à chasse fixe encadré —, émojis compris.
- **Masquer** : pixeliser, flouter, flou « sûr », noircir, avec une intensité.
- **Surligneur**, à main levée ou en rectangle, en mode multiplier ; **projecteur**, en
  rectangle ou en ellipse, à l'opacité réglable ; **compteur**, de plusieurs styles ;
  rectangle plein.
- **Ombre portée** sur les objets, en option.
- **Toile** : verrouillable, et **agrandie d'elle-même** pour qu'aucune annotation ne déborde
  (« Ensures all annotations fit by dynamically resizing canvas. »).
- **Assembler** : on dépose une image sur l'un des **quatre bords** pour l'y accoler, depuis un
  fichier ou par une nouvelle capture.
- **Rogner** avec aimantation ; **redimensionner** en pixels ou en pour-cent, ce qui aplatit
  les annotations (« Can't be undone ») ; zoomer.
- **Couleurs** : une palette de couleurs nommées, la couleur d'accent du système, l'hexadécimal,
  la transparence, une **pipette** qui prend sur l'écran, des couleurs à soi.
- **Objets** : dupliquer, copier seul dans le presse-papiers ; **revenir à l'original**.
- **Fond** : préréglages, appliqués d'office à toutes les captures si on le veut.
- **Les masques et le format éditable.** CleanShot X **avertit** que le fichier `.cleanshot`
  garde les masques modifiables (« Anyone with this file can remove them and reveal the original
  content. »). Il conseille alors d'enregistrer en image. Il avertit, sans empêcher :
  Capture-Craft, lui, ne laisse sortir que l'image aplatie (spécification, § 5, exigence 2).

### L'historique, le pilotage, le reste

- **Historique** : une fenêtre, un filtre, *Clear History…*. Il se désactive.
- **Schéma d'URL** : il se **désactive** (« Allow URL scheme API »). Au premier appel, il
  demande d'autoriser une autre application à commander l'outil et à voir l'écran. Ensuite,
  il **prévient** quand une autre application a capturé l'écran par lui (« Another app used
  CleanShot to capture your screen »).
- **Extensions** : *Annotate* et *Pin to the Screen* dans le menu *Partager* des autres
  applications, pour les images. Un aperçu Quick Look et des vignettes dans le Finder pour
  les fichiers `.cleanshot`.
- **Impression** des longues captures sur plusieurs pages, ou réduites à une page.
- **Raccourcis** : une recherche dans la liste ; la disposition Dvorak-QWERTY est prise en
  compte.
- **Le reste** : statistiques d'usage locales, partage anonyme sur accord, rapports de plantage
  (Sentry), réinitialisation des avertissements, astuces d'accueil, liaison à Raycast AI.

## Ce qu'Yves a réglé dans CleanShot X

Ce sont les réglages présents sur son Mac. Un réglage peut y figurer à sa valeur par défaut : la
liste dit ce qui est en place, pas forcément ce qui a été changé. Pour **remplacer** CleanShot X,
c'est ce que Capture-Craft doit savoir rendre.

| Réglage | Valeur | Dans Capture-Craft aujourd'hui |
|---|---|---|
| Captures Rétina réduites à 1× | oui | **non** — le PNG garde les pixels physiques, sans densité |
| Filet d'un pixel autour de chaque capture | oui | le cadre *filet* existe, posé à la main dans l'éditeur |
| Écran figé pendant la sélection | oui | oui |
| Mode réticule | oui | réticule et loupe dans la sélection |
| Icônes du bureau masquées à la capture | oui | non |
| Fond transparent derrière une fenêtre | oui | la fenêtre est découpée dans l'écran figé (ADR 0013) |
| Vignette fermée après un glisser | oui | non : elle reste ouverte |
| Vignette sur le bord gauche | oui | non réglable |
| Texte reconnu avec les sauts de ligne | oui | pas de texte reconnu |
| Aimantation au rognage | oui | non |
| Curseur dans la capture | non | non |

## Face à Capture-Craft

« Prévu » renvoie à la [spécification](../specification.md) ; « fait » a été vérifié dans le
code de `main` le 2026-11-20.

| Fonction de CleanShot X | Capture-Craft | Recommandation |
|---|---|---|
| Densité Rétina (1× ou `@2x`) | rien : `encoder_png` n'écrit aucune métadonnée | **à faire d'abord** — voir plus bas |
| Fichier et image au presse-papiers | `public.png` seul sous macOS | **à faire** — voir plus bas |
| Actions d'après capture, raccourcis composés | préréglages prévus, pas faits | **à faire**, par les préréglages — leur forme est confirmée |
| Lettres du tout-en-un | **F** fenêtre, **Espace** aussi (issue #9) | **à trancher** : chez CleanShot X, **F** est le plein écran |
| Texte reconnu, deux variantes de saut de ligne | prévu, moteur à décider (A-3) | **à faire**, avec les deux variantes |
| Codes QR | absent de la spécification | **à ajouter** au texte reconnu |
| Épingle : verrou, coins, bordure, ombre | prévue, pas faite | **à faire**, avec *masquer toutes les épingles* |
| Épingler un fichier ou le presse-papiers | absent | **à ajouter** à l'épingle |
| Vignette : taille, côté, délai, après glisser, empilement, tout fermer | vignette faite, sans réglages | **à ajouter** : côté et fermeture après glisser d'abord, ce sont ceux d'Yves |
| Rouvrir la dernière vignette fermée | prévu | à faire, tel que prévu |
| Dernière zone, retardateur | dernière zone prévue | à faire ; le retardateur, plus tard |
| Assembler par dépôt sur un bord | « plus tard » (§ 4.3) | **à remonter** : c'est le geste du mode opératoire |
| Toile agrandie d'elle-même | absent | à ajouter à l'éditeur |
| Styles de flèche, de texte encadré | une flèche, un texte | courbe et double, le texte encadré avec la *bulle* prévue |
| Ombre portée des objets | absent | plus tard, avec les styles et les thèmes |
| Pipette, palette nommée | absent | plus tard |
| Rogner avec aimantation, redimensionner | rognage dans la sélection | plus tard |
| Gabarit de nom, compteur | nommage fixe de la bibliothèque (ADR 0011) | non : la bibliothèque nomme ; à revoir avec *Enregistrer sous* |
| Icônes du bureau masquées | absent | plus tard ; propre à chaque système |
| Historique | bibliothèque permanente | déjà mieux couvert |
| Masques modifiables dans le format | **interdits à la sortie** (exigence 2) | déjà mieux couvert |
| Schéma d'URL avec accord et alerte | `ccraft` ne capture pas l'écran | **garde à poser** le jour où `ccraft` capturera |
| Aperçu et vignettes du document dans le Finder | absent | plus tard ; l'Explorateur de Windows aussi |
| Extensions *Partager* : annoter, épingler | absent | plus tard |
| Impression multipage | absent | avec la capture défilante |
| Nuage, Raycast, statistiques, flou « sûr », mode Studio | hors périmètre | **non** — le flou n'est pas un masque (exigence 3) |

### La densité Rétina — une panne qui ne se voit pas tout de suite

Sur un écran Rétina, Capture-Craft enregistre les pixels physiques, deux fois plus nombreux
qu'à l'écran. Le PNG ne dit pas sa densité : `coeur::image::encoder_png` n'écrit « aucune
métadonnée », par choix.

Une application qui se fie à la densité affiche alors l'image au double de sa taille : une
capture d'une boîte de dialogue, collée dans un courriel ou un document, prend toute la largeur.
Pages, Keynote, Mail et Word en sont, d'après leur comportement connu ; **non vérifié sur le
Mac**. CleanShot X propose deux remèdes, et Yves a choisi le premier : réduire à 1×.

Je recommande, **dans cet ordre** :

1. **écrire la densité** (bloc `pHYs`, 144 ppp pour un écran 2×) dans le PNG qui sort. Ce
   n'est pas une métadonnée de provenance : elle ne dit rien de l'image d'origine, et la règle
   « aucune métadonnée » visait la provenance. Ce choix touche le cœur et le format de sortie,
   et mérite un ADR ;
2. **puis**, en réglage, la réduction à 1×, pour qui partage des images sans perte de taille.

À vérifier d'abord sur le Mac : coller la même capture dans Mail et Pages, avec puis sans
densité.

### Le presse-papiers — fichier et image

Sous macOS, Capture-Craft ne pose que les octets PNG (`public.png`). CleanShot X pose, par
défaut, **le fichier et l'image**. Certaines destinations prennent l'un, d'autres l'autre :
un champ de téléversement, le Finder et certaines messageries veulent un fichier.

Le fichier existe déjà : l'image aplatie est rangée dans la bibliothèque dès la capture. Y
ajouter son URL respecte l'exigence 2, puisque c'est l'image aplatie qui part, jamais
l'original. Windows a l'équivalent (`CF_HDROP` à côté de l'image).

À vérifier sur le Mac et le PC : un collage dans Teams, Mail, le Finder, un champ de
téléversement GitLab.

### Une lettre en conflit

La sélection de Capture-Craft passe en mode fenêtre par **F** (issue #9). Chez CleanShot X,
**F** est le **plein écran**, et **Espace** ou **W** la fenêtre. Yves arrive de CleanShot X sur
son Mac : son doigt cherchera le plein écran sous **F**. **Espace** est commun aux deux et ne
pose pas de problème.

C'est à Yves d'en décider. Deux voies : garder **F** fenêtre — le français l'emporte, et
l'habitude se refait — ou suivre CleanShot X pour **F**, et réserver **Espace** à la
fenêtre.

## Ce qu'en prend la 0.5.0

La 0.5.0 prend ce qui touche à ce qui sort d'une capture, et à la vignette :

- la densité des captures Rétina — #31 ;
- le fichier et l'image au presse-papiers — #32 ;
- le côté de la vignette, et sa fermeture après un glisser — #33.

Le reste a ses propres tickets, hors de la 0.5.0 :

- les préréglages — #34 ;
- le texte reconnu et les codes QR — #35 ;
- l'image épinglée — #36 ;
- l'assemblage par dépôt sur un bord — #37.

La touche **F** reste à trancher par Yves.

## Sources

- L'application : `/Applications/CleanShot X.app` du Mac d'Yves, version 5.0.2, copiée sur le
  P720 pour la lecture puis effacée.
- Les réglages : `defaults read pl.maketheweb.cleanshotx`, sur le Mac, noms de clés et valeurs
  citées seulement.
- Les outils : REA 6.10.1 (`rea-agents`), rizin 0.9.1.
