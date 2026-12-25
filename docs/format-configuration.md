# Le format de la configuration

La configuration de Capture-Craft tient dans un seul fichier JSON, écrit par la fenêtre des
réglages et lisible sans l'outil
([ADR 0019](adr/0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)).
Elle règle aujourd'hui le filigrane
([ADR 0020](adr/0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md)), la
langue de l'application
([ADR 0025](adr/0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md)), ses
mises à jour
([ADR 0026](adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)) et la
réduction des captures à 1×
([ADR 0028](adr/0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md)) et le
projet où se rangent les nouvelles captures
([ADR 0045](adr/0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md)).

| Système | Fichier |
|---|---|
| macOS | `~/Library/Application Support/Capture-Craft/configuration.json` |
| Windows | `%APPDATA%\Capture-Craft\configuration.json` |
| Linux | `~/.config/Capture-Craft/configuration.json` |

La variable `CAPTURE_CRAFT_CONFIGURATION` désigne un autre fichier. Un fichier absent est la
configuration par défaut : aucun filigrane nulle part. `ccraft rendre DOCUMENT
--filigrane CONFIGURATION.json` pose le filigrane d'un tel fichier sur l'image rendue.

À côté de ce fichier, `incidents.log` paraît après un arrêt imprévu de l'application : la date, la
version, la cause, et les derniers avertissements des bibliothèques graphiques. Il garde 64 Kio, ne
part nulle part de lui-même et peut s'effacer sans risque
([ADR 0080](adr/0080-un-arret-imprevu-s-ecrit-sur-la-machine-et-l-application-se.md)).

## Ce qu'elle refuse

Comme le document, la configuration refuse ce qu'elle ne connaît pas : un champ inconnu, une
version plus récente que l'outil, un champ d'une version plus récente que celle qu'elle
déclare, une valeur hors de ses bornes, un texte que la police ne dessine pas, un logo
illisible. Elle est alors **illisible en entier** : aucun filigrane n'est posé, et chaque
sortie de l'image le dit — l'accueil, les réglages, le message de la copie et de
l'enregistrement. Rien n'est ramené dans ses bornes en silence : un réglage corrigé sans le
dire ne donnerait pas ce que dit le fichier. Le premier réglage fait ensuite dans la fenêtre
met le fichier illisible de côté, sous `configuration illisible.json`, et en écrit un neuf.

Une exception, voulue : un code de langue bien formé que l'outil ne parle pas — écrit par une
version plus récente, qui en parle davantage — n'est pas un refus. L'application suit alors la
langue du système, et ses réglages le disent. Un filigrane qui manque ne se voit pas ; une
langue qui manque, si.

## Les versions

| Version | Ce qu'elle ajoute | Outil |
|---|---|---|
| 1 | Le filigrane | 0.2.0 |
| 2 | La langue de l'application, `langue` | 0.3.0 |
| 3 | Le mode des mises à jour, `mise_a_jour` | 0.4.0 |
| 4 | La réduction des captures à 1×, `reduire_a_1x` ; la vignette, `vignette` | 0.5.0 |
| 5 | Le refus de détourer les fenêtres capturées, `fenetres_detourees` ; le cadre de chaque capture, `cadre` | 0.6.0 |
| 6 | Ce qui suit chaque capture, `apres_capture` ; les préréglages, `prereglages` ; la langue du texte reconnu, `texte_reconnu` | 0.7.0 |
| 7 | Les thèmes de l'éditeur, `themes`, et celui où il s'ouvre, `theme` ([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md)) ; le projet où se rangent les nouvelles captures, `projet` ([ADR 0045](adr/0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md)) | 0.11.0 |
| 8 | Le délai de la vignette d'une capture faite pour le presse-papiers, `vignette.delai_du_presse_papiers` ([ADR 0053](adr/0053-ctrl-tenue-la-capture-va-au-presse-papiers-seulement-sa-vign.md)) | 0.12.0 |
| 9 | Le `profil` de flèche effilé ou ouvert dans un thème | 0.13.0 |
| 10 | Le `profil` de flèche élégant ou chevron dans un thème, ceux des styles de CleanShot ([ADR 0055](adr/0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md)) | 0.14.0 |
| 11 | L'annotation sur l'écran figé parmi ce qui suit une capture, l'action `sur_l_ecran` ([ADR 0060](adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)) | 0.17.0 |
| 12 | Les profils d’annotation et le profil d’un préréglage ([ADR 0068](adr/0068-profils-et-barre-adaptative.md)) | 1.0.0 |

La configuration s'écrit dans **la plus ancienne version qui la contient**, comme le document
([ADR 0017](adr/0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)) : en
version 1 tant qu'aucune langue n'est choisie, en version 2 dès qu'elle l'est, en version 3
dès que les mises à jour ne sont plus automatiques, en version 4 dès que les captures sont
réduites à 1× ou que la vignette change de côté ou se ferme après un glisser, en version 5 dès
que les fenêtres capturées ne sont plus détourées ou qu'un cadre est posé sur chaque capture,
en version 6 dès que ce qui suit chaque capture change, qu'un préréglage existe ou qu'une
langue est choisie pour le texte reconnu, en version 7 dès qu'un thème est enregistré ou qu'un
projet est en cours, en version 8 dès que le délai de la vignette d'une capture faite pour le
presse-papiers est écrit, en version 9 si un thème emploie un profil de flèche effilé ou ouvert,
en version 10 s'il emploie un profil élégant ou chevron, en version 11 si une liste d'actions
nomme `sur_l_ecran`, ou si chaque capture montre la vignette et copie, sans rien d'autre.
Un profil personnalisé, un profil actif autre que Complet ou une association à un préréglage demande la version 12.
Une version précédente de l'outil lit donc la configuration de qui garde ce qu'elle connaît,
filigrane compris ; celle de qui choisit ce qu'elle ignore, elle la refuse en entier, et le
dit.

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

**L'en-tête** : `format` vaut `capture-craft/configuration`, `version` vaut de `1` à `12` —
voir *Les versions*.

**`langue`** — version 2, facultatif : la langue de l'application, en code ISO 639 de deux ou
trois lettres minuscules — `fr`, `en`. Absent, l'application parle la première langue du
système qu'elle connaît, et l'anglais si elle n'en connaît aucune. Le choix prend au lancement
suivant de l'application.

**`mise_a_jour`** — version 3, facultatif : ce que l'application fait des nouvelles versions
publiées. Absent, elle les cherche et les installe.

| Valeur | Ce qu'elle fait |
|---|---|
| `automatique` | Cherche au lancement, puis chaque jour, et installe ; la version prend au relancement, que l'utilisateur déclenche. C'est la valeur par défaut : elle ne s'écrit pas |
| `proposee` | Cherche de même, et demande avant d'installer |
| `manuelle` | Ne contacte aucun serveur d'elle-même ; on cherche depuis les réglages |

Une configuration illisible ne dit pas le mode : l'application ne cherche alors rien d'elle-même.
Une version d'essai, construite par une demande de fusion, ne se met jamais à jour, quel que
soit le mode.

**`reduire_a_1x`** — version 4, facultatif : `true` ramène à 1× l'image qui sort d'une capture
plus dense que son écran — un écran Retina, un écran Windows à 150 % : la copie, le
glisser-déposer, l'image visible de la bibliothèque, l'export. Elle prend alors la taille
qu'elle a à l'écran — à 2×, deux fois moins de pixels de côté —, chaque pixel la moyenne de
ceux qu'il recouvre ; le filigrane et le cadre sont posés avant. L'original garde tous ses
pixels. Absent ou `false`, l'image sort avec tous ses pixels, et dit sa densité dans son PNG :
les applications qui la lisent l'affichent à sa taille d'écran, une page web au double. Une
configuration illisible ne réduit rien.

**`vignette`** — version 4, facultatif : la vignette qui paraît après une capture. Absent,
elle paraît à droite et reste ouverte après un glisser-déposer. Chacun de ses champs est
facultatif, et ne s'écrit que s'il change :

| Champ | Valeurs | Ce qu'il règle |
|---|---|---|
| `cote` | `gauche`, `droite` | Le coin bas de l'écran où elle paraît ; `droite` par défaut |
| `fermer_apres_glisser` | `true`, `false` | Elle se ferme une fois la capture déposée ailleurs par un glisser ; un glisser abandonné — lâché hors de toute cible, annulé par Échap — la laisse ouverte. `false` par défaut |
| `delai_du_presse_papiers` | un entier, de `1` à `60` | Version 8. Les secondes que reste la vignette d'une capture faite pour le presse-papiers seulement — ⌃ sous macOS, Ctrl ailleurs, tenue en la prenant —, avant de se fermer d'elle-même ; la survoler suspend le délai. `5` par défaut. Écrit, il demande la version 8, même à `5` ; hors de ses bornes, la configuration est refusée |

**`fenetres_detourees`** — version 5, facultatif : une fenêtre prise en mode fenêtre reçoit
d'office un cadre — ses coins arrondis au rayon des fenêtres du système, un fond transparent,
une ombre portée ([ADR 0031](adr/0031-une-fenetre-capturee-recoit-d-office-un-cadre-ses-coins-un-fo.md)).
Absent ou `true`, elle le reçoit : c'est le défaut, qui ne s'écrit pas. `false` range la
fenêtre telle que l'écran la montrait, coins de bureau compris. Le cadre est dans le
document : l'éditeur le change ou le retire, et l'original ne le connaît pas.

**`cadre`** — version 5, facultatif : le cadre posé d'office sur chaque capture, dans son
document ([ADR 0032](adr/0032-le-cadre-pose-d-office-s-ecrit-dans-la-configuration-comme-un.md)).
Absent, aucun. C'est un style de cadre de l'éditeur et ses réglages ; seul `style` est exigé :

| Champ | Valeurs | Ce qu'il règle |
|---|---|---|
| `style` | `filet`, `ombre`, `dechire`, `relief`, `passe_partout` | Le style, dessiné comme dans l'éditeur |
| `taille` | `fine`, `moyenne`, `grande` | Sa taille ; `moyenne` par défaut |
| `couleur` | `#rrvvbb` | Sa couleur, pour le filet, le relief et le passe-partout ; absente, celle du style |
| `coins` | `true`, `false` | Les coins arrondis ; `true` par défaut |
| `fond_blanc` | `true`, `false` | Un fond blanc plutôt que transparent, pour l'ombre et la déchirure ; `false` par défaut |
| `creux` | `true`, `false` | Un relief en creux plutôt que saillant ; `false` par défaut |
| `cotes` | une liste de `haut`, `droite`, `bas`, `gauche` | Les côtés déchirés ; absente ou vide, le bas |

Le cadre se dessine à la densité de chaque capture : un filet d'un point fait deux pixels sur
un écran Retina. Sur une fenêtre détourée, il prend les coins arrondis de la fenêtre et, s'il
n'a pas d'ombre, la sienne. L'éditeur le change ou le retire ; l'original n'en sait rien.

**`apres_capture`** — version 6, facultatif : ce qui suit chaque capture — celle du raccourci
principal, du menu et de l'accueil
([ADR 0035](adr/0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)).
Une liste d'actions, chacune une fois, dans cet ordre :

| Action | Ce qu'elle fait |
|---|---|
| `sur_l_ecran` | Version 11. Laisse la zone où elle est, sur l'écran figé, et l'annote là avant de la ranger ([ADR 0060](adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)). L'écran entier, pris depuis le menu de l'icône, se range sans s'y arrêter |
| `vignette` | Montre la vignette de la capture |
| `copier` | Copie l'image, comme le bouton *Copier* de la vignette — filigrane compris s'il est posé à la copie |
| `annoter` | Ouvre la capture dans l'éditeur |

La bibliothèque prend toujours la capture : ce n'est pas une action — sauf ⌃ ou Ctrl tenue en
la prenant, qui en fait une capture pour le presse-papiers seulement, rangée seulement si on le
demande, et qui passe outre ces actions ([ADR 0053](adr/0053-ctrl-tenue-la-capture-va-au-presse-papiers-seulement-sa-vign.md)).
Absent, `["sur_l_ecran"]` depuis la 0.17.0, `["vignette"]` avant elle : le défaut ne s'écrit pas,
et un fichier qui ne dit rien suit celui de l'outil qui le lit. Une liste écrite garde ses
actions, sauf une : `["vignette", "copier"]`, dans un fichier d'avant la version 11, se lit
`["sur_l_ecran", "copier"]`. Elle ne refusait pas l'annotation sur l'écran, qui n'existait pas
([ADR 0061](adr/0061-un-reglage-ecrit-avant-l-annotation-sur-l-ecran-ne-la-refuse.md)). Choisie
depuis, elle s'écrit en version 11, et se garde. Une liste vide range la capture sans rien montrer. Sans vignette,
ce que la capture a à dire — un écran qui n'a pas pu l'être, une copie refusée, un filigrane
qu'on ne sait pas lire — se dit à l'accueil.

**`prereglages`** — version 6, facultatif : vingt préréglages au plus, chacun un raccourci qui
fait d'un geste « zone puis action ». Absent ou vide, aucun.

| Champ | Valeurs | Ce qu'il règle |
|---|---|---|
| `nom` | 60 caractères au plus, sur une ligne, pas vide | Son nom, à l'accueil et dans les réglages |
| `raccourci` | ci-dessous ; facultatif | Le raccourci qui le lance ; absent, il ne se déclenche pas |
| `mode` | `zone`, `fenetre` | Le mode où s'ouvre la sélection ; ses lettres en changent toujours. `zone` par défaut, qui ne s'écrit pas |
| `actions` | une liste, comme `apres_capture` ; exigé | Ses actions, qui **remplacent** celles de chaque capture : rien ne s'y ajoute |

Le raccourci s'écrit `commande+maj+C` : `maj`, avec `commande` — ⌘ sous macOS, Ctrl ailleurs —
ou `option` — ⌥, Alt —, jamais les deux, qui feraient Ctrl+Alt, AltGr sur un clavier
français. L'ordre des modificateurs ne compte pas ; il s'écrit toujours `commande+maj+` ou
`option+maj+`. La touche, en dernier, est :

- une lettre majuscule à la même place en AZERTY et en QWERTY : `B` à `Y`, sauf `M`, `Q` et `W`
  — ni `A` ni `Z` ;
- un chiffre de la rangée du haut, `0` à `9` — sur AZERTY, ⇧ les donne ;
- une touche de fonction, `F1` à `F12`.

`commande+maj+4` est réservé : c'est ⇧⌘4, la capture de macOS. Deux préréglages n'ont pas le
même raccourci. Un raccourci hors de ces règles rend la configuration illisible, comme toute
valeur hors de ses bornes : l'application et `ccraft` la lisent de même.

```json
"apres_capture": ["vignette", "copier"],
"prereglages": [
  {
    "nom": "Zone puis copier",
    "raccourci": "commande+maj+C",
    "actions": ["copier"]
  },
  {
    "nom": "Fenêtre à annoter",
    "raccourci": "option+maj+F5",
    "mode": "fenetre",
    "actions": ["annoter"]
  }
]
```

**`texte_reconnu`** — version 6, facultatif : le mode *Texte* de la sélection, qui fait d'une
zone du texte dans le presse-papiers
([ADR 0039](adr/0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)). Un
seul champ, facultatif lui aussi :

| Champ | Valeurs | Ce qu'il règle |
|---|---|---|
| `langue` | un code ISO 639 de deux ou trois lettres minuscules — `fr`, `en`, `de` | La langue que le moteur du système cherche. Absente, macOS reconnaît la langue de chaque texte, et Windows prend la première langue de l'utilisateur qu'il sait lire |

Une langue que le système ne sait pas lire se dit à la lecture, avec celles qu'il lit, et rien
n'est copié. Les codes QR se lisent sans langue. Sans langue choisie, le champ ne s'écrit pas.

**`themes`** — version 7, facultatif : vingt thèmes au plus, chacun un style par outil de
l'éditeur — sa couleur, sa taille, ses variantes, son ombre
([ADR 0046](adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md)).
L'éditeur part du thème en cours et n'y écrit que sur demande : *Enregistrer dans le thème*,
*Nouveau thème…*, dans son menu *Thème*. Les réglages les renomment et les retirent.

```json
"themes": [
  {
    "nom": "Notice",
    "fleche": { "couleur": "#0090ff", "taille": "grande", "ombre": true },
    "bulle": { "couleur": "#ffffff", "forme": "rectangle", "bord": true },
    "masque": { "motif": "aplat" }
  }
],
"theme": "Notice"
```

Un thème porte un `nom` — exigé —, et un objet par outil, chacun facultatif, comme chacun de
ses champs : **un champ absent prend la valeur du thème par défaut**, *Capture-Craft*, que
l'outil fournit et qui ne s'écrit pas. L’éditeur omet le profil de flèche classique lors de l’écriture du thème.

| Outil | Champs | Par défaut |
|---|---|---|
| `fleche` | `couleur`, `taille`, `courbe`, `double`, `profil`, `ombre` | rouge, moyenne, droite, une pointe, classique, sans ombre |
| `ligne`, `rectangle`, `ellipse`, `crayon` | `couleur`, `taille`, `ombre` | rouge, moyenne, sans ombre |
| `surligneur` | `couleur`, `taille` | jaune, moyenne |
| `texte` | `couleur`, `taille`, `style`, `forme`, `queue`, `bord`, `alignement`, `ombre` | rouge, moyenne, `contour`, `arrondie`, `pointe`, sans bord, `gauche`, sans ombre |
| `bulle` | `couleur` — celle du fond —, `taille`, `forme`, `queue`, `bord`, `alignement`, `ombre` | rouge, moyenne, `arrondie`, `pointe`, sans bord, `gauche`, sans ombre |
| `masque` | `motif`, `taille` — son grain | `mosaique`, moyenne |
| `etape` | `couleur`, `taille`, `forme`, `ombre` | rouge, moyenne, `cercle`, sans ombre |
| `projecteur` | `taille` — la densité du voile —, `forme` | moyenne, `rectangle` |
| `loupe` | `couleur` — celle du filet —, `taille` — le grossissement —, `forme`, `lien` | rouge, moyenne, `rectangle`, `net` |
| `tampon` | `opacite`, de 1 à 100, `ombre` | 100, sans ombre |

Le format nomme ce qu'on choisit dans la barre de l'éditeur, pas ce qui se dessine : l'éditeur
en tire l'épaisseur d'un trait à la densité de chaque capture.

- `couleur` : `#rrggbb` ou `#rrggbbaa` ;
- `taille` : `fine`, `moyenne` ou `grande` ;
- `profil` d’une flèche reprend les valeurs du [document](format-document.md#la-flèche). Le profil classique est omis à l’écriture.
- `style` d'un texte : `contour` — un liseré autour des lettres —, `simple`, `encadre` — sur un
  fond — ou `bulle` — l'outil texte pose alors des bulles ;
- `forme` d'une bulle et `queue` : celles du
  [phylactère](format-document.md#le-phylactère--version-5) ; `alignement` : `gauche`,
  `centre` ou `droite` ;
- `forme` d'une étape : `cercle` ou `carre` ; d'un projecteur ou d'une loupe : `rectangle` ou
  `ellipse` ;
- `lien` d'une loupe : `net`, `pointille`, `faisceau`, `bulle`, ou `null` — pas de lien ;
- `motif` d'un masque : `mosaique`, `aplat` ou `pixelisation`. Un thème ne touche jamais aux
  masques posés : il règle ceux à venir.

**Le nom d'un thème** tient sur une ligne, sans espace au début ni à la fin ni caractère de
contrôle, en 40 caractères au plus. Deux thèmes ne portent pas le même nom, majuscules et
minuscules confondues, et aucun ne s'appelle *Capture-Craft*.

**`theme`** — version 7, facultatif : le nom du thème où s'ouvre l'éditeur, l'un de `themes`
à la lettre près. Absent, l'éditeur s'ouvre sur *Capture-Craft*. Choisir un thème dans le menu
de l'éditeur l'écrit ici.

**`projet`** — version 7, facultatif : le projet où se rangent les nouvelles captures, le nom
de son dossier à la racine de la bibliothèque
([ADR 0045](adr/0045-un-projet-est-un-dossier-de-la-bibliotheque-ses-originaux-re.md)).
Absent, elles se rangent sans projet, dans les dossiers de mois de la racine. Le menu de
l'icône et la fenêtre de la bibliothèque le changent ; la fenêtre des réglages ne le montre
pas.

```json
"projet": "Client A"
```

Le nom est celui d'un dossier que l'outil sait créer partout : sans `/ \ : * ? " < > |` ni
caractère de contrôle, sans espace ni point aux bouts, soixante caractères au plus, ni en
forme de mois (`2026-11`), ni un nom que Windows réserve (`CON`, `PRN`, `AUX`, `NUL`, `COM1`
à `COM9`, `LPT1` à `LPT9`). Un autre nom rend la configuration illisible : le fichier voyage
d'une machine à l'autre, et un chemin comme `../Ailleurs` rangerait les captures hors de la
bibliothèque. Un dossier disparu n'est pas une erreur : la capture suivante le recrée.

Tant que la configuration est illisible, le menu de l'icône et la bibliothèque refusent de
changer le projet, et le disent : l'écrire remplacerait le fichier, filigrane compris.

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

## Les profils d’annotation

Le champ facultatif `profils` contient `actif`, le rang à partir de zéro, et `liste`.
Les quatre premiers profils se nomment `Ticket`, `Documentation`, `Complet` et `Confidentiel`, dans cet
ordre. Vingt profils personnels peuvent suivre. Le nom est unique sans égard à la
casse, sans espace aux extrémités ni caractère de contrôle et comporte de 1 à 40
caractères. Les noms anglais `Full` et `Confidential` sont réservés.

Chaque entrée comporte `nom` et `outils`, une liste ordonnée sans doublon parmi
`selection`, `fleche`, `ligne`, `rectangle`, `ellipse`, `crayon`, `surligneur`,
`texte`, `bulle`, `numero`, `masque`, `projecteur`, `loupe`, `tampon`, `cadre` et
`rogner`. Sur l’écran figé, les poignées remplacent ce dernier outil. Un profil
peut conserver ses `styles` sous la forme d’un thème complet. Sans ce champ, il
prend le thème en cours. Les thèmes enregistrés restent indépendants.

Le champ facultatif `profil` d’un préréglage désigne un rang de cette liste.
Sans le champ `profils`, les rangs 0 à 3 restent disponibles. Un rang inconnu,
un outil inconnu ou un doublon fait refuser la configuration. Les réglages
d’origine continuent de s’écrire dans leur ancienne version.

### Règles de partage

Le champ facultatif `partage` de chaque profil accepte `ouverture` (`sur_demande`,
`sur_alerte` ou `toujours`) et cinq booléens. Chaque valeur vraie bloque la sortie
si le risque correspondant est constaté. La valeur fausse prévient dans l’aperçu.

| Champ | Risque |
| --- | --- |
| `secret` | Le rendu contient encore une information potentiellement sensible. |
| `pixelisation` | Un masque visible conserve un échantillon de l’image. |
| `filigrane` | Les destinations diffèrent ou le filigrane est illisible. |
| `coupure` | Le cadrage coupe une annotation. |
| `lecture` | Le texte n’a pas pu être vérifié. |

En l’absence de règles, l’ouverture est à la demande sans blocage. Le profil fourni
Confidentiel impose toujours l’aperçu. Il bloque par défaut les secrets détectés et la
pixelisation. Un changement de profil conserve ses protections pour la capture en cours.

Les règles valent aussi hors de l’éditeur. Sur une vignette, *Copier*, *Glisser*,
*Enregistrer*, *Enregistrer sous…* et *Épingler* attendent le même contrôle, comme
l’épingle d’un fichier ou du presse-papiers. Un refus renvoie vers l’éditeur, où l’aperçu
permet de décider. Un tampon détouré dans la capture suit les blocages, sans second aperçu :
son dialogue montre déjà le morceau. En Confidentiel, aucun tampon ne s’ajoute, parce qu’il
s’écrirait sur le disque.
