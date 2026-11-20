# ADR 0033 — Chaque vignette est une fenêtre fille, retrouvée par son titre ; la fenêtre principale tient la pile

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : les vignettes empilées (issue #40) — la pile et ses cartes (`app/src/pile.rs`),
  leur disposition (`app/src/capture/geometrie.rs`, `empiler`), le bouton *Tout fermer*
  (`app/src/carte.rs`), la forme et le glisser d'une fenêtre fille
  (`app/src/plateforme.rs`), et la fenêtre principale (`app/src/chaine.rs`). Amende
  l'[ADR 0030](0030-la-vignette-est-une-carte-sa-fenetre-en-a-la-taille-le-syst.md) : la
  carte n'y vit plus dans la fenêtre principale.

## Contexte

Une nouvelle capture remplaçait la vignette d'avant : deux captures de suite, et la première
n'était plus que dans la bibliothèque. Chez CleanShot X, les vignettes s'empilent, et se
ferment toutes d'un geste.

La vignette vivait dans la fenêtre principale, celle de l'accueil, rendue à la taille de la
carte (ADR 0030). Deux raisons l'y tenaient : eframe ne donne la fenêtre du système que pour
elle, et le glisser-déposer en a besoin ; et le système en pose les coins et l'ombre, sans
transparence demandée à wgpu, que Windows ne garantit pas. Depuis l'issue #10, une fenêtre
fille se retrouve par son titre — c'est ainsi que la bibliothèque lance ses glissers.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une fenêtre fille par carte, à la taille de la carte** ; le système en pose les coins et l'ombre, retrouvée par son titre pour sa forme et son glisser ; la fenêtre principale ne porte plus que l'accueil, et tient la pile | Chaque carte a les coins et l'ombre du système, comme la vignette seule ; aucune transparence demandée ; une carte n'a qu'un chemin, qu'elle soit seule ou empilée ; l'accueil ne change plus de forme | Chaque carte se cherche par son titre à chaque passe ; ses demandes — ⌘C, Échap, fermer — remontent à la fenêtre principale par un état partagé ; ses fenêtres sont refaites après chaque capture, le temps de laquelle la pile est cachée | **retenue** |
| La fenêtre principale grandit à la hauteur de la pile, egui y dessine les cartes | Une seule fenêtre, un seul glisser | Le système arrondirait et ombrerait la pile entière, pas chaque carte ; les écarts entre les cartes demanderaient la transparence que Windows ne garantit pas, et prendraient les clics destinés à ce qui est dessous | écartée : c'est l'option que l'ADR 0030 écarte, en plus grand |
| La plus récente dans la fenêtre principale, les autres en fenêtres filles | La vignette seule ne change pas | Deux chemins pour une même carte — glisser, forme, entrée —, et une carte qui change de fenêtre quand la suivante arrive : un saut à chaque capture | écartée |

## Décision

Chaque capture pose une carte, fenêtre fille sans bordure, au-dessus de tout, hors de la barre
des tâches, à la taille de la carte. Elle prend la forme de l'ADR 0030 — les coins et l'ombre
du système —, retrouvée par son titre, `capture-craft-vignette-N`, comme son glisser.

La pile est par écran. La plus récente se pose au coin bas de son côté ; les précédentes
au-dessus, à 10 points l'une de l'autre, alignées sur le bord. Une carte qui passerait le haut
de la zone utile se ferme, et les plus anciennes avec elle ; la capture reste dans la
bibliothèque. Une carte qui se ferme fait redescendre celles d'au-dessus, en glissant. Une
nouvelle entre du bord comme la vignette seule.

Ce qui ne regarde qu'une carte se fait dans sa fenêtre : un clic sur *Copier*, un glisser ; son
message se pose sur elle. Ce qui regarde la pile remonte à la fenêtre principale : ⌘C ou
Ctrl+C copie la carte sous le pointeur, sinon la plus récente ; Échap ferme la plus récente ;
*Tout fermer*, sur la carte survolée quand d'autres sont posées, ferme toute la pile. Un
glisser déposé ne ferme que sa carte. Une carte relue après un enregistrement de l'éditeur est
celle du document enregistré, où qu'elle soit dans la pile.

La pile disparaît le temps d'une capture, comme l'accueil : elle entrerait dans l'image.

## Conséquences

- **Ce que ça coûte** :
  - À chaque passe, chaque carte se cherche par son titre — sous macOS, parmi les fenêtres
    de l'application ; sous Windows, par `FindWindowW`. La pile tient sur un écran : quelques
    cartes.
  - Les fenêtres des cartes sont refaites après chaque capture : leur forme et leur ombre se
    reposent pendant six passes.
  - La fenêtre principale ne prend plus la forme de la carte : elle ne porte que l'accueil.
- **Ce qui s'est trouvé en chemin** — deux pannes silencieuses de la vignette seule :
  - ⌘C ou Ctrl+C ne copiait pas. egui-winit en fait un `Event::Copy`, sans la touche ; la
    vignette attendait la touche. La bibliothèque et l'éditeur lisaient déjà l'événement.
  - Le pointeur parti, egui garde sa dernière position jusqu'à une passe qui peut ne pas
    venir : la carte quittée restait voilée. Le survol suit maintenant la présence du
    pointeur.
- **Ce qui reste incertain** :
  - Rien n'a été vu sur l'écran du Mac ni sur celui du PC : la pile, ses glissements, *Tout
    fermer*, ni la forme et l'ombre d'une fenêtre fille.
  - Sous Windows, une fenêtre fille se place en points, convertis par la densité de son
    écran : une carte posée sur un écran d'une autre densité que celui de l'accueil n'a pas
    été vue.
  - Sous macOS, le clavier ne va à une carte que si l'application est au premier plan : la
    capture l'y met, comme pour la vignette seule.
  - Un glisser parti d'une carte suit le chemin de la bibliothèque, jamais vu sur le PC.
- **Ce qui la remettrait en cause** : une ombre ou des coins qui ne prennent pas sur une
  fenêtre fille, aux essais d'Yves — la vignette seule reviendrait alors dans la fenêtre
  principale, et la pile au-dessus d'elle.
