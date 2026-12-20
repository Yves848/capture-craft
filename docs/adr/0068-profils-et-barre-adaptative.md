# ADR 0068 — Profils d’annotation et place de la barre

- **Portée** — Issues #90, #91 et #92. Complète les ADR 0046, 0064 et 0067.
- **Statut** — Retenu pour essai

## Décision

L’éditeur et l’écran figé utilisent les mêmes profils, le même ordre et les mêmes styles.
Le profil Complet conserve au départ les outils habituels. Les outils masqués restent
accessibles par le menu et au clavier. Le recadrage reste propre à l’éditeur.

Sur une zone haute, la palette se place du côté libre. Si les deux côtés conviennent,
le bouton de déplacement les échange. Une sélection large garde la barre en dessous
ou au-dessus. Quand aucune de ces places ne convient, le bouton passe du bord haut
au bord bas. Les calculs utilisent des points logiques dans les limites de l’écran
actif. Les contrôles restent hors du rendu.

Un préréglage peut imposer le profil après validation de la zone. La configuration
enregistre une copie des styles personnalisés du profil, indépendante du catalogue
des thèmes. Changer de profil ne rappelle jamais la commande qui applique un thème
aux annotations sélectionnées. Un profil sans personnalisation suit le thème actif.

Les quatre premiers rangs sont fixes depuis [ADR 0069](0069-controle-du-partage.md). Les profils personnels s’ajoutent à la fin,
sans renumérotation. Cette contrainte permet de renommer sans perdre les associations.
Toute future suppression devra mettre à jour les références dans la même opération.
