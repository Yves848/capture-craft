# ADR 0043 — Le menu de l'icône lance chaque capture et chaque préréglage ; un clic sur une capture récente la copie

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : le menu de l'icône, dans la barre des menus du Mac et la zone de notification
  de Windows (issue #61) — sa description (`app/src/menu_de_l_icone.rs`), sa pose
  (`BarreDesMenus`, `app/src/plateforme.rs`), ce que font ses choix (`app/src/chaine.rs`), et
  les dernières captures de la bibliothèque (`Bibliotheque::dernieres`,
  `app/src/bibliotheque.rs`). Complète l'[ADR 0035](0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)
  sur les préréglages.

## Contexte

Le menu de l'icône ne lançait qu'une capture : *Capturer une zone*. Le reste — la
bibliothèque, l'éditeur, les épingles, les réglages, l'accueil — ouvre une fenêtre ou en
change une. L'ADR 0035 l'avait noté dans ses coûts : un préréglage n'a pas d'entrée dans le
menu, et un préréglage dont le raccourci est refusé reste sans geste.

L'issue #61 demande : une entrée par préréglage, avec son raccourci affiché ; capturer une
fenêtre, l'écran entier ou du texte depuis le menu ; les cinq dernières captures. Elle laisse
une question ouverte : **un clic sur une capture récente la copie-t-il, ou l'ouvre-t-il ?**

Cinq faits du code pèsent :

- Le menu était bâti une fois, au lancement ; seules l'entrée de la mise à jour et celles des
  épingles changeaient, retouchées en place (`BarreDesMenus::epingles`,
  `BarreDesMenus::mise_a_jour` sur `main`). Les préréglages changent dans les réglages, et
  chaque capture change les dernières : le nombre d'entrées varie.
- muda détruit un menu qu'on lâche : sous Windows son `HMENU`, sous macOS le suivi d'un menu
  ouvert. Remplacer le menu pendant qu'il est ouvert le fermerait sous la main.
- Une capture cache l'accueil, la pile et les épingles, et attend 250 ms avant de figer les
  écrans (`DISPARITION`, `app/src/chaine.rs`). Lancée du menu, rien de l'application n'est
  forcément à l'écran : elle figerait aussitôt — le menu encore en train de s'effacer.
- La sélection connaît trois modes — zone, fenêtre, texte —, que ses lettres échangent. Elle
  s'ouvre sur l'écran du pointeur, ou le plus proche quand celui-ci n'a pas pu être capturé
  (`Preparation::ecran_du_pointeur`). L'écran entier n'est pas un de ses modes.
- L'inventaire de la bibliothèque lit chaque document de chaque mois (`Bibliotheque::inventaire`) :
  trop pour cinq noms relus à chaque changement.

## Options pesées

**Ce que fait un clic sur une capture récente**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La copier, comme *Copier* de la bibliothèque — son document, l'image qu'il rend, le filigrane de la copie** | Le geste se termine dans le menu, sans fenêtre. Le besoin courant : recoller une capture faite plus tôt, quand le presse-papiers a servi entre-temps. Sous macOS, le menu ne prend pas la main : ⌘V colle là où l'on était | Le presse-papiers est remplacé, et la réussite ne se montre pas. Pour annoter une capture récente, on passe par la bibliothèque | **retenue** |
| L'ouvrir dans l'éditeur | L'annoter tout de suite : l'éditeur est le cœur de l'outil | Une fenêtre s'ouvre pour chaque clic, même quand on voulait seulement recoller ; la bibliothèque y mène déjà en deux clics | écartée |
| Rouvrir sa vignette | Toutes les actions de la carte : copier, annoter, glisser-déposer, jeter | Un clic de plus pour copier, le cas courant ; une carte qui reparaît, puis s'efface, pour une capture ancienne | écartée |

**Ce que prend l'écran entier**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **L'écran du pointeur, rangé aussitôt, sans sélection** | Un clic, une capture. Le même écran que celui où s'ouvrirait la sélection, et le même repli | Sous Windows, la zone de notification est sur l'écran principal : du menu, l'écran entier est presque toujours celui-là. Un autre écran se prend par la sélection | **retenue** |
| Tous les écrans, en une seule image | Rien à choisir | Des écrans de densités différentes à assembler à une seule échelle ; une capture rangée vient d'un écran, dont elle garde le cadre et la densité | écartée |
| Un mode « écran » dans la sélection : on clique l'écran voulu | N'importe quel écran, d'où qu'on vienne | Une lettre de plus à placer pour AZERTY et QWERTY, une décision à part ; un clic de plus dans le cas courant | écartée pour l'instant : la sélection pourra l'apprendre |

**Comment le menu suit l'application**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Décrit en entier d'après l'état, refait quand la description change ; chaque choix porte dans son identifiant ce qu'il demande** | Une seule fonction décrit le menu, testée sous Linux sans le système. Un choix fait dans un menu remplacé fait encore ce qu'il montrait | Le menu natif est rebâti à chaque changement ; le précédent est gardé jusqu'au suivant, pour ne pas fermer un menu ouvert. Un préréglage se désigne par son rang : réordonnés pendant que le menu est ouvert, le clic fait celui qui est maintenant à ce rang | **retenue** |
| Retouché en place, comme la mise à jour et les épingles l'étaient | Aucun menu rebâti | Une poignée par entrée, des insertions et des retraits à leur place pour des listes qui changent de longueur : autant de chemins où une entrée oubliée reste fausse sans rien dire | écartée |

## Décision

**Le menu, de haut en bas** : la mise à jour, s'il y en a une ; *Capturer une zone*,
*Capturer une fenêtre*, *Capturer l'écran entier*, *Capturer du texte* ; un choix par
préréglage, sous son nom, dans l'ordre des réglages ; *Copier une capture récente*, un
sous-menu des cinq dernières — date, heure et application, d'après leur nom ; la
bibliothèque et l'éditeur ; les épingles ; les réglages et l'accueil ; *Quitter*.

**Les quatre captures** suivent ce que les réglages disent de chaque capture. *Fenêtre* et
*Texte* ouvrent la sélection dans ce mode ; *Écran entier* range l'écran du pointeur, tout
entier, sans sélection. **Un préréglage** fait ce que fait son raccourci, qu'il en ait un ou
non ; un préréglage retiré entre-temps ne capture rien, et l'accueil le dit.

**Un raccourci ne se montre que s'il marche** : enregistré, et non gardé par le système. Sinon
l'entrée reste, sans raccourci, et l'accueil dit pourquoi (ADR 0035). Sous macOS, c'est un
équivalent du menu, que le système affiche ; sous Windows, il suit une tabulation, tel que
l'accueil l'écrit — *Impr. écran*, *Ctrl+Maj+C*.

**Un clic sur une capture récente la copie**, comme *Copier* dans la bibliothèque. La réussite
ne se montre pas ; un échec, une copie sans le filigrane qu'on ne sait pas lire, ou une
capture qui n'est plus là, se disent à l'accueil.

**Une capture lancée du menu attend 400 ms** avant de figer les écrans
(`DISPARITION_DU_MENU`), le temps que le menu s'efface.

## Conséquences

- **Ce que ça coûte** :
  - Copier ne laisse aucune trace visible : on ne sait que c'est fait qu'en collant.
  - Sous Windows, l'écran entier pris du menu est celui de la zone de notification.
  - 400 ms de plus avant la sélection quand elle vient du menu, choisis au-dessus des fondus
    de macOS et de Windows, non mesurés.
  - Les dernières captures se relisent à chaque capture, à la fermeture de la bibliothèque, et
    au plus toutes les deux secondes tant que l'application dessine. Une capture rangée par
    `ccraft`, ou effacée dans le Finder, pendant que l'application dort dans sa barre, n'entre
    au menu qu'au prochain passage — un clic sur une capture effacée le dit, et relit le menu.
- **Ce que ça ferme** : le rang d'un préréglage est son adresse dans le menu ; un préréglage
  désigné par un nom stable demanderait un identifiant au format.
- **Ce qui reste incertain** : rien n'a été vu sur le Mac ni sur le PC — le menu effacé avant
  que les écrans soient figés, l'alignement du raccourci sous Windows, et à qui revient la main
  après une copie sous Windows, où le menu de la zone de notification passe l'application au
  premier plan.
- **Ce qui la remettrait en cause** : un usage où l'on ouvre les captures récentes plus qu'on ne
  les recolle ; un menu qui entre dans l'image malgré l'attente — il faudrait alors attendre
  sa fermeture, que muda ne signale pas sous Windows.
