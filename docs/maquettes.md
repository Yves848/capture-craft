# Retoucher une copie et examiner une livraison

Le menu de sortie de l’éditeur ouvre **Retoucher une copie**. La vue
**Observé** garde la capture avec ses masques et ses annotations. Dans
**Proposé**, sélectionne un outil puis trace un rectangle ou lance
**Repérer les composants**. Un clic choisit le petit composant, Alt le
groupe qui le contient. La poignée change la taille. Les flèches déplacent
la sélection d’un pixel et Maj de dix. Alt ajuste les dimensions.
Ctrl+D ou Cmd+D duplique le composant. Suppr le retire de la proposition.

Les zones sont en pixels du document avant cadrage. La gomme prolonge
les bords visibles. Une rupture qui se retrouve sur les deux côtés peut
prolonger un séparateur. Un fond complexe demande un choix de couleur.
La reconstitution est une hypothèse. Les limites des masques, du cadrage et
des détails simplifiés s’appliquent aux deux positions et aux prélèvements.
Le texte utilise Inter incorporée, avec des métriques estimées et ajustables.

Chaque variante garde son nom, son identifiant numérique et ses 128 derniers
états. L’accord porte sur les opérations actives et inactives, le texte du
ticket, le rendu et l’identité du document, y compris les masques. Une
duplication exige une nouvelle validation. **Enregistrer une copie privée**
crée un fichier neuf. Pour le reprendre, ouvre la capture puis la maquette.
Le profil confidentiel empêche l’écriture. Ne communique ni le projet ni
le document de travail. Utilise de vrais masques pour toute donnée sensible.

## Format de travail

Le JSON privé `capture-craft/maquette`, version 1, contient les empreintes
`origine` et `document`, la `zone` visible et les `variantes`. Leur `position`
désigne un état de l’`historique` à partir de zéro. Chaque état enregistre
les opérations dans l’ordre, les paramètres du ticket et son éventuel
`accord`. Une opération indique son `action`, sa `source`, sa `destination`,
son activation, le fond explicite éventuel, la présentation et la décision
de superposition. Un composant est toujours prélevé dans l’observation
protégée. Il ne contient aucun tampon de pixels dans le projet.
Voir la [maquette d’essai](../essai/maquette.json).

## Rendre avec la ligne de commande

```sh
ccraft maquette rendu essai/maquette.json essai/capture.json --variante 1 --sortie rendu
ccraft maquette ticket essai/maquette.json essai/capture.json --variante 2 --sortie ticket
ccraft maquette controle essai/maquette.json essai/capture.json --variante 1 --nouvelle essai/capture.json --sortie constat
```

Le contrôle accepte les options de [comparaison](comparaison.md) `--aligner`,
`--strict`, `--ignorer`, `--standard` et `--seuil`. Le calage global est
facultatif. Aucune commande ne déplace individuellement une cible pour la
faire coïncider. Une zone absente, masquée ou ignorée reste non vérifiée.

Le JSON sur la sortie standard donne la variante, les types d’opérations,
les chemins relatifs `fichiers` et `ecrit`. En contrôle, chaque entrée de
`controle.criteres` donne le rang de l’opération, la zone, le motif et
`conforme`, `ecart` ou `non_verifie`. Le code 0 indique une production
réussie, 1 une erreur de fichier ou de rendu, 2 un appel incorrect, 3 une
révision nécessaire. Un constat d’écart peut avoir été écrit avec le code 3.
Le refus d’une variante non approuvée ne produit rien.

Le dossier du ticket contient le Markdown et deux PNG portant leur rôle.
Le contrôle joint la nouvelle capture protégée et un commentaire local.
Relis toutes les images et le texte avant toute transmission. Une ressemblance
visuelle ne vérifie aucun comportement du logiciel.
