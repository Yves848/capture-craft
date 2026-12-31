# Spécification — Capture-Craft

Outil de capture d'écran (screen-shot) commun à macOs et Windows

- **État :** le produit est cadré ; l'architecture est décidée — le découpage, le rendu,
  le format du document, la boîte à outils, les chemins de capture, la bibliothèque sur
  disque et le moteur de reconnaissance de texte ([ADR 0039](adr/0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)).
- **Source des décisions :** l'issue #1 et le brainstorming du 2026-11-18, dont les réponses
  figurent dans la [synthèse](analyse/synthese.md#réponses-du-brainstorming).
- **Ce document fait autorité** sur ce que l'outil fait et ne fait pas. La
  [proposition](proposition.md) reste la référence pour le *pourquoi* et pour l'architecture
  recommandée, que l'[ADR 0002](adr/0002-architecture.md) tranche point par point.

## 1. Objet

Capturer l'écran, annoter, conserver et retrouver, avec **le même outil sous Windows et sous
macOS**. Il remplace CleanShot X sur l'un et Snagit sur l'autre.

Quatre usages, tous hebdomadaires, aucun secondaire :

1. **la preuve dans un ticket** — un bug, un écran, un message d'erreur, dans une issue, un
   courriel ou une conversation ;
2. **le mode opératoire** — une suite de captures numérotées et commentées ;
3. **le document d'analyse ou d'architecture** — des captures soignées, masquées, homogènes ;
4. **la référence sous les yeux** — une capture épinglée pendant qu'on travaille ailleurs, ou
   le texte récupéré d'un écran qui ne se copie pas.

Les deux premiers demandent un chemin court ; les deux suivants, de la tenue et de la
mémoire. L'outil doit les deux.

## 2. Cadre

| Sujet | Décision |
|---|---|
| Langage | Rust |
| Plateformes de la première version | macOS 14 ou plus récent ; Windows 11 sur processeur Intel ou AMD |
| Windows 10 | non visé |
| Linux | éditeur, bibliothèque, rendu et ligne de commande y tournent dès le début ; la capture d'écran y demande Hyprland — [ADR 0057](adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md) |
| Licence | `MIT OR Apache-2.0` — [ADR 0003](adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md) |
| Dépendances | aucune sous GPL, AGPL ou LGPL sans alternative permissive |
| Service, compte, nuage propre | aucun |
| Réseau | une seule connexion : la recherche des versions publiées, sur le GitLab du projet ; le mode *à la demande* la coupe — [ADR 0026](adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md) |

## 3. Le parcours

1. Un raccourci global lance la capture. Les écrans sont **figés** à cet instant : la
   sélection porte sur ce qui était affiché, menus ouverts et infobulles compris.
2. La sélection est une zone par défaut ; une lettre bascule vers un autre mode. Un réticule,
   une loupe et les dimensions accompagnent le pointeur ; la loupe écrit la couleur du pixel
   visé, que **C** copie sans rien capturer.
3. **La zone s'annote où elle est**, sur l'écran figé, à sa taille : le reste se voile, les
   outils flottent par-dessus (issue #83, [ADR 0060](adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)).
   Entrée copie l'image, la range dans la bibliothèque avec sa provenance, et ferme ; on peut
   aussi la ranger seulement, l'épingler à sa place, ou renoncer. Ctrl tenue en prenant la zone
   passe outre : elle va au presse-papiers seulement (issue #73).
4. Au choix, une vignette paraît à la place, dans un coin de l'écran, la capture déjà rangée :
   copier, glisser-déposer vers une autre application, épingler, annoter, fermer.
5. **L'éditeur ne s'ouvre que sur demande**, ou si le préréglage utilisé le prévoit.

## 4. Périmètre

### 4.1 Première version

**Capturer**

- Zone, fenêtre, écran entier ; plusieurs écrans, de densités différentes.
- Les fenêtres de Capture-Craft comme les autres : l'éditeur, la bibliothèque et les réglages
  se capturent ; l'accueil, les vignettes et les épingles s'effacent avant chaque capture
  (issue #78, [ADR 0056](adr/0056-l-editeur-la-bibliotheque-et-les-reglages-se-capturent-comme.md)).
- Écrans figés pendant la sélection ; réticule, loupe, dimensions affichées, taille imposée,
  rapport d'aspect verrouillé — un carré si ⇧ est tenue —, reprise de la dernière zone, que
  les flèches déplacent au pixel et que ses poignées étirent
  ([ADR 0058](adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md), issue #83) ;
  l'écran entier se prend aussi depuis la sélection (issue #59).
- La couleur sous le pointeur : la loupe cerne un pixel et écrit sa couleur, `#rrvvbb` comme
  dans le document ; **C** la copie, la sélection se ferme sans rien ranger, et la main
  revient à l'application d'avant (issue #66).
- Tout-en-un : un seul raccourci, le mode se choisit dans la sélection.
- Texte reconnu : un mode de capture dont le résultat est du texte dans le presse-papiers,
  sans image intermédiaire — avec ses sauts de ligne, ou sur une seule ligne si ⇧ est tenue
  en lâchant ; la carte qui le montre copie l'autre façon d'un clic. Une zone qui montre un
  code QR donne son contenu, par le même geste. La langue se règle : automatique, ou une
  langue choisie (issue #35, [ADR 0039](adr/0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)).
- Préréglages de capture nommés — mode, traitement, destination —, chacun avec son raccourci.
  Pour commencer, un préréglage a un nom, un raccourci, le mode où s'ouvre la sélection — zone
  ou fenêtre — et ses actions — annotation sur l'écran, vignette, copie, éditeur —, qui remplacent celles de chaque
  capture ; ce qui suit chaque capture se règle aussi. Le traitement et les destinations
  viendront avec le § 4.2 (issue #34,
  [ADR 0035](adr/0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)).
- Le menu de l'icône, dans la barre des menus du Mac et la zone de notification de Windows :
  capturer une zone, une fenêtre, l'écran entier — celui du pointeur, sans sélection — ou du
  texte ; chaque préréglage, avec son raccourci s'il marche ; et les cinq dernières captures,
  qu'un clic copie (issue #61,
  [ADR 0043](adr/0043-le-menu-de-l-icone-lance-chaque-capture-et-chaque-prereglage.md)).

- Une région en GIF animé ou en vidéo : **G** et **V** dans la sélection. La zone tracée attend
  qu'on lance ; un contour et un panneau — durée, poids, **Arrêter**, **Abandonner** — paraissent
  pendant l'enregistrement, hors du fichier. Le GIF tourne en boucle, sa cadence et sa largeur se
  règlent. La vidéo, en MP4, n'a pas de limite de durée et prend au choix le son du bureau ; le bouton
  dit **oui** ou **non**, et le panneau **Muet** quand la vidéo n'en a pas. Un son
  qui ne se capte pas se dit avant de commencer. Rien ne se monte ni ne s'annote. Le profil
  Confidentiel n'enregistre pas (issue #317, [manuel](enregistrement.md),
  [ADR 0086](adr/0086-un-enregistrement-s-encode-par-nous-et-se-range-en-un-seul-f.md)).

**Après la capture**

- Annotation sur l'écran figé, par défaut : la zone garde sa place et sa taille, huit poignées la
  retaillent avec tous les outils, la barre se tient contre elle, et Espace tenu la déplace, les
  contrôles effacés (issue #87,
  [ADR 0064](adr/0064-la-barre-se-tient-contre-la-zone-et-espace-tenu-la-deplace.md)). La barre est
  un panneau bleu nuit de deux rangées, le même que dans l'éditeur
  ([ADR 0065](adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md)) ; toute
  l'application est de nuit, quel que soit le thème du système (issue #89,
  [ADR 0066](adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md)). Les
  outils sont ceux de l'éditeur, moins le recadrage, que font les poignées. Seule la zone est
  écrite, jamais le reste de l'écran. Un échec laisse la session ouverte, avec ce qu'on y a
  annoté ; Échap demande avant de perdre une annotation. L'écran entier pris depuis le menu de
  l'icône se range aussitôt (issue #83, [ADR 0060](adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)).
- Vignette : copier, enregistrer, glisser-déposer, épingler, annoter, fermer ; rouvrir une
  vignette fermée par erreur. Elle paraît en bas à droite ou à gauche de l'écran, et se ferme
  au choix une fois la capture déposée ailleurs (issue #33). C'est l'image seule, en carte aux
  coins arrondis et à l'ombre du système ; ses actions paraissent au survol, et elle entre en
  glissant depuis le bord (issue #39). Plusieurs vignettes s'empilent dans le coin, la plus
  récente en bas, et se ferment toutes d'un geste ; la plus ancienne se ferme quand la pile
  atteindrait le haut de l'écran (issue #40). *Enregistrer sous…* — ⌘S ou Ctrl+S sur la
  carte — écrit l'image aplatie, filigrane de l'enregistrement compris, dans le dossier
  choisi ; un clic droit ouvre le menu du système, avec toutes ses actions. Les dix dernières
  vignettes fermées se rouvrent, la dernière d'abord, depuis le menu de l'icône ou l'accueil ;
  celle dont l'écran a été débranché depuis revient là où le système la pose (issue #60).
- Capture pour le presse-papiers seulement : ⌃ sous macOS, Ctrl ailleurs, tenue au moment où
  la zone, la fenêtre ou l'écran se prend — la consigne de la sélection le dit. L'image est
  copiée et reste en mémoire, hors de la bibliothèque. Sa vignette ne prend pas le clavier — on colle
  aussitôt où l'on était —, offre Annoter et Enregistrer, et se ferme d'elle-même après un
  délai, 5 s par défaut, de 1 à 60 dans les réglages ; la survoler le suspend. Enregistrer la
  range dans la bibliothèque comme une autre ; l'éditeur l'ouvre sans la ranger, et en partir
  copie l'image annotée. Les actions d'après capture et celles des préréglages ne s'y
  appliquent pas ; fermée, elle ne se rouvre pas (issue #73,
  [ADR 0053](adr/0053-ctrl-tenue-la-capture-va-au-presse-papiers-seulement-sa-vign.md)).
- Image épinglée : toujours au premier plan, taille et opacité réglables, et un mode où les
  clics la traversent. Elle s'épingle depuis la vignette, depuis un fichier — une image PNG
  ou un document —, ou depuis le presse-papiers. Un verrou laisse passer les clics ; elle se
  déverrouille par le menu de l'icône ou par l'accueil. Ses coins arrondis, sa bordure et
  son ombre se choisissent ; toutes les épingles se masquent d'un geste. Elle ne montre que
  l'image aplatie, jamais l'original d'une capture
  ([ADR 0038](adr/0038-chaque-image-epinglee-est-une-fenetre-fille-que-le-systeme-m.md) ;
  issue #36).
- La densité : une capture d'un écran Retina, ou d'un écran Windows à 150 %, dit sa densité
  dans son PNG, et s'affiche à sa taille d'écran dans les applications qui la lisent. Un
  réglage ramène à 1× l'image qui sort, pour les pages web et les messageries, qui ne la
  lisent pas ; l'original garde ses pixels
  ([ADR 0028](adr/0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md) ;
  issue #31).
- Copier pose l'image et un fichier qui la porte, pour les destinations qui ne prennent qu'un
  fichier — un champ de téléversement, le Finder, l'Explorateur
  ([ADR 0029](adr/0029-copier-pose-l-image-et-un-fichier-ecrit-pour-chaque-copie.md) ;
  issue #32).
- Un filigrane, réglé une fois dans les réglages : un texte et un logo, leur allure, leur
  place — un coin ou une mosaïque —, posé à la copie, à l'enregistrement, ou aux deux. Il se
  pose au rendu de l'image qui sort, sur la capture — après les masques, sous le cadre — et
  n'entre jamais dans le document ni dans l'original
  ([ADR 0019](adr/0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md),
  [ADR 0020](adr/0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md) ;
  issue #21).

**Annoter**

- Flèche, ligne, rectangle, ellipse, texte, bulle, étape numérotée, surligneur, crayon,
  projecteur, masquage, rognage.
- Retirer des lignes ou des colonnes au milieu d'une capture se fait dans l'atelier
  [Raccourcir](raccourcir.md), pas par une annotation : la capture reste entière, et chaque
  extrait garde ses coupes dans un projet privé (#192 à #203). L'issue #5 prévoyait une
  treizième annotation, la découpe de bande : cet atelier la remplace.
- Le rognage : on garde une zone de la capture, tirée par ses poignées, et le document garde
  l'image entière ([ADR 0059](adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md) ;
  issue #83).
- La flèche droite ou courbe — une poignée en son milieu la plie, sa pointe suit la courbe —,
  à une ou deux pointes ; le texte à liseré, simple, ou encadré sur un fond de la couleur
  choisie ([ADR 0034](adr/0034-la-fleche-courbe-passe-par-son-milieu-le-texte-encadre-a-son-fond-version-3.md) ;
  issue #43).
- Les styles de flèche de CleanShot, chacun d'un clic : Standard, Élégante, Courbe et
  Double, à côté de la flèche classique
  ([ADR 0055](adr/0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md) ;
  issue #75).
- Pour une notice : le **projecteur**, qui voile l'image hors d'une zone ; la **loupe**, qui
  agrandit un détail dans une lentille, sans jamais montrer ce qu'un masque cache ; la
  **bulle**, un texte encadré qui pointe vers ce qu'il désigne
  ([ADR 0037](adr/0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md) ;
  issue #44).
- Masquer une zone rectangulaire, en ellipse, au lasso ou à main levée, par un aplat, une
  mosaïque ou une pixelisation ; sélectionner plusieurs annotations par les mêmes formes
  ([ADR 0022](adr/0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md),
  [ADR 0023](adr/0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md) ;
  issue #20).
- Styles enregistrés et thèmes : chaque outil garde son style — sa couleur, sa taille, ses
  variantes, son ombre —, et un thème, un style par outil nommé dans la configuration, se
  rappelle d'un geste, par le menu *Thème* de la barre de l'éditeur ; il va aussi aux
  annotations choisies, jamais aux masques posés. *Capture-Craft*, le thème par défaut, est
  fourni. On enregistre les styles du moment dans le thème en cours ou dans un nouveau ; les
  réglages renomment et retirent les thèmes
  ([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md) ;
  issue #64).
- Une ombre douce sous la ligne, la flèche, le rectangle, l'ellipse, le crayon, le texte,
  la bulle, l'étape et le tampon, au choix : le document la porte, et `ccraft` la rend aux
  mêmes octets ([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md) ;
  issue #64).
- Masquage assisté : sur le texte reconnu dans l'image, l'outil propose de masquer adresses
  IP, courriels, jetons et numéros, par motifs. Chaque zone proposée se montre d'abord,
  décochée ; on coche ce qu'on masque, et chaque masque posé est un aplat ou une mosaïque
  ordinaire, qui s'annule. Rien ne dit que tout est masqué : un secret que la lecture ne voit
  pas n'est pas proposé. Sans moteur de lecture — sous Linux, sans Tesseract —, le bouton le dit
  ([ADR 0049](adr/0049-le-masquage-assiste-propose-des-mots-entiers-que-le-coeur-re.md) ;
  issue #62).
- Une capture annotée se rouvre et ses annotations se modifient.
- Zoomer et défiler : ⌘ ou Ctrl et la molette, ou le pincement, zooment autour du pointeur ;
  ⌘= et ⌘- vont de palier en palier, de 10 % à 3 200 % ; *Ajuster* et *100 %* sont à un clic du
  pourcentage de la barre d'état. Zoomée, l'image défile à la molette, ou à la main, Espace
  tenu ; agrandie, elle se montre pixel pour pixel, et l'on voit où s'arrête un masque
  (issue #56).
- Assembler : une image déposée près d'un bord de la capture ouverte s'y accole — un fichier,
  une capture de la bibliothèque, un document avec ses annotations. L'assemblage est une
  nouvelle image d'origine ; les annotations des deux y suivent leur image, et Annuler le
  retire. `ccraft accoler` fait de même
  ([ADR 0036](adr/0036-une-capture-accolee-a-une-autre-fait-une-nouvelle-image-d-origine.md) ;
  issue #37).
- Tamponner : poser un dessin tel quel — une icône, un tampon encreur, un logo —, vectoriel
  ou bitmap, à la taille et à l'opacité voulues, tourné s'il le faut. Une bibliothèque de
  tampons standards est fournie ; on y ajoute les siens, tirés d'une capture par un
  détourage qui rend le fond transparent, sans modèle appris (§ 5.7), ou d'une image PNG. Le
  document contient le dessin du tampon, et se rend partout pareil. `ccraft tampons`,
  `tamponner` et `detourer` font de même
  ([ADR 0042](adr/0042-le-tampon-contient-son-dessin-vectoriel-ou-bitmap-la-version.md) ;
  issue #53).
- Encadrer : un cadre autour de la capture, enregistré avec ses annotations et modifiable
  comme elles. Sept styles — sans cadre, filet, ombre, déchiré, relief, passe-partout, fond —,
  chacun réglable : couleur, taille, coins arrondis, côtés déchirés, fond blanc ou
  transparent. Le fond pose la capture sur un dégradé, parmi six, avec une ombre douce. Le
  cadre se pose après les masques et ne lit pas l'image
  ([ADR 0018](adr/0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md),
  [analyse](analyse/cadres.md) ; issue #18 ; le fond, issue #44). Le fond ne se pose pas
  d'office sur chaque capture : la configuration ne le connaît pas.

**Conserver et retrouver**

- Bibliothèque permanente : rien ne s'efface de soi-même.
- Des fichiers PNG ordinaires dans un dossier, lisibles sans l'outil.
- Provenance relevée d'office : application, titre de la fenêtre, date.
- [Saisir l’instant](instant.md) (#204 à #215). Une session visible
  et volontaire limite les prises à une fenêtre choisie. L’historique glissant
  et les séries programmées restent en mémoire. Les règles de détection se
  rejouent localement. Les seules sorties sont explicites, contrôlées et
  aplaties pour les images. Le profil Confidentiel exclut cet atelier.
- [Démo courte](demo-courte.md) (#216 à #227). Une fenêtre ou une
  zone de cette fenêtre fournit jusqu’à 30 secondes de prises. La pellicule
  peut aussi servir de source. L’atelier distingue temps observés, arrêts sur
  image et clics ajoutés. Il contrôle les masques avant de préparer et relire
  un GIF ou un MP4 silencieux local. Le dossier facultatif réunit cette
  animation, trois vues aplaties, un ticket et un guide.
- [Montrer en direct](montrer-en-direct.md) (#228 à #239). Le
  présentateur travaille sur un aperçu privé. Une seconde fenêtre montre
  uniquement le rendu contrôlé ou un écran d’attente. Les masques opaques
  précèdent les effets. Le gel et le tableau détachent la vue de la source.
  Seules les commandes explicites gardent des étapes dans un brouillon privé
  ou remettent une série annotée à Démo courte. Le profil Confidentiel exclut
  cette présentation.
- [Montage évolutif](montage.md) (#291 à #302). Un plateau garde des prises
  successives et des zones indépendantes. La reprise d’un extrait exige la
  vérification de ses protections et de ses annotations. Le projet autonome
  est privé. Seules les images aplaties sont destinées au partage.
- [Capture multizone](multizone.md) (#279 à #290). **Z** ouvre la sélection
  de plusieurs rectangles dans les écrans figés. Le relâchement ajoute un
  extrait. La validation détache le montage, sans les pixels entre les zones.
  Un modèle mémorise uniquement la géométrie et les réglages. Sa reprise
  exige de revoir le contenu actuel avant toute sortie.
- [Répercuter une correction](diffusion.md) (#267 à #278). Le
  dépôt d’une capture aplatie fournit un lien relatif ou un brouillon local
  de ticket. L’analyse se limite au dossier autorisé. La lecture des vues
  suggère des changements de libellés à vérifier pour chaque occurrence.
  Les révisions confirmées gardent les originaux et les preuves en place.
  Le journal privé contrôle le retrait d’un lot encore intact et sans nouvel
  usage Markdown reconnu dans le dossier.
- [Faire relire](relecture.md) (#255 à #266). Le dossier privé
  conserve les versions et les arbitrages. Un lecteur HTML autonome porte les
  rendus actuels contrôlés. Les retours contiennent des messages ancrés à une
  révision. Chaque rapprochement et chaque validation de correction exigent
  une décision. Le compte rendu Markdown inclut les dernières preuves aplaties.
- [Données d’exemple](donnees-exemple.md) (#243 à #254). La
  bibliothèque, les guides et les séquences enregistrées alimentent une
  séance locale de remplacement. Seules les règles de catégorie peuvent
  être réutilisées. Les identités ambiguës restent opaques jusqu’à décision.
  La relecture des vues, des textes et des noms de sortie conditionne les
  copies PNG, les brouillons privés et le passage dans Démo courte.
- Une fenêtre de bibliothèque : les captures par mois ; la recherche sur la provenance et
  sur le texte des images ; d'une capture, ce que fait la vignette ; la corbeille, qui prend
  une capture entière
  ([ADR 0014](adr/0014-supprimer-une-capture-ses-trois-fichiers-a-la-corbeille-l-or.md)).
- Des projets : un dossier par projet à la racine de la bibliothèque, à côté des mois, qui
  ne contient que des images aplaties — ses originaux restent sous `.originaux`. Le menu de
  l'icône et la fenêtre de la bibliothèque choisissent celui où vont les nouvelles captures ;
  la fenêtre en crée, les montre un à un, et change une capture de projet d'un clic droit,
  sauf celle qui est ouverte dans l'éditeur
  ([ADR 0045](adr/0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md),
  issue #68).
- Plusieurs captures choisies à la fois dans la fenêtre — ⌘ ou Ctrl et un clic, ⇧ et un clic,
  ⌘A ou Ctrl+A — s'exportent en **mode opératoire** : ordonnées et légendées dans un
  dialogue, elles sortent en un dossier neuf, `README.md` et l'image aplatie de chaque étape
  à côté ; `ccraft mode-operatoire` fait de même. Une légende est du texte, pas du Markdown
  (issue #67, [ADR 0051](adr/0051-un-mode-operatoire-s-exporte-en-un-dossier-markdown-ses-lege.md)).
- La bibliothèque dans l'éditeur, en tiroir escamotable à gauche : les mêmes captures et la
  même recherche ; un clic ouvre une capture dans l'éditeur, qui demande d'abord
  d'enregistrer s'il le faut ; copier, glisser, afficher dans le dossier. Le tiroir ne jette
  rien : la corbeille et les originaux sans image restent à la fenêtre, qu'il ouvre
  (issue #15).
- Recherche sur le texte reconnu dans les images. Le texte se lit dans l'image d'origine, une
  fois, en tâche de fond — la capture qu'on vient de prendre d'abord, puis les anciennes —, et
  se garde à côté de son document. La fenêtre et le tiroir y cherchent, et disent ce qui reste
  à lire ou ne se lit pas (issue #63,
  [ADR 0048](adr/0048-le-texte-lu-dans-une-capture-se-garde-dans-un-fichier-a-cote.md)).

**Piloter**

- Une ligne de commande qui rend le chemin du fichier produit, une description en JSON et un
  code de retour.
- Un skill pour les agents qui ont un terminal — Claude Code —, qui leur fait annoter une
  capture avec la ligne de commande, en masquer les secrets et vérifier ces masques, monter
  un mode opératoire, retrouver une capture dans la bibliothèque. La ligne de commande leur
  dit le format qu'elle lit et leur montre où tombent les coordonnées, sur une image
  quadrillée ; le skill voyage avec elle, dans chaque archive. Pas de serveur MCP
  ([ADR 0027](adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md) ; issue #29).

**Reprendre et transformer**

- [Comparer deux captures](comparaison.md) et rejouer un test visuel (#97 à #101 ;
  [ADR 0070](adr/0070-comparaisons-et-essais-visuels.md)).
- [Garder et réviser un guide](guides.md), l'enregistrer pendant qu'on fait le geste, le
  partager dans un lecteur autonome (#102 à #114 ;
  [ADR 0071](adr/0071-revisions-de-guides.md)).
- Simplifier une capture en illustration, sans reprendre un seul de ses pixels (#115 à #121 ;
  [ADR 0072](adr/0072-illustrations.md)).
- [Déplacer des éléments et changer les textes](maquettes.md) d'une copie, distincte de ce
  qui a été observé (#122 à #128 ; [ADR 0073](adr/0073-maquettes.md)).
- [Assembler un contenu défilant](defilement.md) : l'utilisateur fait défiler, l'outil
  assemble (#129 à #135 ; [ADR 0074](adr/0074-defilement.md)).
- [Mesurer](mesures.md) distances, angles, contraste et couleurs (#136 à #142 ;
  [ADR 0075](adr/0075-mesures.md)).
- [Composer une présentation](studio.md) : fonds, formats imposés, mise en page, langues
  (#143 à #150 ; [ADR 0076](adr/0076-studio.md)).
- [Extraire du texte et des tableaux](extraction.md) (#168 à #179).
- [Épingler et comparer pendant une recette](recette.md) (#180 à #191 ;
  [ADR 0079](adr/0079-recette.md)).

**Parler la langue de l'utilisateur**

- L'interface en français et en anglais : la langue du système si l'outil la parle,
  l'anglais sinon, ou celle qu'on choisit dans les réglages. Elle se décide au lancement
  ([ADR 0025](adr/0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md) ;
  issue #27). La ligne de commande reste en français.

**Se tenir à jour**

- Une version publiée cherche la suivante, la télécharge, la vérifie et la met à la place de
  l'installation — l'application, et `ccraft` posé à côté d'elle ; elle prend au relancement,
  que l'utilisateur déclenche. Trois modes, dans les réglages : *automatiques*, par défaut,
  *proposées*, *à la demande*. Un échec se dit, à l'accueil et dans les réglages
  ([ADR 0026](adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md) ;
  issue #28).


### 4.2 Ensuite

- Destinations : téléversement dans une issue GitLab ou GitHub, lien en retour ; commande au
  choix, lancée avec le chemin de l'image. Le document Markdown, son image à côté et le
  brouillon de ticket sont faits ([Répercuter une correction](diffusion.md)).

### 4.3 Plus tard — non décidé

- Capture défilante automatique : l'outil assemble, l'utilisateur fait défiler.
- Le mode opératoire en PDF ou en DOCX : il sort en Markdown
  ([ADR 0051](adr/0051-un-mode-operatoire-s-exporte-en-un-dossier-markdown-ses-lege.md)).
- Détection des visages pour le masquage.

### 4.4 Hors périmètre

Nuage ou service propre à l'outil, comptes, abonnement, activation ; montage vidéo,
micro et webcam dans un enregistrement, transcription ; Windows 10.

## 5. Exigences qui ne se négocient pas

Elles valent pour toute fonction, présente ou à venir.

1. **Le même outil partout.** Mêmes fonctions, même format, mêmes réglages sur toutes les
   plateformes. Une seule entorse admise, et nommée : la qualité de la reconnaissance de
   texte dépend du moteur du système. Pour qu'elle ne se propage pas, le texte est reconnu
   une fois, à la capture, et conservé avec elle.
2. **Ce qui sort de l'outil est aplati.** Une capture ré-éditable garde l'image d'origine
   sous ses annotations, donc sous ses masques. Presse-papiers, glisser-déposer, destinations
   et fichiers de la bibliothèque ne portent que l'image aplatie.
   L’export explicite d’une illustration autonome peut écrire un dessin SVG
   reconstruit uniquement avec ses formes visibles, sans aucun pixel source ni
   contenu sous les masques ([ADR 0072](adr/0072-illustrations.md)).
3. **Un masque détruit l'information.** L'outil de masquage produit un aplat opaque ou une
   mosaïque non reconstituable, et c'est ce qu'il propose d'abord. Il propose aussi, sous son
   nom et averti de ce qu'elle laisse, une pixelisation, qui garde la teinte de la zone et se
   reconstitue sur un texte court : choisie en connaissance de cause (issue #20), elle ne
   promet pas de détruire. Rien de ce que couvrent un aplat ou une mosaïque ne passe dans
   l'image, pas même à travers une pixelisation
   ([ADR 0022](adr/0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md)).
   Un flou qui se déchiffre n'est pas un masque et ne porte pas ce nom.
4. **Pas de capture sans autorisation.** Si le système n'a pas accordé la capture d'écran,
   l'outil le dit et ne produit pas d'image.
5. **Un échec se voit.** Un raccourci qui n'a pas pu être enregistré, une langue de
   reconnaissance absente, un raccord défilant douteux : chacun est signalé, aucun ne rend un
   résultat plausible et faux.
6. **La bibliothèque se lit sans l'outil.** L'index de recherche se reconstruit à partir des
   fichiers ; il n'est jamais la source.
7. **Rien ne dépend d'un tiers qui peut s'arrêter.** Pas de compte, pas d'activation, pas de
   moteur sous licence à échéance, pas de modèle à télécharger pour fonctionner.

## 6. Raccourcis

- **Raccourci global par défaut :** celui que le système réserve à la capture, et que
  CleanShot X et Snagit reprennent déjà — **⇧⌘4** sous macOS, **Impr. écran** sous Windows.
  Il faut pour cela désactiver celui du système. Il reste modifiable.
- **Un seul raccourci global par défaut.** Les modes se choisissent par une lettre dans la
  sélection ; les autres raccourcis globaux sont ceux des préréglages, au choix de
  l'utilisateur.
- **Règles pour tout raccourci proposé par l'outil :** jamais une touche de la rangée des
  chiffres sans ⇧, jamais un symbole décalé, jamais Ctrl+Alt sous Windows — c'est AltGr sur
  un clavier français —, et pour un raccourci global, des lettres à la même place en AZERTY
  et en QWERTY.
- Un raccourci s'enregistre par la position de la touche et s'affiche par son étiquette sur
  le clavier actif.
- **Aucun raccourci ne ferme de fenêtre** sous Windows et Linux : Ctrl+Q n'est pas un geste
  de Windows, et Q touche A, Z et S en AZERTY. Une fenêtre se ferme par sa case ou Alt+F4 ;
  l'application se quitte depuis le menu de son icône, ou en fermant l'accueil
  sous Linux quand la barre du bureau n'a pas de zone de notification
  (issue #65).
- **Ouverte deux fois sous Hyprland, l'application ne pose ses raccourcis qu'une fois.** La
  première instance les tient. La seconde le dit à l'accueil, et « Réessayer » les prend quand
  la première est fermée (issue #228).
- **⌘= et ⌘- zooment la toile de l'éditeur**, jamais l'interface entière ; ni `=` ni `-` ne
  demandent ⇧, en AZERTY comme en QWERTY. *Ajuster* n'a pas de raccourci : ⌘0 est sur la
  rangée des chiffres, et ne fait rien (issue #56).
- **Le raccourci d'un préréglage** suit ces règles par construction : ⇧ avec ⌘ ou ⌥ — Ctrl ou
  Alt sous Windows, jamais les deux —, et une lettre à la même place en AZERTY et en QWERTY
  (toutes sauf A, M, Q, W et Z), un chiffre de la rangée du haut — ⇧ est là — ou F1 à F12. Il
  se choisit dans des listes qui n'offrent que celles-là ; ⇧⌘4 reste à la capture. Un
  raccourci qui ne s'enregistre pas, ou que macOS garde pour lui, se dit à l'accueil et sous
  son préréglage (issue #34,
  [ADR 0035](adr/0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)).

Dans la sélection, **Espace** passe en mode fenêtre — le geste de macOS après ⇧⌘4 —, et
**W** aussi ; la même touche ramène à la zone (issue #9). Pendant un tracé ou sur une zone posée,
**Espace** tenue déplace la zone (issue #87,
[ADR 0064](adr/0064-la-barre-se-tient-contre-la-zone-et-espace-tenu-la-deplace.md)).
**F** passe à l'écran entier : un
clic prend l'écran sous le pointeur, Entrée celui du pointeur. **T** passe en mode texte
(issue #35). **L** pose la dernière zone capturée, si son écran est encore là ; les flèches la
déplacent d'un pixel, de dix avec ⇧, et Entrée ou un clic dedans la prend. Ce que la souris
pose se prend au relâché, ce que le clavier pose attend Entrée. **Ctrl** — ⌃ sous macOS —
tenue à ce moment fait une capture pour le presse-papiers seulement, en zone, en fenêtre ou en
écran entier (issue #73). En mode zone, ⇧ tenue pendant
le tracé fait un carré ; un rapport ou une taille se fixe dans la barre, et la dernière zone
comme ce rapport durent le temps de l'application (issue #59,
[ADR 0050](adr/0050-dans-la-selection-la-souris-prend-au-relache-le-clavier-a-en.md)). Aucune
lettre de la sélection n'est sur la rangée des chiffres ni sous AltGr. **C** copie la couleur
sous le pointeur, là où la loupe la montre (issue #66). **G** et **V** passent en mode GIF et en mode vidéo, où
la zone tracée attend Entrée ; en vidéo, **S** prend ou coupe le son du bureau (issue #317). Les
autres lettres ne sont pas
arrêtées ; la proposition avance **D** défilement, **P** épingler.

Pendant l'annotation sur l'écran, **Entrée** copie, range et ferme ; **⌘S** — Ctrl+S ailleurs —
range et ferme ; **⌘P** — Ctrl+P — range et épingle l'image à sa place ; **Échap** renonce au geste
ou au choix en cours, puis ferme ; **Espace** tenu montre ce que cachent les contrôles, et
un glisser déplace la zone (issue #87). Les outils
gardent leurs lettres de l'éditeur (issue #83).

La fenêtre prise reçoit d'office un cadre : ses coins arrondis, un fond transparent, une
ombre — sauf si elle est coupée par le bord de son écran ou le couvre ; un réglage le
retire (issue #41, [ADR 0031](adr/0031-une-fenetre-capturee-recoit-d-office-un-cadre-ses-coins-un-fo.md)). Un
réglage pose aussi l'un des cadres de l'éditeur sur chaque capture — un filet, une ombre… —,
dans son document (issue #42,
[ADR 0032](adr/0032-le-cadre-pose-d-office-s-ecrit-dans-la-configuration-comme-un.md)).

## 7. Ce qui reste ouvert

| Sujet | Où il se décide |
|---|---|
| Les lettres des modes | **Espace** et **W**, **F**, **T**, **L**, **C**, **G** et **V** sont arrêtées (issues #9, #35, #59, #66 et #317) ; chacune des autres, à la réalisation de son mode. La commande s'appelle `ccraft` |
| L'ordre de réalisation à l'intérieur de la première version | à la planification |
| Où l'outil trouve les identifiants d'une forge pour y téléverser une capture | avec la destination correspondante |
| Tout ce que range le § 4.3 | quand la première version sera en main |

## 8. Documents liés

| Document | Ce qu'il contient |
|---|---|
| [Synthèse](analyse/synthese.md) | CleanShot X et Snagit face à face, les questions du brainstorming et leurs réponses |
| [Proposition](proposition.md) | Le raisonnement, l'architecture recommandée, les pannes silencieuses à prévenir, la façon de vérifier |
| [Analyse de CleanShot X](analyse/cleanshot-x.md) · [Analyse de Snagit](analyse/snagit.md) | Le détail des deux outils de référence, avec les sources |
| [CleanShot X, d'après l'application installée](analyse/cleanshot-x-application.md) | Ce que montre la 5.0.2 lue sur le Mac : ses réglages, ceux d'Yves, et ce qu'en prendre |
| [Analyse des cadres](analyse/cadres.md) | Les cadres des outils voisins, les six styles proposés, ce qui casse en silence |
| [Journal des décisions](adr/README.md) | Les ADR |
