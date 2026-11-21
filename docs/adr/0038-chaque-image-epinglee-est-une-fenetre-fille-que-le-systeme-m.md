# ADR 0038 — Chaque image épinglée est une fenêtre fille que le système met en forme ; son menu est celui du système

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** : l'image épinglée (issue #36) — ses fenêtres et ses gestes
  (`app/src/epingle.rs`), leur forme, leur menu et le presse-papiers (`app/src/plateforme.rs`),
  ce qu'un fichier épinglé montre (`app/src/bibliotheque.rs`, `a_epingler`), le bouton de la
  vignette (`app/src/carte.rs`, `app/src/pile.rs`), et la fenêtre principale
  (`app/src/chaine.rs`). Prolonge l'[ADR 0033](0033-chaque-vignette-est-une-fenetre-fille-retrouvee-par-son-titre.md)
  à une deuxième sorte de fenêtre fille, et fait passer le menu de l'icône par un aiguillage.

## Contexte

La spécification (§ 4.1) prévoit l'image épinglée : toujours au premier plan, à la taille et à
l'opacité réglables, avec un mode où les clics la traversent. L'issue #36 y ajoute, d'après
CleanShot X : un **verrou** qui laisse passer les clics, des **coins arrondis**, une
**bordure** et une **ombre** au choix, **masquer toutes les épingles** d'un geste, et épingler
**un fichier ou l'image du presse-papiers**. Épingler n'expose que l'image aplatie
(exigence 2).

Quatre contraintes resserrent l'espace :

- **L'opacité d'une fenêtre.** Une image à moitié transparente laisse voir ce qui est
  derrière la fenêtre. Pour la dessiner, egui demanderait à wgpu une surface transparente, et
  Windows ne la garantit pas : c'est ce qui a fait poser par le système les coins et l'ombre
  des vignettes (ADR 0030, ADR 0033). Le système, lui, sait rendre une fenêtre entière
  translucide : `NSWindow.alphaValue` sous macOS, une fenêtre `WS_EX_LAYERED` sous Windows.
- **Le verrou.** Les clics doivent aller à ce qui est dessous, pas être ignorés par egui :
  c'est `with_mouse_passthrough` d'egui, `set_cursor_hittest(false)` de winit. Sous Windows,
  winit rend alors la fenêtre `WS_EX_LAYERED | WS_EX_TRANSPARENT` sans lui donner d'opacité,
  et réécrit son style à chaque changement d'état, visibilité comprise : notre opacité doit se
  reposer après. Une épingle verrouillée ne recevant plus un clic, elle se déverrouille
  ailleurs.
- **Le menu.** Une épingle peut être petite : jamais moins de 24 points de côté, souvent
  quelques centaines. Le menu de l'issue a dix choix et deux sous-menus, soit environ
  330 points de haut, vus sous Xvfb sur une épingle de 489 × 366. egui dessine un menu dans la
  fenêtre de son viewport, et le couperait au bord d'une épingle de 220 × 165.
- **Un seul gestionnaire d'événements de menu.** muda 0.21, sous l'icône de la barre des
  menus, n'a qu'un gestionnaire global (`MenuEvent::set_event_handler`), que
  `BarreDesMenus::installer` occupe déjà.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une fenêtre fille par épingle**, sans bordure, au-dessus de tout, à la taille de l'image, retrouvée par son titre (`capture-craft-epingle-N`). Le système pose ses coins, sa bordure, son ombre et son opacité. Le menu du clic droit est celui du système sous macOS et Windows, celui d'egui sous Linux, tirés d'un même modèle | Le chemin de l'ADR 0033, sans transparence demandée à wgpu. Le menu n'est jamais coupé et a l'allure du système | Un menu modal ouvert dans la passe d'une fenêtre fille. Deux rendus d'un même menu. Sous Windows, une opacité à reposer après chaque changement de style par winit | **retenue** |
| Le même, avec le menu d'egui partout | Un seul rendu, le même sur les trois systèmes, aucune boucle modale dans une passe d'egui | Coupé sur une petite épingle. Pour l'éviter, il faudrait grandir la fenêtre le temps du menu, et donc rendre transparente la marge ajoutée, ce que Windows ne garantit pas | écartée : c'est l'option tentante, et elle bute sur la même transparence que l'ADR 0030 |
| L'opacité dessinée par egui : l'image peinte avec un alpha | Un réglage qui marche aussi sous Linux | Sans surface transparente, l'image pâlit sur le fond de la fenêtre au lieu de laisser voir ce qui est derrière | écartée : ce n'est pas de l'opacité |
| Une seule fenêtre transparente, à la taille de l'écran, qui porte toutes les épingles | Une seule fenêtre, une seule passe | Transparence exigée, et clics traversants par zone, que ni egui ni winit n'offrent | écartée |

## Décision

Chaque image épinglée est une fenêtre fille d'egui (`show_viewport_deferred`) sans bordure,
au-dessus de tout et hors de la barre des tâches, à la taille de l'image :

- **Forme.** Le système en pose les coins, la bordure, l'ombre et l'opacité, en la retrouvant
  par son titre (`plateforme::epingle_par_titre`), chaque fois qu'elle change ou reparaît.
- **Verrou.** Verrouillée, elle est `mouse_passthrough`, et se déverrouille par le menu de
  l'icône ou par l'accueil.
- **Menu.** Son menu est un modèle (`plateforme::ElementDeMenu`) :
  - sous macOS et Windows, il est montré par muda sur sa fenêtre ;
  - sous Linux, par egui ;
  - le gestionnaire de l'icône fait suivre les identifiants qu'il ne connaît pas
    (`capture-craft-epingle:N:action`) vers un canal que la fenêtre principale lit
    (`plateforme::choix_des_menus`).
- **Ce qu'elle montre.** Une épingle ne montre que l'image aplatie : celle de la vignette, ou
  ce que `bibliotheque::a_epingler` rend d'un fichier, jamais une image d'origine qu'un
  document désigne.

## Conséquences

- **Ce que ça coûte** :
  - Le menu du système est modal. Tant qu'il est ouvert, la boucle d'egui ne tourne pas :
    les vignettes et les autres épingles se figent, comme sous un dialogue de `rfd`.
  - Sous Linux, ni opacité, ni coins, ni ombre : le menu ne les offre pas, plutôt qu'un choix
    qui ne ferait rien. La bordure y est dessinée par egui.
  - Sous Linux, sans icône, une épingle verrouillée ne se déverrouille que par l'accueil.
  - Les épingles ne survivent pas à l'application : rien ne les enregistre.
  - Une image PNG dont aucun document ne se dit l'origine se montre telle qu'elle est. Un
    original déplacé sans son document n'est plus reconnu ; l'exigence 2 tient sur ce que
    l'outil sait.
- **Ce que ça ferme** : tout autre menu contextuel d'une fenêtre fille passe par le même
  modèle et le même aiguillage. Un deuxième gestionnaire posé par `set_event_handler`
  remplacerait celui de l'icône, et l'un des deux menus deviendrait muet sans erreur.
- **Ce qui reste incertain** — rien n'a été vu sur l'écran du Mac ni sur celui du PC :
  - le menu de muda ouvert dans la passe d'une fenêtre fille, sous la boucle de winit ;
  - l'opacité d'une fenêtre `WS_EX_LAYERED` dont wgpu peint la surface en DirectX 12 :
    Windows peut l'afficher noire, ou pas du tout ;
  - l'ombre de DWM, obtenue en étendant le cadre d'un pixel dans la fenêtre
    (`DwmExtendFrameIntoClientArea`) ;
  - sous Linux, sous Xvfb : l'épingle, sa molette, son menu, le verrou et ses clics qui
    traversent, *Masquer* et *Montrer*, *Annoter* au double-clic ont été vus.
- **Ce qui la remettrait en cause** :
  - Une opacité qui ne prend pas sous Windows, aux essais d'Yves. Le réglage y serait alors
    retiré du menu, comme sous Linux, plutôt que dessiné par egui.
  - Un menu du système qui se comporte mal dans la passe d'une fenêtre fille. Il serait alors
    ouvert depuis la passe de la fenêtre principale, au prix d'une passe de retard.
