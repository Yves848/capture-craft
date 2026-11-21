# ADR 0036 — Une capture accolée à une autre fait une nouvelle image d'origine ; le format ne change pas

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** : l'assemblage de captures (issue #37) — l'image et le document assemblés
  (`coeur/src/assemblage.rs`, `Annotation::decalee` dans `coeur/src/document.rs`), la commande
  `ccraft accoler` (`cli/src/main.rs`), le dépôt sur un bord dans l'éditeur
  (`app/src/appli.rs`), son historique (`app/src/modele.rs`), ce qui s'enregistre où
  (`app/src/fichiers.rs`), et la place du pointeur lue du système (`app/src/plateforme.rs`).
  Laisse le format en l'état
  ([ADR 0005](0005-le-document-d-une-capture-annotee.md),
  [ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)) et garde
  le contrat des trois fichiers d'une capture
  ([ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)).

## Contexte

Dans CleanShot X, on dépose une image sur l'un des quatre bords de la capture ouverte : elle
s'y accole. C'est le geste d'un mode opératoire — deux écrans d'une même démarche, une seule
image. La spécification le rangeait au § 4.3, « non décidé ». L'issue #37 demande de trancher
ce qu'il devient dans le document : **une image d'origine faite de plusieurs**, ou **un
document qui en assemble plusieurs**.

Trois contraintes cadrent la réponse. Un document désigne **une** image d'origine, par son nom
et l'empreinte de ses octets, et refuse ce qu'il ne connaît pas (ADR 0005) ; la 0.6.0 a figé
la version 3 du format. Une capture de la bibliothèque est trois fichiers du même nom —
l'image visible, l'original, le document —, que la corbeille et la restauration retrouvent par
ce nom (ADR 0011, ADR 0014). Et l'éditeur ne remplace jamais, hors de la bibliothèque, un
fichier qu'il n'a pas écrit.

## Options pesées

**Ce que devient l'assemblage dans le document.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une nouvelle image d'origine**, faite des pixels des deux, et les annotations des deux, décalées avec leur image | Le document reste ce qu'il est : une image, des annotations. Aucune version nouvelle ; la 0.5.0 et la 0.6.0 relisent un assemblage. `ccraft rendre`, le tiroir, la corbeille, le skill n'ont rien à apprendre. Les annotations de la pièce restent modifiables | La pièce ne se détache plus une fois enregistrée : seul Annuler, dans la session, la retire. La provenance de la pièce se perd | **retenue** |
| Un document qui assemble plusieurs images, chacune à sa place | La pièce se détache, se déplace, garde sa provenance | Une version 4 du format, que toutes les versions publiées refusent ; un rendu qui compose ; une capture qui n'a plus un original mais plusieurs — le contrat du même nom (ADR 0011) et la corbeille à revoir. Pour un gain que l'issue ne demande pas | écartée |
| La pièce aplatie, ses annotations brûlées dans ses pixels | Le plus simple : une image contre une image | Les annotations de la pièce ne se modifient plus, et ses masques deviennent des pixels qu'aucun document ne dit plus — à l'encontre du § 4.1, « ses annotations se modifient » | écartée |

**Où s'enregistre l'assemblage.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Dans la bibliothèque, à la place de l'original, sous son nom ; ailleurs, sous un nom libre, `<nom>-assemblee.png` et son document** | Une capture de la bibliothèque reste trois fichiers du même nom. Ailleurs, l'image qu'on a ouverte et son document ne sont jamais remplacés | Dans la bibliothèque, l'original d'avant n'existe plus après l'enregistrement — comme une annotation enregistrée remplace la précédente | **retenue** |
| Une nouvelle capture dans la bibliothèque | L'original d'avant reste | Deux captures pour un geste, la première souvent inutile ; une provenance à inventer pour la seconde | écartée |
| Remplacer partout l'image ouverte | Un seul cas | Hors de la bibliothèque, l'éditeur écraserait un fichier de l'utilisateur | écartée |

**Où tombe le fichier déposé.** winit 0.30, sur lequel repose egui, ne dit pas où un fichier
est lâché : sous macOS, sous Windows et sous X11, il reçoit cette position du système et
l'ignore. Et pendant qu'un fichier glisse au-dessus d'elle, la fenêtre ne reçoit pas les
mouvements du pointeur : la dernière position qu'egui connaît est celle d'avant le glisser.

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Lire le pointeur du système**, à chaque image pendant le survol et au dépôt — `NSEvent.mouseLocation` sous macOS, `GetCursorPos` sous Windows, `QueryPointer` sous X11 — et le rapporter à la fenêtre | La position vraie, sans toucher à winit. Le survol peut montrer le bord choisi | Une conversion par système, que seuls des essais sur le Mac et le PC vérifient. Sous Wayland, la place des fenêtres ne se dit pas : pas de position | **retenue** |
| La dernière position du pointeur connue d'egui | Rien à écrire | Fausse pendant tout glisser venu d'une autre application : l'image s'accolerait au bord d'une position périmée, sans un mot | écartée |
| Une version modifiée de winit qui transmet la position | La position, partout où le système la donne | Un fork à maintenir, sur trois systèmes, pour une information que le système donne aussi directement | écartée |

## Décision

**L'assemblage fait une nouvelle image d'origine.** La pièce se pose contre le côté choisi,
centrée sur l'autre axe ; ce qui n'est couvert par aucune des deux est transparent. L'image
garde la densité de la capture
([ADR 0028](0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md)) : une pièce
d'une autre densité garde ses pixels, et le message le dit. Le document assemblé porte les
annotations de la capture puis celles de la pièce, décalées avec leur image ; le cadre et la
provenance de la capture. Le cadre de la pièce n'est pas repris, et le message le dit. Le
format ne change pas : un assemblage s'écrit dans la plus ancienne version qui contient ses
annotations.

**La pièce s'ouvre comme un fichier qu'on ouvre** : une image de la bibliothèque vient avec
son original et ses annotations — pas son image aplatie, dont les masques seraient devenus
des pixels —, un document avec les siennes, une autre image telle quelle.

**Ce qui est refusé, avant toute écriture** : une image assemblée de plus de 2²⁸ pixels, la
limite du cadre ; un cadre qui, autour de l'assemblage, la dépasserait ; une pièce dont le
document ne se rend pas ; une annotation qui, décalée, sortirait de la grille des pixels. Dans
l'éditeur, en plus, un assemblage plus grand que ce que l'écran affiche.

**Dans l'éditeur, un fichier lâché près d'un bord de la capture s'y accole ; au cœur de
l'image, il s'ouvre, comme avant.** La bande de chaque bord, en dedans, vaut le quart du petit
côté de l'image affichée, entre 24 et 120 points ; au-dehors de l'image, dans la toile, c'est
le bord franchi qui compte. Pendant le survol, la toile montre la bande où la capture
s'accolera et le dit ; au cœur, elle dit qu'elle ouvrira, et que les bords accolent. Sans
position — sous Wayland, ou si le système ne répond pas —, le dépôt ouvre : jamais un bord
deviné. L'assemblage entre dans l'historique, image d'origine comprise : Annuler le retire,
même après un enregistrement.

**`ccraft accoler`** fait le même assemblage : une capture — document ou image —, une pièce,
un côté, et un document de sortie, écrit avec son image d'origine à côté de lui. Il ne
remplace aucun des fichiers donnés, même avec `--ecraser`.

**Ce qui s'enregistre où.** Dans la bibliothèque, l'image visible d'abord, puis l'original
assemblé à la place de l'ancien, puis le document. Ailleurs, l'image assemblée prend un nom
libre à côté de l'image ouverte — `capture-assemblee.png` —, et le document le sien à côté du
document ouvert ; les assemblages suivants reprennent ces noms. Une image collée garde son nom
provisoire jusqu'au premier enregistrement, qui le fixe pour tout l'historique. Une image
d'origine que l'éditeur a lue n'est jamais réécrite ; une qu'il a produite l'est tant que le
disque ne porte pas ses octets sous son nom — ainsi, un assemblage annulé puis enregistré dans
la bibliothèque y remet l'original d'avant.

## Conséquences

- **Ce que ça coûte** :
  - L'éditeur garde les octets PNG de chaque image d'origine de la session, pour qu'Annuler la
    retrouve ; il ne garde décodée que celle qu'on voit. Une longue suite d'assemblages de
    grandes captures pèse donc en mémoire jusqu'à la fermeture.
  - Dans la bibliothèque, l'original et le document se remplacent l'un après l'autre, chacun
    d'un coup. Une coupure entre les deux laisse un document qui désigne l'ancien original :
    il refuse alors de s'ouvrir, en le disant ; l'image visible, écrite d'abord, montre
    l'assemblage. Rien ne se perd sans bruit, mais la capture demande alors une main.
  - La pièce ne se détache plus après l'enregistrement, et sa provenance se perd.
  - Le dépôt dépend de trois lectures du pointeur, une par système, et de leur conversion
    dans le repère d'egui — zoom compris.
- **Ce qui s'est trouvé en chemin** :
  - winit 0.30 ignore la position d'un dépôt sous macOS, Windows et X11 ; egui garde les
    fichiers survolés jusqu'au dépôt ou à l'abandon, sans position.
  - Une annotation qui débordait de sa capture — la pointe d'une flèche courbe, coupée au bord
    — paraît, une fois l'assemblage fait, sur l'image voisine. C'est le dessin juste du
    document assemblé, mais il surprendra : l'essai le regarde.
- **Ce qui reste incertain** :
  - Rien n'a été vu sur l'écran du Mac ni sur celui du PC : ni la lecture du pointeur, ni le
    survol, ni le dépôt. Sous Linux, sur un écran virtuel X11, un fichier glissé depuis une
    autre application a été vu : le bord éclairé suit le pointeur, le dépôt accole, Annuler
    et Rétablir, l'enregistrement à côté de l'image ouverte.
  - Plusieurs écrans de densités différentes : sous Windows, le pointeur se divise par la
    densité de la fenêtre ; sous macOS, il se rapporte à la hauteur de l'écran principal.
    Une fenêtre à cheval sur deux écrans n'a pas été essayée.
  - Une vignette du tiroir glissée sur la capture : c'est un glisser parti de l'application
    elle-même ; que la toile se redessine pendant qu'il dure n'a pas été vu.
- **Ce qui la remettrait en cause** : le besoin de détacher ou de déplacer une pièce après
  l'enregistrement, ou d'en garder la provenance. Il faudrait alors un document qui assemble
  plusieurs images, et la version 4 du format.
