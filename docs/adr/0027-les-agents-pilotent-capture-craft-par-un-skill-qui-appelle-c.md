# ADR 0027 — Les agents pilotent Capture-Craft par un skill qui appelle ccraft, pas par un serveur MCP

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : comment un agent — Claude Code ou tout agent qui a un terminal — se sert de
  Capture-Craft : par quelle interface, ce que `ccraft` doit lui offrir pour cela, où vit le
  skill et comment il voyage. Prolonge le § 4.1 de la spécification, « Piloter ».

## Contexte

L'issue #29 : « Skill ou mcp — utiliser la CLI de capture-craft en skill. Peut-on développer
des skills particuliers (et utiles) basés sur la CLI ? »

Ce que la décision trouve en place, relevé le 2026-11-20 sur la 0.4.0 :

- **`ccraft` a déjà le contrat d'un outil de script** : deux commandes, `nouveau` et
  `rendre`, une description en JSON sur la sortie standard, des codes de retour 0, 1, 2
  (`cli/src/main.rs`). Il ne capture pas : la capture appartient à l'application
  ([ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)). Un
  agent travaille donc sur des images qu'il a déjà — une capture de navigateur sans tête,
  celle que l'utilisateur lui donne, une capture de la bibliothèque ;
- **les usages qu'un agent peut servir sont ceux du § 1 de la spécification** : la preuve
  dans un ticket, le mode opératoire, l'illustration d'un document — chacun avec des masques
  dès qu'il quitte la machine ;
- **le format n'est pas à côté de l'exécutable** : il est décrit dans
  `docs/format-document.md`, dans le dépôt. L'archive d'une version porte `ccraft` et son
  LISEZMOI, pas le format (`scripts/paquets.sh`). Un agent ailleurs n'a que sa mémoire du
  format, qui a des versions ([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md))
  et refuse ce qu'il ne connaît pas ([ADR 0005](0005-le-document-d-une-capture-annotee.md)) ;
- **les coordonnées d'un document sont des pixels de l'image d'origine** (format du
  document, *Les règles*). Un agent ne voit pas ces pixels : l'image qu'il lit est réduite
  pour tenir dans ce que le modèle reçoit, d'un facteur qu'il ne connaît pas et qui dépend
  du client et du modèle. Une position estimée à l'œil tombe à côté, d'autant plus loin que
  l'écran capturé était dense. Pour une flèche, c'est laid ; pour un masque, un secret passe
  dans l'image partagée, et rien ne le dit — l'exigence 3 de la spécification tient au
  masque, pas à sa place, et l'exigence 5 veut qu'un échec se voie.

Deux façons d'outiller un agent existent. Un **skill** est un dossier — un `SKILL.md` et ses
références — que l'agent charge quand la tâche correspond à sa description ; il dit quoi
faire, l'agent agit avec ses propres outils, ici le terminal. Un **serveur MCP** est un
processus que le client de l'agent lance et qui lui expose des outils typés, appelés par un
protocole.

## Options pesées

**L'interface**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un skill qui fait appeler `ccraft`** | Le contrat existe et il est testé : le JSON, les codes de retour, les refus. Rien à faire tourner : le skill est du texte, `ccraft` un exécutable. Tout agent qui a un terminal s'en sert ; le format `SKILL.md` est lu par plusieurs agents | Il faut un terminal et `ccraft` à portée de l'agent. Le skill est du texte, qui peut mentir : un exemple que `ccraft` refuse, une option renommée — il faut une garde (plus bas) | **retenue** |
| Un serveur MCP — un mode `ccraft mcp`, ou un exécutable à part — qui expose le cœur en outils | C'était l'option tentante, et l'issue la nomme : c'est la façon reconnue de donner des outils à un agent ; des outils typés, qu'un agent n'appelle pas de travers ; et surtout, il sert les clients **sans terminal**, comme Claude Desktop | Une seconde interface sur le même cœur, à versionner et tester à côté de `ccraft`, dont elle dupliquerait le contrat ; un protocole à écrire — aucun SDK MCP dans l'arbre, et en ajouter un engage ses licences ([ADR 0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md)) — ; un processus déclaré dans la configuration de chaque client. Et il ne règle pas ce qui fait échouer un agent : appeler `ccraft` n'est pas difficile, **savoir où poser un masque et vérifier qu'il couvre** l'est, et un outil typé n'y change rien | écartée tant que l'usage visé a un terminal |
| Les deux | Chacun son client | Deux contrats pour une seule chose, qui divergeront | écartée |

**Le format, pour l'agent**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`ccraft aide document` et `ccraft aide configuration` rendent `docs/format-*.md`, embarqués à la compilation** | L'agent lit le format du `ccraft` qu'il a sous la main, quel que soit l'âge du skill : le skill s'installe une fois par copie, alors que `ccraft` se met à jour seul ([ADR 0026](0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)) | La documentation du dépôt devient une sortie de l'exécutable : ses liens relatifs y sont morts — l'aide dit d'où ils partent | **retenue** |
| Une copie du format dans le skill | Rien à changer dans `ccraft` | Elle reste à la version du jour où le skill a été copié, pendant que `ccraft` change sous elle : l'agent écrit un document que son `ccraft` refuse, ou ignore ce qu'il accepte | écartée |

**Les coordonnées, pour l'agent** : une seule option tient, `ccraft reperer`. Dire dans le
skill de quel facteur l'image est réduite est impossible — il dépend du client et du modèle,
et l'agent ne le voit pas. Reste à lui montrer des pixels qu'il ne peut pas mal lire :
`reperer` écrit une image de travail où chaque ligne d'une grille porte sa coordonnée, en
pixels de l'image d'origine ; `--zone` découpe une région et l'agrandit, pixel pour pixel,
pour vérifier de près qu'un masque couvre ce qu'il doit. Un document s'y voit rendu, masques
posés, **sans son cadre** : les coordonnées de la grille sont alors celles qu'on écrit dans
le document. La grille est faite d'annotations, dessinées par le cœur — aucun second dessin
([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)). Ses chiffres vivent
dans des bandeaux hors de l'image : un premier essai les posait sur l'image, et sur la vue
agrandie du masque de l'essai ils cachaient le haut de ce qu'on venait vérifier.

**Un skill ou plusieurs** : un seul, `capture-craft`. La preuve de bug, le mode opératoire et
la recherche dans la bibliothèque partagent la même boucle et les mêmes règles de masque.
Trois skills les recopieraient chacun, ou compteraient sur l'agent pour en charger un autre ;
la revue des masques, qui doit se faire même quand on n'a demandé qu'une flèche, ne peut pas
dépendre de cela. Le mode opératoire et la bibliothèque sont des références que le skill
charge à la demande.

## Décision

Un agent pilote Capture-Craft par le skill `skills/capture-craft`, qui lui fait appeler
`ccraft` ; il n'y a pas de serveur MCP. `ccraft` porte ce qu'un agent ne peut pas savoir
seul — le format qu'il lit (`ccraft aide document`, `ccraft aide configuration`) et où
tombent les coordonnées (`ccraft reperer`) ; le skill porte la méthode — la boucle, la revue
et la vérification des masques, ce qui sort et ce qui reste —, et voyage dans chaque archive
publiée et chaque version testable, dans un dossier `skills/`.

## Conséquences

- **Ce que ça coûte** : le skill est un texte qui doit rester vrai. `cli/tests/skill.rs` le
  tient contre le `ccraft` du dépôt : chaque exemple JSON se rend, chaque commande et chaque
  option qu'il fait taper existe, son en-tête se lit — une description YAML illisible et le
  skill ne serait jamais chargé, sans un mot. Le reste — la méthode, les réglages conseillés
  — ne se teste pas ; il se juge à l'usage. `reperer` est une commande de plus à tenir.
- **Ce que ça coûte aussi** : le skill s'installe à la main — une copie dans le dossier des
  skills de l'agent —, et la mise à jour de l'ADR 0026 ne le suit pas. Un skill ancien avec
  un `ccraft` récent reste juste : le format se lit dans `ccraft`, et un `ccraft` récent lit
  les anciennes versions. Un skill récent avec un `ccraft` ancien se heurte à un refus, qui
  se dit.
- **Ce que ça ferme** : un agent sans terminal — Claude Desktop, une conversation de
  claude.ai — ne se sert pas de Capture-Craft. Et l'agent ne capture pas : il travaille sur
  les images qu'il a.
- **Ce qui la remettrait en cause** : un usage depuis un client sans terminal, ou la capture
  demandée à l'application par la ligne de commande (proposition, § 5) — une conversation
  avec un processus vivant, là où un serveur a sa place. Le serveur MCP viendrait alors
  **par-dessus `ccraft`**, pas à côté de lui.

## Suites

- Le guide du site décrit `ccraft` : à la prochaine version publiée, il dira `reperer`,
  `aide document` et le skill.
- Les essais d'Yves diront si le skill se déclenche quand il le faut, et si ses réglages
  conseillés donnent des captures qu'il garderait.
