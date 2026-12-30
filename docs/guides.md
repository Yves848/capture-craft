# Conserver et réviser un guide

Dans la bibliothèque, choisis les captures puis **Exporter un mode opératoire**.
Pour un export ponctuel, donne un titre, écris les légendes puis exporte. Pour y
revenir, clique sur **Garder un brouillon**. Le bouton dossier **Guides et versions**
ouvre aussi l’historique quand aucune capture n’est sélectionnée.

Duplique une étape pour réutiliser son image avec une autre légende. Les flèches
déplacent l’étape entière. Une source déplacée dans un autre projet est retrouvée
quand une seule capture possède le même original et les mêmes annotations. Si
l’association est incertaine, utilise **Rattacher** et garde un nouveau brouillon.
Un PNG autonome ne contient aucune annotation modifiable.

Le nom « Étape 2 » et le numéro posés par l’enregistreur suivent l’ordre du guide.
Après un déplacement, l’étape concernée le signale. Garde un brouillon pour redessiner
le numéro puis relis l’image. Un nom ou un numéro que tu as réécrit reste le tien.

**À traiter seulement** et F6 facilitent la relecture. **Inchangée** désigne une étape
reprise telle quelle d’une version validée. Examine les rendus et confirme
les masques de chaque capture concernée avant de la valider. Vérifie le titre,
l’ordre et les légendes dans **Aperçu du guide**. **Créer la version validée**
conserve une nouvelle révision. Ouvrir une révision antérieure puis enregistrer crée
une autre branche de l’historique. Le profil Confidentiel empêche l’écriture du guide.

## Ligne de commande

Dans le dossier d’une révision, commence par lire ses identifiants. Le second exemple
associe une nouvelle image à l’étape nommée `e1`. Remplace ce nom par l’identifiant
affiché dans ton premier résultat. Répète `--etape` pour associer d’autres candidats.

```sh
ccraft guide analyser guide.json
ccraft guide analyser guide.json --etape e1 candidat.png
ccraft guide regenerer guide.json --sortie lecture
```

L’analyse compare chaque candidat au rendu conservé, au pixel près. Elle ne modifie
aucune décision. Les résultats JSON indiquent `guide`, `revision`, `verdict`, `ecrit`
et `etapes`. Une étape porte un `id`, un `etat`, un `motif` éventuel et, quand une
comparaison réussit, le verdict et les nombres de pixels et régions concernés.
Un contrôle impossible demande une intervention. Le rapport ne reproduit ni texte
reconnu, ni légende, ni image.

| Code | Signification |
| --- | --- |
| 0 | Version validée. Pour une régénération, le dossier a été écrit. |
| 1 | Guide illisible ou destination indisponible, dont un nom déjà pris. |
| 2 | Appel incorrect, étape inconnue ou dupliquée. |
| 3 | Révision humaine nécessaire. Aucun dossier produit. |

## Format de travail privé

Le dossier `guides` est à côté du fichier de configuration. Chaque sous-dossier
`revision-…` contient son propre `guide.json` au format `capture-craft/guide`,
version 2. Il passe en version 3 dès qu’une langue montre sa propre capture, et en version 4
dès que son titre est traduit. Les guides
linéaires de version 1 restent lisibles. Le bloc facultatif
`parcours` porte les résultats, les zones et les choix. Une illustration de
résultat est liée à l’identifiant de son étape et à l’empreinte de son rendu.
Le manifeste conserve les identifiants du guide, de la révision et du
parent éventuel, la date, le titre, le terme utilisé pour numéroter les étapes,
les étapes dans l’ordre et l’empreinte d’approbation éventuelle.

Chaque entrée associe l’identifiant de l’étape à sa source, son nom, sa légende, son
état, ses contrôles et les empreintes des fichiers. Le sous-dossier de même identifiant
contient le rendu `rendu.png`, l’original `.originaux/capture.png` et, pour une
capture modifiable, `capture.json`. Le SHA-256 du document est calculé avec un chemin
d’origine normalisé pour suivre les déplacements. Les empreintes détectent les
modifications accidentelles. Elles ne prouvent pas l’identité de l’auteur.

**Garde ce dossier privé.** Il contient les pixels d’origine sous les masques et les
informations de provenance. Le dossier de lecture, créé à part, contient uniquement
`README.md` et les PNG aplatis numérotés.

## Actualiser une capture

Dans l’éditeur, le menu de **Copier** propose **Actualiser la capture**. Dans un
brouillon, **Actualiser la capture** concerne une étape. **Actualiser la série**
prépare une file d’identifiants. Suspendre permet de reprendre la série dans le
dialogue. Sauter laisse l’étape non vérifiée. Après chaque prise acceptée, un
nouveau brouillon garde le résultat. Les étapes sautées s’écrivent ensemble, dans un seul
brouillon, quand la série s’arrête ou se suspend. Les révisions déjà écrites restent
disponibles.

Choisis une image, colle-la ou reprends la zone de cette étape. En cas de doute
sur l’écran, refais la sélection ou annule. Les objets viennent du document en
cours. Si la source était aplatie, on ne peut pas retrouver les objets qu’elle
contenait. Un cadrage que le document ne permet pas de reprendre doit être corrigé avant
la nouvelle prise.

D’un écran à 1× à un écran à 2×, les annotations doublent avec l’image, dans un sens comme
dans l’autre, même si la zone retracée a quelques pixels de plus ou de moins. L’échelle vient
des densités des deux captures. À défaut, elle se déduit des dimensions, et l’application
demande de la vérifier. **Échelle des annotations** la corrige. Les objets déjà replacés à la
main restent alors en place.

À côté de **Créer la révision**, une ligne dit ce qui manque encore, par exemple le
nombre d’objets à vérifier.

Examine **Avant** et **Après**. Vérifie les masques avant de chercher les autres
cibles. Même un masque pixelisé est rendu opaque pour cette recherche. La lecture
de texte et la recherche d’un motif sur tout l’écran s’effectuent en mémoire.
Les boutons de même nom sont proposés séparément, et une coche marque la position
prise. Clique dans **Après** pour désigner une cible à la main. Le centre de la lentille
se règle indépendamment du détail agrandi.

Quand un bouton que l’étape désigne ou cite a changé de nom, l’ancien et le nouveau
libellé s’affichent. Si la consigne ou un texte posé sur l’image dit encore l’ancien,
décide de chaque citation : **Écrire** le nouveau ou **Garder** l’ancien. **Créer la
révision** attend ta réponse. Ce contrôle demande la lecture de texte. Un libellé mal lu
peut échapper à la recherche : relis la consigne.

Quand la capture porte une illustration, un bilan dit ce que chaque forme est devenue.
Survole une ligne de **Retrouver les formes déplacées** pour l’entourer dans les deux vues.

| État | Ce que la recherche a trouvé |
| --- | --- |
| En place | Le même élément, au même endroit |
| Déplacée | Le même élément ailleurs. Sa nouvelle position est proposée |
| Ambiguë | Plusieurs endroits possibles. Choisis le bon |
| Manquante | Rien de semblable dans la nouvelle prise |
| Sans repère | La forme couvre un aplat, sans texte ni détail à reconnaître |
| Non cherchée | La forme est hors du cadre, sous un masque, ou au-delà de 128 recherches par le dessin |

**Nouveaux éléments** liste ce qui n’existait pas avant. Les étapes et les langues qui
montrent la même capture sont nommées : elles gardent l’ancienne image jusqu’à leur propre
actualisation.

Une prise acceptée dans l’éditeur ouvre un document distinct en mémoire. Dans un
guide, `source` vaut alors `@revision` et les pixels de l’étape appartiennent
à cette révision. La vérification porte sur son original, son document et son
rendu. Le champ `zone` permet de reprendre la même sélection si l’écran convient. Une
capture prise depuis le lancement de Capture-Craft l’apporte quand tu l’ajoutes au guide.
Plus ancienne, elle n’en a pas : sélectionne la zone à la première actualisation, et la
révision la retient. L’export ne contient jamais cet emplacement.

## Simplifier les captures d’un guide

**Simplifier la série** passe chaque étape en revue. Une étape déjà illustrée garde ses
formes. Le panneau compte celles qui sont posées, celles que tu as retouchées et celles
qu’un masque ou le cadre rend inutilisables. Si ses réglages diffèrent de ceux de la série,
tu choisis : **Appliquer ceux de la série** ou **Garder ceux de l’étape**.

Une étape traitée se rouvre avec ses formes, tes retouches et son accord : suspends la
série, puis clique sur **Rouvrir**. Si le fichier d’une capture manque, l’étape concernée
est nommée. Remets-le à sa place avant de réessayer. **Abandonner la série** demande
confirmation dès qu’un travail serait perdu.

Quand plusieurs étapes montrent la même capture, **Illustration commune** affiche les
formes qu’elles partagent et **Variante de l’étape** ce que celle-ci en fait. La vue commune
se déduit des étapes : une forme présente dans une seule n’y figure pas.

Les annotations gardent visible ce qu’elles désignent. Si l’une d’elles ne montre aucune
forme, un message le dit. Après le déplacement ou le retrait d’une annotation, **Adapter aux
cibles** rend aussi leur forme aux éléments que plus rien ne désigne. Les formes copiées vers
les autres étapes laissent à chacune sa propre cible.

**Conserver les en-têtes** garde le titre de la page et les titres des colonnes d’un tableau.
Ils se reconnaissent à leur place, à leur encre ou à leur fond : vérifie-les. Sur **Papier uni
sans capture**, un élément gardé visible est représenté par sa forme, puisque ses pixels n’y
sont plus. Une illustration de ce type, validée par une version antérieure, est à relire.

Choisir un préréglage l’applique aux formes déjà posées. Celles que tu as retouchées restent.
Quand tu modifies un préréglage, les illustrations qui le suivaient proposent **Passer à la
version actuelle** à leur prochaine ouverture. Tes retouches restent, l’accord est à redonner.
Si seuls le détail ou les éléments à proposer ont changé, un message dit que les formes posées
restent les mêmes : ces réglages servent à la détection.
Une illustration dont tu as changé la palette ou le détail ne suit plus son préréglage.
Les préréglages sont dans `simplifications.json`, à côté de la configuration, avec les 32
dernières versions remplacées.

## Rapprocher un README retouché

Ouvre la version ayant servi à l’export puis prépare les nouvelles légendes et
l’ordre souhaité. **Rapprocher un README** demande la copie modifiée par
l’auteur. L’application montre la version de départ, le texte de l’auteur et la
proposition. La version de départ est la dernière version validée, même si des
brouillons ont été gardés depuis. Les ajouts indépendants suivent l’étape concernée
et restent dans les révisions suivantes. Les titres, les liens d’illustration et les
renvois générés sont renumérotés. Une structure qu’on ne reconnaît plus demande de
rapprocher les textes complets à la main.

Les liens de l’auteur vers une étape (`#étape-2`) et ses images (`02.png`) suivent
l’étape visée, et chaque bloc montre ce qui a changé. Un renvoi vers une étape
retirée, ou un numéro cité dans une phrase, est à vérifier avant de continuer.

Choisis la formulation voulue pour chaque bloc ou réécris son résultat Markdown.
Les légendes ordinaires restent échappées. Les décisions figurent dans `fusion`
avec l’empreinte du README et celle du plan proposé. Elles peuvent rester en
attente dans un brouillon. Une modification ultérieure du plan ou du fichier
invalide le rapprochement. L’export crée un nouveau dossier et laisse le
README de l’auteur intact.

## Enregistrer une procédure

Ouvre **Guides et versions → Enregistrer une procédure**. Tu peux commencer
sans autorisation avec **Ajouter à la main**. Choisis une image de la bibliothèque
et clique sur une commande, ou trace le trajet d’un glissement. La nouvelle étape
reprend les pixels visibles de l’image, y compris les protections déjà appliquées.

Pour une nouvelle prise, clique sur **Choisir les fenêtres** et coche celles que
tu veux utiliser. Dégage chaque fenêtre avant la prise. Si elle a changé de titre,
de place ou de taille, refais la sélection. Sur Mac et PC, **Démarrer** ouvre un
panneau flottant. Mets l’enregistrement en pause avant de saisir des informations
privées. Le texte saisi peut rester visible à la reprise. Un clic très bref peut
échapper à la détection et un menu peut disparaître avant la prise. Vérifie chaque
image et remplace au besoin celle de l’étape.

| Système | Prise ciblée | Suivi des gestes |
| --- | --- | --- |
| macOS | [Une seule fenêtre ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/sccontentfilter/init(desktopindependentwindow:)) après autorisation | Position et état du bouton gauche |
| Windows | [Une fenêtre désignée par son HWND](https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow) avec les fenêtres secondaires exclues | Position et état du bouton gauche |
| Linux avec Hyprland | Uniquement si Wayland fournit une identité unique à `grim -T` et que les fenêtres et couches visibles peuvent être vérifiées | Prise à la demande puis geste indiqué sur l’image |

Une erreur d’identification, une superposition détectée ou un refus du système
interrompt la prise. Sous Linux, une fenêtre qui ne rend pas son image en trois secondes
est refusée : place-la en entier sur un seul écran, puis réessaie. Le geste reste dans la liste, sans image. Choisis
**Fournir une image** ou retire-le avant de créer les étapes. Un second appui
pendant une prise attend son tour. Le logiciel n’essaie jamais de photographier un écran entier
pour en extraire la fenêtre. La liste de fenêtres et les gestes servent uniquement
à la session. Les prises ne suivent aucune destination automatique.

Chaque geste reçoit un numéro et une flèche, à la même taille apparente sur tous les écrans.
Ils se posent à côté de la cible, là où ils couvrent le moins de texte et de contours, et la
pointe s’arrête au bord du libellé. Dans une interface très dense, relis leur place.

**Arrêter et relire** conserve les gestes en mémoire. Les numéros permettent de
les parcourir. **Lire le nom de la commande** cherche localement un intitulé
courant et isolé près du clic. Le nom d’un menu courant peut être proposé avec
l’option choisie. Clique sur la suggestion pour l’insérer ou saisis
ta propre consigne. Les regroupements et doublons restent à décider. Après un
regroupement, **Changer d’image** alterne entre les deux prises. **Séparer**
retrouve les gestes initiaux. **Annuler le retrait** restaure une étape supprimée.

Les prises n’existent qu’en mémoire jusqu’à la création des étapes. Si tu fermes la
bibliothèque ou quittes Capture-Craft avant, la fenêtre reste ouverte et pose la question ;
fermer de nouveau pendant qu’elle est à l’écran les abandonne. **Abandonner la procédure**
demande confirmation. Une série d’actualisation suspendue prévient de même pour la prise que
tu n’as pas acceptée.

Un guide prévient aussi des changements qu’aucune version ne porte : titre, légendes, ordre,
parcours et étapes validées. **Garder un brouillon** les enregistre, et la fermeture demandée
reprend ensuite. Une correction ou une série d’illustrations en cours retient de même : elle
se garde dans sa propre fenêtre.

**Créer les étapes** écrit le brouillon privé avec ses originaux. **Annoter** ouvre
une copie pour déplacer la flèche, changer le numéro ou poser un masque opaque.
Chaque correction enregistrée crée un brouillon à vérifier. Relis les masques et
les légendes avant d’approuver le guide. En profil Confidentiel, l’écriture des
guides et l’enregistreur sont indisponibles.

## Documenter un résultat et ses alternatives

Dans une révision, ouvre **Résultats et parcours**, puis sélectionne l’action.
L’image du résultat est celle d’une autre étape du même guide. Ajoute-la au
brouillon ou recapture-la et enregistre la révision avant de la choisir.
Quand l’image change, sélectionne-la de nouveau et revois la conclusion.

Dans **Comparer avant et après**, marque une zone stricte pour la commande
concernée et les zones à ignorer pour les données dynamiques. Clique sur
**Garder les zones strictes et ignorées** pour conserver ces règles. Le lecteur
compare la fenêtre entière, au pixel près, en excluant les zones ignorées. Le cadre,
l’ombre, les numéros et les flèches de la notice ne se comparent pas.
La zone stricte ne peut pas chevaucher une exclusion.

**Chercher un message dans le résultat** lit uniquement l’illustration protégée.
Une ligne isolée comme « Fichier prêt » ou « Accès refusé » peut être proposée
si la reconnaissance locale est disponible. Un extrait encadre l’endroit où elle a été
lue : une notification d’une autre application s’y reconnaît. **Utiliser ce message** la
reprend, **Ignorer** l’écarte. Le résultat n’est marqué comme observé que si le texte est
dans la zone stricte. Ailleurs, ou sans zone, le texte est repris et la réponse reste non
vérifiée : choisis toi-même **Réponse observée** ou **Erreur observée**.
Une attente et une réponse inconnue restent signalées comme non vérifiées.
Le dépannage est un texte indépendant de la consigne.

Sans choix, la lecture continue à l’étape suivante. Ajoute des choix pour
indiquer plusieurs suites ou une fin. Par exemple, « Fichier prêt » termine la
procédure et « Accès refusé » ouvre le dépannage. Ajoute au dépannage un choix
de retour à la première action et un choix pour quitter. Un chemin sans sortie,
un renvoi cassé, un choix sans nom ou une étape inaccessible bloque l’approbation.
L’export Markdown reprend les alternatives et leurs numéros à jour.

## Suivre un guide

**Essayer le parcours** ouvre un aperçu sans enregistrer la progression.
**Suivre le guide** ouvre la révision validée dans la langue choisie sous **Langue de
l’aperçu et de l’export**. La flèche droite confirme une
étape linéaire et la flèche gauche revient sur la réponse précédente. Espace
suspend ou reprend, Échap quitte. On peut déplacer, réduire ou redimensionner
le panneau et désactiver son maintien au premier plan. Seules les étapes
parcourues comptent. Une réponse inconnue interrompt la lecture sans valider
l’action.

La lecture manuelle ne demande aucune autorisation de capture. Pour comparer
une image de résultat, ouvre **Vérifier une fenêtre**, choisis une fenêtre et
vérifie sa position, ses dimensions et son échelle. **Vérifier une seule fois**
donne accès à cette fenêtre entière pour cette comparaison. Une capture de fenêtre
convient telle quelle comme image du résultat. Une zone tracée à la main convient si elle
suit le bord de la fenêtre à un ou deux points près. La vérification est indisponible pour
une sélection partielle.

La vérification s’arrête et dit pourquoi si la fenêtre est couverte, a bougé, a changé de
taille, d’échelle ou de titre, si sa taille n’est pas celle du guide, ou si un masque couvre
l’image du résultat hors d’une zone ignorée. Réponds alors à la main. Même en cas de
correspondance, toi seul choisis la suite.

Le fichier privé `progression.json` ne garde que les identifiants du guide,
de la révision, des étapes visitées et de l’étape courante, les indices de
choix et les états de lecture. La progression d’une autre révision ne se
transfère pas. Les images du lecteur ne sont jamais enregistrées. La CLI
ignore la progression du lecteur.

## Décliner une étape dans plusieurs langues

Dans le parcours d’une révision enregistrée, ouvre **Versions linguistiques**.
Précise la langue de l’application illustrée. Renseigne la consigne, la légende,
la description pour le lecteur d’écran et les éventuels résultats et choix.
Les textes restent indépendants de la langue de Capture-Craft. Relis les
données sensibles, y compris les libellés encore visibles dans l’image.

L’image que verra cette langue s’affiche au-dessus des textes. **Choisir une capture…** lui en
donne une de la bibliothèque, sans créer d’étape : les autres langues gardent la leur. Une
capture masquée demande la même vérification qu’une étape. **Étape montrée** reprend l’image
d’une autre étape du guide. **Revenir à l’image de l’étape** annule le choix. **Actualiser** et
**Simplifier la série** ne touchent pas l’image propre à une langue : choisis-la de nouveau
quand cet écran change.

Tant que la langue montre l’image de l’étape, l’application dit quels textes s’y lisent
encore. Une illustration sur papier uni qui n’en garde aucun convient à toutes les langues.
Sinon, la lecture se fait en mémoire et peut manquer un libellé. Vérifie d’abord les masques :
une image dont ils attendent une relecture n’est pas lue.

Le titre du guide se traduit au même endroit, au-dessus des textes de l’étape : il est commun
à toutes les étapes. Saisis-le, puis **Valider le titre**. Changer le titre d’origine ou sa
traduction demande de le valider de nouveau. Un titre non traduit ne bloque pas l’export : celui
d’origine sert, et **Guides et versions** le dit avant d’exporter.

Une langue reste grisée tant qu’une étape l’attend. Son numéro s’affiche dans **Guides et
versions**. **Retirer cette traduction** demande confirmation.

Le guide range le titre traduit dans `titres` par code, et ces textes dans
`parcours.traductions`. En version 3, `ecran` y
décrit l’image propre à la langue, dont les fichiers sont dans le sous-dossier du code, par
exemple `e1/de/rendu.png`. Une application antérieure à la version 3 refuse ce guide, et une
application antérieure à la version 4 refuse un guide au titre traduit.
La validation de chaque traduction porte sur ses textes et la source commune.
Un changement de la source impose une nouvelle relecture. Le texte Markdown
manuel appartient à l’original et reste intact. L’export d’une traduction
emploie le titre et les textes saisis pour cette langue. `ccraft guide analyser` et `regenerer`
nomment sous `titres_a_traduire` les langues dont le titre sortirait dans le texte d’origine.
Un guide multilingue exige un choix explicite. Par exemple, lance
`ccraft guide regenerer guide.json --langue de --sortie lecture-de`.
Les autres choix sont `fr`, `en` et `original`. Une traduction manquante ou
périmée bloque la sortie demandée. Les PNG communs restent identiques. Celui d’une langue
qui a sa propre capture prend la place de l’image de l’étape.
