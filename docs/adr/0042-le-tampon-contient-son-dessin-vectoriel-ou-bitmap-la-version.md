# ADR 0042 — Le tampon contient son dessin, vectoriel ou bitmap : la version 6 du format

- **Date** : 2026-11-29
- **Statut** : proposé
- **Portée** :
  - Le document : l'annotation `tampon` et son dessin (`coeur/src/document.rs`,
    `coeur/src/tampon.rs`, `coeur/src/chemin.rs`), leur rendu et leur boîte
    (`coeur/src/rendu.rs`, `coeur/src/boite.rs`). Ouvre la version 6 du format, selon
    l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md) ; la
    0.8.0 a figé la version 5.
  - Le détourage (`coeur/src/detourage.rs`) et la bibliothèque standard
    (`coeur/src/modeles.rs`).
  - Les tampons de l'utilisateur et le détourage dans l'éditeur (`app/src/tampons.rs`), et la
    ligne de commande (`ccraft tampons`, `tamponner`, `detourer`).
  - Nuance l'[ADR 0005](0005-le-document-d-une-capture-annotee.md) : un document peut
    désormais porter des pixels — ceux d'un tampon bitmap, jamais ceux de son image d'origine.

## Contexte

L'issue #53 demande des tampons : un clipart ou un bitmap qu'on appose sur une image, une
bibliothèque de tampons standards, et la création d'un tampon depuis une capture, son fond
retiré par un détourage. Un tampon peut être vectoriel ou bitmap.

Jusqu'ici, tout ce qu'une annotation dessine se décrit en quelques nombres — une couleur, une
zone, un texte que la police embarquée façonne (ADR 0006). Un tampon apporte un dessin
arbitraire, et l'ADR 0005 a fait du document un JSON qui ne contient aucun pixel et désigne
son image par un chemin et une empreinte. Il faut décider où vit le dessin d'un tampon posé.

Trois faits pèsent :

- un document se rend aussi ailleurs que là où il a été annoté : `ccraft rendre` dans un
  pipeline, le skill des agents (ADR 0027), un autre poste. Les tampons de l'utilisateur, eux,
  vivent sur son poste ;
- les encreurs standards — « APPROUVÉ », « CONFIDENTIEL » — ont un texte qui suit la langue
  de l'interface (`app/src/textes/fr.rs`, `en.rs`) ;
- le détourage lit des pixels de la capture. Ceux de l'image d'origine sont, sous un masque,
  ce que l'ADR 0005 protège.

## Options pesées

**Où vit le dessin d'un tampon posé**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le document contient le dessin** : un vecteur (formes en chemins de la syntaxe `d` de SVG, sans arc) ou une image PNG en URL `data:` | Le document se suffit : il se rend pareil partout, que la bibliothèque ait changé ou manque. Un tampon posé ne change plus | Un document plus lourd : jusqu'à 4 Mio d'image par tampon, en base64 (+33 %). Un dessin corrigé dans la bibliothèque ne corrige pas les captures déjà tamponnées | **retenue** |
| Le document désigne le tampon par son nom : `"tampon": "approuve"`, ou le chemin d'un tampon de l'utilisateur | Le plus léger ; un dessin retouché se propage. La forme la plus tentante, celle d'une bibliothèque de symboles | Rend une capture dépendante d'un dossier de son poste : ailleurs, le tampon manque. Pire, en silence : un encreur rendu sous une autre langue change de texte, un dessin retouché change des images déjà envoyées, et un réexport ne redonne plus l'image partagée | écartée : la panne est silencieuse |
| Le tampon est un fichier à côté du document, désigné par chemin et empreinte, comme l'image d'origine | Tient la lettre de l'ADR 0005 : pas de pixel dans le JSON | Un fichier de plus par tampon, qui doit suivre la capture dans chaque copie, déplacement et mise à la corbeille (ADR 0014) : chaque oubli casse le document. Le JSON n'en dit pas plus sur ce qu'il porte | écartée : beaucoup de fichiers à garder ensemble, pour un principe que le contenu ne menace pas (voir plus bas) |
| Le tampon s'imprime dans l'image d'origine, comme un assemblage (ADR 0036) | Aucun changement de format | Plus d'opacité, de taille ni de place à reprendre après coup : le tampon n'est plus une annotation | écartée : ne répond pas à l'issue |

**Le vecteur** : SVG entier, lu par `resvg`, aurait accepté les fichiers du commerce. Mais
il apporte du texte, du CSS et des ressources externes à lire, et une dépendance lourde
dans le cœur que l'ADR 0004 veut sobre. Le format retient les chemins seuls, peints de
couleurs du document. L'arc `A` n'y est pas : il s'écrit en courbes `C`.

**D'où le détourage tire ses pixels** : de l'image telle qu'on la voit, annotations et
masques posés, sans le cadre. Tirés de l'origine, ils rendraient lisible dans un tampon, puis
dans tout document où on le pose, ce qu'un masque cache. Cette fuite serait silencieuse.
C'est elle qui garde l'esprit de l'ADR 0005 : un document porte les pixels d'un tampon,
jamais ceux d'une origine masquée.

**Les tampons de l'utilisateur** : des fichiers PNG dans le dossier `tampons`, à côté du
fichier de configuration (`%APPDATA%\Capture-Craft\tampons` sous Windows). Dans la
configuration en base64, ils l'auraient alourdie à chaque lecture, et partagée avec elle ;
dans la bibliothèque des captures, ils s'y seraient mêlés. Un dossier de PNG se voit, se
sauvegarde et se remplit sans l'outil.

## Décision

Une annotation `tampon` contient son dessin — un vecteur de chemins peints ou une image PNG
en URL `data:` — dans la version 6 du format ; aucun document ne désigne un tampon par son nom
ou par un fichier ; le détourage lit l'image annotée et masquée, sans son cadre.

## Conséquences

- **Ce que ça coûte** : des documents plus lourds, jusqu'à 4 Mio par image tamponnée ; la
  même image posée dix fois est contenue dix fois. Un tampon bitmap voyage en clair dans le
  JSON : qui l'ouvre dans un éditeur de texte peut en extraire l'image. La CLI et l'éditeur
  réécrivent tout PNG importé, pour n'en garder que les pixels et la densité.
- **Ce que ça ferme** : une bibliothèque qui corrigerait les captures déjà tamponnées. Les
  fichiers SVG du commerce, tant que le cœur ne lit que des chemins. Un tampon qui laisse voir
  ce qu'un masque cache : les annotations qui passent dans la zone détourée entrent dans le
  tampon, il faut les ôter d'abord.
- **Ce qui la remettrait en cause** : des documents que leurs tampons rendraient trop lourds
  à lire ou à copier — un dessin mis en commun dans le document, désigné par ses poses,
  deviendrait alors une version suivante du format.

## Suites

- Importer un SVG simple (chemins et couleurs) comme tampon vectoriel de l'utilisateur :
  l'éditeur n'en crée aujourd'hui que des bitmaps — détourés, ou importés d'un PNG.
