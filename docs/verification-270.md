# Vérification de l’issue 270 — la pièce jointe pour GitLab, GitHub ou Jira

La fonction est livrée depuis la 1.0.0, avec [les issues 267 à 278](verification-267-278.md).
Cette vérification reprend chaque critère de
l’[issue 270](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/270) et corrige les
trois défauts trouvés dans le texte des brouillons. Le [manuel](diffusion.md#déposer-et-joindre)
décrit l’usage.

## Ce qui était faux

| Défaut | Effet constaté avant la correction |
| --- | --- |
| Le brouillon Jira recevait l’échappement de Markdown | `{code}` ouvrait un bloc qui avalait la suite, `!img.png!` insérait une image, `\<` et `\&` s’affichaient avec leur barre oblique |
| Une adresse nue était échappée | GitLab et GitHub liaient `http://a.be/x%5C_y` au lieu de `http://a.be/x_y` |
| Les espaces de tête étaient gardées | Quatre espaces faisaient un bloc de code, une espace et un tiret faisaient une puce |

## Ce que Jira interprète

Les règles viennent du moteur de rendu lui-même, `atlassian-renderer` 8.0.33, monté dans
l’ordre de composants de Jira 9.12 (`system-renderercomponentfactories-plugin.xml` de
`jira-core` 9.12.0).

- La barre oblique échappe seulement `- # * _ + ? ^ ~ | % { } [ ] ( ) ! @`. Devant un
  autre signe, elle s’affiche.
- `\{\{mot\}\}` reste lu comme du texte à chasse fixe. Les accolades passent donc par une
  entité, `&#123;` et `&#125;`, que Jira affiche en clair.
- Une adresse est reconnue avant les échappements. Un signe échappé qui la touche entrerait
  dans le lien, d’où l’espace ajoutée.
- `h1.` à `h6.`, `bq.`, une puce, `#`, `|` et `----` comptent en tête de ligne seulement.

Le brouillon entier de 39 747 descriptions tirées au hasard dans ces signes a été rendu par ce
moteur, puis comparé au texte saisi.

| Descriptions | Nombre | Résultat |
| --- | --- | --- |
| Sans adresse | 32 148 | Toutes identiques au texte saisi, espaces comprises, la capture présente |
| Avec une adresse | 7 599 | 7 505 identiques, à l’espace ajoutée près. 94 diffèrent : l’adresse y touche une émoticône ou une image, sans espace |

Pour GitLab et GitHub, trois descriptions hostiles par destination ont été rendues par leur
propre service de rendu Markdown, avec des textes fictifs. Les liens sont entiers et le texte
s’affiche tel que saisi, sauf la formule décrite dans les limites. Seul cet essai a utilisé le
réseau. Capture-Craft ne le fait pas.

## Les critères

**Le texte adapté et le PNG protégé.** La capture `essai/capture.json` donne un PNG aplati de
1 280 × 560 pixels. Les noms, le jeton et l’adresse masqués y sont couverts, y compris dans la
loupe. Le fichier contient les pixels et la densité, sans texte ni document. GitLab et GitHub
reçoivent un fichier `.md`, Jira un fichier `.txt`.

**Les fichiers de travail séparés, aucun envoi.** Le dossier choisi reçoit le PNG et le
brouillon, rien d’autre. Le journal privé reste avec la configuration et contient des noms et
des empreintes. Rien n’est écrit avant la case à cocher. L’application et la commande ont été
lancées dans un espace sans réseau. Les fichiers ont été créés normalement dans
l’application, et la commande y a préparé son lot.

**L’interface et le guide dans les deux langues.** Le parcours complet a été fait en français
vers Jira et en anglais vers GitHub, de la bibliothèque à la création des fichiers. La fiche
« Joindre une preuve à un ticket » existe dans les deux langues.

## Les trois systèmes

La même demande, `essai/capture.json` vers Jira avec la description
`Panne {code} [ici]`, donne partout les mêmes fichiers.

| Fichier | Empreinte SHA-256 |
| --- | --- |
| `billet.png` | `89edcf42d96414f290328f584694f4ae3f7e5bf0b36089a6777c1954c73712da` |
| `ticket-jira-billet.txt` | `93136e407bdf7f28243ce33d97b1bba73b3df5ad58d8b49230e1a1cb49c6e571` |

| Système | Essais |
| --- | --- |
| Linux x86-64 | `sh scripts/verifier.sh` réussi. Parcours complet dans l’application, sur un écran virtuel, dans les deux langues |
| macOS 27, Apple Silicon | 684 tests de l’éditeur réussis, 2 ignorés. Les 8 tests du moteur et les 7 de la commande sur cette fonction réussis |
| Windows x86-64, sous Wine | Les 8 tests du moteur et les 6 de la commande réussis. Le septième, sur les liens symboliques, est réservé aux systèmes Unix |

## Un verrou qui survivait

Le premier passage du pipeline a échoué sur deux tests de révisions de guide, avec
« entity already exists ». L’échec par moments était connu, sa cause non. Le classement de la
bibliothèque se protège par un verrou de fichier, levé en fermant ce fichier. Sous Linux et
macOS, un programme lancé au même instant hérite du fichier jusqu’à son démarrage : le verrou
lui survivait et l’écriture suivante était refusée. Dans l’application, une pièce jointe créée
pouvait alors rester sans lien dans la bibliothèque. Le verrou se lève maintenant
explicitement. Le test ajouté reproduit cet héritage. Il échouait avant la correction.

Pendant que huit fils lançaient des programmes sans arrêt, 20 000 prises du verrou ont donné
9 146 refus à tort sans la correction, aucun avec elle. L’échec du pipeline a aussi été
reproduit deux fois sur 82 passages courts sans elle, jamais sur 82 avec elle.

## Les limites

- Aucun brouillon n’a été collé dans un vrai ticket Jira, ni en mode **Texte** ni en mode
  visuel. Le conseil du manuel vient du fonctionnement connu de l’éditeur. Le rendu vient du moteur de
  Jira 9.12, sans ses macros ni ses extensions. Le nouvel éditeur de Jira Cloud n’a pas été
  essayé : il peut laisser la notation wiki telle quelle.
- La référence à l’image est locale. Sur GitLab et GitHub, remplace-la par le lien donné après
  l’envoi du PNG. Jira retrouve la pièce jointe par son nom : si Jira la renomme, corrige le
  brouillon.
- Sur GitHub, `$x$` s’affiche en formule malgré les barres obliques. GitLab l’affiche tel quel.
- Une adresse collée à une émoticône ou à `!image!`, sans espace, peut encore être mal lue
  par Jira.
- Une mention `@nom` écrite dans la description prévient la personne une fois le ticket publié.
- Sur le Mac, la fenêtre n’a pas été manipulée. Windows natif n’a pas été essayé. Pour
  l’éditeur sous Wine, voir la [vérification précédente](verification-267-278.md#versions-testables).
