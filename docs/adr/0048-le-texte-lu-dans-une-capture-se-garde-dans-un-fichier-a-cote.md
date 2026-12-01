# ADR 0048 — Le texte lu dans une capture se garde dans un fichier à côté de son document ; le format ne change pas

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : le texte reconnu de chaque capture de la bibliothèque (issue #63) — son nom et
  son format (`coeur/src/bibliotheque.rs`), sa lecture en tâche de fond
  (`app/src/lecture/fond.rs`), l'inventaire, la recherche et la corbeille
  (`app/src/bibliotheque.rs`), ce que disent la fenêtre et le tiroir
  (`app/src/gestionnaire.rs`). Complète l'[ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md),
  qui disposait trois fichiers par capture, et l'[ADR 0014](0014-supprimer-une-capture-ses-trois-fichiers-a-la-corbeille-l-or.md),
  qui les jetait dans un ordre.

## Contexte

La spécification promet la recherche sur le texte reconnu dans les images
(`docs/specification.md:181`). La fenêtre de la bibliothèque et le tiroir de l'éditeur
cherchent dans le nom, le mois et la provenance d'une capture, pas dans son texte. Trois
exigences bornent la réponse :

- **§ 5.1** — le texte est reconnu une fois, à la capture, et conservé avec elle. Les
  moteurs de macOS et de Windows ne lisent pas pareil
  ([ADR 0039](0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)) : un
  texte relu ailleurs serait un autre texte ;
- **§ 5.6** — l'index de recherche se reconstruit à partir des fichiers, il n'est jamais la
  source ;
- **§ 5.5** — un échec se voit, et rien ne rend un résultat plausible et faux.

L'[ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md) prévoyait
de mettre ce texte dans le document : « le texte reconnu y a sa place, la version 1 du
format restant ouverte » (ADR 0011, ligne 86). Depuis, les versions 1 à 6 du document sont
figées. Le format refuse tout champ qu'il ne connaît pas (`docs/format-document.md:71`). Un
document qui portait un champ nouveau s'écrirait donc en version 7, et la 0.10.0 le
refuserait.

Deux faits pèsent aussi :

- **L'arriéré.** Toutes les captures prises avant cette version sont à lire, en tâche de
  fond, sur une bibliothèque où l'éditeur réécrit des documents au même moment.
- **L'image d'origine change.** Un assemblage enregistré dans l'éditeur remplace l'original
  sous le même nom (`app/src/fichiers.rs:12`,
  [ADR 0036](0036-une-capture-accolee-a-une-autre-fait-une-nouvelle-image-d-origine.md)).
  Un texte gardé par le nom de la capture vaudrait alors pour une image qui n'est plus la
  sienne.

## Options pesées

**Où se garde le texte.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un fichier `.txt` à côté du document**, dans `.originaux/AAAA-MM/`, sous le même nom | Le format du document ne change pas : la 0.10.0 et tous les `ccraft` lisent encore chaque capture. La lecture en tâche de fond ne fait que créer des fichiers, et ne réécrit jamais un document que l'éditeur a ouvert. Le texte se lit sans l'outil : `grep`, un éditeur, un agent | Un quatrième fichier par capture : la corbeille, l'inventaire et les orphelines doivent le connaître. Une version d'avant le laisse derrière elle quand elle jette une capture. Il doit dire sur quelle image il a été lu | **retenue** |
| Un champ du document, `texte`, en version 7 | Ce que prévoyait l'ADR 0011. Un fichier de moins, et la corbeille ne change pas | Toute capture lue passe en version 7, et la 0.10.0 refuse de la rouvrir, pour un champ qui ne change rien au rendu. Lire l'arriéré réécrirait chaque document ancien, et le passerait lui aussi en version 7. Pendant une lecture de quelques secondes, l'éditeur peut enregistrer le même document : selon qui écrit en dernier, des annotations ou le texte se perdent, sans que rien ne le dise | écartée : une panne silencieuse sur les annotations, et une rupture de compatibilité sans contrepartie |
| Un index unique pour la bibliothèque — un JSON, une base SQLite | Une seule lecture pour chercher | L'index serait le seul endroit où vit le texte : il deviendrait la source, ce que le § 5.6 interdit. Il se désaccorde de la bibliothèque au premier fichier jeté ou renommé dans le Finder | écartée : § 5.6 |
| Un bloc `iTXt` dans un PNG | Le texte voyage avec l'image | Dans l'image visible, il partirait avec chaque copie, ce que les masques cachent compris : la panne qu'a écartée l'ADR 0011. Dans l'original, il changerait ses octets, donc l'empreinte que vérifie le document | écartée |

**Ce qui dit que le texte vaut encore.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **L'empreinte de l'image lue, dans la première ligne du fichier**, comparée à celle que désigne le document | Un texte lu sur un autre original se reconnaît, quel que soit ce qui a remplacé l'image : l'éditeur, une synchronisation, une restauration à la main. La recherche l'ignore, et il se relit | Le fichier n'est pas du texte pur : sa première ligne est un en-tête | **retenue** |
| Effacer le texte quand l'éditeur remplace l'original | Le fichier reste du texte pur | Chaque chemin qui remplace un original devrait y penser. Un chemin oublié laisse un texte faux que rien ne signale : le « plausible et faux » du § 5.5 | écartée |

**Quelle image se lit.** L'original, que la capture vient de donner, et pas l'image
visible. L'image visible porte le filigrane de l'enregistrement : avec un filigrane
« Confidentiel », chaque capture se trouverait par ce mot. Elle porte aussi les
annotations, dont le texte exact est déjà dans le document. Le texte comprend donc ce que
les masques cachent, comme l'original.

**Quand se lit le texte.** Un seul fil lit tout : la capture qu'on vient de prendre, et
l'arriéré. Il parcourt la bibliothèque de la capture la plus récente à la plus ancienne. Une
capture rangée ou un enregistrement de l'éditeur le réveille, et il repart en tête. La
capture neuve passe donc avant l'arriéré, par le même chemin que lui. Lire dans le fil de la
capture aurait fait deux chemins pour un même fichier, et retardé la vignette du temps du
moteur.

## Décision

Le texte reconnu dans l'image d'origine d'une capture se garde dans
`.originaux/AAAA-MM/<nom>.txt`, à côté de son document. Le format du document ne change pas.
Le fichier commence par la ligne `capture-craft/texte 1 sha256=<empreinte de l'image lue>`,
suivie du texte, une rangée par ligne. Il ne vaut que pour l'original de cette empreinte. Un
fil le lit en tâche de fond, de la capture la plus récente à la plus ancienne. La recherche
de la fenêtre et du tiroir y cherche.

Six règles l'accompagnent :

- **Lu une fois.** Une image sans texte donne l'en-tête seul : elle est lue, et ne se relit
  pas. Un fichier qui ne se lit pas comme ce format — une autre version, un fichier abîmé à
  la main — n'est ni cherché, ni remplacé.
- **Rien d'écrit sur une capture qui a changé.** Le texte ne s'écrit que si, la lecture
  finie, le document désigne encore les octets lus et l'original est encore là. Une capture
  jetée pendant la lecture ne laisse pas de texte seul.
- **La corbeille le prend avec l'original.** Il dit ce que cachaient les masques : il part
  juste après l'original, avant le document et l'image visible. L'ordre de l'ADR 0014
  devient original, texte, document, image visible.
- **Un texte resté seul se montre.** Il compte parmi les orphelines, comme un original sans
  image visible, et se jette avec elles.
- **Une capture qui échoue ne bloque pas les autres.** Elle ne s'essaie plus de la session.
  Après trois échecs à la suite, la passe s'arrête : c'est le moteur qui ne lit pas, pas une
  capture. Le dernier échec se dit dans la fenêtre et le tiroir, tant qu'aucune lecture n'a
  réussi depuis.
- **L'arriéré prend au plus la moitié de la machine.** Entre deux lectures, le fil se repose
  autant qu'il a lu. Tant que du texte reste à lire, une recherche qui ne trouve rien le
  dit, avec le nombre de captures en attente.

## Conséquences

- **Ce que ça coûte** :
  - Quatre fichiers par capture. Une version d'avant celle-ci qui jette une capture laisse
    son texte dans le dossier caché. La version suivante le montre parmi les orphelines, mais
    rien ne le montre tant qu'on reste sur l'ancienne.
  - La recherche trouve une capture par un mot qu'un masque cache. Elle ne montre pas ce mot,
    mais le résultat en dit l'existence à qui regarde l'écran.
  - L'arriéré se lit au premier lancement de cette version. Le moteur tourne alors des
    minutes, voire des heures sur une grande bibliothèque, à moitié de sa vitesse. Sa durée
    n'a pas été mesurée. Une capture ancienne ne se trouve par son texte qu'une fois lue.
  - Sous Linux, aucun texte ne se lit : la fenêtre dit pourquoi, et combien de captures
    restent à lire.
  - Après un assemblage, la capture ne se trouve plus par son texte jusqu'à la relecture,
    quelques secondes. L'ancien texte n'est pas montré entre-temps.
- **Ce que ça ferme** :
  - Le nom `<nom>.txt` sous `.originaux/AAAA-MM/` entre dans le contrat des noms de l'ADR
    0011. Un `.txt` là n'est plus un fichier libre.
  - Changer ce qu'on garde demande une version 2 de l'en-tête, que la version 1 refusera de
    lire et laissera telle quelle.
  - Le texte est gardé sans la place des lignes dans l'image. Le masquage assisté, qui doit
    savoir où est le texte, lit l'image lui-même : il ne peut pas partir de ce fichier.
  - Les codes QR ne se cherchent pas : seul le texte du moteur se garde.
- **Ce qui la remettrait en cause** :
  - Une recherche trop lente sur une grande bibliothèque : chaque lecture de la bibliothèque
    relit tous les documents et tous les textes. Un index se reconstruirait alors de ces
    fichiers, qui resteraient la source.
  - Un service de synchronisation qui ignore les fichiers cachés ou `.txt`, et sépare le
    texte de son original. Le texte se relirait, ce qui viole le § 5.1 sans rien casser.
  - Le besoin de chercher le texte des annotations, ou de montrer l'extrait trouvé. Montrer
    un extrait montrerait ce que les masques cachent, et demanderait de le filtrer par les
    masques.
