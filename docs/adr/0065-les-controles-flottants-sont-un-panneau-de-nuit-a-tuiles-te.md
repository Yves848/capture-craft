# ADR 0065 — Les contrôles flottants sont un panneau de nuit à tuiles teintées, dans les deux thèmes

- **Date** : 2026-12-20
- **Statut** : accepté, étendu par ADR 0066 (toute l'application), amendé par ADR 0067 (ni tuile ni teinte au repos)
- **Portée** : les contrôles de l'éditeur, de la sélection et de l'annotation sur l'écran
  (`app/src/flottant.rs`, `app/src/chrome.rs`, `app/src/selection.rs`, `app/src/appli.rs`,
  `app/src/appli/sur_l_ecran.rs`), leurs couleurs (`Jetons::NUIT`, dans `app/src/apparence.rs`).
  Amende l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md) (les
  teintes et l'accent du système, des boutons séparés sans fond commun),
  l'[ADR 0063](0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md) (des boutons
  neutres, une image par thème) et
  l'[ADR 0041](0041-la-barre-de-l-editeur-tient-sur-une-rangee-les-reglages-de-l.md) (une seule
  rangée).

## Contexte

Avec les icônes de l'ADR 0063, le bouton lui-même restait un carré au chrome du système, cerné d'un
filet. Yves, dans l'issue #87 : « le bouton en lui-même reste une simple ligne qui fait vraiment
application bon marché ». La référence qu'il donne est RelyoHub, son autre application : des panneaux
bleu nuit, des tuiles pleines, un seul bouton bleu.

Un fond teinté par bouton avait été refusé avec l'ADR 0062. Deux choses diffèrent ici : l'icône est
un objet en volume et non un aplat, et la teinte, à peine marquée, se pose sur un panneau sombre qui
tient les boutons ensemble.

Trois maquettes à taille réelle ont été posées dans l'issue avant tout code. Yves a choisi la
première.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **A : un panneau de nuit, des tuiles teintées de la couleur de l'outil, les icônes en volume** | La forme de RelyoHub. Se détache de tout écran. Les icônes choisies restent | Le panneau est sombre sur un système clair, et ne suit plus l'accent du système | **retenue** |
| B et C, les deux autres maquettes | Voir les images de l'issue | Non choisies | écartées |
| Le même panneau, clair sous un thème clair | Suit le système | Deux apparences à tenir sur un écran figé dont le fond est quelconque ; les icônes claires y perdaient déjà leur papier blanc | écartée |

**Une ou deux rangées** : à 38 points, les tuiles de la barre la plus chargée ne tiennent plus sur une
rangée dans une fenêtre de 1280. Les rétrécir ramenait aux petits boutons dont on se plaint ; les
replier en menu cachait les outils à la largeur d'origine. Deux rangées, elles, tiennent dans la
fenêtre la plus étroite.

## Décision

**Tout contrôle flottant est de nuit, sous les trois systèmes et dans les deux thèmes : un panneau
bleu nuit porte des tuiles sans contour, chacune teintée de la couleur de son outil, et une seule
action pleine, écrite en toutes lettres.**

- Le panneau de l'éditeur et celui de l'annotation ont deux rangées : les outils ; puis l'historique,
  les réglages et, au bout, les sorties. Sa largeur ne dépend pas de l'outil en main.
- L'outil en main a seul un bord, clair, sur un fond bleu : il se voit aussi sans distinguer les
  couleurs.
- « Copier » est plein, en dégradé bleu, et montre sa touche. Dans une fenêtre plus étroite que le
  panneau, les outils se replient en menu (ADR 0041) et « Copier » n'a plus que son icône.
- Les menus, les infobulles et les pastilles de texte que ces contrôles ouvrent sont de nuit aussi.
- Le bleu du panneau est fixe. L'accent du système reste à la zone : son pointillé, ses poignées.
- L'application n'embarque plus qu'une image par icône, celle du fond sombre.
- La bibliothèque, les réglages et l'accueil gardent l'allure du système.

## Conséquences

- **Ce que ça coûte** :
  - Le haut de l'éditeur prend 123 points au lieu de 56 : autant de moins pour l'image.
  - Sur un système clair, l'éditeur mêle un panneau de nuit et un tiroir clair.
  - Qui a choisi un accent vert ou rose ne le retrouve pas dans le panneau.
  - Une couleur de plus à tenir : `Jetons::NUIT`, à côté des six jeux des systèmes.
- **Ce que ça ferme** : des contrôles flottants qui suivent le thème du système.
- **Ce qui la remettrait en cause** : un essai où le panneau gêne sur un bureau clair, ou où la
  hauteur perdue se sent sur un petit écran.
