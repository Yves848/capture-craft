# Le format de la configuration

La configuration de Capture-Craft tient dans un seul fichier JSON, écrit par la fenêtre des
réglages et lisible sans l'outil
([ADR 0019](adr/0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)).
Elle règle aujourd'hui le filigrane
([ADR 0020](adr/0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md)).

| Système | Fichier |
|---|---|
| macOS | `~/Library/Application Support/Capture-Craft/configuration.json` |
| Windows | `%APPDATA%\Capture-Craft\configuration.json` |
| Linux | `~/.config/Capture-Craft/configuration.json` |

La variable `CAPTURE_CRAFT_CONFIGURATION` désigne un autre fichier. Un fichier absent est la
configuration par défaut : aucun filigrane nulle part. `ccraft rendre DOCUMENT
--filigrane CONFIGURATION.json` pose le filigrane d'un tel fichier sur l'image rendue.

## Ce qu'elle refuse

Comme le document, la configuration refuse ce qu'elle ne connaît pas : un champ inconnu, une
autre version, une valeur hors de ses bornes, un texte que la police ne dessine pas, un logo
illisible. Elle est alors **illisible en entier** : aucun filigrane n'est posé, et chaque
sortie de l'image le dit — l'accueil, les réglages, le message de la copie et de
l'enregistrement. Rien n'est ramené dans ses bornes en silence : un réglage corrigé sans le
dire ne donnerait pas ce que dit le fichier. Le premier réglage fait ensuite dans la fenêtre
met le fichier illisible de côté, sous `configuration illisible.json`, et en écrit un neuf.

## Exemple

`essai/configuration.json` en est un complet, logo compris. Sans logo :

```json
{
  "format": "capture-craft/configuration",
  "version": 1,
  "filigrane": {
    "a_la_copie": true,
    "a_l_enregistrement": false,
    "dessin": {
      "texte": "© Exemple SA\nConfidentiel",
      "graisse": "grasse",
      "couleur": "#ffffff",
      "lisere": "#111111",
      "opacite": 70,
      "hauteur": { "type": "relative", "pourcent": 4.0 },
      "angle": 0.0,
      "disposition": { "type": "ancre", "ancre": "bas_droite", "marge": 2.0 }
    }
  }
}
```

## Les champs

**L'en-tête** : `format` vaut `capture-craft/configuration`, `version` vaut `1`.

**`filigrane`** :

| Champ | Ce qu'il règle |
|---|---|
| `a_la_copie` | Le filigrane est posé sur l'image copiée — vignette, bibliothèque, tiroir, éditeur |
| `a_l_enregistrement` | Il est posé sur l'image visible de la bibliothèque — celle que le glisser-déposer emporte — et sur l'image exportée |
| `dessin` | Le filigrane lui-même, ci-dessous |

**`dessin`** :

| Champ | Valeurs | Ce qu'il règle |
|---|---|---|
| `texte` | 300 caractères, 5 lignes au plus, séparées par `\n` ; facultatif | Le texte, en Inter |
| `graisse` | `normale`, `grasse` | |
| `couleur` | `#rrggbb` ou `#rrggbbaa` | La couleur des lettres |
| `lisere` | `#rrggbb` ou `#rrggbbaa` ; facultatif | Un trait autour des lettres, qui les détache de tout fond |
| `logo` | `data:image/png;base64,…` ; facultatif | Un PNG de 4 Mio et 4 096 pixels de côté au plus, posé à gauche du texte, à sa hauteur |
| `opacite` | 1 à 100 | L'opacité de l'ensemble, en pourcents |
| `hauteur` | `{"type": "relative", "pourcent": 1 à 50}` ou `{"type": "fixe", "pixels": 4 à 2000}` | La hauteur du texte, toutes lignes comprises, et du logo : en pourcents du petit côté de l'image, ou en pixels |
| `angle` | −90 à 90 | En degrés ; positif, le filigrane monte vers la droite |
| `disposition` | `{"type": "ancre", "ancre": …, "marge": 0 à 25}` ou `{"type": "mosaique", "ecart": 0 à 50}` | Un seul filigrane, à une ancre et à une marge du bord — en pourcents du petit côté —, ou répété en quinconce sur toute l'image, séparé d'un écart |

Les ancres : `haut_gauche`, `haut`, `haut_droite`, `gauche`, `centre`, `droite`,
`bas_gauche`, `bas`, `bas_droite`.

« L'image », ci-dessus, est la capture annotée : sur une capture encadrée, le filigrane se
pose sous le cadre, et sa hauteur, sa marge et son écart se mesurent sur la capture, pas
sur l'image encadrée. Le bord le découpe avec elle : rien de lui ne déborde dans la marge,
l'ombre ou le creux d'une déchirure.

Un filigrane sans texte ni logo ne pose rien, même demandé. Trop grand pour l'image, un
filigrane seul est réduit jusqu'à tenir entre ses marges. Une mosaïque pose au plus 4 096
filigranes : au-delà, l'écart s'élargit.
