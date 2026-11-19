# Le format du document — versions 1 et 2

Un document décrit une capture annotée : quelle image, et quelles annotations dessus. Il ne
contient aucun pixel. Le pourquoi de ce format est dans
l'[ADR 0005](adr/0005-le-document-d-une-capture-annotee.md) ; le code qui le lit est
[`coeur/src/document.rs`](../coeur/src/document.rs).

**Deux versions.** La version 1 est figée depuis la version 0.1.0 de l'outil, son premier
exécutable distribué ([ADR 0007](adr/0007-la-version-1-du-format-reste-ouverte.md)). La
version 2 lui ajoute le [cadre](#le-cadre--version-2), et rien d'autre
([ADR 0017](adr/0017-le-cadre-entre-au-format-en-version-2-pose-apres-les-annotat.md)).

- L'outil lit les deux versions.
- Il écrit **la plus ancienne qui dit tout** : un document sans cadre s'écrit en version 1,
  et la version 0.1.0 le lit ; un document encadré s'écrit en version 2. Retirer le cadre
  d'un document le ramène à la version 1.
- Un document de version 1 qui porte un cadre est refusé : la version 0.1.0 le refuserait
  pour « champ inconnu », sans dire qu'il est trop récent.
- La version 0.1.0 refuse un document de version 2 en disant qu'elle ne connaît pas cette
  version.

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

- **Coordonnées** : des pixels de l'image d'origine, l'origine en haut à gauche. Aucune
  densité d'écran n'y entre.
- **Couleurs** : `#rrvvbb`, ou `#rrvvbbaa` avec une opacité.
- **Ordre** : les annotations se dessinent dans l'ordre de la liste ; la dernière est
  au-dessus.
- **Ce qui n'est pas connu est refusé** : un champ en trop, un type d'annotation ou une
  version inconnus, et le document n'est pas rendu du tout.
- **L'image d'origine** se désigne par un chemin relatif au dossier du document, séparé par
  des `/` sur tous les systèmes, et par l'empreinte SHA-256 des octets de son fichier. Une
  image d'une autre empreinte est refusée — y compris la même image ré-encodée.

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

## Les annotations

| `type` | Champs | Ce qu'elle dessine |
|---|---|---|
| `ligne` | `de`, `vers`, `trace` | Un trait aux bouts arrondis |
| `fleche` | `de`, `vers`, `trace` | Un trait et une pointe pleine en `vers`, longue de 4 épaisseurs, réduite si la flèche est plus courte |
| `rectangle` | `zone`, `trace`, `fond` | Un contour, à cheval sur le bord de la zone, et un fond ; l'un des deux au moins |
| `ellipse` | `zone`, `trace`, `fond` | Inscrite dans la zone ; mêmes règles que le rectangle |
| `crayon` | `points`, `trace` | Un trait à main levée, deux points au moins |
| `surligneur` | `points`, `trace` | Comme un crayon, mais il teinte ce qu'il couvre au lieu de le recouvrir : un texte noir reste noir |
| `masque` | `zone`, `motif` | Détruit ce qu'il couvre — voir plus bas |
| `texte` | `position`, `texte`, `taille`, `couleur`, `graisse`, `contour` | Un texte, écrit avec la police de l'outil — voir plus bas |

Un point s'écrit `[x, y]`. Une `zone` s'écrit `{ "x", "y", "largeur", "hauteur" }`. Un
`trace` s'écrit `{ "couleur", "epaisseur" }`, l'épaisseur en pixels.

## Le masque

Un masque **détruit l'information** ([spécification, § 5.3](specification.md#5-exigences-qui-ne-se-négocient-pas)).
Sa zone est en pixels entiers : un bord lissé laisserait voir la moitié de chaque pixel du
bord. Sa couleur est opaque, et le document qui en porte une translucide est refusé.

| `genre` | Champs | Ce qu'il met à la place de l'image |
|---|---|---|
| `aplat` | `couleur` | Une couleur unie |
| `mosaique` | `couleur`, `grain`, `graine` | Des pavés de `grain` pixels de côté, de teintes tirées autour de `couleur` à partir de `graine` |

**Aucun des deux ne lit l'image qu'il couvre.** Une mosaïque ordinaire fait la moyenne des
pixels de chaque pavé : elle garde une trace de ce qu'elle cache, et un texte pixellisé de
cette façon se retrouve en essayant des candidats jusqu'à obtenir les mêmes pavés. Celle-ci
a l'allure d'une mosaïque et rien de son contenu : deux images qui ne diffèrent que sous un
masque donnent la même image aplatie, à l'octet près — c'est ce que vérifient les tests du
cœur. La même graine donne les mêmes pavés sur toutes les machines et dans toutes les
versions : le tirage est écrit dans le cœur, il ne dépend d'aucune bibliothèque.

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

**Ce que la police n'a pas est refusé**, en nommant le caractère : un emoji, l'arabe,
l'hébreu, le chinois, le japonais. Le dessiner autrement mettrait un rectangle à la place
d'un mot. Inter couvre le français, typographie comprise — espaces insécables, guillemets,
apostrophe courbe —, le latin étendu, le grec, le cyrillique, les flèches et ✓ ✗ ⚠. Sont
refusés aussi un caractère de contrôle autre que `\n`, et un texte sans aucun signe visible.

## Le cadre — version 2

Facultatif : ce qui entoure la capture dans l'image aplatie. Il est fait de cinq éléments,
chacun facultatif — un cadre qui ne dit rien est refusé. Les styles de l'éditeur (filet,
ombre, déchiré, relief, passe-partout) n'en sont que des réglages : le document ne connaît
pas leurs noms ([analyse](analyse/cadres.md)).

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
  que du document. Ce qu'un masque couvre ne peut donc pas passer dans le cadre : deux
  images qui ne diffèrent que sous un masque donnent la même image encadrée, à l'octet près.
- **La même image partout** : le cadre se calcule en entiers, ou par les quatre opérations
  et la racine carrée, qui s'arrondissent de la même façon sur toutes les machines. Les
  dents d'une déchirure se tirent dans le cœur, comme les pavés d'une mosaïque.
