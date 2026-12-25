# Comparer deux captures

Sélectionne deux captures dans la bibliothèque, puis **Comparer**. Dans l’éditeur,
le menu de **Copier** propose aussi un fichier, le presse-papiers et une nouvelle
capture. Le premier rendu tient compte du document en cours. Les masques de gauche
ne protègent pas l’image de droite. Vérifie les deux avant de les partager.

La fenêtre d’où tu demandes une nouvelle capture s’écarte pendant la prise, puis revient
à sa place, même si tu annules. Une capture faite depuis le lancement de Capture-Craft est
reprise au même endroit, sans rien sélectionner. Cet emplacement reste en mémoire : après
un redémarrage, trace la zone toi-même. Un tracé qui s’approche à 10 pixels de la taille de
la première image prend cette taille. **L** propose la dernière zone capturée.

La molette zoome autour du pointeur. Glisse pour déplacer les deux images ensemble.
En mode volet, déplace la séparation à la souris ou avec ← et →. Tiens Espace pour
déplacer l’image au lieu du volet. ↑ et ↓ parcourent les régions modifiées. Les zones
se tracent dans les coordonnées de la référence et se corrigent au pixel près.

## Automatiser la vérification

```sh
ccraft comparer avant.json apres.json --seuil 0.50 --strict 12,40,120,32 --ignorer 700,0,85,24 --rapport ecarts.png
ccraft comparer avant.png candidat.png --reference reference.json
```

Les deux arguments sont des PNG autonomes ou des documents Capture-Craft. L’image
d’origine identifiable est refusée. Le traitement ne lit jamais l’écran. Le filigrane
optionnel de `--filigrane CONFIG.json` s’applique aux deux rendus. `--rapport` crée
un PNG opaque sous un nouveau nom. Il ne contient aucun calque ni texte OCR. La planche
exportée par l’application suit la langue de l’interface. Celle de `ccraft` est en français.

Les zones sont répétables, en pixels de l’image de gauche, dans l’ordre x, y, largeur,
hauteur. `--standard` suit le seuil global. `--strict` impose zéro différence.
`--ignorer` retire la zone du dénominateur, sans la cacher. Une exclusion qui croise
une zone stricte, une zone hors image et une surface entièrement exclue sont refusées.

`--aligner aucun` exige les mêmes dimensions. `--aligner auto` recherche un déplacement
global dans une limite de 32 pixels. Entre une capture à 1× et une à 2×, il ramène d’abord la
seconde image à la taille de la première, puis cherche le déplacement, dans un sens comme
dans l’autre. Une capture à 1× ne dit pas sa densité : celle de l’autre suffit. Une zone
retracée à la main peut avoir quelques pixels de plus ou de moins. Le déplacement est alors
retenu si les contours des deux images le montrent nettement. `--aligner DX,DY` situe le
contenu de la seconde image par rapport à la première.

Les autres cas sont refusés, avec leur raison :

| Champ JSON `motif` | Raison | Ce qui reste possible |
| --- | --- | --- |
| `dimensions` | Tailles différentes, sans alignement automatique | `--aligner auto`, si l’une est à 1× et l’autre à 2× |
| `cadrage` | À la même échelle, les images ne montrent pas la même zone | Reprendre la même zone |
| `densite` | Densités qui ne sont pas du simple au double | Reprendre la capture à la même échelle |
| `calage_incertain` | Aucun déplacement ne se détache | Reprendre la même zone |

Dans l’application, la vue côte à côte reste disponible. L’alignement automatique n’est
conseillé que s’il peut aboutir.
Les bords sans correspondance sont comptés séparément. La zone stricte doit rester
entièrement comparable sans rééchantillonnage.

| Code | Champ JSON `verdict` | Sens |
| --- | --- | --- |
| 0 | `identique` | Aucun écart sur les pixels comparés, sans transformation |
| 0 | `accepte_avec_ecarts` | Écarts dans la limite ou transformation appliquée |
| 3 | `regression` | Seuil dépassé ou zone stricte modifiée |
| 1 | `impossible` | Échec de lecture, de comparaison ou d’écriture |
| 2 | `impossible` | Appel invalide |

La sortie standard contient un objet JSON. Les diagnostics sont sur la sortie d’erreur.
`avant` et `apres` donnent les dimensions. `compares`, `differents`, `ignores` et
`sans_correspondance` sont des nombres de pixels. `pourcentage` est comparé à
`seuil_pourcent` avant tout arrondi. `regions` regroupe les pixels contigus par un
bord ou un coin. `zones_en_ecart` donne les indices des règles concernées à partir de
zéro. `rapport` est le chemin du PNG demandé. Une comparaison impossible peut ne
contenir que le verdict et le motif.

## Référence visuelle

Ouvre **Tests visuels**, donne un nom à l’essai et enregistre la référence. Chaque
exécution conservée ajoute un dossier dans `essais-visuels`, à côté du fichier de
configuration. Les fichiers `avant.png` et `apres.png` sont les rendus aplatis.
`reference.json` associe les règles au rendu de gauche. `resultat.json` conserve le
verdict, la date, les empreintes des rendus et la zone de recapture quand elle est connue.

Pour relancer l’essai, reprends la version voulue dans l’historique puis choisis un
fichier ou une nouvelle prise. Une zone connue se réutilise sur un écran de même nom,
position et taille. Si cet écran est absent ou ambigu, sélectionne la zone ou annule.
Changer de référence ouvre la vue côte à côte et demande une confirmation. La version
précédente reste dans l’historique. Le profil Confidentiel empêche la conservation des
essais et l’export de la planche.

Le format `capture-craft/essai-visuel` version 1 associe `nom`, `dimensions`,
`pixels_par_metre` (ou `null` quand la densité est inconnue),
`empreinte` (SHA-256 des octets RGBA du rendu) et `regles`. Ce dernier objet contient
`seuil_pourcent`, `calage` (`aucun`, `automatique` ou un objet `manuel` avec `dx` et
`dy`) et `zones`. Chaque zone contient une `regle` (`standard`, `stricte`, `ignoree`)
et un `cadre` avec `x`, `y`, `largeur`, `hauteur`. La commande vérifie l’empreinte et
les dimensions et la densité avant le calcul. Elle ne modifie aucune référence.

[L’exemple GitLab CI](../essai/comparaison.gitlab-ci.yml) emploie la scène fictive du
dépôt. Ses deux entrées sont faites pour donner une régression. Le rapport reste
disponible quand le job échoue.
