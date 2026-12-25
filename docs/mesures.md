# Mesures et contrôles graphiques

Appuyer sur **M** pendant la sélection ou ouvrir **Mesurer** dans le menu de
sortie de l'éditeur. Dessiner de A vers B et déplacer C pour un angle au
sommet A. Les flèches déplacent le point actif d'un pixel, Maj en déplace
dix et Alt suspend l'accrochage. Les extrémités d'une zone désignent les
bords, ainsi la différence entre 10 et 34 vaut 24 px. Seules les cotes
conservées rejoignent le [document](format-document.md). Revenir à l'éditeur
les applique ensemble. Annuler y rétablit l'état antérieur.

Confirmer le système d'origine pour utiliser une densité PNG. Un facteur
de 2 donne 12 unités pour 24 pixels, celui de 1,5 en donne 16. Sans densité,
étalonner explicitement ou rester en pixels. Le zoom de l'inspecteur change
seulement l'affichage.

## Couleurs et accessibilité

Les valeurs sont des canaux sRGB non prémultipliés sur huit bits. Une zone
fournit la moyenne arithmétique par canal des pixels visibles, alpha compris.
Le nombre indiqué exclut les pixels entièrement transparents et les enveloppes
des masques. Une couleur composite ne permet pas de retrouver son opacité
d'origine. Le regroupement des couleurs est approximatif. Le dégradé compare
quatre orientations sur une grille de 13 par 13. Un écart maximal supérieur
à 24 sur un canal signale un fond complexe. Les points et l'angle proposés
se corrigent à la main.

Seules les nuances retenues et nommées sont copiées. Le CSS déclare des
variables sous `:root`. Le JSON `capture-craft/palette` en version 1 donne
`espace` et le tableau ordonné `couleurs`. Chaque entrée contient `nom`,
`hex`, `rgb`, `hsl`. Alpha se lit à quatre décimales en CSS, la teinte
et les pourcentages à deux. Les identifiants ASCII commencent par une lettre
puis acceptent lettres, chiffres, tirets et soulignés. Les doublons sont
refusés indépendamment de la casse.

Les [critères WCAG 2.2](https://www.w3.org/TR/WCAG22/#contrast-minimum)
comparent les [luminances relatives](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)
avant arrondi, sur deux couleurs opaques.

| Usage confirmé | AA | AAA |
| --- | ---: | ---: |
| Texte courant | 4,5 | 7 |
| Grand texte | 3 | 4,5 |
| [Objet graphique concerné](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html) | 3 | sans objet |

Sur fond variable, examiner le minimum aux points tracés. L'estimation sur
capture dépend du lissage. Une correction vise la paire sélectionnée et doit
être revue sur les autres fonds. Les simulations utilisent les matrices
du [modèle de Machado, Oliveira et Fernandes](https://doi.org/10.1109/TVCG.2009.113)
à sévérité maximale en sRGB linéaire. Elles aident à examiner les symboles
et légendes. Elles ne constituent pas une certification.

Les composants proposés et leurs groupes restent modifiables. Chaque bord
et chaque centre se mesure depuis le repère, en largeur ou en hauteur.
L'espacement est le vide entre un composant et le précédent de la liste,
dans la direction choisie. Le premier composant n'en a pas, ni deux
composants qui se recouvrent dans cette direction : un tiret remplace
la valeur. Une valeur fréquente n'ajoute aucune exigence au projet.

L'encre donne des hypothèses typographiques, signe par signe. Un accent,
un jambage ou une seconde ligne ne les changent pas.

- La **taille** vient de la hauteur des lettres, à 10 % près environ selon la police, et à
  deux pixels près pour un petit texte. Quand toutes les lettres ont la même
  hauteur, comme dans `PARTAGER` ou `annexe`, l'image ne dit pas si ce sont
  des capitales : l'inspecteur montre les deux tailles possibles. Il n'en
  montre aucune quand les lignes n'ont pas le même corps.
- La **graisse** vient de l'épaisseur du trait. Elle reste non déterminée
  quand les deux tailles possibles donnent deux réponses.
- L'**interligne** va d'une ligne de base à la suivante. Il reste non
  déterminé quand l'écart n'est pas régulier.
- La **ligne de base** est la première rangée sous les lettres de la première
  ligne, jambages exclus.

La famille exacte et les métriques de la police d'origine restent inconnues.

Dans l'inspecteur, une cote se lit et se copie avec la virgule en français.
Écrite sur l'image annotée, elle garde le point : le rendu d'un document ne
dépend pas de la langue de l'interface.

## Règles et revues

Choisir le projet, la propriété et les deux repères. Relire le résultat
puis valider la règle. Enregistrer une copie privée et la rouvrir si le
projet est déplacé. Une modification change la révision. La revue conserve
l'empreinte des règles de sa création. L'historique de la session nomme pour
chaque revue sa capture, son système, son heure et la révision des règles.
L'extrait d'une revue ne se dessine que sur la capture contrôlée. Quand une
autre est ouverte, l'inspecteur dit laquelle rouvrir. Le nom de la capture
reste dans la fenêtre et n'entre dans aucun export. Une revue déjà exportée
dans un dossier ne s'y réécrit pas. Une variante de maquette ne sert
jamais de nouvelle prise. Le profil Confidentiel garde le travail en mémoire
et refuse l'écriture des règles, de la palette et des revues.

Le fichier [d'exemple](../essai/regles.json) porte le format
`capture-craft/regles` version 1, le nom `projet`, le numéro `revision` et
la liste `regles`. Chaque règle donne son identifiant `id`, son `composant`,
`active`, son `origine`, une éventuelle empreinte `reference`, ses points
`a` et `b`, son facteur de référence `echelle` si connu, sa `propriete`,
son `unite`, la valeur `attendu`, la `tolerance` et ses `exceptions`.
Un nom de projet, de composant, de règle ou de contexte est un identifiant
de 56 caractères au plus. Choisir des noms sans donnée privée.

- `largeur`, `hauteur`, `alignement_x`, `alignement_y` et `distance`
  recherchent une transition unique par direction dans le voisinage des
  points. Un aplat ou plusieurs bords voisins empêchent la vérification.
- `taille`, `base`, `interligne` et `rayon` sont des estimations dans la
  zone AB. Les unités de longueur sont `px` et `logique`. Une taille à deux
  solutions ou un interligne irrégulier donne `non_verifie`, avec le motif
  `indetermine`.
- `couleur` compare le pixel A à `teinte` en hexadécimal. L'unité `canal`
  mesure le plus grand écart absolu RGBA à partir de zéro.
- `{"contraste":{"usage":"texte","aaa":false}}` compare A et B. L'usage
  peut aussi être `grand` ou `objet`. L'unité est `rapport`. Le seuil
  normatif est obligatoire et sa tolérance vaut toujours zéro.
- Une exception indique `systeme`, `theme` ou `etat` et remplace `attendu`
  et `tolerance` dans ce seul contexte. Plusieurs exceptions applicables
  donnent un conflit. Un thème ou un état requis et absent suspend le contrôle.

```sh
ccraft inspecter essai/regles.json --vue macos 2 essai/capture.json --vue windows 1.5 essai/capture.json --vue linux 1 essai/capture.json --rapport schemas
```

Donner un document par vue. Les PNG seuls sont refusés. Après `--vue`,
indiquer `macos`, `windows`, `linux` ou `?`, puis un facteur décimal, `?`
ou `auto` (densité du PNG divisée par 72 ppp sous macOS ou 96 ailleurs).
`--theme`, `--etat` et `--decaler DX,DY` concernent la dernière vue.
La translation globale, en pixels de la nouvelle prise, vient après la mise
à l'échelle et s'applique à toutes les règles. Corriger la vue manquante
et relancer cette seule entrée si nécessaire. Les contrôles restent locaux.

La sortie standard `capture-craft/inspection` version 1 porte `commande`,
`code` et `vues`. Chaque vue `capture-craft/revue` version 1 contient
`source` (rang dès 1), `contexte`, `projet`, `revision`, `empreinte`
et `resultats`. Chaque contrôle indique ses identifiants, propriété, unité,
valeur attendue, tolérance, rang de l'exception appliquée, points effectifs,
`estime`, `mesure`, `pixels`, `observee`, `fond`, `teinte`, `verdict`
et `motif`. Une valeur indisponible vaut `null`. Les verdicts sont `exact`,
`tolere`, `ecart` et `non_verifie`. La limite de tolérance est incluse.

Les codes sont 0 pour un lot conforme, 1 pour un contrôle impossible,
2 pour une syntaxe incorrecte et 3 pour un écart. Un contrôle incomplet
prime sur un écart, et les deux figurent dans les résultats. Les diagnostics
techniques vont sur la sortie d'erreur. `--rapport` exige un dossier neuf
et crée le bilan et un schéma PNG par contrôle, en français. Le schéma d'un contrôle
incomplet dit sa raison. Exporté par l'application, il suit la langue de l'interface.
Les nombres du schéma prennent la virgule en français, ceux du JSON gardent le point.
Le [job GitLab CI](../essai/inspection.gitlab-ci.yml)
utilise des données fictives et des artefacts privés même en cas d'échec.
