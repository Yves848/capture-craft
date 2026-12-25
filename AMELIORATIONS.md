# Améliorations

## Comment il se tient

Une entrée par titre `### A-N — Titre`. Le numéro N n'est jamais réutilisé, même après
suppression. L'état d'une entrée est sa section : À faire, En cours, Fait. Sous le titre,
une ligne de métadonnées `**Clé :** valeur`, séparées par ` · ` — `Type`, `Priorité`,
`Échéance`, `Provenance`, `Dépend de` —, puis le texte libre.

## À faire

### A-16 — Les accents par touches mortes dans l'éditeur

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #2, ADR 0010

La quatrième question du prototype, retiré sans avoir été essayé : la saisie des accents par
touches mortes dans un champ egui, sur un clavier AZERTY, sous macOS et sous Windows. Elle
concerne l'outil texte de l'éditeur ; l'essai figure dans `essai/A-ESSAYER.md` depuis
l'issue #6, sans réponse encore. S'il échoue, une piste avant de rouvrir l'ADR 0008 : les
forks d'egui et de winit d'ArtCraft, qui corrigent la saisie sous macOS et Windows, et sur
lesquels l'application compile sans retouche (A-22,
[analyse](docs/analyse/artcraft-librairies.md#les-forks-et-les-accents-a-16)).

### A-9 — Rendu partiel pour l'éditeur

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** ADR 0004 · **Dépend de :** A-3

Le cœur ne sait rendre qu'une image entière : 165 ms de dessin pour 5120 × 2880 pixels,
mesuré sur le P720. Un éditeur fluide lui demandera une zone, à l'échelle affichée. À écrire
avec l'éditeur, pas avant : c'est lui qui dira quelle zone et quelle échelle. Depuis le zoom
(A-46), il le sait : la vue de la toile. Le zoom n'a rien demandé de plus au rendu — il
agrandit la texture de l'image entière.

### A-10 — Confirmer le format éditable

**Type :** Décision · **Priorité :** Moyenne · **Provenance :** brainstorming du 2026-11-18,
ADR 0005

La question 8 du brainstorming — une capture annotée se rouvre-t-elle ? — n'a pas été posée
en séance. L'ADR 0005 la tient pour acquise. Si la réponse est non, le document n'a plus
d'objet.

### A-22 — Se servir des librairies d'ArtCraft

**Type :** Décision · **Priorité :** Moyenne · **Provenance :** issue #24

L'[analyse](docs/analyse/artcraft-librairies.md) est faite. ArtCraft n'a pas de bibliothèque
de composants qui uniformise ses applications : `craft-libs` est surtout fait de formats, et
son seul crate d'interface, `craft-ui`, laisse thèmes, icônes et polices à chaque application.
`craft-ui` ne compile qu'avec les forks d'egui et de winit d'ArtCraft, à poser à la racine de
Capture-Craft, et `craft-libs` n'a publié aucune version. Trois décisions d'Yves, avec ma
recommandation : ne pas construire l'interface sur `craft-ui` (D1) ; corriger les dialogues
et l'écriture dans l'application, sur le principe de `craft-dialogs` et de `craft-atomic`,
sans en dépendre (D2 : A-23, A-24) ; garder les forks en réserve pour les accents (D3 : A-16).

## En cours

**Les essais, système par système.** Une entrée en attente d'essai en sort quand Yves l'a vue sur le
PC *et* sur le Mac : la capture, le presse-papiers, le clavier et les fenêtres y passent par un code
différent. Un résultat se note ici, à sa date. « Geste N » renvoie à l'essai court,
`essai/A-ESSAYER.md` ; les autres se suivent dans `essai/NOTES-PAR-VERSION.md` (issue #57).

Le 2026-12-25, Yves rend les dix gestes bons sur le Mac avec la 1.0.2 installée, puis les gestes 1 à 3
et les nouveautés avec la version à essayer de !160 (issue #303). Deux captures de fenêtre annotées
le confirment dans la bibliothèque. Aucun modèle de visuel n'y était rangé : ce geste reste à voir.

| Entrée | Couverte par | PC | Mac |
|---|---|---|---|
| A-15 La chaîne | gestes 1, 2 et 4 | à voir | 1.0.2, vu |
| A-30 La densité, A-31 Copier, A-35 Le cadre | geste 2 | à voir | 1.0.2 et !160, vu |
| A-34 La fenêtre avec son ombre | geste 3 | à voir | 1.0.2 et !160, vu |
| A-32, A-33 et A-44 La vignette | geste 4 | à voir | 1.0.2, vu |
| A-13, A-14 L'éditeur, A-16 Les accents | geste 5 | à voir | 1.0.2, vu |
| A-19 La bibliothèque | geste 6 | à voir | 1.0.2, vu |
| A-40 Le texte reconnu | geste 7, sans les codes QR | à voir | 1.0.2, vu |
| A-38 Les préréglages | geste 9 | à voir | 1.0.2, vu |
| A-21, A-27, A-29, A-36, A-37, A-39, A-41 à A-43, A-46 à A-53 | notes par version | à voir | à voir |

### A-53 — La capture pour le presse-papiers seulement

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #73

⌃ sous macOS, Ctrl ailleurs, tenue au moment où la zone, la fenêtre ou l'écran se prend : la
capture est copiée, reste en mémoire, et rien n'est écrit. Sa vignette ne prend pas le clavier,
offre *Annoter* et *Enregistrer*, et se ferme après un délai — 5 s, de 1 à 60 dans les
réglages, `vignette.delai_du_presse_papiers`, version 8 de la configuration —, suspendu au
survol. *Enregistrer* la range dans la bibliothèque comme une autre ; l'éditeur l'ouvre sans
la ranger, et en partir copie l'image annotée — une copie refusée pose la question
d'enregistrer ([ADR 0053](docs/adr/0053-ctrl-tenue-la-capture-va-au-presse-papiers-seulement-sa-vign.md),
qui amende l'ADR 0035 : la bibliothèque ne prend plus *toujours* la capture).

**Vu marcher** : sous Linux, les tests, et vingt gardes vues rouges dans une copie jetable —
⌃ lue au relâché et à Entrée, effacée par la décision suivante, ignorée du texte ; la version 8
et les bornes du délai ; l'échéance, le survol, la minuterie qu'un échec n'arme pas, la carte
qui ne prend pas le clavier et ne se glisse pas ; dans l'éditeur, la copie au départ, la
question si elle est refusée, l'enregistrement sous un nom libre ; la découpe partagée avec
une capture rangée. `cargo check` pour macOS et Windows. Sur l'écran virtuel du P720 : la
consigne, l'étiquette de la zone, la carte et son fil, sa fermeture à 5 s, le survol,
*Enregistrer* (trois fichiers, la carte devient ordinaire), *Annoter* puis la fermeture de
l'éditeur sans question, rien d'écrit, l'image fléchée lue dans le presse-papiers ; le curseur
du délai, la version 8 écrite, puis retirée à 5 s. Cet essai a trouvé quatre défauts que les
tests laissaient passer — deux messages coupés au bord de la carte, le fil invisible sur une
capture bleue, l'étiquette du délai sous son curseur — : corrigés, sans garde, ce sont des
questions de place à l'écran.

**Jamais vu** : sur le Mac et sur le PC, rien. Le clavier laissé à l'application d'avant
(une carte qui ne s'active pas), le survol sous macOS par une zone de suivi, la fenêtre qui
reprend le clavier sous Windows, l'image encore collable après la fermeture de l'application.
**Reste** : le câblage de la sélection à la carte, dans `Chaine`, n'a pas de test — une
`Chaine` entière ne se construit pas sans toucher à la vraie bibliothèque — ; il est vu
marcher sur l'écran virtuel.

**En attente d'Yves** : l'essai sur le Mac et sur le PC (`essai/A-ESSAYER.md`).

### A-52 — Les thèmes et l'ombre des annotations

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #64, `docs/analyse/notice.md`

Chaque outil de l'éditeur garde son style — sa couleur, sa taille, ses variantes, son ombre — :
le bleu de la flèche ne va plus au rectangle, et ce qu'on change sur une sélection va aux
outils des annotations choisies. Un thème est ce style par outil, nommé, dans la
configuration, qui passe en version 7 : le menu *Thème* de la barre en change d'un geste et le
donne aux annotations choisies, en une étape, sans toucher aux masques ; *Enregistrer dans* et
*Nouveau thème…* y écrivent ; les réglages renomment et retirent. L'ombre se pose sous la
ligne, la flèche, le rectangle, l'ellipse, le crayon, le texte, l'étape et le tampon : le
document passe en version 7, que `ccraft` rend aux mêmes octets
([ADR 0046](docs/adr/0046-un-theme-est-un-style-par-outil-dans-la-configuration-l-ombr.md)).
**Vu marcher** : sous Linux, les tests, chaque garde vue rouge ; `cargo check` pour macOS et
Windows. Sur l'écran virtuel du P720 : le menu *Thème*, le choix d'un thème, *Enregistrer
dans* qui s'allume, le dialogue — nom pris refusé, Entrée —, le refus d'une configuration
illisible, et les réglages qui renomment, retirent et refusent un nom pris. Cet essai a
trouvé quatre défauts que les tests laissaient passer — le menu large de 600 points, la ligne
éteinte qui se lisait allumée, Entrée sans effet, une étiquette qui chevauchait sa liste — :
les trois premiers ont maintenant leur garde.

**Jamais vu** : sur le PC, rien — la barre à 1280 points sous l'allure de Windows n'est que
calculée ; l'ombre dans l'éditeur n'a été vue que par les tests du rendu. **Reste** : un nom
de thème se tape dans les réglages comme celui d'un préréglage, appliqué à chaque lettre —
« NOTICE » refusé laisse « NOTIC » dans le fichier tant qu'on ne l'a pas corrigé ; plusieurs
styles par outil, à la Snagit, n'y sont pas (ADR 0046).

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-51 — Le masquage assisté

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #62, spécification § 4.1 ·
**Dépend de :** A-40

Avec l'outil masque, rien de choisi, le bouton *Masquage assisté* de la barre lit l'image
d'origine et ouvre à droite un panneau : courriels, adresses IP, jetons et mots de passe,
numéros de téléphone, de carte ou de compte, chacun décoché, sa zone bordée de tirets sur la capture. On
coche dans la liste, par genre ou un à un, ou d'un clic sur la zone ; *Masquer N zones* pose un
aplat ou une mosaïque ordinaire sur chacune, d'un seul pas d'historique. Ce dont l'encre est
déjà sous un aplat ou une mosaïque est compté à part, et revient si Annuler l'en découvre. Le
panneau rappelle toujours que la lecture ne voit pas tout. Les motifs et les zones — des mots
entiers, une marge autour — sont dans le cœur (ADR 0049). **Vu marcher** : sous Linux, les
tests du cœur et de l'éditeur, et l'éditeur sur un écran virtuel — le bouton et sa bulle, le
panneau qui dit qu'il n'y a pas de moteur, puis, la lecture simulée le temps d'un essai, la
liste, les cases, le clic sur une zone, un lot masqué, annulé et rétabli ; sur le Mac, par SSH,
Vision sur l'image de l'essai — ses trois secrets proposés, rien d'autre, chacun reconnu sous
les masques de `capture.json` — et la zone d'un secret qui couvre toute son encre, sans son
voisin.

**Jamais vu** : les mots et leurs cadres rendus par `Windows.Media.Ocr` (contrôlés en types
seulement) ; l'application elle-même sur le Mac comme sur le PC ; le bouton dans la barre
AppKit.
**Reste** : un secret collé à son étiquette fait masquer l'étiquette avec lui (`mdp=hunter2`) ;
les motifs sont des heuristiques, à juger sur de vraies captures ; une ligne dont le moteur
ne rend pas les mots compte pour un seul mot, et son masque couvre la ligne.

### A-49 — Ranger les captures par projet

**Type :** Tâche · **Priorité :** Basse · **Provenance :** issue #68, spécification § 4.1

Des dossiers, pas des étiquettes (ADR 0045) : un projet est un dossier de la racine de la
bibliothèque, à côté des mois, qui ne contient que des images aplaties ; ses originaux et ses
documents vont sous `.originaux/<projet>/`. Le projet des nouvelles captures est dans la
configuration, `projet`, version 7. Le menu de l'icône le choisit ; la fenêtre de la
bibliothèque montre les projets en colonne, en crée, filtre la grille, et change une capture de
projet d'un clic droit — l'original, le document, puis l'image visible, remis en place si l'un
échoue. Elle refuse de déplacer la capture ouverte dans l'éditeur, et le menu de refaire une
configuration illisible. **Vu marcher** : sous Linux, les tests, chaque garde vue rouge.

**Jamais vu** : sur le PC ou le Mac — la colonne dessinée, le champ du nom, le sous-menu coché
de la zone de notification et de la barre des menus. **Reste** : renommer un projet dans
l'outil, ses originaux avec lui ; un projet par préréglage ; le tiroir filtré par projet. Une
vignette encore ouverte dont la capture change de projet désigne l'ancienne place et ne la
suit pas ; ce qu'elle fait alors de *Annoter* n'a pas été essayé.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-46 — Le zoom et le défilement de l'éditeur

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #56

La toile montrait toujours l'image entière, jamais plus grande qu'à 100 % : une grande
capture s'y voyait réduite, et un masque pouvait laisser dépasser un bord de lettre sans que
rien ne le montre. ⌘ ou Ctrl et la molette, ou le pincement, zooment autour du pointeur ;
`⌘=` et `⌘-` — `Ctrl` hors de macOS, sans Maj en AZERTY — vont de palier en palier, de 10 % à
3 200 % ; un clic sur le pourcentage de la barre d'état ouvre *Ajuster*, *100 %* et les
paliers. Zoomée, l'image défile à la molette, ou à la main, Espace tenu, sans rien tracer ni
se décoller d'un bord. Agrandie, elle se montre pixel pour pixel. egui n'agrandit plus
l'interface au clavier. La vue garde sa position exacte, l'affichage seul s'arrondit au pixel
de l'écran : les crans de molette ne dérivent pas. La grille compte chaque ligne depuis le
bord de l'image : en cumulant l'écart, elle s'écartait jusqu'à 5 points des pixels à fort
zoom. Le menu écrit `Ctrl+=` et `Ctrl+-`, là où egui écrivait `Ctrl+Equals`. **Vu
marcher** : sous Linux, les tests, dont cinq qui font passer le clavier, le pincement, la
molette et Espace par l'éditeur ; chaque garde vue rouge. Sur un écran virtuel du P720 : le
menu, `Ctrl+=`, la molette autour d'un mot, la main, la grille à 800 %.

**Jamais vu** : sur le PC — `Ctrl+=` et `Ctrl+-` sur le clavier belge, le pincement du pavé
tactile, la main ; sur le Mac, `⌘=` et `⌘-`. Le clic du menu n'a pas d'essai automatique.
**Reste** : le rendu se fait toujours sur l'image entière (A-9). Sous X11, un cran simulé
par xdotool arrive deux fois — winit lit aussi le défilement que le serveur en déduit — :
l'écran virtuel zoome de ×1,49 par cran, l'éditeur de ×1,22.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-48 — Exporter un mode opératoire

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #67, `docs/analyse/notice.md` ·
**Dépend de :** A-19

Plusieurs captures se choisissent à la fois dans la fenêtre de la bibliothèque — ⌘ ou Ctrl et
un clic, ⇧ et un clic, ⌘A ou Ctrl+A ; la barre ne copie, n'annote ni ne jette plus rien
alors. *Exporter un mode opératoire…*, dans la barre ou le menu du clic droit, ouvre un
dialogue : un titre, les étapes de la plus ancienne à la plus récente, chacune avec son
aperçu et sa légende, à monter, descendre ou retirer. Le dossier choisi reçoit un dossier
neuf, nommé d'après le titre — `README.md` et l'image aplatie de chaque étape, `01.png`,
`02.png`… —, puis s'ouvre. `ccraft mode-operatoire` fait de même pour les agents. Une
légende est du texte, échappé ; ni PDF ni DOCX
([ADR 0051](docs/adr/0051-un-mode-operatoire-s-exporte-en-un-dossier-markdown-ses-lege.md)).
**Vu marcher** : sous Linux, les tests — les légendes relues par un vrai lecteur Markdown —,
chaque garde vue rouge ; sur l'écran virtuel du P720, la sélection, le dialogue, ↑, ✕, Échap
et le clic à côté qui ne le ferment pas, Suppr dans une légende qui ne jette rien.

**Jamais vu** : l'export de bout en bout dans l'application — sur le P720, le sélecteur de
dossier passerait par le bureau d'Yves, il n'a pas été ouvert ; sur le PC, rien : Ctrl et un
clic, le dossier montré dans l'Explorateur ; sous macOS, que les tests ; le rendu de
`README.md` par GitLab. **Reste** : le sélecteur de dossier bloque, sans fenêtre parente
(A-23) ; le dialogue fermé, ses légendes ne vivent plus que dans `README.md` ; le tiroir de
l'éditeur ne choisit qu'une capture ; l'ordre se change par boutons, pas en glissant.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-47 — Chercher dans le texte des captures

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #63, spécification § 4.1

La bibliothèque ne cherchait que dans le nom, le mois et la provenance d'une capture. Le texte
de son image d'origine se lit désormais une fois, en tâche de fond. Le moteur est celui du
mode *Texte* (ADR 0039), sans les codes QR. La capture qu'on vient de prendre passe d'abord,
puis les anciennes, à mi-vitesse. Le texte se garde dans `.originaux/AAAA-MM/<nom>.txt`,
avec l'empreinte de l'image lue : un texte lu avant un assemblage ne fait plus rien trouver,
et se relit. Le format du document ne change pas (ADR 0048). La fenêtre et le tiroir y
cherchent. Une recherche vide dit combien de captures restent à lire, et ce qui empêche de
lire. La corbeille prend le texte juste après l'original. **Vu marcher** : sous Linux, les
tests avec un moteur d'essai, chacune des dix-huit gardes vue rouge.

**Jamais vu** : Vision et `Windows.Media.Ocr` sur une vraie bibliothèque, la durée de
l'arriéré, la machine pendant qu'il se lit. **Reste** : les codes QR ne se cherchent pas ; la
recherche ne montre pas l'extrait trouvé ; une version d'avant qui jette une capture laisse son
texte, que la suivante montre parmi les orphelines.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-50 — La sélection : écran entier, dernière zone, zone ajustable

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #59, spécification § 4.1

La sélection n'avait ni l'écran entier, ni la dernière zone, ni de zone contrainte. Elle a
maintenant un mode *Écran* — `F`, ou son bouton dans la barre : un clic prend l'écran sous le
pointeur, `Entrée` celui du pointeur —, et `F` ne mène plus à la fenêtre, qui se prend par
`Espace` ou `W`. `L` pose la dernière zone, sur son écran ; les flèches la déplacent d'un
pixel, de dix avec ⇧ ; `Entrée` ou un clic dedans la prend. En mode zone, ⇧ tenue fait un
carré ; le bouton des proportions fixe un rapport ou une taille tapée. La règle : ce que la
souris pose part au relâché, ce que le clavier pose attend `Entrée` (ADR 0050). **Vu
marcher** : sous Linux, les tests, chaque garde vue rouge, et l'application sur deux écrans
simulés (Xvfb), en français et en anglais.

**Jamais vu** : sur le Mac ou le PC — les lettres lues sur un clavier AZERTY belge, la
répétition des flèches tenues, une zone posée sur un écran pendant que le clavier va à
l'autre.

**Reste** : la dernière zone et la contrainte ne survivent pas à un redémarrage ; une zone
tracée ne s'ajuste pas aux flèches avant de partir, et aucune zone n'a de poignées pour
changer de taille ; un préréglage ne s'ouvre pas en mode écran — le format ne connaît que la
zone et la fenêtre. **À la sortie de la version** : le site, qui décrit la version publiée —
`site/langues/fr.json` et `en.json` disent encore que `F` prend une fenêtre (lignes 127, 144
et 315).

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-44 — La vignette : enregistrer sous, rouvrir, clic droit

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #60, spécification § 4.1

La vignette ne savait ni s'enregistrer ailleurs ni revenir une fois fermée. *Enregistrer
sous…* — ⌘S ou Ctrl+S sur la carte, ou son menu — écrit l'image aplatie, celle de la
bibliothèque, filigrane de l'enregistrement compris, sous le nom de l'image visible, dans le
dossier choisi. Un clic droit ouvre le menu du système, avec toutes les actions de la carte ;
son choix revient à la fenêtre principale par son identifiant, comme celui d'une épingle
(ADR 0038). La pile garde de quoi rouvrir ses dix dernières cartes fermées — jamais leur
image : une capture se relit de la bibliothèque —, la dernière d'abord, depuis *Rouvrir la
dernière vignette fermée* du menu de l'icône ou le bouton *Rouvrir* de l'accueil. Une carte
épinglée ne s'est pas fermée : elle ne se rouvre pas. **Vu marcher** : sous Linux, les tests,
chaque garde vue rouge.

**Jamais vu** : sur le Mac ou le PC — le menu du clic droit, le dialogue d'enregistrement,
⌘S et Ctrl+S, la liste des écrans branchés, lue sans capture par Core Graphics et par
`EnumDisplayMonitors`. **Reste** : le dialogue est celui de l'éditeur, bloquant et sans
fenêtre parente — A-23 le concerne aussi ; la liste des cartes fermées ne survit pas à un
redémarrage de l'application.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-43 — Le menu de l'icône : préréglages, quatre captures, dernières captures

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #61 · **Dépend de :** A-38

Le menu de l'icône ne capturait qu'une zone. Il capture aussi une fenêtre, l'écran entier —
celui du pointeur, sans sélection — et du texte ; il a une entrée par préréglage, son raccourci
affiché seulement s'il marche ; et *Copier une capture récente* copie l'une des cinq
dernières, comme *Copier* de la bibliothèque. Une capture lancée du menu attend qu'il se soit
effacé (ADR 0043). **Vu marcher** : sous Linux, les tests — le menu n'y existe pas.

**Jamais vu** : sur le Mac ou le PC — le menu lui-même, l'attente de 400 ms avant de figer les
écrans, le raccourci aligné à droite sous Windows, à qui revient la main après une copie sous
Windows.

**Reste** : l'écran entier d'un autre écran que celui du pointeur — sous Windows, la zone de
notification est sur l'écran principal ; une capture rangée par `ccraft` pendant que
l'application dort n'entre au menu qu'au prochain passage. **À la sortie de la version** : le
site, qui décrit la version publiée — le menu de l'icône, ses captures et ses préréglages.

**En attente d'Yves** : l'essai sur le PC et sur le Mac.

### A-39 — La notice : projecteur, loupe, bulle, fond dégradé

**Type :** Tâche · **Priorité :** Haute · **Échéance :** 2026-11-21 · **Provenance :** issue #44,
analyses de CleanShot X et de Snagit

Faire d'une capture une page de notice, de guide ou de manuel. Ajoutés à l'éditeur et à
`ccraft` :
- le projecteur, qui voile l'image hors de sa zone ;
- la loupe, qui agrandit un détail dans une lentille ;
- la bulle, un texte encadré qui pointe ;
- le style de cadre *Fond*, un dégradé sous la capture.

Le format passe en version 4 (ADR 0037). **Vu marcher** : sous Linux, les tests, le rendu de
`ccraft`, et l'éditeur sur un écran virtuel.

**Jamais vu** : sur le Mac ou le PC ; la saisie d'une bulle au clavier, sur l'écran virtuel.

**Reste** pour la notice — rognage, découpe de bande, styles enregistrés, ombre des
annotations, export d'un guide : l'[analyse](docs/analyse/notice.md), qui les range. **À la
sortie de la version** : le site, qui décrit la version publiée — le guide gagne P et G, la
bulle et le fond ; la fiche technique sort « bulle, projecteur » du prévu.

### A-42 — La mise en page : poignées, alignement, règles, phylactère, loupe reliée

**Type :** Tâche · **Priorité :** Haute · **Échéance :** 2026-11-21 · **Provenance :** issues
#45 à #49, sous #44

Poser une page de manuel au cordeau. Ajoutés à l'éditeur et à `ccraft` :
- les poignées d'étirement et de rotation (#48) ;
- la sélection multiple, aligner et répartir, la grille et l'aimant (#49) ;
- les règles et les repères (#47) ;
- le phylactère : forme, queue, bord, ombre, alignement des lignes (#46) ;
- la loupe reliée à son détail (#45).

Le format passe en version 5
([ADR 0040](docs/adr/0040-la-rotation-le-phylactere-le-lien-de-la-loupe-et-les-reperes.md)).
**Vu marcher** : sous Linux, les tests, chaque garde vue rouge, le rendu de `ccraft`, et
l'éditeur sur un écran virtuel.

**Jamais vu** : sur le Mac ou le PC ; une bulle saisie au clavier, sur l'écran virtuel.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-41 — Assembler des captures en déposant sur un bord

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #37, analyse de CleanShot X

Une image lâchée près d'un bord de la capture ouverte s'y accole ; au cœur, elle s'ouvre comme
avant. L'assemblage est une nouvelle image d'origine, le format ne change pas (ADR 0036) ;
`ccraft accoler` fait de même. winit ne dit pas où tombe un fichier : l'éditeur lit le
pointeur du système. **Vu marcher** : sous Linux, les tests — l'assemblage au pixel près, son
annulation, ce qui s'enregistre où, le choix du bord —, `ccraft accoler`, et sur un écran
virtuel X11 le survol, le dépôt, Annuler, Rétablir et l'enregistrement.

**Jamais vu** : sur le Mac ni sur le PC, où le pointeur se lit autrement.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-40 — Le texte reconnu, et les codes QR

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #35, analyse de CleanShot X

Un mode *Texte* dans la sélection (**T**) : la zone tracée devient du texte dans le
presse-papiers, avec ses sauts de ligne, ou sur une seule ligne si ⇧ est tenue en lâchant ;
sa carte montre le texte et copie l'autre façon d'un clic. Une zone qui montre un code QR
donne son contenu. Le moteur est celui du système — Vision, `Windows.Media.Ocr` —, les codes
QR et l'ordre des lignes sont au cœur
([ADR 0039](docs/adr/0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md)) ;
la langue se règle, et la configuration passe en version 6. Une langue que le système ne lit
pas se dit, rien n'est copié.

**Vu marcher** : sous Linux, les tests, le mode *Texte* et sa carte sur un écran virtuel, la
configuration écrite en version 6 ; sur le Mac, Vision par ses essais natifs — un texte
dessiné relu dans l'ordre, un écran Retina plein de texte, un texte court dans une grande
zone, une langue choisie, une langue absente qui se dit.

**Jamais vu** : l'application sur le Mac ; tout ce qui touche Windows, contrôlé en types
seulement.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-38 — Les préréglages de capture

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #34, analyse de CleanShot X

Chaque capture montrait sa vignette, et rien d'autre. Ce qui la suit se règle — vignette,
copie, éditeur —, et des préréglages font d'un raccourci « zone puis action » : un nom, un
mode, des actions qui remplacent celles de chaque capture. Le raccourci se choisit parmi ceux
qui tiennent sur AZERTY comme sur QWERTY ; un refus se dit à l'accueil et sous le préréglage.
La configuration passe en version 6 (ADR 0035). **Vu marcher** : sous Linux, les tests, et
sur un écran virtuel un raccourci pris par un autre client puis rendu par *Réessayer*,
« zone puis copier » sans vignette, « fenêtre puis éditeur », un raccourci changé dans les
réglages et réenregistré.

**Jamais vu** : sur le Mac ou le PC — l'enregistrement des raccourcis, la lecture des
raccourcis de macOS, la main rendue à l'application d'avant. **Reste** : le traitement et les
destinations de la spécification. Chaque préréglage a son entrée dans le menu de l'icône
depuis A-43.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-37 — Les styles de flèche et de texte

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #43, analyse de CleanShot X

L'éditeur n'avait qu'une flèche droite et un texte à liseré. La flèche se courbe — sa poignée
la plie, sa pointe suit la courbe — et prend une double pointe ; le texte s'écrit aussi
simple, ou encadré sur un fond. Le format passe en version 3 (ADR 0034). **Vu marcher** : sous
Linux, les tests, le rendu de `ccraft`, et l'éditeur sur un écran virtuel.

**Jamais vu** : sur le Mac ou le PC.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-36 — Les vignettes empilées

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #40, analyse de CleanShot X

Une nouvelle capture remplaçait la vignette d'avant. Les cartes s'empilent maintenant dans le
coin de leur écran, chacune dans une fenêtre à elle ; *Tout fermer* les ferme toutes, et la
plus ancienne se ferme quand la pile atteindrait le haut de l'écran (ADR 0033). En chemin,
⌘C sur la vignette, qui ne copiait pas, copie. **Vu marcher** : sous Linux, les tests de la
pile, et la pile sur un écran virtuel.

**Jamais vu** : sur le Mac ou le PC.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-35 — Un cadre sur chaque capture

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #42, analyse de CleanShot X

Le cadre ne se posait qu'à la main, dans l'éditeur. Un réglage pose l'un de ses styles sur
chaque capture, dans le document ; la configuration en garde le style et ses réglages, en
version 5 (ADR 0032). Sur une fenêtre détourée, il en prend les coins et l'ombre. **Vu
marcher** : sous Linux, les tests du rangement ; le formulaire et ses captures sur un écran
virtuel.

**Jamais vu** : sur le Mac ou le PC. **Reste** : l'aperçu des réglages ne montre pas le
cadre.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-34 — La fenêtre avec son ombre

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #41, retour d'Yves sur la
0.5.0

Une fenêtre capturée sortait en rectangle, les coins de bureau compris (ADR 0013). Elle reçoit
d'office un cadre : coins arrondis au rayon du système, fond transparent, ombre (ADR 0031).
Un réglage le retire ; la configuration passe en version 5. **Vu marcher** : sous Linux, les
tests du rangement ; le rayon de macOS, relevé par AppKit sur le Mac.

**Jamais vu** : une fenêtre détourée à l'écran, sur le Mac ou le PC.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-33 — La vignette en carte

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #39, retour d'Yves sur la
0.5.0 (« visuellement, on ne s'est pas rapproché de CleanShot X »)

La vignette était un panneau à angles droits, avec une barre d'icônes et une légende. Elle
devient l'image seule, en carte : coins et ombre du système, actions au survol, entrée
glissée (ADR 0030). **Vu marcher** : sous Linux, sur un écran virtuel, la carte, son voile et
ses boutons ; sur le Mac, l'essai AppKit de sa forme.

**Jamais vu** : la carte sur l'écran du Mac ou du PC, son ombre, son entrée.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-32 — La vignette : son côté, et sa fermeture après un glisser

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** issue #33, analyse de CleanShot X

La vignette paraissait en bas à droite et restait ouverte après un glisser-déposer. Deux
réglages, dans la version 4 de la configuration : son côté, et sa fermeture une fois la
capture déposée ailleurs — pas après un glisser abandonné. **Vu marcher** : sous Linux, sur
un écran virtuel, la vignette à gauche.

**Jamais vu** : un vrai glisser, sur le Mac comme sur le PC.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-31 — Copier pose le fichier et l'image

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #32, analyse de CleanShot X

Copier posait l'image seule ; un champ de téléversement, le Finder ou l'Explorateur veulent
un fichier. La copie pose maintenant l'image et un fichier écrit pour elle, avec les mêmes
octets, dans les caches de l'utilisateur ; sous Windows, le PNG de Capture-Craft, densité
comprise
([ADR 0029](docs/adr/0029-copier-pose-l-image-et-un-fichier-ecrit-pour-chaque-copie.md)).
**Vu marcher** : sur le Mac, un presse-papiers à part reçoit un seul élément, le PNG et
l'adresse d'un fichier aux mêmes octets.

**Jamais vus** : la copie sous Windows, seulement compilée ; une vraie application qui colle.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-30 — La densité des captures, et leur réduction à 1×

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #31, analyse de CleanShot X

Une capture d'un écran Retina gardait ses pixels sans dire sa densité : collée ailleurs, elle
paraissait au double de sa taille d'écran. Elle la dit maintenant dans son PNG, de la capture
à toutes ses sorties, et un réglage ramène l'image qui sort à 1×, l'original gardant ses
pixels ([ADR 0028](docs/adr/0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md)).
**Vu marcher** :
- sur le Mac, un PNG à 144 ppp donne une `NSImage` deux fois moins grande, par le
  presse-papiers aussi ;
- sous Linux, la densité de l'écran factice à 2× suit la zone jusqu'à la bibliothèque.

**Jamais vus** : l'image dans Mail, Pages, Word ou Teams ; la densité d'un écran Windows à
150 %.

**En attente d'Yves** : l'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).

### A-29 — Un skill pour les agents

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #29

Un agent qui a un terminal — Claude Code — se sert de Capture-Craft par le skill
`skills/capture-craft`, qui lui fait appeler `ccraft` ; pas de serveur MCP
([ADR 0027](docs/adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)).
Le skill porte la méthode : la boucle `nouveau` → `reperer` → annotations → `rendre`, la
revue des secrets avant qu'une capture sorte, la vérification de chaque masque de près, le
mode opératoire, la recherche dans la bibliothèque. `ccraft` porte ce que l'agent ne peut pas
savoir seul : le format qu'il lit (`aide document`, `aide configuration`) et où tombent les
coordonnées (`reperer`, une image quadrillée, `--zone` pour agrandir). Le skill voyage dans
chaque archive et chaque version testable ; `cli/tests/skill.rs` le tient contre `ccraft`.
**Vu marcher** : sous Linux, un agent qui n'avait que le skill a préparé la capture d'essai
pour une issue publique — trois secrets masqués en mosaïque, vérifiés de près, la ligne
d'erreur encadrée et légendée ; ses retours ont corrigé la grille d'une zone en bande et
précisé le skill. **Jamais vus** : le skill chargé de lui-même par Claude Code sur le Mac ou
le PC ; `ccraft.exe` appelé par un agent ; un mode opératoire ou une recherche dans la
bibliothèque menés par un agent. **En attente d'Yves** : l'essai sur le Mac et le PC
(`essai/A-ESSAYER.md`) — et s'il faut aussi un serveur MCP pour un client sans terminal.

### A-27 — L'interface en anglais et en français

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #26, issue #27, issue #13

Décision d'Yves du 2026-11-20 : l'anglais et le français, selon la langue du système, avant
la demande au lanceur d'ArtCraft. **Faite** le 2026-11-20 (#27) : toute l'interface passe
par deux catalogues typés, `app/src/textes/fr.rs` et `en.rs`, que le compilateur oblige à
être complets ; un test refuse toute phrase écrite ailleurs dans `app/src`. La langue se
décide au lancement — le choix des réglages, sinon la langue du système, sinon l'anglais —
et se choisit dans une section *Langue* des réglages
([ADR 0025](docs/adr/0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md)).
L'anglais suit le vocabulaire du site. **En attente d'Yves** : l'essai sur le Mac et le PC —
textes coupés, tournures, français oublié. Restent en français, voulu : `ccraft` et les
messages du cœur ; et, sous macOS, les textes d'AppKit quand la langue choisie dans nos
réglages n'est pas celle du système.


### A-25 — Proposer Capture-Craft à la suite ArtCraft

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #13 · **Dépend de :** A-26,
A-27

Numérotée A-20 jusqu'au 2026-11-20 : la publication des versions avait pris le même numéro
le même jour, et le garde.

La voie : une « community app » du lanceur d'ArtCraft, comme SolidCraft et MailCraft, que
seul un mainteneur peut accepter — voir l'[analyse](docs/analyse/artcraft.md). Décisions
d'Yves du 2026-11-20 : le nom est gardé, et chaque message signale l'homonyme ; un miroir
GitHub aux *releases* lisibles par le lanceur (A-26) ; l'anglais avant la demande au lanceur
(A-27) ; la signature macOS est déjà faite (A-7). Le premier message est parti le 2026-11-20
([plan de diffusion](docs/plan-de-diffusion.md)). La première
release GitHub est là (A-26) et l'anglais livré (A-27) : reste la demande sur le lanceur, prête dans
l'analyse, qui part du compte d'Yves.

### A-21 — Le cadre d'une capture

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #18

Six styles de cadre dans l'éditeur — sans cadre, filet, ombre, déchiré, relief,
passe-partout —, réglages des cinq éléments que le format connaît depuis sa version 2
([ADR 0018](docs/adr/0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md),
[analyse](docs/analyse/cadres.md)). Vu marcher sous Linux, sur un affichage virtuel : chaque
style, l'annulation, une flèche tracée sur une image encadrée. **En attente des essais
d'Yves** : les styles eux-mêmes — sont-ce les bons, aux bonnes tailles ? —, et ce que
deviennent les pixels transparents d'un cadre collé dans Teams, Mail et les applications de
Windows, qui peuvent les rendre noirs.

Le coût : sur une capture de 5120 × 2880, préparer un cadre complet prend 0,5 s sur le P720,
dont 0,3 s pour estomper l'ombre, et l'éditeur la garde tant que le cadre ne change pas.
Changer de réglage sur une très grande capture se sent ; estomper l'ombre sur plusieurs fils,
ou à l'échelle affichée (A-9), le réduirait.

### A-19 — Le gestionnaire de bibliothèque

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #10 · **Dépend de :** A-15

Une fenêtre pour la bibliothèque, à la place du dossier ouvert dans le Finder. Fait : les
captures par mois, relues sur le disque hors du fil de l'interface — à l'ouverture, au
retour dans la fenêtre, après une capture ou un enregistrement de l'éditeur ; aperçus
réduits par moyenne, en tâche de fond, la dernière demande d'abord ; recherche sur
l'application, la fenêtre et la date, sans accents ; copier et glisser l'image **aplatie** ;
annoter ; afficher dans le dossier ; la corbeille, les trois fichiers, l'original d'abord, et
les originaux sans image visible signalés
([ADR 0014](docs/adr/0014-supprimer-une-capture-ses-trois-fichiers-a-la-corbeille-l-or.md)).
Vu marcher sous Linux, sur un affichage virtuel, avec une bibliothèque d'essai. **En attente
des essais d'Yves** : le glisser et *Afficher dans le Finder* n'ont jamais tourné sous macOS
ni Windows, et la corbeille de macOS passe par `NSFileManager`, dont *Remettre* n'est pas
garanti.

Pas encore : la recherche sur le texte des images (le moteur de reconnaissance reste à
décider, A-3) ; renommer. Choisir plusieurs captures à la fois : fait avec l'export d'un mode
opératoire (A-48).

### A-17 — Le premier retour d'un testeur

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #9 · **Dépend de :** A-15

Quatre remarques : l'icône manque ; on ne peut pas prendre une fenêtre seule ; l'interface
sort de l'univers d'Apple ; la barre des menus paraît en double après ⇧⌘4. Fait : les
fenêtres de sélection posées au-dessus de tout, et l'échec dit ; le mode fenêtre, découpé
dans l'écran figé
([ADR 0013](docs/adr/0013-la-capture-d-une-fenetre-se-decoupe-dans-l-ecran-fige.md)), et la
barre des modes ; l'icône, dans le paquet macOS et l'exécutable Windows ; la police du
système, l'accueil et le menu de l'icône à la façon de macOS. Les tests passent sur le Mac ;
**personne n'y a encore regardé l'écran**. L'issue #9 reste ouverte jusqu'aux essais.

Reste, pour « l'univers Apple », ce qui demande de voir l'écran du Mac pour être jugé : une
vignette flottante, arrondie et ombrée comme celle de CleanShot X, plutôt qu'une fenêtre
carrée ; la barre de titre de l'éditeur fondue dans sa barre d'outils (voir `DESIGN.md`,
*Écarts connus*) ; et, si les essais le demandent, l'ombre des fenêtres capturées
(ADR 0013).

Le 2026-11-20 (issue #16), devant la 0.2.0, tout sonnait faux sur le Mac : l'imitation
d'egui est remplacée, dans l'éditeur, la bibliothèque et l'accueil, par les contrôles
d'AppKit — barre d'outils, barre des réglages, recherche, alerte
([ADR 0024](docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)).
Restent dessinés : la vignette, la fenêtre des réglages, le bandeau de la sélection, le
tiroir, et la barre des menus est à faire.

### A-15 — La chaîne : capture, bibliothèque, vignette, partage

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #8 · **Dépend de :** A-13

Décisions d'Yves du 2026-11-19 : la capture entre dans l'application
([ADR 0010](docs/adr/0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)),
la bibliothèque vit dans `Images/Capture-Craft`
([ADR 0011](docs/adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)),
le partage de cette version est copier et glisser-déposer. Fait : l'application en tâche de
fond, son icône et son menu ; le raccourci global, et ce qui le dit pris ; la sélection sur
les écrans figés ; l'autorisation vérifiée avant ; la bibliothèque, avec la provenance ; la
vignette et ses quatre actions ; l'éditeur ouvert depuis elle. Vu marcher sous Linux, de bout
en bout, avec la capture factice, sur un affichage virtuel. **En attente des essais d'Yves
sur le Mac et le PC** — le code de capture, de raccourci, d'icône et de glisser n'y a jamais
tourné. L'issue #8 reste ouverte jusqu'à ces essais.

### A-13 — Écrire l'éditeur

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #6

Devant la version testable de !9, le 2026-11-18 : « il n'y a aucun éditeur, c'est toujours
la même app jetable ». L'éditeur passe donc avant le reste du cœur, sous egui
([ADR 0008](docs/adr/0008-l-interface-s-ecrit-avec-egui.md)) : `app/`, l'exécutable
`capture-craft`. Sa première version ouvre une capture — fichier, document, image glissée
ou collée —, y pose les huit annotations du cœur à la souris, les choisit, les déplace, les
supprime, annule et rétablit, enregistre, exporte et copie. Vu marcher sous Linux, sur un
affichage virtuel ; **en attente des essais d'Yves sur le Mac et le PC**, rendus dans
l'issue #6. La capture et la vignette sont venues avec A-15, le zoom avec A-46. Pas encore :
un rendu partiel pour les grandes images (A-9).

### A-14 — Donner à l'éditeur l'allure d'un outil de la catégorie

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #7 · **Dépend de :** A-13

« Ça commence à me plaire », et : des icônes, pas les glyphes qu'on voit partout, animées au
survol. Choix d'Yves du 2026-11-19 : les icônes dessinées dans le code
([ADR 0009](docs/adr/0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md)),
une seule barre d'outils et une barre de réglages qui suit l'outil, l'allure de la
catégorie — CleanShot X —, sans maquette préalable. Fait : les deux thèmes, clair et sombre,
qui suivent le système ; les icônes et leur geste ; la toile, le bandeau des messages, la
confirmation. Vu sous Linux, sur un affichage virtuel ; **en attente des essais d'Yves sur
le Mac et le PC**. Pas encore : la barre de titre fondue dans la fenêtre sous macOS, le
mouvement réduit quand le système le demande — egui ne le lit pas.

### A-12 — Construire la version testable macOS de l'application

**Type :** Tâche · **Priorité :** Moyenne · **Provenance :** demande d'Yves du 2026-11-18

L'éditeur lie les frameworks d'Apple : zig, qui ne fournit que `libSystem`, ne le lie pas
depuis le P720, et le SDK d'Apple ne s'emploie d'après sa licence que sur un ordinateur
Apple. Pour l'instant, `scripts/construire-sur-mac.sh HOTE` le construit sur le Mac d'Yves
par SSH, à la demande, et l'y dépose dans Téléchargements : chaque demande de fusion qui
touche l'éditeur doit le lancer. Les versions **publiées**, elles, se construisent sur un
runner GitLab du Mac, aux seuls tags de version — il n'occupe pas le Mac à chaque poussée
([ADR 0015](docs/adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)).
Le runner pourrait aussi construire les versions d'essai ; ce n'est pas décidé.


## Fait

### A-26 — Publier aussi sur GitHub, au format du lanceur d'ArtCraft

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #25, issue #13

Le lanceur d'ArtCraft ne télécharge que des *releases* GitHub, et n'y lit que des noms de
la forme `<app>-<version>-<os>-<arch>[-portable].<ext>` : un DMG sous macOS, `windows-x64`
et non `windows-x86_64`, `SHA256SUMS.txt`. Il écarte tout autre fichier sans un mot : aucun
paquet de la 0.2.0 n'y serait lu ([analyse](docs/analyse/artcraft.md#ce-quil-lit-au-fichier-près)).
GitLab reste la source. `scripts/lanceur/` refait les paquets de ceux de GitLab, dont les noms ne
changent pas, et ses essais les lisent comme lui
([ADR 0081](docs/adr/0081-le-lanceur-d-artcraft-recoit-ses-paquets-refaits-de-gitlab.md)). `main` et
les étiquettes publiées partent vers le [miroir](https://github.com/Yves848/capture-craft), où chaque
version a sa release
([publier une version](docs/publier-une-version.md#le-miroir-github-et-le-lanceur-dartcraft)).

**Vu marcher** le 2026-12-25 : la 1.1.0 y est, téléchargée sans compte. Ses empreintes concordent, les
exécutables Linux et Windows sont ceux de GitLab, et les règles du lanceur trouvent un paquet pour
chaque système. Sur le Mac, le DMG et l'application sont acceptés comme notarisés. **Jamais vu** : le
lanceur lui-même, qui n'a pas encore Capture-Craft à son catalogue (A-25).

### A-11 — Finir les annotations du cœur

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #5

Six annotations manquaient au cœur : texte, bulle, étape numérotée, projecteur, rognage,
découpe de bande. Aucune n'attend l'ADR 0002. **Le texte est fait** : une police embarquée,
Inter, façonnée par `harfrust` — [ADR 0006](docs/adr/0006-le-texte-des-annotations.md).
**L'étape numérotée aussi** (issue #17) : elle a ouvert la version 2 du format, la 0.1.0
ayant figé la version 1 ; un nouveau type y entre jusqu'à la prochaine version publiée, et
déclare sa version dans `Annotation::version_requise` —
[ADR 0017](docs/adr/0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md).
**La bulle et le projecteur aussi** (issue #44, A-39) : la version 4 du format —
[ADR 0037](docs/adr/0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md).
**Le rognage aussi** (issue #83, A-57) : la version 10 du format, une zone gardée posée après
les masques — [ADR 0059](docs/adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md).
La découpe de bande, qui retire le milieu de l'image, n'est pas devenue une annotation :
l'atelier [Raccourcir](docs/raccourcir.md) (issues #192 à #203) la remplace, sur l'image déjà
annotée et masquée, et laisse la capture entière.

### A-64 — Sous Linux, l'icône attend la barre du bureau

**Type :** Correctif · **Priorité :** Haute · **Provenance :** issue #240

Lancée avant la barre, à l'ouverture de session, l'application restait sans icône jusqu'à son
relancement, et fermer l'accueil la quittait. L'icône attend maintenant la barre, s'y inscrit quand
elle arrive, et l'accueil le dit aussitôt. Sans barre du tout, rien ne change : fermer l'accueil
quitte.
**Reste** : une barre qui arriverait dans l'instant où l'inscription vient d'être refusée serait
manquée — jamais vu sur 60 départs croisés —, et l'accueil le dirait.

**Vu marcher** : `scripts/banc-linux/icone.py`, sur un vrai bus D-Bus et une barre factice — barre
déjà là, en retard, relancée, absente ; le retard vu rouge avant le correctif. **Jamais vu** : la
vraie barre d'Omarchy.

### A-63 — Le site montre l'application telle qu'elle est

**Type :** Correctif · **Priorité :** Haute · **Provenance :** issue #88

Le site dessinait encore les boutons d'avant A-58. L'éditeur, l'écran figé, la bibliothèque et l'essai
sont redessinés aux mesures et aux couleurs de l'application, dans les deux modes de la page. Les
icônes du site sortent du script qui fait celles de l'application. Le guide suit : la recherche lit
aussi le texte des images, les réglages d'un outil se prennent d'un clic, `Espace` déplace la zone.
**Non retenu** : les objets en volume ; le site montre l'application, qui ne les a plus.

**Vu marcher** : trois gardes, vues rouges sur l'ancien site — mêmes icônes, mêmes outils dans le
même ordre, mêmes couleurs ; les pages en français et en anglais, claires et sombres, à 1440, 1024
et 390 pixels de large.

### A-62 — L'allure de RelyoHub à la lettre, jugée à un pixel par point

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #89

À l'essai de A-61, Yves gardait « l'impression d'un visuel `bon marché` ». Ses écrans ont un pixel par
point, et les rendus avaient été jugés à deux. Sur trois maquettes à la bonne densité, il a choisi des
icônes au trait d'un seul gris, la couleur pour ce qui est choisi
([ADR 0067](docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md)). Les réglages
de l'outil se prennent d'un clic, et l'accueil montre les dernières captures.
**Non retenu** : une icône par couleur de famille ; les objets en volume, gardés pour le site (#88).

**Vu marcher** : les essais ; sur l'écran virtuel du P720, à un pixel par point, les quatre fenêtres,
la sélection, l'annotation, la vignette et les menus, dans les trois allures ; l'exécutable Windows
sous Wine. Confirmé par Yves sur le Mac le 2026-12-20 : « cette allure me convient ». **Jamais vus** :
un vrai écran Windows, un vrai Hyprland.

### A-61 — Toute l'application de nuit

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #89

Le panneau de A-60 laissait le reste à l'ancienne allure : la bibliothèque et l'accueil en contrôles
de macOS, les réglages en une longue page, l'éditeur à deux teintes. Yves a choisi, sur trois
maquettes : « tout de nuit, et le fond et le tiroir de l'éditeur suivent »
([ADR 0066](docs/adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md)). Les
réglages ont dix rubriques, l'accueil trois actions en lignes.
**Reste** : les icônes « Réglages » et « Glisser » sont au trait, faute d'image en volume ; les
images du site montrent l'ancienne allure jusqu'à la prochaine version publiée.

**Vu marcher** : les gardes, chacune vue rouge ; les tests sur le Mac ; sur l'écran virtuel du P720,
les fenêtres dans les trois allures, et la version Windows sous Wine. Pas vu : l'écran d'un Mac ni
d'un vrai PC.

### A-60 — Des boutons sur un panneau de nuit, à la manière de RelyoHub

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #87

Le bouton, resté un carré cerné d'un filet, « fait vraiment application bon marché ». Yves a choisi,
sur trois maquettes, un panneau bleu nuit à tuiles teintées, avec les icônes de A-58. Il a deux
rangées, et il est le même dans les deux thèmes, pour la sélection, l'annotation et l'éditeur
([ADR 0065](docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md)).
**Non retenu** : un panneau clair sous un thème clair. La bibliothèque, les réglages et l'accueil
sont dans l'issue #89.

**Vu marcher** : les gardes, chacune vue rouge ; sur l'écran virtuel du P720, la sélection,
l'annotation, leurs menus et l'éditeur, dans les deux thèmes.

### A-59 — La barre contre la zone, et Espace pour la déplacer

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #87

Yves a complété l'issue le 2026-12-20 : sur un grand écran, les boutons sont trop loin de la zone, et
la zone doit se déplacer. La barre se tient contre elle et la suit ; Espace tenu la déplace, pendant
le tracé, sur une zone posée et pendant l'annotation
([ADR 0064](docs/adr/0064-la-barre-se-tient-contre-la-zone-et-espace-tenu-la-deplace.md)).
Confirmé par Yves sur le Mac le même jour.

### A-58 — Des boutons en couleurs, avec de vraies icônes

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #87

Un premier jeu, dessiné dans le code sur des boutons teintés, a été refusé à l'essai : « cheap ».
Yves a choisi, sur trois maquettes, des objets en volume. Les 32 icônes sont des images générées,
claires et sombres, dans `app/icones/` ; les boutons, opaques, sont neutres, et l'outil en main est
cerné de l'accent
([ADR 0063](docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md)).
**Non retenu** : des boutons teintés, qui font une guirlande ; la bibliothèque, les réglages,
l'accueil et la vignette, dont l'issue ne parle pas.

**Vu marcher** : les gardes, rouges puis vertes ; sur l'écran virtuel du P720, l'éditeur, la
sélection et l'annotation, dans les deux thèmes. Remplacé par A-62, qu'Yves a retenu.

### A-57 — L'éditeur et la sélection à la manière de l'outil d'Omarchy

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #83

Des contrôles flottants, les mêmes sous les trois systèmes, aux teintes et à l'accent du
système : boutons séparés sans bande, « Copier » seul plein de l'accent, pointillé autour de
l'image, état et messages en pastilles ; dans la sélection, les modes en haut, la consigne en
bas, huit poignées sur la zone posée
([ADR 0058](docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)).
**Non retenu** : l'orange de l'image de référence, qui est l'accent du thème d'Omarchy ; la
bibliothèque, les réglages et l'accueil.

**L'annotation sur l'écran figé** : la zone tracée reste à sa place, à sa taille, et s'annote
là ; le reste de l'écran se voile, les outils flottent, translucides. Ce qu'on garde est la
zone, jamais l'écran. C'est le défaut ; la vignette d'abord reste un réglage — version 11 de la
configuration
([ADR 0060](docs/adr/0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md)). Un
réglage « vignette, copier » d'avant ne la refuse pas (#86,
[ADR 0061](docs/adr/0061-un-reglage-ecrit-avant-l-annotation-sur-l-ecran-ne-la-refuse.md)).

**Le recadrage** : l'outil « Recadrer » (`X`) montre l'image entière, la part ôtée sous un
voile, et huit poignées. Le document garde l'original et dit la zone qu'on en montre, posée
après les masques : version 10 du format
([ADR 0059](docs/adr/0059-le-rognage-est-une-zone-gardee-du-document-posee-apres-les-m.md)).

Publiés le 2026-12-19 : les contrôles flottants et le recadrage dans la 0.16.0, l'annotation sur
l'écran dans la 0.17.0, les réglages d'avant dans la 0.17.1.

**Vu marcher** : les gardes, rouges puis vertes ; sur l'écran virtuel du P720, l'éditeur, la
sélection et l'annotation dans les trois allures ; depuis les paquets publiés de la 0.17.1, une
zone tracée, annotée et gardée, sous Linux sur écran virtuel et sous Windows par Wine. Sur le Mac,
Yves a validé l'allure, puis l'annotation sur l'écran avec la version d'essai `4bc47c4`, au code
de la 0.17.1 : « c'est ce que je voulais ».

Issue fermée par Yves le 2026-12-19, sur son essai du Mac. **Jamais vus** : un vrai Hyprland, où
l'écran annoté garde seul son espace — cinq vérifications l'attendent dans
`scripts/banc-linux/verifier.py` ; un vrai Windows ; une capture depuis le paquet macOS publié.
Restent ouvertes, plus anciennes : sous Windows, l'écran figé descend d'un pixel (#84) ; un arrêt
à l'ouverture de la sélection (#85).

### A-23 — Les dialogues de fichiers ne bloquent plus la boucle d'événements

**Type :** Correctif · **Priorité :** Moyenne · **Provenance :** issue #24

Les huit dialogues de fichiers s'ouvrent attachés à leur fenêtre, ou seuls pour le menu de
l'icône et les cartes, sans figer l'application ; leur réponse se lit à une passe suivante
(`app/src/dialogues.rs`). Elle vaut pour la capture qui l'a demandée : une autre capture, une
fermeture ou *Quitter* demandés entre-temps attendent qu'on ait répondu.

**La panne qu'ArtCraft décrit ne se produit pas ici** : sur le Mac, avec le winit de
l'application, le survol d'un fichier pendant un dialogue bloquant attend la fermeture, sans
panique ([analyse](docs/analyse/artcraft-librairies.md#les-dialogues-de-fichiers-a-23)).

**Vu marcher** : les gardes, rouges puis vertes ; sur le Mac, les panneaux réels, en feuille et
seuls, l'application continuant de tourner ; sous Wine, le dialogue de Windows, validé et annulé ;
sous Linux, l'éditeur qui ouvre le fichier choisi sans autre geste. Essayé par Yves sur le Mac le
2026-12-18 : « tout va bien ». **Jamais vu** : un vrai Windows.

### A-28 — Les mises à jour de l'application

**Type :** Tâche · **Priorité :** Critique · **Échéance :** 2026-11-20 · **Provenance :** issue #28

Une version publiée cherche la suivante dans les releases du projet, au lancement puis chaque
jour, la télécharge par le `curl` du système, la vérifie — l'empreinte de `SHA256SUMS`, et
sous macOS la signature de l'équipe Developer ID et Gatekeeper —, et remplace l'application,
et `ccraft` posé à côté d'elle, par renommage ; elle prend au relancement, que l'utilisateur
déclenche. Trois modes dans les réglages : *automatiques*, par défaut, *proposées*, *à la
demande*
([ADR 0026](docs/adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)).
Seule une version construite pour un tag porte la marque de publication qui la fait se
mettre à jour ; les scripts de publication la vérifient. **Vu marcher** : sous Linux, le
parcours entier contre un serveur d'essai, avec le refus d'une archive substituée ; sous
Xvfb, l'application elle-même — la version trouvée et installée, l'accueil et les réglages
qui le disent, *Relancer* qui ferme l'ancienne et ouvre la nouvelle, l'échec d'un dossier
fermé en écriture ; sur le Mac, l'installation de la vraie 0.3.0 téléchargée, sa signature
vérifiée, et le refus d'un paquet retouché, d'une autre version que l'annoncée, d'une autre
équipe. Publiée dans la 0.4.0 ; sous Linux, la 0.4.0 publiée, se faisant passer pour une
0.3.0, s'est remplacée par la release réelle.

**Vu marcher, le 2026-12-18, de la 0.14.0 publiée à la 0.15.0 publiée** : sur le Mac d'Yves,
l'application installée s'est remplacée et relancée, relevé dans le journal du système et dans
l'environnement du processus ; sous Wine, l'exécutable Windows s'est remplacé pendant qu'il
tournait, `ccraft.exe` avec lui, dans un dossier à espace et accent, puis *Relancer* a ouvert
la nouvelle version et effacé le chantier. Wine y emploie un `curl` sous Schannel et un
`bsdtar` de MSYS2, pas ceux de Microsoft.

**Corrigé ensuite** : une installation automatique qui échoue se retente au bout d'une heure, et
non le lendemain, garde vue rouge ; la version simulée ne se dit plus « d'essai ». Issue fermée
par Yves le 2026-12-18, sans essai sur un PC. **Jamais vus** : un vrai Windows, dont le réseau
d'entreprise de l'issue #51, restée ouverte ; le menu de l'icône ; renoncer à la relance à
l'alerte d'enregistrement.

### A-24 — Écrire jusqu'au disque

**Type :** Correctif · **Priorité :** Moyenne · **Provenance :** issue #24

Captures, documents, réglages, tampons, exports et modes opératoires sont forcés jusqu'au
disque avant de prendre leur nom (`commun/disque.rs`) : une coupure de courant ne laisse plus
un fichier vide sous le bon nom. Un volume qui ne sait pas le faire, réseau le plus souvent,
n'empêche pas d'enregistrer. Sous Windows, un renommage refusé parce qu'un antivirus,
l'indexeur ou OneDrive tient le fichier se retente pendant moins d'une seconde ; la mise à
jour, le rangement d'une capture dans un projet et l'export en profitent aussi
([analyse](docs/analyse/artcraft-librairies.md#lécriture-sur-le-disque-a-24)).

**Vu marcher** : les gardes, rouges puis vertes, sous Linux et sous Wine, dont un vrai fichier
tenu puis lâché ; sous Linux, les appels système d'un enregistrement. Sur le Mac d'Yves, forcer
une image de 6 Mo prend 7 ms. **Jamais vus** : un vrai antivirus ; un volume réseau sous macOS,
dont le refus n'est que simulé.

### A-56 — Capturer Capture-Craft avec Capture-Craft

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #78

L'éditeur, la bibliothèque et les réglages se capturent comme toute fenêtre, dans tous les
modes, et font la provenance. L'accueil, les vignettes et les épingles restent hors de l'image
([ADR 0056](docs/adr/0056-l-editeur-la-bibliotheque-et-les-reglages-se-capturent-comme.md)).
Avant, macOS les effaçait de la capture, et Windows ne laissait pas les choisir. A-55, un
script pour les images du dépôt, n'était pas la fonction demandée. Publiée dans la 0.15.0.

**Vu marcher** : sur le Mac, par Yves, le 2026-12-18, avec la 0.15.0 : l'éditeur, la
bibliothèque et les réglages. La règle des titres, vue rouge puis verte ; sous Wine,
l'énumération de vraies fenêtres, rouge puis verte. **Jamais vu** : la capture sur un vrai PC ;
Yves ne peut pas l'essayer, et a demandé de fermer l'issue sur l'essai du Mac. Aucun test ne
lance le filtre de ScreenCaptureKit : y toucher demande un nouvel essai sur le Mac.

### A-55 — Les captures d'écran de Capture-Craft lui-même

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #78

La capture est factice sous Linux, où tourne le dépôt. `node scripts/captures/capturer.mjs`
lance donc l'application sur un écran virtuel et capture l'éditeur, la bibliothèque et les réglages, en français et en
anglais, dans `site/actifs/images/captures/`. Ce qu'on y voit est inventé, et l'application
tourne dans un bac à sable, sans quoi elle afficherait le chemin de la machine
([mode d'emploi](scripts/captures/README.md)).

**Vu marcher** : les six images, regardées une à une ; deux passes de suite, identiques à
l'octet. Gardes vues rouges dans des copies jetables : une fenêtre jamais dessinée, un clic à
côté, une taille inattendue. **Reste** : aucune page du site n'emploie ces images, et elles
montrent l'allure de Linux, pas celle de macOS ou de Windows.

### A-54 — Les styles de flèche de CleanShot

**Type :** Amélioration · **Priorité :** Haute · **Provenance :** issue #75

Le menu de style de la flèche propose Classique, puis les quatre styles de CleanShot :
Standard, Élégante (Fancy), Courbe (Curved) et Double. Chacun pose d'un clic un profil, une
courbure et une double pointe, et une seule annulation le défait. Les bascules *Flèche courbe*
et *Double pointe* restent dessous. Deux profils nouveaux, `elegant` et `chevron`, ouvrent la
version 9 du document et la version 10 de la configuration, figées par la 0.14.0. Le dessin
des profils de la version 8 reste le même, à l'octet. La *Pointe ouverte* se lit toujours,
mais n'est plus proposée
([ADR 0055](docs/adr/0055-les-styles-de-fleche-de-cleanshot-sont-des-reglages-de-l-edi.md)).

**Vu marcher** : sous Linux, les tests, et onze gardes vues rouges dans une copie jetable :
le dessin figé des profils de la version 8 (pointe ouverte, fût effilé), la boîte du chevron
droit, l'encoche de l'élégante, le chevron ouvert, le fût de l'élégante, les retraits sur une
courbe, l'épaisseur des branches, les versions 9 et 10. `ccraft rendre` dessine les quatre
styles à côté de ceux de CleanShot. Sur l'écran virtuel du P720 : le menu, ses cinq icônes,
l'info-bulle, une flèche Double tracée. Sur le Mac : les tests de l'application, et l'essai
rendu à l'octet près comme sous Linux.

**Publiée sans essai** : le 2026-12-13, Yves a demandé de publier la 0.14.0 sans l'essayer
(« pas besoin de test »). **Jamais vu** : le menu natif de macOS et ses icônes, et la
comparaison avec CleanShot à l'œil d'Yves. **Reste** : aucune garde ne voit la marge de la
boîte d'une élégante courbe. Elle reprend celle du fût effilé, une épaisseur, plus large que
ce que demande le fût élégant.

### A-7 — Décider la signature des exécutables

**Type :** Décision · **Priorité :** Haute · **Provenance :** A-6, issue #58 · **Dépend de :** A-3

**Tranchée pour macOS** le 2026-11-19 : la version publiée est signée de l'identité Developer
ID d'Yves et notarisée
([ADR 0015](docs/adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)) ;
les versions d'essai gardent leur identité stable
([ADR 0012](docs/adr/0012-les-versions-de-developpement-pour-macos-se-signent-d-une-id.md)).
**Tranchée pour Windows** le 2026-12-01
([ADR 0047](docs/adr/0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md)) :
le pipeline d'un tag signe `capture-craft.exe` et `ccraft.exe` au nom d'Yves Godart, par
jsign, avant le zip et donc avant `SHA256SUMS` ; le certificat est un certificat IV chez
SSL.com, la clé dans eSigner — Artifact Signing est fermé aux particuliers hors des
États-Unis et du Canada. Une version publiée ne part plus sans signature. **Vu marcher**,
sous Debian 13 comme le runner : la signature d'essai et sa vérification sur les vrais
exécutables, l'archive et `SHA256SUMS` qui les portent, `ccraft.exe` signé qui se lance sous
Wine ; chaque refus du script vu rouge — sans horodatage, autre éditeur, autre racine, deux
signatures, variables absentes.

**Jamais vu** : une signature par eSigner, et un exécutable signé sous Windows. **Reste** :
signer n'apporte pas la réputation SmartScreen d'office, et un poste géré peut encore
refuser un éditeur nouveau.

**Pas de certificat** : le 2026-12-08, Yves refuse d'en payer un
([ADR 0054](docs/adr/0054-sans-certificat-payant-chaque-version-declare-ses-executable.md)).
Chaque version part avec des exécutables Windows non signés, et la demande de fusion qui la
prépare renouvelle `distribution/windows-sans-signature` pour elle
([ADR 0052](docs/adr/0052-une-version-peut-partir-sans-signature-windows-si-elle-le-de.md)) :
la 0.11.0, puis la 0.12.0. Les étapes de [Signer sous Windows](docs/publier-une-version.md#signer-sous-windows)
ne servent que si cette décision tombe ; SignPath Foundation, gratuite pour les projets
libres, n'a pas été examinée plus loin.

### A-45 — La version d'essai macOS a son propre identifiant

**Type :** Correctif · **Priorité :** Moyenne · **Provenance :** issue #69, essai de #60 sur le Mac

L'essai et la version publiée portaient le même identifiant sous deux signatures : macOS ne
garde qu'une autorisation d'enregistrer l'écran pour les deux, et l'accorder à l'une la
retirait à l'autre. L'essai s'appelle désormais `com.yg-devworks.capture-craft.essai`,
« Capture-Craft essai » ; la publication garde l'identifiant que vérifie la mise à jour
(ADR 0044). **Vu marcher** : le test des deux identifiants, vu rouge trois fois ; le signataire
qui refuse l'identifiant publié, sur le Mac ; l'essai déposé par `construire-sur-mac.sh`, signé
sous `com.yg-devworks.capture-craft.essai`, sans toucher l'autorisation de la version installée.

**Fermé sans l'essai des Réglages**, décidé par Yves le 2026-12-01 : le MacBook Pro n'est plus
un poste de travail depuis le 2026-11-27, et personne n'est devant son écran pour accorder
l'autorisation que macOS demande. Les deux autorisations côte à côte dans les Réglages n'ont
donc **jamais été vues**. Le risque restant est faible : macOS range ces autorisations par
identifiant, et les deux versions n'en partagent plus. **Reste** : les essais déjà déposés dans
`~/Downloads` gardent l'ancien identifiant.

### A-3 — Décider l'architecture

**Type :** Décision · **Priorité :** Haute · **Provenance :** issue #1

Écrire la décision de l'[ADR 0002](docs/adr/0002-architecture.md), et un ADR par choix
réellement disputable. Sont tranchés : la licence (ADR 0003), le découpage et le rendu
(ADR 0004), le format du document (ADR 0005), la boîte à outils graphique — egui, sans
attendre les essais (ADR 0008) —, la capture dans l'application (ADR 0010), la bibliothèque
sur disque (ADR 0011). Fait le 2026-11-21 avec le dernier point, le moteur de reconnaissance
de texte : celui du système, les codes QR et l'ordre des lignes dans le cœur
([ADR 0039](docs/adr/0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md),
A-40).

### A-20 — Publier les versions par un tag

**Type :** Tâche · **Priorité :** Critique · **Échéance :** 2026-11-19 · **Provenance :** issue #11

Un tag `vX.Y.Z` sur `main` publie la version : Windows et Linux construits sur le runner du
P720, macOS sur un runner du Mac, signé Developer ID et notarisé, trois archives publiques
dans le registre de paquets, et la release, que crée le pipeline
([ADR 0015](docs/adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md),
[Publier une version](docs/publier-une-version.md)). Fait : le pipeline et ses scripts, les
licences tierces jointes à chaque archive, les tags `v*` protégés, `gitlab-runner` installé
sur le Mac. Vu marcher : le pipeline d'un tag dans un projet d'essai privé, supprimé depuis —
préparation, Windows et Linux, dépôt des archives et release —, avec une archive macOS
factice ; sur le Mac, depuis la session comme le runner : tests, signature Developer ID en
runtime renforcé, `ccraft` qui rend l'essai à l'empreinte du P720, l'application qui démarre.
Fait le 2026-11-19 : le runner du Mac enregistré et le profil de notarisation créé par Yves,
le tag `v0.1.0` a été le premier essai des deux — pipeline 1069 vert, macOS notarisé, trois
archives téléchargées sans compte et conformes à `SHA256SUMS`, l'archive macOS mise en
quarantaine acceptée par Gatekeeper. La 0.2.0 et la 0.3.0 ont suivi le 2026-11-20 par le même
chemin ; la 0.2.0 a attendu que la session du Mac soit déverrouillée pour la notarisation.

### A-18 — Un test de la ligne de commande échoue sur un Mac

**Type :** Correctif · **Priorité :** Basse · **Provenance :** issue #9

`rendre_reconnait_l_image_d_origine_sous_un_autre_nom` (`cli/tests/commande.rs`) liait
`capture.png` sous le nom `Capture.PNG` : sur APFS, insensible à la casse, c'est le même nom,
et le lien échouait (« File exists »). Le code de `ccraft` n'était pas en cause. Le test ne
lie plus que si l'autre nom n'existe pas, et vérifie dans tous les cas qu'il désigne le même
fichier : sur un Mac, il éprouve ainsi le cas réel — `Capture.PNG` pour `capture.png` —, et
sous Linux, un lien physique. Toute la suite passe sur le Mac ; le test rougit sur les deux
systèmes quand la garde de `ccraft` ne compare plus que les chemins.

### A-2 — Prototype jetable sur les deux machines

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1, issue #2

**Clos sans avoir été essayé**, le 2026-11-19. Écrit et contrôlé sous Linux, il attendait
les essais du Mac et du PC, qui n'ont pas eu lieu. Yves a décidé, dans l'issue #8, que la
capture entre dans l'application et que le prototype soit retiré
([ADR 0010](docs/adr/0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)) :
ses questions — densités mêlées, capture du système, glisser-déposer — se jugent désormais
par les essais de l'application (A-15), et la quatrième, les accents, par A-16. Son code reste
dans l'historique, au [dernier commit qui le porte](https://gitlab.yg-devworks.com/yves/capture-craft/-/tree/16c26358178d30718bd11dec366801951f4ae2e3/prototype).

### A-8 — Écrire le cœur de l'outil

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #4

Fait le 2026-11-18. Espace de travail Cargo à la racine : `coeur/` (`ccraft-coeur`) et
`cli/` (`ccraft`). Le cœur lit et écrit le document de l'ADR 0005, dessine les sept
annotations qui ne demandent ni police ni reconnaissance de texte — ligne, flèche,
rectangle, ellipse, crayon, surligneur, masque — et aplatit le tout. Les masques ne lisent
pas l'image qu'ils couvrent. `ccraft nouveau` et `ccraft rendre`. Les contrôles d'A-5 sont
reportés sur ce code, et `scripts/verifier.sh` refuse toute dépendance système dans le cœur.
Chaque garde a été vue échouer. Ne sont pas faits : texte, bulle, étape numérotée,
projecteur, rognage, découpe de bande — le texte attend une police embarquée.

### A-1 — Brainstorming de cadrage

**Type :** Décision · **Priorité :** Critique · **Provenance :** issue #1

Fait le 2026-11-18. Réponses dans la [synthèse](docs/analyse/synthese.md#réponses-du-brainstorming),
conséquences dans la [spécification](docs/specification.md) et l'[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).

### A-4 — Écrire la spécification

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1 · **Dépend de :** A-1

Fait le 2026-11-18 pour le produit. Son § 7 liste ce qui reste ouvert ; l'architecture y
entrera avec A-3.

### A-5 — Faire juger le code par `scripts/verifier.sh`

**Type :** Tâche · **Priorité :** Haute · **Provenance :** issue #1

Fait le 2026-11-18, avec le premier code — celui du prototype : tests, contrôle de types pour
Windows et macOS, licences de l'arbre de dépendances. Chaque garde a été vue échouer. Ils
portent sur le code de l'outil depuis qu'il existe, et sur lui seul depuis le retrait du
prototype (issue #8).

### A-6 — Préparer la publication du dépôt

**Type :** Tâche · **Priorité :** Basse · **Provenance :** brainstorming du 2026-11-18, issue #3

Fait le 2026-11-18 : le dépôt est public, sous le nom `yves/capture-craft`. Relus avant la
bascule : les diffs de tout l'historique, les issues, les demandes de fusion et leurs
commentaires — aucun secret ; le projet n'avait ni variable d'intégration continue, ni clé de
déploiement, ni crochet. `.claude/forge.md` nomme la forge, qui est désormais l'adresse
publique du dépôt. `docs/historique/` — le journal brut des demandes — n'a jamais été suivi,
mais il existe sur la machine : `.gitignore` l'écarte désormais, pour qu'un `git add -A` ne
le publie pas. Le README dit sous quelle licence une contribution est reçue. Cette relecture a été faite par motifs et à l'œil, sans outil
spécialisé : aucun n'est installé sur la machine. La signature des exécutables devient A-7.
