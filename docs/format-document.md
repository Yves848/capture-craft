# Le format du document — versions 1 à 11

Un document décrit une capture annotée : quelle image, et quelles annotations dessus. Il ne
contient aucun pixel de la capture — seul un [tampon](#le-tampon--version-6) bitmap porte les
siens, ceux de son propre dessin. Le pourquoi de ce format est dans
l'[ADR 0005](adr/0005-le-document-d-une-capture-annotee.md) ; le code qui le lit est
[`coeur/src/document.rs`](../coeur/src/document.rs).

## Les versions

| Version | Ce qu'elle ajoute | État |
|---|---|---|
| 1 | Ligne, flèche, rectangle, ellipse, crayon, surligneur, masque, texte ; la provenance | **figée** par la 0.1.0, la première version publiée de l'outil ([ADR 0007](adr/0007-la-version-1-du-format-reste-ouverte.md)) |
| 2 | L'étape numérotée, `etape` ; le [cadre](#le-cadre--version-2), `cadre` ([ADR 0018](adr/0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md)) ; le [masque](#le-masque) en ellipse ou en contour, et la pixelisation ([ADR 0022](adr/0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md), [ADR 0023](adr/0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md)) | **figée** par la 0.2.0 ([ADR 0017](adr/0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)) |
| 3 | La [flèche](#la-flèche) courbe, `milieu`, et à double pointe, `double` ; le [texte](#le-texte) sur un fond, `fond` ([ADR 0034](adr/0034-la-fleche-courbe-passe-par-son-milieu-le-texte-encadre-a-son-fond-version-3.md)) | **figée** par la 0.6.0 |
| 4 | Le [projecteur](#le-projecteur--version-4), `projecteur` ; la [loupe](#la-loupe--version-4), `loupe` ; la [bulle](#la-bulle--version-4), `pointe` d'un texte ; le [fond dégradé](#le-fond-dégradé--version-4) du cadre, `degrade` ([ADR 0037](adr/0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md)) | **figée** par la 0.7.0 |
| 5 | La [rotation](#la-rotation--version-5) du rectangle, de l'ellipse et du texte, `rotation` ; le [phylactère](#le-phylactère--version-5) — `forme`, `queue`, `bord` et `ombre` d'une bulle — et l'`alignement` des lignes d'un texte ; le [lien](#le-lien-de-la-loupe--version-5) d'une loupe à son détail, `lien` ; les [repères](#les-repères--version-5) du document, `reperes` ([ADR 0040](adr/0040-la-rotation-le-phylactere-le-lien-de-la-loupe-et-les-reperes.md)) | **figée** par la 0.8.0 |
| 6 | Le [tampon](#le-tampon--version-6), `tampon` : un dessin vectoriel ou une image, contenu dans le document ([ADR 0042](adr/0042-le-tampon-contient-son-dessin-vectoriel-ou-bitmap-la-version.md)) | **figée** par la 0.10.0 |
| 7 | L'[ombre](#lombre--version-7), `ombre`, de la ligne, de la flèche, du rectangle, de l'ellipse, du crayon, du texte sans fond, de l'étape et du tampon ([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md)) | **figée** par la 0.11.0 |
| 8 | Les profils de [flèche](#la-flèche) effilé et ouvert, `profil` | **figée** par la 0.13.0 |
| 9 | Les profils de [flèche](#la-flèche) élégant et chevron, ceux des styles de CleanShot ([ADR 0055](adr/0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md)) | **figée** par la 0.14.0 |
| 10 | Le [rognage](#le-rognage--version-10), `rognage` : la part de la capture qui reste ([ADR 0059](adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md)) | **figée** par la 0.16.0 |
| 11 | Les illustrations, les cotes et les [propriétés des objets](#les-propriétés-des-objets--version-11) | **figée** par la 1.0.0 |

**Un document s'écrit dans la plus ancienne version qui contient tout ce qu'il emploie** : un
document qui n'emploie rien de la version 2 s'écrit en version 1, et la 0.1.0 le lit ; dès
qu'il porte une étape, un cadre, un masque en ellipse ou en contour, ou une pixelisation, il
s'écrit en version 2 ; une flèche courbe ou à double pointe, ou un texte sur un fond, le fait
passer en version 3 ; un projecteur, une loupe, une bulle ou un fond dégradé, en version 4 ;
une rotation, une bulle d'une autre forme ou d'une autre queue, bordée ou ombrée, des lignes
centrées ou à droite, une loupe reliée à son détail ou des repères, en version 5 ; un tampon,
en version 6 ; une ombre ailleurs que sous une bulle, en version 7. Un profil de flèche
effilé ou ouvert demande la version 8 ; élégant ou chevron, la version 9. Un rognage demande la
version 10. Les illustrations, les cotes et les propriétés des objets demandent la version 11. Ces éléments retirés, il
revient à la version de ce qu'il emploie encore. Un lecteur lit toutes les versions qu'il
connaît, refuse une version plus récente en le disant, et refuse un document qui emploie ce
que sa version déclarée n'a pas — une étape dans un document de version 1, une flèche
courbe dans un document de version 2.

## Un exemple

```json
{
  "format": "capture-craft/document",
  "version": 1,
  "origine": {
    "fichier": "capture.png",
    "sha256": "9f2c…64 caractères hexadécimaux…",
    "largeur": 1920,
    "hauteur": 1080
  },
  "provenance": {
    "date": "2026-11-19T14:02:11+01:00",
    "application": "Safari",
    "fenetre": "Issue #42 — GitLab"
  },
  "annotations": [
    { "type": "fleche", "de": [400, 300], "vers": [620, 410],
      "trace": { "couleur": "#e5484d", "epaisseur": 6 } },
    { "type": "masque", "zone": { "x": 700, "y": 400, "largeur": 260, "hauteur": 32 },
      "motif": { "genre": "aplat", "couleur": "#000000" } },
    { "type": "texte", "position": [640, 260], "texte": "Ici, à corriger", "taille": 32,
      "couleur": "#e5484d", "graisse": "grasse",
      "contour": { "couleur": "#ffffff", "epaisseur": 3 } }
  ]
}
```

`ccraft nouveau capture.png` écrit un document sans annotation pour une image ; on y ajoute
les annotations à la main, en attendant l'éditeur.

## Les règles

- **Coordonnées** : des pixels de l'image d'origine, l'origine en haut à gauche, que la
  capture soit recadrée ou non. Aucune densité d'écran n'y entre.
- **Couleurs** : `#rrvvbb`, ou `#rrvvbbaa` avec une opacité.
- **Ordre** : les annotations se dessinent dans l'ordre de la liste ; la dernière est
  au-dessus.
- **Ce qui n'est pas connu est refusé** : un champ en trop, un type d'annotation ou une
  version inconnus, et le document n'est pas rendu du tout. Une version connue qui n'a pas
  le type employé l'est aussi.
- **L'image d'origine** se désigne par un chemin relatif au dossier du document, séparé par
  des `/` sur tous les systèmes, et par l'empreinte SHA-256 des octets de son fichier. Une
  image d'une autre empreinte est refusée — y compris la même image ré-encodée.
- **Une capture assemblée** — deux captures accolées dans l'éditeur ou par `ccraft accoler` —
  est un document comme un autre : son image d'origine est l'image assemblée, et ses
  annotations celles des deux, décalées avec leur image. Rien n'y dit l'assemblage
  ([ADR 0036](adr/0036-une-capture-accolee-a-une-autre-fait-une-nouvelle-image-d-origine.md)).

## La provenance

Facultative : d'où vient la capture, relevé d'office quand l'application la prend. Un
document écrit par `ccraft nouveau`, ou ouvert sur une image quelconque, n'en a pas.

| Champ | Ce qu'il porte |
|---|---|
| `date` | obligatoire — l'instant de la capture, à la seconde, avec le décalage de l'heure locale : `2026-11-19T14:02:11+01:00`, ou `Z` pour l'heure universelle. Une autre forme est refusée |
| `application` | facultatif — l'application dont une fenêtre était sous la zone capturée, son nom pour l'utilisateur |
| `fenetre` | facultatif — le titre de cette fenêtre |

La provenance reste dans le document, que la bibliothèque range à l'écart de l'image
qu'on partage ([ADR 0011](adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)) :
le titre d'une fenêtre peut être aussi confidentiel que ce qu'elle montre.

## Les propriétés des objets — version 11

Le champ facultatif `objets` décrit les annotations que l’éditeur a nommées,
cachées, verrouillées ou groupées. Chaque clé est le rang dans `annotations`,
compté à partir de zéro, **masques compris**. La pile se dessine du premier
au dernier rang. Le panneau Objets présente au premier rang ce qui est devant.

Pour un document dont les deux premières annotations sont une flèche et une
étape, ce fragment les associe et nomme la flèche.

```json
"objets": {
  "0": { "nom": "Relance", "groupe": 1 },
  "1": { "groupe": 1 }
}
```

| Propriété | Valeur si absente | Effet |
|---|---|---|
| `nom` | chaîne vide | Nom dans l’éditeur, au plus 96 caractères sans caractère de contrôle. |
| `cache` | `false` | Si vrai, l’annotation reste dans le fichier et disparaît de l’image, y compris dans les loupes. |
| `verrouille` | `false` | Si vrai, l’éditeur empêche la sélection et la modification jusqu’au déverrouillage. |
| `groupe` | aucun | Entier de 1 à 4 294 967 295 partagé par au moins deux annotations. |

Un groupe a la même visibilité et le même verrouillage pour tous ses membres.
Le lecteur refuse les groupes incohérents, les rangs absents et toute entrée qui
désigne un **masque**. Cacher un objet ne supprime aucune donnée du fichier et
ne protège aucun pixel de l’original. Seul un masque protège ces pixels dans
l’image aplatie. Les repères et le nom des objets ne sont jamais dessinés.

En modifiant l’ordre ou en supprimant des annotations à la main, reporte les
clés vers les nouveaux rangs. Retire le groupe d’un membre resté seul. Le champ
`objets` vide est omis à l’écriture. Voir [ADR 0078](adr/0078-espaces-et-objets.md).

## Les annotations

| `type` | Champs | Ce qu'elle dessine |
|---|---|---|
| `ligne` | `de`, `vers`, `trace`, `ombre` | Un trait aux bouts arrondis |
| `fleche` | `de`, `vers`, `trace`, `milieu`, `double`, `profil`, `ombre` | Par défaut, un trait et une pointe pleine en `vers`, longue de 4 épaisseurs, réduite si la flèche est plus courte ; courbe ou à double pointe en version 3 — voir plus bas |
| `rectangle` | `zone`, `trace`, `fond`, `rotation`, `ombre` | Un contour, à cheval sur le bord de la zone, et un fond ; l'un des deux au moins. Tourné en version 5 — voir plus bas |
| `ellipse` | `zone`, `trace`, `fond`, `rotation`, `ombre` | Inscrite dans la zone ; mêmes règles que le rectangle |
| `crayon` | `points`, `trace`, `ombre` | Un trait à main levée, deux points au moins |
| `surligneur` | `points`, `trace` | Comme un crayon, mais il teinte ce qu'il couvre au lieu de le recouvrir : un texte noir reste noir |
| `masque` | `zone`, `motif` | Cache ce qu'il couvre : l'aplat et la mosaïque le détruisent, la pixelisation le brouille — voir plus bas |
| `texte` | `position`, `texte`, `taille`, `couleur`, `graisse`, `contour`, `fond`, `pointe`, `alignement`, `forme`, `queue`, `bord`, `ombre`, `rotation` | Un texte, écrit avec la police de l'outil, sur un fond en version 3, en bulle en version 4, en phylactère et tourné en version 5 — voir plus bas |
| `etape` | `numero`, `centre`, `taille`, `forme`, `couleur`, `ombre` | Version 2 — une étape numérotée : une pastille pleine et son numéro — voir plus bas |
| `projecteur` | `zone`, `forme`, `voile` | Version 4 — voile l'image hors de sa zone, pour y mener l'œil — voir plus bas |
| `loupe` | `zone`, `centre`, `grossissement`, `forme`, `trace`, `lien` | Version 4 — un détail de l'image, agrandi dans une lentille, relié à elle en version 5 — voir plus bas |
| `tampon` | `zone`, `dessin`, `opacite`, `rotation`, `ombre` | Version 6 — un dessin, vectoriel ou bitmap, étiré dans sa zone — voir plus bas |

Un point s'écrit `[x, y]`. Une `zone` s'écrit `{ "x", "y", "largeur", "hauteur" }`. Un
`trace` s'écrit `{ "couleur", "epaisseur" }`, l'épaisseur en pixels. `ombre`, facultatif,
pose une [ombre](#lombre--version-7) sous l'annotation : version 5 sous une bulle, version 7
partout ailleurs.

## La rotation — version 5

`rotation`, facultatif sur un `rectangle`, une `ellipse` et un `texte` — et sur un
[`tampon`](#le-tampon--version-6), en version 6 : un nombre de degrés,
de -360 à 360, dans le sens des aiguilles d'une montre à l'écran. L'annotation tourne autour
du centre de son corps :

- **le rectangle et l'ellipse**, autour du centre de leur `zone`, qui reste celle de
  l'annotation droite ;
- **le texte**, autour du centre de ses lignes, qui est aussi celui de son fond : un fond
  déborde des lignes autant d'un côté que de l'autre. Sa `pointe`, elle, ne tourne pas :
  elle reste sur ce qu'elle désigne, et la queue s'y rend depuis le fond tourné.

À 0, ou absente, l'annotation est droite et le document n'emploie rien de la version 5. Un
masque, une loupe ou un projecteur ne tournent pas : un masque en `contour` couvre déjà
n'importe quel quadrilatère, et une lentille tournée ne grossirait plus au pixel près.

<a id="la-flèche--version-3-pour-ses-styles"></a>

## La flèche

| Champ | Ce qu'il dit |
|---|---|
| `de`, `vers` | Ses deux bouts ; la pointe est en `vers` |
| `trace` | Sa couleur et l'épaisseur de son fût |
| `milieu` | Facultatif, version 3 : la flèche est **courbe**, et passe par ce point à mi-chemin. Absent, elle est droite |
| `double` | Facultatif, version 3 : `true` pose une pointe en `de` aussi |
| `profil` | `classique` par défaut, omis à l’écriture. En version 8, `effile` élargit progressivement le fût vers la pointe et `ouvert` dessine une pointe aux ailes fines, creusée jusqu'au fût. En version 9, `elegant` et `chevron` — voir plus bas. Tous se combinent avec `milieu` et `double` |

Le fût effilé passe de 0,2 à 1,8 fois l’épaisseur du trait. Avec deux pointes, il est le
plus fin au milieu et s’élargit vers chaque extrémité.

Les profils de la version 9 dessinent les styles de flèche de CleanShot
([ADR 0055](adr/0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md)) :

- `elegant` — le style *Fancy* : un fût effilé plus fin, de 0,1 à 1,2 fois l'épaisseur du
  trait, et une pointe aux ailes recourbées. Ses coins sont ceux de la pointe pleine, à 4
  épaisseurs du sommet et 2 de l'axe ; sa base se creuse jusqu'à une encoche, sur l'axe, aux
  trois quarts de sa longueur, où le fût la rejoint ;
- `chevron` — la pointe ouverte des styles *Curved* et *Double* : deux branches de
  l'épaisseur du trait, coupées d'équerre, dont le bord extérieur part du sommet à 45° de
  l'axe et court sur 2,8 épaisseurs en profondeur comme en largeur. Le sommet est exactement
  en `vers` ; le fût, du trait ordinaire, s'arrête sous la jonction des branches.

Comme celle de la pointe pleine, la taille de ces pointes se réduit quand la corde est
plus courte qu'elles. Le dessin d'un profil est figé avec la version qui l'a apporté.

Une flèche courbe est une courbe de Bézier quadratique de `de` à `vers` : son point de
contrôle vaut `2 × milieu − (de + vers) / 2`. **Chaque pointe suit la tangente de la courbe
à son bout** — la droite qui va du point de contrôle à ce bout —, et non la corde : sans
quoi la flèche montrerait à côté de ce qu'elle désigne. Les pointes se réduisent quand la
corde est plus courte qu'elles, deux pointes se partageant la corde. Une flèche translucide
se pose d'un seul tenant : là où le fût passe sous une pointe, la couleur ne fonce pas. Un
`milieu` qui n'est pas fait de deux nombres finis est refusé.

```json
{ "type": "fleche", "de": [40, 300], "vers": [420, 120], "milieu": [120, 140], "double": true,
  "profil": "chevron", "trace": { "couleur": "#e5484d", "epaisseur": 6 } }
```

## Le masque

Un masque cache la partie de l'image que couvre sa **zone**, par un **motif**.

### La zone

| Zone | S'écrit | Version |
|---|---|---|
| Rectangle | `{ "x", "y", "largeur", "hauteur" }` | 1 |
| Ellipse | `{ "ellipse": { "x", "y", "largeur", "hauteur" } }` — inscrite dans ce rectangle | 2 |
| Contour | `{ "contour": [[x, y], [x, y], [x, y], …] }` — trois sommets au moins, le dernier rejoint le premier | 2 |

La zone est **sur la grille des pixels** : des entiers, un sommet `[x, y]` étant le coin
commun à quatre pixels. Un pixel est couvert **en entier ou pas du tout** : il l'est si son
centre est dans la zone ou sur son bord. Un bord lissé laisserait voir la moitié de chaque
pixel du bord. Un contour couvre ce qu'il entoure au moins une fois — un tracé qui se croise
ne laisse pas de trou là où il repasse ([ADR 0023](adr/0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md)).
Une zone qui ne couvre aucun pixel de l'image est refusée.

### Le motif

| `genre` | Champs | Ce qu'il met à la place de l'image | Version |
|---|---|---|---|
| `aplat` | `couleur` | Une couleur unie, opaque | 1 |
| `mosaique` | `couleur`, `grain`, `graine` | Des pavés de `grain` pixels de côté, de teintes tirées autour de `couleur` à partir de `graine` | 1 |
| `pixelisation` | `grain` | Des pavés de `grain` pixels de côté, d'au moins 4, chacun de la moyenne de ce qu'il couvre | 2 |

**L'aplat et la mosaïque ne lisent pas l'image qu'ils couvrent**
([spécification, § 5.3](specification.md#5-exigences-qui-ne-se-négocient-pas)). Une mosaïque
ordinaire fait la moyenne des pixels de chaque pavé : elle garde une trace de ce qu'elle
cache, et un texte pixellisé de cette façon se retrouve en essayant des candidats jusqu'à
obtenir les mêmes pavés. Celle-ci a l'allure d'une mosaïque et rien de son contenu. La même
graine donne les mêmes pavés sur toutes les machines et dans toutes les versions : le tirage
est écrit dans le cœur, il ne dépend d'aucune bibliothèque. Leur couleur est opaque, et le
document qui en porte une translucide est refusé.

**La pixelisation, elle, lit ce qu'elle couvre**, et c'est son rôle : elle garde la teinte
générale de la zone et en efface le détail
([ADR 0022](adr/0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md)). Elle
ne détruit pas l'information : un texte court se reconstitue. Ses pavés partent du coin haut
gauche de la zone — de son rectangle englobant, pour une ellipse ou un contour — et chacun
prend la moyenne des pixels couverts qu'il contient, couleur et opacité, sur l'image telle
que l'ont faite les annotations posées avant elle.

**Rien de ce que couvre un aplat ou une mosaïque ne passe dans l'image aplatie**, même à
travers une pixelisation : posée avant eux, elle ne compte pas les pixels qu'ils couvriront ;
posée après, elle ne voit que leur motif. Deux images qui ne diffèrent que sous les aplats
et les mosaïques donnent la même image aplatie, à l'octet près — c'est ce que vérifient les
tests du cœur.

## Le texte

Il s'écrit avec **la police de l'outil**, Inter 4.1, embarquée dans le cœur, et jamais avec
une police du système : un document donne la même image sur toutes les machines
([ADR 0006](adr/0006-le-texte-des-annotations.md)).

| Champ | Ce qu'il dit |
|---|---|
| `position` | Le coin haut gauche de la première ligne, sur la ligne d'ascendante de la police |
| `texte` | Le texte ; `\n` passe à la ligne, et rien d'autre : un texte trop long déborde |
| `taille` | Le cadratin, en pixels de l'image, plus grand que 0 et d'au plus 10 000. Une ligne occupe 1,21 fois la taille |
| `couleur` | La couleur des lettres, opaque ou non |
| `graisse` | `normale` ou `grasse` |
| `contour` | Facultatif : un liseré autour des lettres, tracé sous elles ; son `epaisseur` est ce qui dépasse des lettres |
| `fond` | Facultatif, version 3 : une couleur, celle d'un fond plein aux coins arrondis, sous les lettres et leur liseré |
| `pointe` | Facultatif, version 4 : le point que désigne le texte, qui devient une [bulle](#la-bulle--version-4). Seulement avec un `fond` |
| `alignement` | Facultatif, version 5 : `gauche` — par défaut —, `centre` ou `droite`. Chaque ligne s'aligne ainsi sur la plus longue |
| `forme`, `queue`, `bord`, `ombre` | Facultatifs, version 5 : la [forme du phylactère](#le-phylactère--version-5), sa queue, son bord et son ombre |
| `rotation` | Facultatif, version 5 : voir [la rotation](#la-rotation--version-5) |

**Le fond** déborde des lignes de 0,35 fois la `taille` à gauche et à droite, de 0,15 fois
en haut et en bas, et ses coins sont arrondis de 0,25 fois la `taille`. Ces proportions sont
celles de la version 3 : elles ne changeront pas sans une autre version. La couleur des
lettres reste celle de `couleur` : le document ne la déduit pas du fond. L'éditeur y met
l'encre qui se lit sur lui — blanche sur un fond sombre, sombre sur un fond clair.

**Ce que la police n'a pas est refusé**, en nommant le caractère : un emoji, l'arabe,
l'hébreu, le chinois, le japonais. Le dessiner autrement mettrait un rectangle à la place
d'un mot. Inter couvre le français, typographie comprise — espaces insécables, guillemets,
apostrophe courbe —, le latin étendu, le grec, le cyrillique, les flèches et ✓ ✗ ⚠. Sont
refusés aussi un caractère de contrôle autre que `\n`, et un texte sans aucun signe visible.

## La bulle — version 4

Un texte sur un fond qui a une `pointe` : le fond s'y prolonge d'une queue, un triangle dont
le sommet est la pointe. La bulle d'un mode opératoire — « cliquez ici ».

```json
{ "type": "texte", "position": [640, 200], "texte": "Le journal", "taille": 24,
  "couleur": "#ffffff", "graisse": "grasse", "fond": "#0090ff", "pointe": [600, 290] }
```

- **La queue sort du côté du fond que la pointe dépasse le plus** — le bas, le haut, la
  gauche ou la droite : une pointe loin à gauche d'un fond large prend une queue à gauche,
  pas une lame tirée du haut. Sa base, large de 0,84 fois la `taille`, suit la
  pointe le long de ce côté sans entrer dans les coins arrondis, et s'enfonce dans le fond de
  la profondeur d'un coin.
- **Fond et queue se remplissent d'un seul tenant** : une bulle translucide ne fonce pas où
  ils se recouvrent.
- **Une pointe dans le fond** ne dessine pas de queue.
- **Sont refusés** une pointe sans `fond`, et une pointe qui n'est pas faite de deux nombres
  finis.

Ces proportions sont celles de la version 4.

## Le phylactère — version 5

Une bulle de bande dessinée, ou l'encadré d'une notice : un texte sur un fond, dont la forme,
la queue, le bord et l'ombre se règlent. Absents, ces champs laissent la bulle de la version 4
telle quelle, à l'octet près.

```json
{ "type": "texte", "position": [640, 372], "texte": "Et le jeton,\nil part aussi ?",
  "taille": 18, "couleur": "#111111", "graisse": "grasse", "fond": "#ffffff",
  "pointe": [610, 322], "alignement": "centre", "forme": "nuage", "queue": "pensee",
  "bord": { "couleur": "#111111", "epaisseur": 2 }, "ombre": true }
```

| Champ | Ce qu'il dit | Absent |
|---|---|---|
| `forme` | `arrondie` — le fond des versions 3 et 4 —, `rectangle` — aux coins vifs —, `ovale` — l'ellipse qui passe par les quatre coins du fond —, `nuage` — l'ovale bordé de festons — ou `cri` — l'ovale hérissé de pointes inégales | `arrondie` |
| `queue` | `pointe` — le triangle de la version 4 —, `courbe` — aux côtés courbes, qui s'effile —, `pensee` — trois ronds qui décroissent jusqu'à la pointe — ou `trait` — un trait droit jusqu'à elle. Seulement avec une `pointe` | `pointe` |
| `bord` | Un `trace` : un liseré tout entier à l'extérieur du fond et de sa queue | Pas de bord |
| `ombre` | `true` : une ombre douce sous le fond et sa queue. Sans fond, c'est l'[ombre de la version 7](#lombre--version-7), sous les lettres | Pas d'ombre |

- **Les mesures suivent la `taille`** :
  - les festons d'un nuage ont un rayon de 0,5 fois la `taille`, espacés de 1,5 rayon ;
  - les pointes d'un cri mesurent de 0,5 à 1 fois la `taille`, toutes les 0,9 fois ;
  - les ronds d'une pensée ont des rayons de 0,3, 0,2 et 0,12 fois la `taille`.

  Les ronds s'espacent également jusqu'à la pointe, que le dernier touche. Trop près du fond,
  ils rapetissent, puis disparaissent.
- **Le trait d'une queue `trait`** a la couleur et l'épaisseur du bord. Sans bord, il prend la
  couleur du fond, avec le dixième de la `taille` pour épaisseur.
- **L'ombre** est noire, d'opacité 0x40. Son flou vaut 0,3 fois la `taille`, entre 2 et 40
  pixels, et elle chute du tiers de ce flou.
- **D'un seul tenant.** Fond, festons, pointes, ronds, queue et bord se peignent sans se
  recouvrir. Une bulle translucide ne fonce nulle part, et son bord ne se voit pas à travers
  son fond.
- **Sont refusés** :
  - une `forme` ou un `bord` sans `fond` ; une `ombre` sans `fond` avant la version 7 ;
  - une `queue` sans `pointe` ;
  - un `bord` d'épaisseur nulle.

## L'étape numérotée

Version 2. Une pastille pleine et, dessus, son numéro : les étapes d'un mode opératoire.

```json
{ "type": "etape", "numero": 3, "centre": [640, 260], "taille": 30, "forme": "cercle",
  "couleur": "#e5484d" }
```

| Champ | Ce qu'il dit |
|---|---|
| `numero` | Un entier de 0 à 4 294 967 295 |
| `centre` | Le centre de la pastille |
| `taille` | La hauteur de la pastille, en pixels de l'image, plus grande que 0 et d'au plus 10 000 |
| `forme` | `cercle` — un disque — ou `carre` — un carré aux coins arrondis du cinquième de la taille environ (22 %) |
| `couleur` | Le fond de la pastille, opaque ou non |

Le reste se déduit, et fait partie du rendu :

- **le numéro** s'écrit en chiffres arabes, avec la police de l'outil en grasse, d'un
  cadratin de 0,6 fois la taille ; il est centré sur la pastille par son encre, et non par
  l'avance de ses chiffres ;
- **la pastille s'allonge** quand le numéro ne tient plus : elle est large de la taille, ou
  de l'encre du numéro plus la moitié de la taille si c'est plus. Le cercle devient une
  gélule, le carré un rectangle ; les chiffres, eux, ne rapetissent pas — de l'étape 1 à
  l'étape 12, ils ont la même hauteur ;
- **l'encre du numéro** est blanche sur un fond sombre, `#111111` sur un fond clair : clair
  quand 0,299 R + 0,587 V + 0,114 B dépasse 160, l'opacité du fond n'y entrant pas.

## Le projecteur — version 4

Un voile sur l'image, percé là où l'on veut mener l'œil : « regardez ici », sans rien dessiner
sur ce qu'on montre.

```json
{ "type": "projecteur", "zone": { "x": 58, "y": 218, "largeur": 730, "hauteur": 34 },
  "forme": "rectangle", "voile": "#0b0d1299" }
```

| Champ | Ce qu'il dit |
|---|---|
| `zone` | Ce qui reste éclairé |
| `forme` | `rectangle`, ou `ellipse` inscrite dans la zone |
| `voile` | La couleur du voile ; son opacité fait sa densité. Entièrement transparente, elle est refusée |

**Tous les projecteurs d'un document percent un même voile** :

- **Une seule pose.** Le voile se pose une fois, à la place du premier projecteur de la liste,
  percé de l'union de toutes leurs zones.
- **Avant et après lui.** Ce qui est dessiné avant le premier projecteur est voilé hors des
  zones ; ce qui l'est après reste vif. L'éditeur range donc les projecteurs en tête : les
  flèches et les bulles restent nettes partout.
- **Un seul voile.** Deux projecteurs de voiles différents sont refusés : l'un des deux serait
  ignoré sans que rien ne le dise.
- **Accolée à une autre**, une capture garde son voile sur elle seule : l'assemblage ajoute à
  la fin des projecteurs rectangulaires qui éclairent la capture qui n'en avait pas, et la
  marge transparente. Si la pièce avait un autre voile, elle prend celui de la capture, et
  l'outil le dit. Rien ne distingue ces projecteurs des autres : supprimer celui de la capture
  laisse le voile, qui la couvre alors tout entière, flèches et bulles comprises — il se pose
  à la première zone ajoutée, en fin de liste —, tant qu'ils restent.

Le voile ne lit pas l'image : il assombrit d'une quantité qui ne dépend que du document. **Il
n'est pas un masque** : ce qu'il assombrit se lit encore, et un secret hors des zones reçoit
son aplat ou sa mosaïque (spécification, § 5.3).

## La loupe — version 4

Un détail de l'image, agrandi dans une lentille : le bouton trop petit pour se lire sur la
capture entière.

```json
{ "type": "loupe", "zone": { "x": 66, "y": 380, "largeur": 60, "hauteur": 22 },
  "centre": [1010, 470], "grossissement": 3, "forme": "rectangle",
  "trace": { "couleur": "#ffffff", "epaisseur": 3 } }
```

| Champ | Ce qu'il dit |
|---|---|
| `zone` | Le détail agrandi, en pixels entiers. Il tient dans l'image et n'est pas vide |
| `centre` | Le centre de la lentille, où qu'elle soit — sur son détail ou loin de lui |
| `grossissement` | De 2 à 8 : chaque pixel du détail devient un carré de ce côté |
| `forme` | `rectangle`, aux coins arrondis de 8 % du petit côté — 28 pixels au plus —, ou `ellipse` |
| `trace` | Le trait qui cerne la lentille |

- **La lentille** mesure la zone multipliée par le grossissement. Son coin haut gauche est le
  centre moins sa demi-taille, arrondi au pixel : chaque pixel agrandi tombe sur des pixels
  entiers.
- **L'agrandissement est au plus proche** : pas de lissage. Une interface reste nette, et les
  octets sont les mêmes sur toutes les machines.
- **Elle se pose sur une ombre douce** noire, d'opacité 0x48. Son flou est le dixième du petit
  côté, entre 2 et 40 pixels, et elle chute du tiers de ce flou.

**Ce que la loupe montre** est la toile telle que l'ont faite les annotations posées avant
elle, avec deux règles :

- **Sans le voile des projecteurs.** Elle met un détail en avant, comme eux, et le montre net
  même hors de leurs zones.
- **Après les aplats et les mosaïques qui la suivent.** Ce qu'ils couvrent ne passe jamais par
  la lentille, comme ailleurs (spécification, § 5.3) : deux images qui ne diffèrent que sous
  eux donnent la même image, à l'octet près.

## Le lien de la loupe — version 5

`lien`, facultatif : la loupe cerne son détail et le relie à sa lentille.

```json
{ "type": "loupe", "zone": { "x": 560, "y": 226, "largeur": 120, "hauteur": 26 },
  "centre": [1040, 140], "grossissement": 3, "forme": "rectangle",
  "trace": { "couleur": "#ffffff", "epaisseur": 3 }, "lien": "faisceau" }
```

**Le cadre du détail** a la forme et le trait de la lentille. Ses coins arrondis sont ceux de
la lentille, à l'échelle du détail. Il passe tout entier à l'extérieur de la `zone`.

**Les liens :**

| `lien` | Ce qui relie le cadre à la lentille |
|---|---|
| `net` | Deux traits fins, par l'extérieur, de 0,6 fois l'épaisseur du trait |
| `pointille` | Les mêmes, et le cadre du détail, en pointillé |
| `faisceau` | Les deux traits, et le faisceau qu'ils bordent, teinté de la couleur du trait au cinquième de son opacité. Le détail n'est pas teinté |
| `bulle` | La lentille s'étire en une queue pleine jusqu'au cadre du détail |
| `eclair` | Un éclair, de la couleur du trait, du cadre à la lentille |

- **Le lien ne lit pas l'image, et il n'entre jamais dans le détail.** Il se dessine avant la
  lentille et son ombre, qui le recouvrent là où ils se touchent. Ce que la lentille montre
  n'en dépend donc pas.
- **Lentille et cadre qui se touchent ne se relient pas** : le cadre seul se dessine, sous la
  lentille qui le couvre en partie.

## Le cadre — version 2

Facultatif : ce qui entoure la capture dans l'image aplatie. Il est fait de cinq éléments —
six en version 4, avec le fond dégradé —, chacun facultatif : un cadre qui ne dit rien est
refusé. Les styles de l'éditeur (filet, ombre, déchiré, relief, passe-partout, fond) n'en sont
que des réglages : le document ne connaît pas leurs noms ([analyse](analyse/cadres.md)).

```json
"cadre": {
  "bord": { "genre": "dechire", "cotes": ["droite", "bas"], "profondeur": 9, "pas": 13,
            "graine": 4127509307 },
  "ombre": { "couleur": "#00000050", "flou": 6, "decalage": [1, 2] }
}
```

| Champ | Ce qu'il porte | Absent |
|---|---|---|
| `bord` | La forme du bord de l'image — voir plus bas | Droit |
| `bordure` | `{ "couleur", "epaisseur", "relief" }` : une bande autour de l'image, hors d'elle, qui suit son bord. `relief`, facultatif : `saillant` ou `creux`, la lumière venant d'en haut à gauche | Pas de bordure |
| `ombre` | `{ "couleur", "flou", "decalage" }` : la silhouette de l'image et de sa bordure, décalée de `[x, y]` pixels, estompée sur `flou` pixels ; l'opacité de la couleur fait son intensité | Pas d'ombre |
| `marge` | L'espace autour de l'image et de sa bordure, en pixels, de chaque côté | 0 |
| `fond` | La couleur sous tout le reste : la marge, et les pixels transparents de l'image | Transparent |
| `degrade` | Version 4 : un [fond dégradé](#le-fond-dégradé--version-4), à la place du fond uni — l'un ou l'autre, pas les deux | Pas de dégradé |

| `genre` du bord | Champs | Ce qu'il fait |
|---|---|---|
| `droit` | — | Rien : la forme par défaut |
| `arrondi` | `rayon` | Arrondit les quatre coins de l'image ; un rayon plus grand que la moitié du petit côté s'y ramène |
| `dechire` | `cotes`, `profondeur`, `pas`, `graine` | Arrache les côtés nommés — `haut`, `droite`, `bas`, `gauche`, chacun une fois — de dents d'au plus `profondeur` pixels, espacées de `pas` pixels en moyenne, tirées de `graine`. La profondeur se ramène au tiers du petit côté |

**Les règles du cadre :**

- **Les mesures** sont des pixels de l'image, entiers, d'au plus 1 000 : épaisseur et rayon
  d'au moins 1, profondeur d'au moins 1, pas d'au moins 2. L'image encadrée ne dépasse pas
  16 384 × 16 384 pixels.
- **L'image grandit** de la bordure et de la marge sur chaque côté ; là où l'ombre déborde
  de la marge, la marge s'élargit pour qu'elle ne soit jamais coupée.
- **Une déchirure emporte ce qu'elle coupe**, annotations comprises.
- **Sont refusés** : un cadre vide ; une bordure en relief sur un bord déchiré ; une ombre
  entièrement transparente.
- **Le cadre se pose après les annotations, et ne lit pas l'image.** Il en recopie les
  pixels là où le bord la garde ; la forme, la bordure, son relief et l'ombre ne dépendent
  que du document. Ce qu'un aplat ou une mosaïque couvre ne peut donc pas passer dans le cadre : deux
  images qui ne diffèrent que sous l'un d'eux donnent la même image encadrée, à l'octet près.
  Le filigrane d'une sortie, quand il y en a un, se pose entre les deux : sur la capture
  annotée, sous le cadre ([ADR 0020](adr/0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md)).
- **La même image partout** : le cadre se calcule en entiers, ou par les quatre opérations
  et la racine carrée, qui s'arrondissent de la même façon sur toutes les machines. Les
  dents d'une déchirure se tirent dans le cœur, comme les pavés d'une mosaïque.

## Le fond dégradé — version 4

Un fond qui passe d'une couleur à l'autre, sous la marge du cadre et les pixels transparents de
l'image : la vitrine d'une page de présentation.

```json
"cadre": {
  "bord": { "genre": "arrondi", "rayon": 10 },
  "ombre": { "couleur": "#00000052", "flou": 24, "decalage": [0, 8] },
  "marge": 48,
  "degrade": { "couleurs": ["#6366f1", "#a855f7", "#ec4899"], "sens": "bas-droite" }
}
```

| Champ | Ce qu'il dit |
|---|---|
| `couleurs` | De 2 à 4 couleurs, également espacées, la première au départ |
| `sens` | `bas`, `droite`, `bas-droite` — du coin haut gauche au coin bas droit —, ou `haut-droite` — du coin bas gauche au coin haut droit |

- **Le calcul.** Chaque pixel prend sa place le long du sens en entiers, et ses couleurs se
  mêlent composante par composante, opacité comprise. L'arrondi de chacune passe par une trame
  ordonnée de Bayer, 8 × 8 : un dégradé lent ne fait pas de bandes, et donne les mêmes octets
  sur toutes les machines.
- **Les refus.** Sont refusés un `degrade` avec un `fond`, et moins de 2 ou plus de 4 couleurs.

## La simplification — version 11

Le champ facultatif `illustration` ajoute des formes opaques entre la capture et les
annotations. Le document de travail conserve les pixels d’origine. Un détail
simplifié reste récupérable et les formes ne comptent jamais comme masques.

```json
"illustration": {
  "autonome": true,
  "objets": [
    { "id": 1, "cadre": { "x": 20, "y": 30, "largeur": 150, "hauteur": 18 },
      "forme": "barre", "couleur": 3, "role": "manuel" }
  ]
}
```

- `objets` en ordre de peinture, 8 192 au plus. Chaque `id` entier positif est
  unique dans l’illustration. Le `cadre` non vide reste dans la capture en
  pixels d’origine. `couleur` désigne la palette de 0 à 4.
- `forme` admet `barre`, `aplat`, `arrondi`, `disque`, `image` et `plus`. Le
  pictogramme `image` est géométrique. `role` admet `manuel`, `texte`, `entete`,
  `bouton`, `icone`, `image` et `tableau`. Un objet `conserve` laisse son détail
  visible. Sur papier autonome, où il n’y a plus de détail, sa forme le représente.
  Un objet `a_revoir` interdit la validation. Ces deux indicateurs sont faux par défaut.
- `style` accepte une `palette` de cinq couleurs opaques, un `detail` de 1 à 3,
  les indicateurs `textes`, `boutons`, `images`, `tableaux`, `garder_entetes`,
  `garder_cibles` et les formes `forme_texte`, `forme_image`, `forme_bouton`.
  La réouverture reprend les objets et le style du document.
- `autonome` vaut faux par défaut. Sur papier autonome, les primitives qui
  dépassent le cadrage ou rencontrent un masque sont écartées en entier.
  L’éditeur calcule `approbation` après relecture de l’illustration. Modifier
  l’image, les formes, le cadre, le rognage ou les annotations impose une
  nouvelle relecture avant la diffusion. Ne jamais fabriquer cette valeur.

Le [choix du SVG autonome](adr/0072-illustrations.md) limite les documents
exportables. L’[exemple complet](../essai/illustration.json) se lit avec le PNG d’essai.

## Le rognage — version 10

Facultatif, au niveau du document, à côté d'`annotations` : la part de la capture qui reste
dans l'image aplatie. Absent, elle y est entière
([ADR 0059](adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md)).

```json
"rognage": { "x": 240, "y": 96, "largeur": 1280, "hauteur": 720 }
```

Un rectangle de pixels entiers de l'image d'origine, tout entier dans elle, d'un pixel au
moins ; une zone qui en sort est refusée.

- **Il se découpe après les annotations et les masques**, dont les coordonnées ne bougent
  pas : une loupe montre encore un détail coupé, et une pixelisation à cheval sur le bord garde
  ses pavés. Une annotation tout entière hors de la zone ne se voit pas.
- **Le [filigrane](format-configuration.md) et le [cadre](#le-cadre--version-2) viennent après
  lui**, sur ce qui reste.
- **Il n'efface rien** : l'image d'origine garde ce qui est coupé, comme ce que couvrent les
  masques. C'est l'image aplatie qui se partage.
- **Accolée à une autre**, une capture recadrée y entre telle qu'on la voit. Ses annotations
  restent modifiables si elles tiennent toutes dans la zone ; sinon elles entrent dans l'image.

## Les repères — version 5

Facultatif, au niveau du document, à côté d'`annotations` : les guides de la mise en page,
que l'éditeur tire de ses règles pour aligner et aimanter. **Ils ne se dessinent pas** :
l'image rendue est la même avec ou sans eux.

```json
"reperes": { "verticaux": [60, 880], "horizontaux": [470] }
```

| Champ | Ce qu'il porte |
|---|---|
| `verticaux` | Les abscisses des repères verticaux, en pixels de l'image, de 0 à sa largeur |
| `horizontaux` | Les ordonnées des repères horizontaux, de 0 à sa hauteur |

Chacun est facultatif, mais l'un des deux au moins a un repère : des repères vides ne
s'écrivent pas. Au plus 256 repères de chaque sens. Accolée à une autre, une capture garde ses
repères, décalés avec elle ; ceux de la pièce ne la suivent pas, comme son cadre.

## L'ombre — version 7

`"ombre": true` sur une ligne, une flèche, un rectangle, une ellipse, un crayon, un texte sans
fond, une étape ou un tampon : une ombre douce et noire, tirée de ce que l'annotation dessine,
qui se détache vers le bas. Absent ou `false`, pas d'ombre, et le document n'emploie rien de
la version 7 ([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md)).

```json
{ "type": "fleche", "de": [120, 80], "vers": [400, 260],
  "trace": { "couleur": "#e5484d", "epaisseur": 6 }, "ombre": true }
```

- **Elle se tire de ce qui est dessiné** : le trait, la pointe, le fond, les lettres et leur
  liseré, la pastille et son numéro, le dessin du tampon — à son opacité. Ce dessin, estompé,
  devient l'ombre, d'une opacité de 0x70 là où il est plein.
- **Son estompe suit l'annotation** :
  - l'épaisseur du trait, pour la ligne, la flèche, le crayon, et le rectangle ou l'ellipse
    qui ont un `trace` ;
  - 0,06 fois le petit côté de la zone, pour un rectangle ou une ellipse sans trait, et pour
    le tampon ;
  - 0,12 fois la `taille` d'un texte ; 0,25 fois celle d'une étape.

  Elle reste entre 2 et 40 pixels, arrondie au pixel, et l'ombre tombe vers le bas de la
  moitié de son estompe, arrondie au-dessus.
- **Elle se pose juste sous l'annotation**, à sa place dans la liste : ce qui est dessiné
  avant elle s'assombrit, ce qui vient après la recouvre.
- **Sous une bulle**, c'est l'ombre de la version 5, sous le fond et sa queue, aux mesures du
  [phylactère](#le-phylactère--version-5).
- **Le surligneur, le masque, le projecteur et la loupe n'en ont pas** : le surligneur
  foncerait ce qu'il éclaire, et la loupe a la sienne. `ombre` y est refusé, comme un champ
  inconnu.

Ces proportions sont celles de la version 7 : elles ne changeront pas sans une autre version.

## Le tampon — version 6

Un dessin qu'on appose tel quel : une icône, un tampon encreur — « APPROUVÉ »,
« CONFIDENTIEL » —, un logo, un morceau de capture détouré. **Le document contient le
dessin** : il se rend de la même façon partout, que la bibliothèque de tampons d'où il vient
ait changé ou qu'elle manque sur la machine qui le lit
([ADR 0042](adr/0042-le-tampon-contient-son-dessin-vectoriel-ou-bitmap-la-version.md)).

```json
{ "type": "tampon", "zone": { "x": 1500, "y": 60, "largeur": 96, "hauteur": 96 },
  "dessin": { "vecteur": { "largeur": 100, "hauteur": 100, "formes": [
    { "chemin": "M50 4 C75 4 96 25 96 50 C96 75 75 96 50 96 C25 96 4 75 4 50 C4 25 25 4 50 4 Z",
      "fond": "#30a46c" },
    { "chemin": "M29 51 L44 66 L72 36", "trace": { "couleur": "#ffffff", "epaisseur": 10 } }
  ] } },
  "opacite": 90, "rotation": -8 }
```

| Champ | Ce qu'il porte |
|---|---|
| `zone` | Où le dessin s'étire, en pixels de l'image : sa boîte de dessin — ou son image — y est mise à l'échelle, sur chaque axe. Pour ne pas le déformer, la zone garde les proportions du dessin |
| `dessin` | `{ "vecteur": … }` ou `{ "image": … }`, l'un des deux — voir dessous |
| `opacite` | Facultatif : de 1 à 100 pourcents, 100 par défaut. Le tampon se pose d'un bloc : deux formes qui se recouvrent ne foncent pas là où elles se touchent |
| `rotation` | Facultatif : voir [la rotation](#la-rotation--version-5) ; le tampon tourne autour du centre de sa zone |

**Rien du tampon ne sort de sa zone** : une forme qui déborde de sa boîte de dessin y est
coupée. La place d'un tampon dans l'image est donc sa zone, tournée.

### Le dessin vectoriel

`{ "largeur", "hauteur", "formes" }` : une boîte de dessin de `largeur` × `hauteur` unités —
positives, de 100 000 au plus —, et de 1 à 1 024 formes, dessinées dans l'ordre, la dernière
au-dessus. Une forme :

| Champ | Ce qu'il porte |
|---|---|
| `chemin` | Un chemin dans la syntaxe de l'attribut `d` de SVG, en unités de la boîte : les commandes `M` `L` `H` `V` `C` `S` `Q` `T` `Z`, absolues en capitales, relatives en minuscules. L'arc `A` n'est pas pris : il s'écrit en courbes `C`. Les chemins de toutes les formes font au plus 1 Mio |
| `fond` | Facultatif : la couleur qui remplit le chemin, selon la règle non nulle, celle de SVG |
| `trace` | Facultatif : le trait du chemin, `{ "couleur", "epaisseur" }`, l'épaisseur en unités de la boîte ; bouts et angles arrondis, par-dessus le fond |

L'un des deux, `fond` ou `trace`, au moins. Le texte d'un tampon encreur est fait des contours
des lettres, des chemins comme les autres : il ne dépend d'aucune police une fois posé.

### Le dessin bitmap

`"image": "data:image/png;base64,…"` : un fichier PNG, en base64, de 4 Mio au plus et de
4 096 pixels au plus de chaque côté, qui ne soit pas tout transparent. Sa transparence est
celle du tampon. Réduite, l'image se lisse comme le logo d'un filigrane ; agrandie, elle
s'interpole. L'éditeur et `ccraft tamponner` réécrivent le PNG qu'on leur donne : le document
n'en garde que les pixels et la densité, rien de ce que le fichier portait d'autre.

**Une image tamponnée voyage dans le document**, et le document se partage moins que l'image
aplatie, mais il se partage : ce qu'on détoure d'une capture, on le donne.

## Cotations conservées

La version 11 accepte aussi le tableau facultatif `cotes`. Chaque cote porte
`axe` (`horizontal`, `vertical`, `libre`, `zone` ou `angle`), trois points
`a`, `b`, `c` et un `libelle` d'au plus 96 caractères sans contrôle.
Un point est une paire [x, y] de coordonnées entières en pixels du fichier.
Le troisième point sert uniquement à l'angle BAC. Sans `echelle`, les
longueurs restent en pixels. Avec `echelle` entre 0,01 et 100, le rendu
divise les pixels par ce nombre et indique l'unité logique. Les angles
s'expriment en degrés. Le document accepte au plus 512 cotes.

Les cotes se dessinent avant les annotations et leurs masques. Un repère
temporaire, une palette ou une règle de projet ne rejoint jamais cette liste.
Modifier la liste exige de relire une illustration approuvée. Le rendu SVG
autonome refuse les cotes. Les rendus PNG les aplatissent.
