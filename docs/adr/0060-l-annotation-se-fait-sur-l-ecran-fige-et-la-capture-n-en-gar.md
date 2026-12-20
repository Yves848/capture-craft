# ADR 0060 — L'annotation se fait sur l'écran figé, et la capture n'en garde que la zone

- **Date** : 2026-12-19
- **Statut** : accepté, amendé par ADR 0061 (un réglage écrit avant elle), ADR 0063 (des boutons opaques) et ADR 0064 (la barre contre la zone, Espace)
- **Portée** : ce qui suit un tracé (`app/src/chaine.rs`), l'éditeur (`app/src/appli.rs`), le
  détachement de la zone gardée (`coeur/src/detachement.rs`), l'action `sur_l_ecran` de la
  configuration (version 11). Revient sur une option écartée de
  l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md) ; amende
  l'[ADR 0035](0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)
  (une quatrième action, et un autre défaut) et
  l'[ADR 0050](0050-dans-la-selection-la-souris-prend-au-relache-le-clavier-a-en.md) (ce que
  devient la zone prise au relâché).

## Contexte

L'ADR 0058 avait écarté « annoter en plein écran, sur l'écran figé », comme une autre demande
que celle de l'issue #83. C'était une erreur de lecture. Yves l'a dit après avoir essayé la
version qui en est sortie : dans l'outil d'Omarchy, l'annotation se fait comme si l'on était sur
l'écran d'origine, avec les contrôles ajoutés par-dessus, translucides. La fenêtre de l'éditeur,
aussi ressemblante soit-elle, ne rend pas cela : la capture y change de place, parfois
d'échelle, et ce qui l'entourait disparaît.

Trois faits bornent la réponse :

- **L'écran est déjà là.** La sélection montre une image figée de chaque écran, en plein écran,
  au-dessus de tout, sous les trois systèmes. Rien n'est à capturer de plus.
- **Cette image contient ce qu'on n'a pas choisi** : les autres fenêtres, une conversation, une
  notification. La bibliothèque garde l'original d'une capture, et un document recadré garde ce
  qu'il coupe (ADR 0059).
- **La zone doit pouvoir s'agrandir** après coup, par ses poignées : ce qui est autour doit donc
  rester disponible tant qu'on annote.

## Options pesées

**Où se fait l'annotation, et ce qu'elle garde**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La session annote l'écran figé tout entier, la zone étant son rognage ; à la fin, un document neuf est détaché, dont l'image d'origine n'est que la zone** | Poignées, historique, aimant et masques de l'éditeur servent tels quels. Rien de l'écran hors de la zone n'est écrit, nulle part | Une annotation à cheval sur le bord doit se ramener à la zone ; celles qui ne s'écrivent pas une fois coupées font entrer toutes les annotations dans l'image | **retenue** |
| La même session, et le document gardé avec son rognage | Aucun code de détachement ; la zone s'agrandirait encore depuis la bibliothèque | L'écran entier, dans `.originaux`, à chaque capture, sans que rien ne le dise. La recherche de la bibliothèque lirait le texte de ce qu'on n'a pas capturé | écartée : la panne la plus coûteuse, et la plus silencieuse |
| Une image d'origine réduite à la zone dès le tracé, refaite à chaque poignée tirée | La confidentialité tient d'elle-même | L'historique traverserait des images d'origine différentes ; rétrécir puis agrandir perdrait ou décalerait un masque coupé | écartée |
| L'éditeur ouvert sans bordure, en plein écran, sa toile calée sur la zone | Aucun mode nouveau dans la sélection | Une seconde fenêtre par-dessus la première : un clignotement, une place et un clavier à redemander à chaque système, et un troisième réglage des fenêtres sous Hyprland | écartée |

**Ce qui l'ouvre**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une action de plus parmi celles qui suivent une capture, `sur_l_ecran`, et c'est le défaut** | Le parcours d'Omarchy sans rien régler ; la vignette revient en la décochant ; un préréglage garde les actions qu'il dit | Qui n'a rien réglé voit son habitude changer : la vignette ne paraît plus d'elle-même | **retenue** |
| Toujours, sans réglage | Une seule façon de faire | Casse les préréglages « zone puis copier », qui n'attendent rien | écartée |
| Sur demande seulement : la vignette d'abord | Aucune habitude changée | Ce n'est pas ce que montre la référence : la zone quitterait l'écran avant qu'on l'annote | écartée, et à une case près si l'essai le demande |

## Décision

**Après le tracé, la zone reste où elle est, à sa taille, et s'annote sur l'écran figé ; la
capture qu'on garde ne contient que la zone.**

- La session vit dans la fenêtre de sélection de l'écran choisi. Le reste de l'écran est voilé ;
  les outils flottent en haut, une pastille en bas, translucides tous les deux.
- Les huit poignées de la zone se tirent avec tous les outils.
- **Copier**, ou **Entrée**, copie, range et ferme. **Enregistrer** range et ferme ; **Épingler**
  range et pose l'image à sa place. **Échap** renonce d'abord au geste, au texte ou au choix en
  cours, puis ferme sans rien garder — après une question si l'on avait annoté.
- **Un échec ne ferme pas la session** : elle le dit, et ce qu'on a annoté reste.
- **Ce qu'on voit est ce qu'on garde** : l'aperçu rend le document détaché, pas celui de la
  session.
- Au détachement, une annotation qui déborde garde ses coordonnées, hors de l'image s'il le
  faut ; un masque rectangulaire se coupe au bord ; une annotation entièrement dehors s'en va.
  Un masque en ellipse ou au lasso coupé en haut ou à gauche, une loupe dont le détail est
  dehors n'ont pas d'écriture : les annotations entrent alors dans l'image, et la pastille le
  dit avant qu'on finisse.
- ⌃ ou Ctrl tenue au relâché va toujours au presse-papiers seulement, sans s'arrêter (ADR 0053).
  La capture de l'écran entier depuis le menu se range toujours aussitôt. La lecture du texte et
  la couleur ne changent pas.
- Une capture rouverte depuis la bibliothèque, une vignette ou un fichier s'ouvre dans la
  fenêtre de l'éditeur : son écran n'est plus là.

## Conséquences

- **Ce que ça coûte** :
  - Une configuration qui nomme l'action `sur_l_ecran` est de version 11 ; les versions publiées
    la refusent. Le défaut, lui, ne s'écrit pas : un fichier qui ne dit rien change de sens d'une
    version à l'autre.
  - L'image d'un écran reste en mémoire tant qu'on annote : soixante mégaoctets pour un écran de
    5120 × 2880.
  - Une zone rangée depuis l'écran ne s'agrandit plus ensuite : le reste n'a pas été gardé.
  - La barre couvre le haut de l'écran. Elle passe en bas quand la zone y est ; une zone qui
    prend tout l'écran a toujours quelque chose dessous.
- **Ce que ça ferme** : changer d'écran en cours d'annotation. Les autres écrans redeviennent
  ceux du bureau, où l'on peut lire ou copier.
- **Ce qui la remettrait en cause** :
  - Une habitude de la vignette qui manquerait à l'usage : le défaut s'inverse sans toucher au
    reste.
  - Un besoin d'ajouter du contexte à une capture rangée : il faudrait garder plus que la zone,
    et le dire.
