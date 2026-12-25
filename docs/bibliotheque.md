# Bibliothèque privée et commande ccraft

La grille et la liste gardent le projet visité. Au pied, un filtre ou une recherche ajoute au nombre de captures celui des captures affichées. La chronologie ajoute les mois représentés. La mention « Prochaines prises » indique séparément la destination. Espace ouvre le rendu de la sélection, les flèches suivent les résultats, 1:1 respecte la densité de l’écran et Échap revient à la sélection. Dans le tiroir, le clavier reste à l’éditeur.

**Filtres** combine les critères par ET. Chaque mot peut appartenir à un champ différent. L’OCR de recherche porte toujours sur l’image d’origine. Un mot peut donc retrouver une capture qui le masque. Il n’y a ni extrait ni autocomplétion. Les notes sont facultatives. La mémorisation des recherches est désactivée initialement et nécessite ensuite une action sur chaque requête à retenir. Une collection enregistrée a un nom explicite. Sa suppression conserve les captures. Les couleurs, les rapprochements et l’aperçu utilisent le rendu protégé.

**Classer** prépare des modifications pour la seule sélection visible. Les étiquettes sont séparées par une virgule. Les homonymes sans distinction de casse ou d’accents ne sont ajoutés qu’une fois. Le renommage global annonce sa portée. Une correction manuelle est prioritaire sur les règles. Une nouvelle règle reprend les filtres et les actions, sauf les notes et les titres. Sa simulation précède l’activation. Les règles évaluent une seule fois les données disponibles à l’enregistrement de la prise. Les conditions sur l’OCR nécessitent une nouvelle simulation après reconnaissance. Une concurrence entre deux actions différentes bloque leur application, et le bilan nomme les règles en cause avec leur rang dans la liste. À la prise, la capture reste alors à sa place et le message de la prise nomme ces règles. Réactiver une règle garde son rang. Une saisie que rien n’a encore appliquée attend quand on choisit une autre capture : **Classer** la signale, et propose de la reprendre ou de l’abandonner. Fermer la fenêtre la signale et attend la réponse. Le dernier classement privé est réversible. Pour revenir sur un déplacement, sélectionner le projet précédent et vérifier le nouveau bilan.

Le menu **•••** ouvre trois outils.

- **Images proches** classe les prises à partir d’un rendu ou d’un PNG choisi. Une requête externe reste en mémoire : le panneau la nomme, dit de chaque prise si elle lui est identique, ressemblante ou lointaine, et ouvre la comparaison des deux. Il compare aussi le PNG à la capture choisie. Il ne range jamais ce PNG dans la bibliothèque. Si le fichier change, le choisir de nouveau. L’analyse vérifie les candidats à l’égalité, propose des rapprochements et distingue les rafales de huit secondes au plus dans la même application. Le résumé visuel donne une indication, suffisamment grossière pour manquer un changement important. Examiner la comparaison avant de former une pile. Le premier membre sélectionné sert de couverture. Une action sur une couverture vise cette capture seule. Déplier la pile pour sélectionner plusieurs membres.
- **Versions et usages** montre les enregistrements observés, leurs parents et les liens connus. « Conserver cette version protégée » garde son rendu local. Un masque ou recadrage modifié interdit de consulter un aperçu historique incompatible. Les révisions de guides et les compositions Studio enregistrées par cette version enregistrent leurs liens à la source. Un lien paraît dès l’enregistrement du guide ou de la composition. Une association à un export ou à un ticket est explicite et locale. « À revoir » suit les versions et les fichiers manquants. Vérifier un usage ne change ni sa version d’origine ni le document publié. Quand le document lié n’est plus à sa place, « Retirer ce lien » l’oublie, après confirmation. Vérifier d’abord qu’il n’a pas été déplacé et que son disque est branché. Un lien vers un document présent ne se retire pas. « Ne plus conserver » met à la corbeille le rendu gardé d’une version. Les usages externes et les documents anciens jamais enregistrés par cette version peuvent rester inconnus.
- **Espace et nettoyage** additionne les longueurs de fichiers, avec dédoublonnage des liens physiques sous Unix. Ce calcul ne prédit pas la place libérée. Les favoris, piles, usages connus, versions conservées, captures ouvertes et bilans incertains sont protégés, et le bilan dit pour chaque capture ce qui la retient. Épingler une capture ne la protège pas non plus : l’épingle garde son image en mémoire, et le bilan le dit avant la corbeille. Annoter une capture ne la protège pas : seules comptent les versions gardées par « Conserver cette version protégée ». Un original modifié, un document illisible ou un second JSON du même nom à côté du PNG visible interdisent aussi le classement et le nettoyage assisté. Un original absent interdit le classement. Si le document le nomme encore, c’est la trace d’une suppression interrompue : le bilan la signale et la confirmation jette ce qui reste. Un PNG isolé reste éligible. Avant confirmation, examiner le projet et les fichiers, y compris les originaux. L’outil refait le contrôle, s’arrête à la première erreur et laisse les autres captures en place. Refaire le bilan pour reprendre. La corbeille du système peut conserver des données sensibles. Capture-Craft ne la vide jamais.

## Commandes

La racine est le dossier Capture-Craft, qui contient les mois et les projets. Une commande de lecture ne crée ni index ni dossier. Seul `classer` avec `--appliquer` écrit dans la bibliothèque. Tous les chemins reçus désignent des fichiers locaux.

```sh
ccraft bibliotheque inventaire RACINE [--projet NOM] [--debut 0] [--limite 100]
ccraft bibliotheque rechercher RACINE [--texte MOTS] [--criteres FILTRES.json | --collection NOM]
ccraft bibliotheque collections RACINE
ccraft bibliotheque usages RACINE [--id ID]
ccraft bibliotheque stockage RACINE [--id ID]
ccraft bibliotheque doublons RACINE
ccraft bibliotheque classer RACINE --id ID [--id ID] --modification ACTION.json
ccraft bibliotheque classer RACINE --id ID --regles [--appliquer PLAN]
```

Les lectures acceptent `--debut` à partir de zéro, `--limite` de 1 à 1 000, `--id` répété et les filtres. Les résultats suivent les mois et les noms décroissants, puis le projet. Un chemin est absent par défaut. `--chemins` demande le chemin relatif du seul PNG visible dont les pixels correspondent au rendu vérifié. Un filigrane ou un redimensionnement extérieur peut empêcher cette vérification. La commande refuse de proposer l’original à la place. Un nom de projet, de collection ou de fichier peut être sensible. Garder les rapports locaux.

Un filtre est un objet JSON. Les champs absents conservent leurs valeurs par défaut. Les bornes `du` et `au` sont des dates locales ISO inclusives. Les dimensions sont en pixels. Une chaîne vide pour le projet sélectionne les captures sans projet. La couleur est celle du groupe RVB dominant quantifié sur quatre bits par canal. Le type d’annotation suit le format du document.

```json
{
  "texte": "commande", "du": "2026-01-01", "au": "2026-12-31",
  "application": "Terminal", "fenetre": "", "projet": "Support",
  "largeur": 1600, "hauteur": 1000, "favoris": true,
  "etiquettes": ["Incident"], "couleur": "#ffffff",
  "annotee": true, "annotation": "fleche", "a_revoir": false,
  "champs": {"identite": true, "ocr": true, "annotations": true, "notes": false}
}
```

Pour une modification explicite, indiquer les identifiants retournés par l’inventaire et choisir soit un fichier d’action soit les règles actives. Les actions acceptent `favori`, `ajouter`, `retirer`, `titre`, `note`, `ignorer` et `projet`. Les champs omis restent inchangés.

```json
{"favori": true, "ajouter": ["Incident"], "retirer": ["À trier"], "projet": "Support"}
```

La simulation renvoie `plan` et une ligne par cible. Avec `--regles`, une ligne bloquée par des règles qui se contredisent porte `conflit`, la liste de leurs `rang` et `nom`. Répéter exactement la commande avec `--appliquer` et cette empreinte uniquement après accord. Une cible ouverte, un nom pris, une modification du contenu ou un lien incertain suspend l’opération. Un incident en cours de lot laisse un bilan par élément. Chaque déplacement garde ensemble les quatre fichiers et exige un volume qui accepte les liens physiques. Aucun verbe ne supprime de capture.

## Réponse JSON version 1

La sortie standard contient un objet `format` égal à `capture-craft/bibliotheque`, `version` égal à 1, `complet` et `resultats`. Les diagnostics lisibles vont sur la sortie d’erreur. Les listes donnent `total` avant pagination. Inventaire et rapports ajoutent `debut`, `limite`, `incertains`, `absents`, `avertissements` et les totaux `projets`. Une ligne contient un identifiant opaque, les dimensions disponibles, les nombres d’annotations et d’étiquettes, le favori, l’état de lecture, la pile, les utilisations connues et les indicateurs de révision et de disponibilité. Les usages indiquent la nature du lien, une empreinte de document, la version employée et la position. Le stockage donne les octets et le nombre de fichiers. Un rapprochement compare `id` et `autre`, avec le motif `octets`, `pixels` ou `similaire`. Les empreintes présélectionnent les égalités sur toute la collection. Chaque capture est rapprochée d’une égale plus haut dans la liste, à l’octet d’abord, sinon au pixel. Les rapprochements approximatifs du rapport comparent un voisinage de 24 captures. Utiliser la recherche inversée de l’éditeur pour confronter une image à toutes les autres.

| Code | Signification |
|---|---|
| 0 | Lecture complète, y compris zéro résultat, ou opération réussie |
| 1 | Fichier, registre, cible ou plan refusé |
| 2 | Arguments ou syntaxe invalides |
| 3 | Résultats partiels, cibles bloquées ou application interrompue |

Un résultat vide avec le code 3 ne prouve aucune absence. Le champ `utilisations_connues` se limite au catalogue local. Aucune note, requête, ligne OCR, provenance de fenêtre ou image originale n’entre dans les rapports.

## Fichiers et récupération

Le registre `.classement/registre.json` porte le format `capture-craft/classement` version 1. Les clés des fiches sont les chemins relatifs des images visibles, avec des barres obliques. Les identifiants suivent les déplacements gérés. Les notes, favoris, étiquettes, versions, usages, décisions, piles, exclusions, règles, collections et recherches retenues sont privés. Les aperçus explicitement conservés sont nommés par identifiant et empreinte de version. Sauvegarder le dossier privé avec les PNG et `.originaux`. Une restauration doit respecter cette arborescence. Un registre illisible bloque les modifications. Fermer l’éditeur, conserver une copie du registre endommagé et restaurer la dernière sauvegarde valide.

`.classement/modeles/` garde les [modèles du Studio](studio.md#modèles-du-projet), un dossier par projet. Le sauvegarder avec le registre. Ni la corbeille, ni **Espace et nettoyage**, ni `ccraft bibliotheque` ne le parcourent. Ses octets n’entrent pas dans le bilan d’espace.

`.classement/index.json` est un cache privé jetable. Une empreinte de 64 caractères précède les données JSON. Le cache inclut du texte normalisé potentiellement masqué. Ne jamais le joindre à un ticket. L’outil vérifie sa version et son empreinte puis les dates et longueurs des quatre fichiers de chaque capture. Une réécriture externe à taille et date strictement identiques peut nécessiter **Reconstruire l’index**. Les sorties et confirmations relisent les sources. La reconstruction remplace le cache après écriture complète. Les verrous sont libérés par le système à la fermeture du processus. Les prises Confidentiel ne sont pas rangées.
