# Retoucher une copie et examiner une livraison

Le menu de sortie de l’éditeur ouvre **Retoucher une copie**. La vue
**Observé** garde la capture avec ses masques et ses annotations. Dans
**Proposé**, sélectionne un outil puis trace un rectangle ou lance
**Repérer les composants**. Un clic choisit le petit composant, Alt le
groupe qui le contient. La poignée change la taille. Les flèches déplacent
la sélection d’un pixel et Maj de dix. Alt ajuste les dimensions.
Ctrl+D ou Cmd+D duplique le composant, à la première place libre à côté.
Suppr le retire de la proposition, même s’il a été déplacé. La croix de la
liste retire la retouche seule, et le composant reprend sa place.

Une retouche qui en chevauche une autre se signale, pendant le geste et
après. Celle qui recouvre un élément resté en place aussi. Poser un bouton
dans une carte ou une icône dans un bouton ne se signale pas. La variante ne
se valide qu’une fois la retouche déplacée ou le chevauchement accepté. Une
retouche refusée dit pourquoi dans la liste, et les autres restent visibles.

Les zones sont en pixels du document avant cadrage. La gomme prolonge
les bords visibles. Une rupture qui se retrouve sur les deux côtés peut
prolonger un séparateur. Un fond complexe demande un choix de couleur.
La reconstitution est une hypothèse. Les limites des masques, du cadrage et
des détails simplifiés s’appliquent aux deux positions et aux prélèvements.
Le texte utilise Inter incorporée. La taille, la graisse, la couleur et
l’alignement d’un libellé se déduisent de l’encre qui se détache du fond,
que la sélection soit serrée ou large. Un texte reconnu affine la mesure.
L’icône d’un bouton reste hors du libellé. Tout reste ajustable.
Dans **Apparence**, **Fond uni** repeint le fond du bouton. Ses coins
arrondis, son bord, son texte et son icône restent.

**Aligner et répartir** place une retouche sur un bord ou au milieu, en
largeur comme en hauteur. Le repère est la première retouche ou un composant
resté en place, surligné sur l’image. Les écarts aux voisins les plus proches
se lisent sous la destination.

Chaque variante garde son nom, son identifiant numérique et ses 128 derniers
états. L’accord porte sur les opérations actives et inactives, le texte du
ticket, le rendu et l’identité du document, y compris les masques. Une
duplication exige une nouvelle validation. **Annuler** rend la variante qui
vient d’être retirée. **Comparer** nomme les deux variantes et montre ce qui
diffère. **Enregistrer une copie privée**
crée un fichier neuf. Pour le reprendre, ouvre la capture puis la maquette.
Si les masques, les annotations ou le cadrage ont changé depuis, la maquette
se rouvre avec ses retouches. Tous les accords tombent, les variantes qui en
avaient un sont marquées « à revoir », et une retouche qui touche une zone
protégée est signalée. Une image d’origine différente est refusée.
Le profil confidentiel empêche l’écriture. Ne communique ni le projet ni
le document de travail. Utilise de vrais masques pour toute donnée sensible.

## Écrire le ticket

Le titre et la liste des retouches sont proposés d’après les retouches, dans
la langue de l’interface. Le titre suit tant que tu ne l’as pas réécrit. La
liste se corrige aussi, et un bouton rend celle qui est proposée. La
description reste à écrire. Le commentaire d’un contrôle se relit et se
corrige avant l’export. Un texte qui contient une donnée sensible n’est pas
écrit.

## Reprendre sur une nouvelle capture

Chaque retouche reste au choix, et aucune n’est cochée d’avance. L’atelier
dit ce qu’il voit : encore à faire avec une place trouvée, plusieurs places
possibles, aucune place, ou déjà faite d’après le contrôle. Une retouche dite
déjà faite se reprend quand même, au cas où le contrôle se tromperait.

## Format de travail

Le JSON privé `capture-craft/maquette`, version 1 ou 2, contient les empreintes
`origine` et `document`, la `zone` visible et les `variantes`. Leur `position`
désigne un état de l’`historique` à partir de zéro. Chaque état enregistre
les opérations dans l’ordre, les paramètres du ticket et son éventuel
`accord`. Le champ `descriptif` n’est présent que si l’auteur a réécrit la
liste des retouches : le fichier passe en version 2, qu’une version antérieure
de l’application refuse. Un texte jugé sensible n’empêche pas d’ouvrir un
fichier plus ancien, mais il se corrige avant d’enregistrer. Une opération indique son `action`, sa `source`, sa `destination`,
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
Une zone n’est dite conforme que si la page se reconnaît autour d’elle. Une
page vide, une autre page ou une page défilée donnent `contexte_different`,
et une zone que rien n’entoure donne `sans_repere`. Les deux restent non
vérifiées, avec le code 3. Le Markdown de `ccraft` est en français.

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
