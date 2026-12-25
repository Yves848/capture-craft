# Extraire du texte et des données

Dans l’éditeur, ouvre le menu de sortie puis **Extraire**, ou tape « extraire »
dans Actions avec Ctrl + K ou ⌘ + K. Dans la bibliothèque, sélectionne des
captures et choisis **Extraire** au clic droit. Pour partir d’une collection,
ouvre-la et sélectionne toutes ses captures avec Ctrl + A ou ⌘ + A.
La touche T de l’écran figé garde sa fonction de copie immédiate.

## Relire avant de copier

À gauche, l’image protégée permet de choisir des mots en glissant du premier
au dernier. **Tracer une zone** sélectionne les mots touchés par un rectangle.
**Ajouter aux extraits** les garde dans l’ordre choisi. Ajoute une autre capture,
réordonne les extraits et copie leur texte avec **Copier les extraits**.
La lecture d’une zone correspond aux mots reconnus, même si le rectangle
ne touche qu’une partie du mot.

À droite, sélectionne une cellule. Le cadre sur l’image et le détail agrandi
montrent d’où elle vient. Corrige la valeur puis clique sur **Appliquer**.
La coche marque les décisions prises. Les suggestions ne changent rien
avant ta décision. **Alerte suivante**
parcourt le lot. Une ligne parasite peut être écartée. **Écarter** exclut
la capture entière du résultat et conserve le fichier. L’historique de la
vue garde jusqu’à 64 décisions. Changer de vue garde ses valeurs corrigées
pendant la session. Retester un modèle modifié recalcule ses résultats.

- **Texte** reconstitue les lignes. Le champ corrigé modifie la sortie du lot.
  La sélection directe et les extraits restent fidèles au texte reconnu.
- **Tableau** sépare selon les écarts entre mots et les alignements. Vérifie
  les cases vides et les fusions horizontales. Sépare les cellules fusionnées
  avant de modifier les colonnes. XLSX garde les fusions. Les autres formats
  laissent leurs prolongements vides. Les en-têtes C1, C2… sont des repères.
- **Code** estime le retrait à partir des positions des caractères. Vérifie
  les symboles et l’espacement. Le langage proposé reste modifiable et
  accompagne la copie Markdown. Capture-Craft n’exécute aucun extrait.
- **Journaux** relève horodatage, niveau, corrélation et message. Une ligne
  sans heure ni niveau en tête prolonge le message précédent, même si elle
  cite un niveau plus loin, comme `logger.error(…)` dans une trace.
- **Données** repère liens HTTP et HTTPS, IP, chemins, UUID, références de
  tickets, courriels et couleurs hexadécimales. `#1234` se lit comme un ticket,
  `#333` comme une couleur. Un chemin relatif demande une extension, comme
  `src/main.rs`. Choisis la valeur puis **Copier** pour la récupérer seule.
  Aucun lien ne s’ouvre.
- **Modèle** aligne des champs nommés sur plusieurs captures.

Les moteurs locaux de l’éditeur sont Vision sur Mac, Windows.Media.Ocr sous
Windows et Tesseract sous Linux. Les lectures varient selon le système, la
langue installée et la résolution. Dans les tableaux et modèles, un mot contenant des
chiffres demande une relecture si le score du moteur est inférieur à 85 sur
100. Tesseract note les mots et Vision note les lignes. Windows.Media.Ocr
ne donne pas ce score. Le seuil est une aide à la relecture. Un texte sans
alerte peut contenir des erreurs. Vérifie le résultat avant de l’utiliser.

## Préparer un modèle

Ouvre le premier document du [lot fictif](../essai/commandes/commande-1.json)
et ajoute le deuxième. Dans **Modèle**, ouvre [extraction.json](../essai/extraction.json)
puis **Tester sur le lot**. L’arrivée d’un bandeau déplace la dernière ligne.
Le modèle cherche toujours la valeur à droite de « Total TTC ».

**Ajouter un champ** donne un nom à la colonne et définit son type. Pour
un numéro avec des zéros initiaux, choisis Texte. Pour un repère, sélectionne
son libellé sur l’image et ajoute-le au champ, ou saisis ses variantes séparées
par des virgules. Pour une zone fixe ou relative, trace son rectangle puis
choisis **Utiliser la zone**. Un libellé associé à ce rectangle permet de
détecter un décalage. Un changement de règle exige un nouveau test explicite.

**Enregistrer le modèle** écrit les règles seules dans un nouveau fichier.
**Dupliquer** propose un autre nom. Vérifie les libellés, noms et motifs
saisis avant de transmettre les règles à quelqu’un.

### Format capture-craft/extraction en version 1

Le modèle est un objet JSON avec les clés suivantes.

| Clé | Valeur |
| --- | --- |
| format, version | `capture-craft/extraction`, entier 1 |
| nom | Nom du modèle |
| langue | `fr` ou `en` pour les séparateurs et l’ordre des dates |
| champs | De 1 à 64 objets, noms distincts, dans l’ordre des colonnes |

Chaque champ a un `nom`. Les autres propriétés ont les valeurs suivantes.

| Clé | Valeur ou défaut |
| --- | --- |
| nature | `texte` par défaut, `nombre`, `devise`, `date`, `url`, `courriel` |
| position | `libelle` par défaut, `fixe` ou `relative` |
| libelles | Liste de variantes du repère à gauche de la valeur. Requise en mode libellé |
| zone | Objet `x`, `y`, `largeur`, `hauteur` en pixels pour une zone fixe, en dix-millièmes des dimensions pour une zone relative. Absent ou nul en mode libellé |
| obligatoire | Faux par défaut. Une valeur masquée obligatoire bloque la capture |
| repeter | Faux par défaut. Aligne les occurrences par rang et répète les champs uniques |
| prefixe | Texte à retirer en tête, vide par défaut |
| motif | Expression régulière Rust appliquée avant conversion, vide par défaut |
| somme | Noms des champs dont ce montant doit être la somme, liste vide par défaut |

Les coordonnées partent du coin supérieur gauche du rendu recadré. Les dates
sont converties au format AAAA-MM-JJ. Une date courte compatible avec deux
interprétations différentes demande une relecture. Les montants utilisent
un point décimal en sortie. Un modèle français présente les décimales
avec une virgule pour la relecture et la correction. Un symbole monétaire ne déclenche aucun change.
Pour un champ répété, vérifie les lignes où il manque une occurrence.

## Traiter un lot

Ajoute un fichier ou un dossier. Le dossier est lu sans descendre dans les
sous-dossiers. Quand le document désigne son PNG voisin, le couple compte pour
une seule capture. La limite est de 1 000 captures. **Suspendre** laisse
finir la lecture en cours. **Reprendre** continue la file. **Relire les
changements** garde les décisions des sources identiques et relance les
lectures nécessaires. Les décisions et extraits ne persistent pas après
fermeture de l’atelier.

Une capture identique ou un résultat de modèle identique signale un doublon
possible. Garde les deux ou écarte une capture. Un modèle dont tous les champs facultatifs sont
vides demande une relecture. Les tableaux réunis doivent
avoir les mêmes colonnes. La copie et l’export du lot attendent la résolution
des alertes. L’aperçu est limité à 24 000 caractères et représente XLSX
en texte tabulé. Le fichier contient toutes les lignes retenues.

## Piloter le traitement avec ccraft

La commande autonome utilise Tesseract sur les trois systèmes. Le programme
`tesseract` doit être dans le PATH et disposer des données de la langue
choisie. `--langue fr` demande les données `fra`. Sans option, la commande
demande l’anglais. Elle travaille localement sans fenêtre.

```sh
ccraft extraire verifier essai/commandes --modele essai/extraction.json --langue fr --format xlsx
ccraft extraire exporter essai/commandes --modele essai/extraction.json --langue fr --format xlsx --sortie commandes.xlsx
ccraft extraire verifier essai/capture.json --mode journaux --langue fr
```

Donne une ou plusieurs sources, un document, un PNG autonome ou un dossier.
Choisis `--mode texte` (par défaut), `tableau`, `code`, `journaux`, `donnees`
ou remplace le mode par `--modele FICHIER`. Les formats sont `txt`, `tsv`,
`csv` (point-virgule), `xlsx`, `md` et `json` (par défaut). Le JSON garde les
chaînes, l’ordre des colonnes et leurs types. Les colonnes de dates et montants
du modèle deviennent des cellules typées dans le classeur. Les nombres de plus
de 15 chiffres restent du texte dans Excel. CSV et TSV neutralisent les débuts
de formules par une apostrophe. Un nombre négatif simple, comme `-1210.50`,
reste un nombre. Pour un tableur, utilise ces formats ou XLSX.

`verifier` n’écrit rien. `exporter` exige une nouvelle destination et refuse
un lot incomplet. Le bilan JSON sur la sortie standard donne un numéro par
source, le nombre de lignes, l’état et les coordonnées des alertes, sans
chemin ni contenu reconnu. Le code 0 indique une réussite, 1 un refus
et 2 une erreur de syntaxe. En cas de doute, ouvre la source dans l’atelier.
La commande ne lit pas les décisions en mémoire de l’éditeur.

## Confidentialité

L’atelier lit le rendu recadré et protégé, sans cadre décoratif. Il écarte
les mots touchant les masques et ignore le texte de recherche de la bibliothèque.
Si un masque coupe une valeur, une cellule ou une donnée, ce qui en reste
porte une alerte et bloque la sortie jusqu’à ta décision.
Dans Données, un masque collé contre une valeur entière lève la même alerte.
Laisse voir l’espace entre les deux pour l’éviter.
Ne fournis jamais un original séparé de son document comme PNG autonome.
Un PNG autonome ne porte aucune information sur les masques d’un autre fichier.
Les données visibles peuvent rester sensibles. L’atelier est désactivé pour
une session confidentielle. Comme les autres commandes autonomes, `ccraft`
ne consulte pas le profil de l’application.
