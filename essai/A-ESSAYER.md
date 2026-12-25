# Version testable de Capture-Craft

- **Construite depuis :** {{VERSION}}
- **Le :** {{DATE}}

Une version à essayer sur ta machine, pas une version à distribuer : les exécutables ne sont
pas signés pour être distribués.

## Boutons de la fenêtre sur Mac · #308

1. Sur Mac, ouvre `essai/capture.json`, puis **Studio de présentation** avec ⌘ K.
   Le titre et **Ouvrir** se lisent en entier, sous les boutons rouge, jaune et vert.
2. Glisse la bande qui porte ces boutons : la fenêtre se déplace. Un double-clic
   dessus l’agrandit, selon ton réglage du Dock.
3. Dans la bibliothèque, choisis deux captures et lance **Comparer**. **Fermer** se
   lit et se clique. À la fermeture, la recherche reprend sa place à côté des boutons.

## Montage évolutif · #291 à #302

1. Ouvre `essai/capture.json` sur Mac, Windows ou Linux. Avec ⌘ K ou Ctrl K,
   cherche **Montage évolutif**. Nomme le projet « Incident de commande ».
2. Passe en **Plateau flottant**, choisis **Capturer** et appuie sur **Z**.
   Trace deux zones puis **Ajouter au plateau**. Vérifie les trois miniatures.
   Reviens au montage, déplace une miniature puis essaie Alt + flèche haut.
3. Légende un extrait, duplique-le et recadre la copie. Dessine un masque
   puis une flèche. Compare les dispositions et les repères en mode **Libre**
   avec et sans Alt. Essaie **Annuler** puis **Rétablir**.
4. Avec **Reprendre cet extrait**, change une des zones. Vérifie le masque,
   corrige la flèche sur la nouvelle vue et confirme. Restaure une version
   précédente et vérifie que les autres miniatures restent identiques.
5. Enregistre le projet privé sous un nouveau nom, puis rouvre-le. Vérifie
   le contrôle obligatoire dans **Aperçu du PNG**, y compris après une
   modification. Compare le PNG et les fichiers séparés. Essaie aussi le
   profil Confidentiel, qui doit empêcher la copie et l’écriture.

## Capture multizone · #279 à #290

1. Sur Mac, Windows ou Linux avec Hyprland, ouvre `essai/capture.json` dans
   l’éditeur. Lance la capture avec ⇧⌘4 ou Impr. écran, puis appuie sur **Z**.
   Trace un rectangle autour du titre et un autre autour de « Commande perdue ».
   Garde le texte situé entre les deux hors des zones.
2. Clique sur un contour vert, puis retire cet extrait avec **Suppr**.
   Annule avec ⌘ Z ou Ctrl Z. Essaie les poignées, les flèches et Alt + flèches.
   Avec **H**, masque et réaffiche les barres. Ajoute une zone sur un autre
   écran si tu en as un. Essaie aussi **E** puis **N** au clavier.
3. Inverse deux miniatures par glissement, puis avec Ctrl + Page précédente.
   Vérifie la renumérotation dans **Disposition**. Compare ligne, colonne,
   grille et positions. Règle marges, alignement, fond et numéros. Dans
   **Aperçu**, vérifie que le texte exclu reste absent entre les extraits.
4. Enregistre le modèle **Commande**. Dans **PNG séparés**, désigne un
   dossier de test existant et le préfixe **commande**. Vérifie l’ordre des
   PNG puis réessaie sans changer le nom. Le premier lot doit rester intact.
   Échap quitte sans créer de montage dans la bibliothèque.
5. Déplace la fenêtre et rappelle le modèle dans une nouvelle capture. Vérifie
   que la copie est bloquée avant le contrôle. Ajuste les rectangles et coche
   **J’ai vérifié ces zones** dans **Aperçu**. Ctrl + Entrée copie seulement.
   Recommence avec Entrée et vérifie l’original du montage dans la bibliothèque.
   Le profil Confidentiel doit ouvrir le montage en mémoire avant toute sortie.

## Éditeur de Capture-Craft

Ouvre **Réglages** sur Mac ou **Paramètres** sous Windows et Linux. Dans
**Mises à jour**, vérifie que **Capture-Craft · yg-devworks** apparaît au-dessus
de la version, en français et en anglais. Sur le Mac, vérifie aussi la mention
**yg-devworks** dans les informations de l’application.

## Pièce jointe pour Jira, GitLab ou GitHub · #270

1. Dans la bibliothèque, sans sélection, ouvre **••• → Répercuter une correction →
   Déposer et joindre**. Choisis **Jira**, puis un dossier vide avec **Dossier des
   documents…**.
2. Décris : `Panne {code} [ici] http://exemple.be/a_b`. **Vérifier le lot** montre le
   texte exact. Rien n’est encore écrit dans le dossier.
3. Coche et crée. Le dossier contient le PNG et le brouillon, rien d’autre.
4. Dans un ticket Jira, en mode **Texte**, joins le PNG et colle le brouillon.
   L’aperçu doit montrer `Panne {code} [ici]`, un lien entier et la capture.
   Recommence avec **GitLab** ou **GitHub**.

## Répercuter une correction · #267 à #278

1. Copie le dossier `essai/diffusion` dans tes documents. Dans la bibliothèque,
   sans sélection, ouvre **••• → Répercuter une correction**. Le billet de train
   est déjà chargé. Choisis cette copie avec **Dossier des documents…**.
2. Clique sur **Rechercher les usages**. À l’étape 3 de `achat.md`, compare
   « Réserver » et « Choisir ma place ». Utilise la suggestion ou modifie
   manuellement la légende et le texte alternatif. Coche ce seul usage.
   Parcours `support.md`, puis `ticket-84.md`, qui doit rester figé.
3. Vérifie le lot et coche le contrôle. Après création, ouvre `achat-v2.md`
   à côté de l’original. Seule la révision pointe vers la nouvelle image.
   Dans **Historique**, essaie le retrait. Recommence après avoir ajouté une
   note dans la révision. Cette fois l’application doit préserver ta note.
4. Ouvre `essai/capture.json` dans l’éditeur, puis **Répercuter une correction**
   dans la palette d’actions. Vérifie les masques. Dépose une version avec
   bordure à côté de la copie de `support.md` et copie le lien. Mémorise le
   dossier, rappelle-le puis retire le favori. Prépare enfin un complément
   pour GitLab, GitHub ou Jira. Aucune de ces opérations n’envoie le billet.

## Faire relire · #255 à #266

1. Dans la bibliothèque, ouvre **•••** puis **Faire relire**. Sans sélection,
   tu retrouves un billet de train fictif. Choisis **Ouvrir un dossier privé**
   et ouvre **essai/relecture.json**. Dans **Retours**, importe deux fois
   **essai/retour.json**. Tu dois obtenir quatre messages puis zéro ajout.
2. Filtre sur Noé. Retrouve aussi sa réponse à Lou. Efface le filtre.
   Avec **F6**, retrouve le premier point. Choisis **Charger une correction**
   et ouvre **essai/recette/correction.png**. Le bouton remonte de 12 pixels.
   Lance **Rechercher la zone**, choisis le bon emplacement ou trace-le
   directement, puis **Rattacher la zone** et **Valider la correction**.
3. Choisis **Enregistrer le dossier privé** sous un nom neuf. Dans **Vérifier
   et partager**, relis les avis et les images, coche la vérification et crée
   le lecteur. Ouvre la page dans ton navigateur, ajoute une remarque sur un
   rectangle et télécharge tes retours. Réimporte-les dans la même révision.
4. Retourne au contrôle, vérifie puis crée le **Compte rendu**. Ouvre
   **relecture/README.md**. La nouvelle image et les décisions y figurent.
   Un deuxième export au même endroit doit échouer sans remplacer le premier.
5. Pour tester une autre entrée, ouvre **essai/capture.json** dans l’éditeur,
   puis **Faire relire** dans le menu de **Copier**. Vérifie que le rendu
   masque les données avant toute diffusion. Garde le dossier privé sur ta machine.

## Données d’exemple · #243 à #254

1. Ouvre **Données d’exemple** dans la bibliothèque sans rien sélectionner.
   Compare **Original privé**, **Aplats** et **Exemples**. Les noms et les
   courriels doivent suivre la bonne personne lorsque les deux lignes changent
   de place. Essaie **Autres noms**, puis **Tutoriel** et **Assistance**.
2. Dans **Règles de remplacement**, charge **essai/exemples.json**.
   Les noms prennent un libellé, les courriels restent fictifs.
   Reviens à **Démo commerciale** et coche la vérification de la première vue.
3. Dans la seconde, clique sur **Appliquer la correction** sous la légende.
   Vérifie la vue. À 2,8 s, choisis **Garder masqué** pour L. Martin.
   Vérifie la troisième vue, puis **Valider la série**.
4. Exporte les trois PNG. Contrôle le bandeau, les noms numérotés et le
   rectangle opaque sur la notification. Crée un guide privé. Ouvre la
   série dans **Démo courte** et relis un GIF ou un MP4. Reviens à l’atelier.
5. Recommence avec deux captures de test sélectionnées dans la bibliothèque.
   Trace un masque à la main. Après relecture, change une règle et vérifie
   que la validation est à refaire. Ne partage aucune donnée réelle.

## Déplacer la zone avec Espace, sous Linux · #241

Sur un portable sous Hyprland, au **pavé tactile**, sans souris branchée :

1. Capture une zone. Une fois les outils affichés, tiens **Espace** et glisse : la zone suit le
   doigt, à la même taille. Relâche : les outils reviennent contre elle.
2. Presse **Échap**, puis relance une capture. Pendant que tu traces, tiens **Espace** : la zone
   suit au lieu de grandir. Relâche Espace : le tracé reprend.
3. Ferme la capture, puis tape du texte ailleurs en posant la paume sur le pavé : le pointeur ne
   doit pas bouger, comme avant.

## Montrer en direct · #228 à #239

1. Dans la **Bibliothèque**, clique sur l’écran à droite du viseur, ou
   presse **Ctrl + Maj + F8**. Prends **Essayer avec E42**. La simulation
   intégrée fonctionne hors connexion, sans accès au bureau.
2. Ouvre la fenêtre du public et place-la à côté de l’aperçu. Vérifie
   l’écran d’attente. Retire le masque sur l’aperçu privé, retrace-le sur
   tout le nom avec **Masque opaque**, coche la vérification et clique sur
   **Montrer au public**. Les commandes et le nom doivent rester invisibles.
3. Démarre **Enregistrer la démo**. Entoure E42, garde l’étape, puis
   **Figer pour le public**. Clique sur **Relancer**. E42 doit rester en
   place. Passe au tableau quadrillé, trace une flèche et reviens à
   **Source**. Clique sur **Reprendre le direct**, puis arrête la démo.
4. Déplace et réduis la palette. Essaie le laser, la loupe, le zoom et
   Échap. Trace un trait de 2 s et garde l’étape avant sa disparition.
   **Écran d’attente** doit faire disparaître toute l’image du public.
5. Ouvre une étape par son numéro. Déplace un objet, ajoute une légende
   puis crée le brouillon. Vérifie son contenu dans **Guides et versions**.
   Dans l’atelier, **Ouvrir dans Démo courte** transfère le film. Essaie
   les sorties ci-dessous avant de fermer et effacer la session.
6. Sur une fenêtre réelle sans données privées, refais l’essai. Déplace
   ou recouvre la fenêtre source pendant le direct. Vérifie le retour à
   l’attente. En visioconférence, partage uniquement **Capture-Craft · Public**.

## Démo courte · #216 à #227

1. Dans la **Bibliothèque**, ouvre le viseur **Saisir l’instant** puis
   **Essayer la démo courte**. Cette simulation intégrée ne filme rien.
   Les cinq états durent ensemble 5 s. L’erreur E42 apparaît à 2,400 s et la
   reprise à 2,800 s. Essaie Espace, les flèches, Début et Fin.
2. Dans **Réglages**, passe à **Lecture guidée** avec un maintien de
   2 000 ms. Le bandeau doit annoncer 1,600 s de plus. Essaie le zoom à
   150 %, puis **Placer un clic** sur l’alerte et **Retirer le repère**.
3. Dans **Livrer**, la préparation doit rester bloquée. Dans **Masques**,
   regarde l’état 5. Le nom a bougé vers la droite. Vérifie les deux masques
   opaques, puis coche **J’ai vérifié cet état**. Parcours les autres vues.
4. Dans **Livrer**, choisis GIF et 1 image/s. Confirme la vérification
   et prépare l’aperçu. E42 et la reprise doivent rester visibles. Enregistre
   le GIF puis exporte le dossier complet. Ouvre les trois PNG, le ticket et
   le guide. La reprise doit être à 2,800 s en temps source et à 4,400 s
   en lecture. Répéter l’export au même endroit doit préserver le dossier.
5. Clique sur **Revenir aux prises**, recommence en MP4 et vérifie la vidéo
   dans un lecteur externe. Elle doit être silencieuse. Pour un essai réel,
   choisis une fenêtre dégagée dans **Préparer**, puis **Démo courte**.
   Essaie Pause, Reprendre et Arrêter et relire. Le profil Confidentiel doit
   empêcher la prise. Sous Linux, les clics se placent à la main.

## Saisir l’instant · #204 à #215

1. Dans la **Bibliothèque**, clique sur le viseur ou sur **••• → Saisir
   l’instant**. Choisis **Essayer avec une alerte**. La simulation fonctionne
   sans capturer ton bureau. Vérifie que la pellicule contient cinq états pour 26 prises sur 5 secondes.
2. Dans **Déclencheur**, charge `essai/instant.json`. Le nom de l’archive doit
   disparaître sur chaque vue. **Tester sur la pellicule** retrouve l’alerte à
   3 secondes. Avec 2 000 ms de durée minimale, elle est trop brève.
3. Remets la durée à 0. Essaie **Texte reconnu** avec `E42`. Utilise les flèches,
   le zoom et **Montrer les écarts**. Reviens à la miniature de l’alerte.
4. Dans **Séquence**, relis les trois vues, vérifie les masques et coche la
   confirmation. Exporte le ticket et le guide dans un nouveau dossier.
   Les deux séries de PNG doivent être identiques et le nom doit rester caché.
5. Choisis **Tout effacer**. Actualise les fenêtres, choisis un exemple sans
   données privées. Essaie **Différé**, **Rafale** et **Intervalles**. Dans
   **Retour manuel**, teste **Pause**, **Reprendre** et **Arrêter et relire**.
6. Trace une zone sur une vue, arme la capture automatique et change le contenu
   de la fenêtre. Recommence en déplaçant la fenêtre. La prise doit alors
   s’interrompre. Le profil Confidentiel doit empêcher l’ouverture de l’atelier.

## Raccourcir une capture · #192 à #203

1. Ouvre `essai/capture.json`. Cherche **Raccourcir** avec **Ctrl K** ou
   **⌘ K**, puis ouvre **Projet → Ouvrir un projet → essai/extraits.json**.
2. Dans **Résultat**, vérifie les raccords horizontaux et verticaux de
   « Incident » à 1 228 × 492 px. Passe à « Preuve » à 1 280 × 255 px.
   Les trois omissions portent les coordonnées d’origine. Annule puis rétablis.
3. Reviens à « Incident ». Dans **Source**, retire les lignes 230 à 240.
   La loupe bloque la sortie. Essaie **Conserver les cibles**, annule, puis
   essaie **Retirer les loupes**. Les données masquées restent illisibles.
4. Dans **Suggestions**, reconnais le texte, choisis **Journal** et vérifie
   les alertes avec une ligne de contexte. Examine le résultat avant de copier.
5. Ouvre la même capture dans une nouvelle session. Applique
   `essai/modele-extrait.json`, vérifie le résultat et valide. Teste la
   sortie vers le Studio et le guide dans un nouveau dossier.

La commande `ccraft aide raccourcir` explique aussi le contrôle des séries.

## Ce que c'est

**Capture-Craft** — `Capture-Craft.app` sous macOS, `capture-craft.exe` sous Windows : il vit
en tâche de fond, son icône dans la barre des menus (macOS) ou la zone de notification
(Windows, Linux). Le raccourci — `⇧⌘4` sous macOS, `Impr. écran` ailleurs — fige les écrans ;
tu traces une zone, ou tu choisis une fenêtre, et tu l'annotes là où elle est ; `Entrée` la copie et
la range dans la bibliothèque, `Images/Capture-Craft`. Un réglage remet à la place la vignette, dans
un coin : copier, glisser vers une autre application, annoter dans l'éditeur, épingler au-dessus de
tout, fermer. La bibliothèque a sa fenêtre : on y retrouve, cherche, copie,
glisse, annote et jette ses captures ; l'éditeur la porte aussi en tiroir, à gauche. On le
quitte depuis le menu de son icône.

**`ccraft`**, la ligne de commande, sans fenêtre : elle rend un document annoté en image. Elle
sert ici à vérifier que ta machine dessine exactement la même image que celle qui a construit
la version — et c'est elle qu'appelle **le skill** des agents, `skills/capture-craft`.

| Fichier | Ce que c'est |
|---|---|
| `Capture-Craft.app` | Capture-Craft pour macOS 14 ou plus récent, processeur Apple — seulement dans la version déposée sur le Mac, voir plus bas |
| `windows/capture-craft.exe` | Capture-Craft pour Windows 11, processeur Intel ou AMD |
| `linux/capture-craft` | Pour Linux x86_64 ; la capture demande Hyprland, `grim`, et `tesseract` pour le texte |
| `macos/ccraft`, `windows/ccraft.exe`, `linux/ccraft` | La ligne de commande |
| `skills/capture-craft` | Le skill qui apprend à Claude Code à annoter et masquer une capture avec `ccraft` |
| `essai/capture.png`, `essai/capture.json` | Une capture factice — rien de réel — et son document annoté |
| `essai/configuration.json` | Un filigrane tout réglé, fictif lui aussi — texte, liseré, logo, mosaïque inclinée |
| `attendu/aplatie.png` | L'image que donne ce document sur la machine qui a construit la version |
| `attendu/filigranee.png` | La même, avec le filigrane de `essai/configuration.json` |
| `SHA256SUMS` | Les empreintes des exécutables |

Capture-Craft pour macOS ne se construit pas sur la machine de développement : il lie les
bibliothèques d'Apple, qui ne s'emploient que sur un Mac. Il se construit donc sur le Mac, et
y est déposé, dans Téléchargements, avec le reste de cette version.

## Nouveau dans cette version

**Épingles et recette graphique · issues 180 à 191**

1. Ouvre `essai/capture.json`. Avec ⌘ + K sur Mac ou Ctrl + K ailleurs,
   cherche « recette ». Trace un cadre autour de la ligne d’erreur et
   clique sur **Épingler la sélection**. Vérifie que le numéro masqué
   reste illisible. Depuis la bibliothèque, essaie aussi le clic droit.
2. Coche **Barre flottante**, essaie le volet, les contours et
   l’alternance. Reviens à **Image** pour déplacer l’épingle. Enregistre
   le groupe, ferme-le, puis restaure-le. Si une fenêtre externe est
   disponible, attache l’épingle et déplace la fenêtre. Une prise reste
   volontaire avec **Capturer cette fenêtre**.
3. Ferme le groupe. Ouvre `essai/recette/reference.png` dans l’éditeur
   puis relance « recette ». Choisis **Ouvrir une observation…** et
   sélectionne `essai/recette/livraison.png`. Dans **Zones**, saisis
   x = 40, y = 224, largeur = 520 et hauteur = 60. Choisis **Géométrique**,
   tolérance 2, puis **Ajouter la règle** et **Vérifier**.
4. Le bouton a bougé de 36 px vers le bas. Le reste de la fenêtre a bougé
   de 24 px. L’écart local de **12 px** dépasse la tolérance. Vérifie
   **Preuve**, **Copier le ticket** et **Exporter les preuves…**.
   Clique sur **Conserver ce contrôle**.
5. Ouvre `essai/recette/correction.png` comme nouvelle observation,
   puis clique sur **Vérifier**. Le résultat doit indiquer **Conforme**
   et **Corrigé**. Conserve-le et vérifie que les deux dossiers existent.
6. Ajoute une zone **Confidentielle** sur un autre détail. La preuve
   précédente doit disparaître. Après vérification, contrôle l’aplat
   dans les trois PNG exportés. Une zone **Ignorée** reste visible.
   Le profil **Confidentiel** interdit cet atelier.

**Extraire des données · issues 168 à 179**

1. Ouvre `essai/commandes/commande-1.json` dans l’éditeur. Appuie sur ⌘ + K
   sur Mac ou Ctrl + K ailleurs, tape « extraire » et valide. Sélectionne
   des mots sur l’image, puis clique sur **Ajouter aux extraits**.
2. Choisis **Ajouter une capture…** et ouvre `commande-2.json`. Ajoute un
   autre passage, change l’ordre des extraits et vérifie leur copie. Le nom
   du client doit rester masqué, y compris dans le détail agrandi.
3. Dans **Modèle**, choisis **Ouvrir un modèle…** et charge
   `essai/extraction.json`. Clique sur **Tester sur le lot**. Un bandeau
   déplace le total de la deuxième commande. Retrouve les commandes 48213
   et 48214 et vérifie les montants de 1 210 et 605. Si le moteur a hésité,
   utilise **Alerte suivante**, corrige une valeur, annule et recommence.
4. Vérifie l’aperçu puis exporte en XLSX. Le classeur doit contenir deux
   lignes de données, avec une date et un montant par commande. Vérifie
   que le client est absent. Recommence depuis la bibliothèque en
   sélectionnant deux captures, puis **Extraire** au clic droit.
5. Avec `essai/capture.json`, compare **Texte**, **Code**, **Journaux** et
   **Données**. Sur l’écran figé, T permet toujours la copie immédiate.

L’éditeur utilise le moteur du système sur Mac et Windows, Tesseract sous
Linux. La commande autonome demande Tesseract sur les trois systèmes.
Avec les données françaises installées, lance depuis le dossier de l’essai
la commande suivante en adaptant le chemin de l’exécutable à ton système.

```sh
linux/ccraft extraire verifier essai/commandes --modele essai/extraction.json --langue fr --format xlsx
```

Le bilan doit signaler deux sources et ne contenir aucun texte reconnu.
`ccraft aide extraction` explique les réglages et comment exporter le lot.

**Objets et espaces de travail · issues 160 à 167**

1. Ouvre `essai/capture.json`. Choisis **Documentation** dans le menu sous
   les outils. Les six masques sont séparés des 19 autres annotations.
   Clique sur leur nombre pour les repérer. Vérifie que le contour vert
   reste absent de l’aperçu de partage.
2. Filtre les objets avec « Relance ». Sélectionne la bulle, change son texte
   et son nom puis clique sur **Appliquer**. Vérifie la taille et la couleur.
   Retire le filtre. Le cadenas protège « Titre de l’exemple ». L’œil retire
   une annotation du rendu, son texte reste dans le document privé.
3. Choisis « Erreur de commande ». « Point de départ » doit suivre quand tu
   déplaces le groupe. Essaie **Dissocier**, Maj + clic, **Grouper** et **Ordre**.
   Pour une répartition à vides égaux, choisis au moins trois objets ou groupes.
   Annule puis rétablis. Enregistre une copie et rouvre-la pour vérifier les noms.
4. Avec ⌘ + K sur Mac ou Ctrl + K ailleurs, tape « reperer », puis essaie les
   flèches, Entrée et Échap. Cherche « ajuster » pour revoir l’image entière.
   En anglais, essaie « mask » et « fit ». La palette signale les commandes
   indisponibles.
5. Avec le menu **•••** du panneau, essaie le bas et les deux côtés, agrandis
   ou réduis le panneau. Le titre propose les autres panneaux au même endroit.
   Réduis la fenêtre, puis agrandis-la. Change d’espace et reviens. En profil
   ordinaire, vérifie aussi la reprise après réouverture et sur un second écran.
   **Réinitialiser cet espace** ne change que cet espace sur cet écran.
6. Zoome, sélectionne une annotation et appuie sur **F10**. Reviens avec F10,
   le bouton de sortie ou Échap. Compare le cadrage et la sélection. Sur un Mac
   dont les touches pilotent le son, utilise Fn + F10.
7. L’espace **Confidentiel** présente les contrôles de protection. Vérifie
   l’indication du profil réel. Active le **profil** Confidentiel puis reviens
   à Express. La capture demeure protégée et la disposition n’est plus écrite
   sur disque pendant cette session confidentielle.

Pour reprendre les autres essais, rouvre le document fourni sans enregistrer
les retouches de cette prise. Les validations de la maquette et de l’illustration
dépendent de la version de travail.

**Premier tour avec les fichiers fictifs**

1. Ouvre `essai/capture.json` dans l’éditeur. Appuie sur J pour changer de profil,
   puis ouvre l’aperçu avec ⌘ + Maj + P sur Mac ou Ctrl + Maj + P sur PC.
   Compare les destinations, puis reviens sans copier.
2. Ouvre le Studio de présentation et charge `essai/studio.json`. Vérifie les
   trois formats en français et en anglais. Le lot doit montrer six visuels.
3. Dans une bibliothèque d’essai, passe de Grille à Liste. Sélectionne une
   capture, appuie sur Espace, puis sur → et Échap. La liste doit retrouver
   la capture visitée. Aucune mise à la corbeille n’est nécessaire.

Les essais détaillés des issues #90 à #159 suivent dans l’ordre.

### Barre et profils — #90 à #92

1. Trace une zone de 330 × 165 puis une zone verticale de 320 × 719 sur un écran de
   1 280 × 720. Observe les poignées, déplace la barre de l’autre côté, puis retaille la zone.
   En plein écran, change de bord et tiens Espace pour annoter sous la barre.
2. Ouvre `essai/capture.json`. Avec J puis Maj + J, change de profil dans les deux sens.
   Dans une bulle, écris « Jeudi ». Les lettres doivent y rester. Dans la liste des
   profils, utilise les flèches, Entrée puis Échap et vérifie que rien n’est copié.
3. Dans Ticket, choisis une flèche rouge courbe. Dans Documentation, prends une flèche
   bleue droite. Relance l’application. Retrouve les deux styles et les masques d’origine.
4. Duplique Documentation, renomme la copie, déplace un outil à la souris puis avec
   Avant et Après. Retire la loupe et prends-la avec G. Réinitialise Documentation.
   La copie doit rester intacte. Essaie-la avec un préréglage de capture.
5. Le fichier `essai/configuration.json` contient un exemple de préréglage lié à Ticket.
   Pour l’essayer, utilise une copie dans un dossier de test avec la variable
   `CAPTURE_CRAFT_CONFIGURATION`. Garde tes réglages habituels séparés.

### Vérifier avant partage — #93 à #96

1. Dans la copie des réglages de test, désactive le filigrane à la copie. Ouvre l’aperçu
   avec Ctrl + Maj + P ou ⌘ + Maj + P. Compare Presse-papiers et Fichier PNG. Vérifie que le
   filigrane apparaît sur le fichier et que les repères jaunes restent hors du PNG.
2. Compare Messagerie (320), Ticket (640), Document (960) et 100 %. Réduis la fenêtre.
   Vérifie que le défilement donne accès à toute l’image et que son poids reste le même.
3. Dans les profils, ouvre Vérifier avant partage. Bloque la pixelisation pour Ticket.
   Essaie de copier puis de glisser une capture pixelisée. Remplace la pixelisation par
   un aplat et revérifie. Si la reconnaissance de texte manque, son échec doit se lire.
4. Avec le préréglage Vérifier en mémoire, capture une scène fictive. Change de profil,
   puis reviens à Confidentiel. Essaie Échap, la copie et l’export séparément. Vérifie que
   seul le PNG demandé apparaît, sans document, original, vignette ni fichier de copie.
   L’historique du presse-papiers du système peut garder l’image.

### Comparer deux rendus — #97 à #101

Dans la bibliothèque, choisis deux captures avec Ctrl ou ⌘ et un clic puis Comparer.
Essaie le volet au clavier, la superposition et le zoom à la molette. Inverse les côtés
et reviens au premier ordre. Trace une zone stricte, puis une exclusion par-dessus.
Le conflit doit empêcher de conclure. Retire l’exclusion, vérifie les régions et exporte
le rapport sous un nouveau nom.

Dans **Tests visuels**, nomme la référence et enregistre-la. Rejoue avec une sélection,
ferme la fenêtre puis rouvre cette version dans l’historique. Essaie de reprendre la zone
sur le même écran, puis après l’avoir débranché. Annule une première fois le remplacement
de la référence. Confirme à la deuxième tentative et retrouve l’ancienne dans la liste.
Le profil Confidentiel doit empêcher l’enregistrement d’un test.

À partir du dossier de la version d’essai, exécute avec le binaire de ton système
`ccraft comparer essai/capture.json attendu/aplatie.png --rapport comparaison.png`.
Attends une égalité. Avec `attendu/filigranee.png` à droite et un autre nom de rapport,
attends une régression et le code 3.

### Garder et relire un guide — #102, #106, #107

Sélectionne deux captures fictives dans la bibliothèque. Dans **Exporter un mode
opératoire**, duplique la première étape et écris une autre légende. Déplace la copie
puis garde un brouillon. Rouvre-le avec le bouton dossier **Guides et versions**.
Vérifie les masques, puis chaque étape. F6 passe à la suivante. Crée la version validée
et exporte-la. Le dossier de lecture contient un README et trois images.

Dans le dossier `guides` voisin de ta configuration, repère le fichier `guide.json` de
cette version. Essaie `ccraft guide analyser guide.json` dans son dossier, puis
`ccraft guide regenerer guide.json --sortie lecture`. Le code 0 indique le succès.
Lance les deux commandes sur le brouillon. Elles doivent rendre 3 sans rien écrire.

### Reprendre les objets et le texte du guide — #103 à #105

Ouvre `essai/capture.json` et choisis **Actualiser la capture**. Donne une nouvelle
prise, puis vérifie les masques. Déplace la pointe d’une flèche, annule, change de
cible et vérifie chaque objet. Le document précédent doit rester intact.

Dans un brouillon de trois étapes, suspends puis reprends **Actualiser la série**.
Saute la deuxième étape et traite la troisième. La deuxième doit rester non vérifiée.
Dans un README exporté, ajoute une précision sur le CSV. Modifie la légende de la
même étape, déplace-la et rapproche le README. Vérifie l’ajout et le lien de l’image.
Modifie le README après la prévisualisation. L’export doit demander une nouvelle lecture.

### Enregistrer une procédure — #108 à #110

Dans **Guides et versions**, ouvre **Enregistrer une procédure**. Choisis une
image de la bibliothèque, indique un clic puis sur une deuxième image trace un
glissement. Essaie de retirer et restaurer le geste après avoir changé sa légende.
Crée le brouillon, clique sur **Annoter**, déplace le numéro et masque une valeur
fictive. Vérifie que la version précédente n’a pas changé.

Sur Mac et PC, dispose deux fenêtres côte à côte. N’autorise que la première.
Essaie le menu Format, le choix CSV, une notification qui couvre la fenêtre,
une pause sur un formulaire et un arrêt avant de relâcher la souris. Sur deux
écrans d’échelles différentes, déplace la fenêtre après l’avoir choisie. La
prise doit être refusée. Vérifie que ni le presse-papiers ni la bibliothèque
n’ont reçu d’image. Sur Hyprland, utilise la prise à la demande si elle est
proposée. Dans les trois cas, essaie aussi le refus d’autorisation.

### Résultats, parcours et lecteur — #111 à #114

Associe au premier geste une image de résultat. Compare les deux rendus et
ignore l’horloge. Essaie les choix **Fichier prêt** et **Accès refusé**, avec
une étape de dépannage qui renvoie à la première et permet de quitter. Déplace
l’étape de dépannage puis retire-la pour vérifier le diagnostic du renvoi.
Vérifie aussi le Markdown et l’aperçu d’un guide linéaire.

Lis une version validée sans permission de capture. Essaie les flèches, une
étape facultative, la pause, la fermeture puis la reprise sur la même version.
Refais une prise après déplacement de la fenêtre entre sélection et vérification.
Une correspondance ne doit jamais provoquer une action dans la fenêtre. Compare
le dossier privé avant et après la lecture. Seule la progression doit changer.

### Simplifier et traduire — #115 à #121

Ouvre `essai/capture.json`. Dans **Simplifier la capture**, compare le bandeau
avec la capture protégée. Déplace ensemble la barre et le disque, annule et
change la palette. Lance la détection, garde l’en-tête et refuse une suggestion.
Valide le résultat puis rouvre le document. Reprends ce style dans un guide,
exclus une étape et vérifie que les autres gardent leurs propres exceptions.

Ouvre `essai/illustration.json` sur papier uni et exporte-le en SVG. Compare
avec `ccraft illustration essai/illustration.json --format svg --sortie dessins`.
Dans la troisième ligne du tableau, la barre centrale doit rester absente si tu
retires le rectangle noir du SVG. Le document avec loupe doit refuser ce format.

Enregistre une révision du guide. Dans le parcours, ouvre **Versions linguistiques**.
Essaie « Choisis une adresse », « Choose an address » et « Wähle eine Adresse ».
Valide les textes et compare les images exportées. Modifie la seule légende
allemande, puis la consigne partagée. Observe les validations à reprendre.

### Observé et proposé — #122 à #128

Ouvre `essai/capture.json`, puis **Retoucher une copie** et **Ouvrir une maquette**.
Choisis `essai/maquette.json`. Compare les deux variantes. Dans la seconde,
déplace la copie avec les flèches et annule. Essaie la gomme sur un dégradé,
un texte très long et le déplacement vers une zone masquée. Les erreurs
doivent empêcher la validation. Enregistre une nouvelle copie du projet,
rouvre-la et vérifie l’historique.

Prépare le ticket local. Ouvre séparément ses deux PNG et vérifie les rôles.
Prends la même capture comme livraison et contrôle la correction. La
proposition diffère encore. Tente une reprise et reviens au premier projet.
Vérifie aussi le bilan de la ligne de commande avec
`ccraft maquette ticket essai/maquette.json essai/capture.json --variante 1 --sortie ticket`.

### Capturer un tableau et le paginer — #129 à #135

Presse **D** pendant la sélection. Trace une zone dans une seule fenêtre,
place le panneau de suivi à côté et démarre. Défile en gardant un tiers de
recouvrement. Essaie une pause, un retour, un saut trop grand puis une
reprise intermédiaire. Pour un tableau, indique les bandes fixes et alterne
les deux axes. Vérifie sur la carte qu’il ne reste pas de trou. Compare la
prise manuelle avec le pilotage si le système l’autorise.

Dans l’éditeur, trace un masque à cheval sur deux pages. Ouvre **Découper
et paginer**. Ajuste les coupures, répète l’en-tête et vérifie que le masque
reste sur les deux pages. Essaie la recherche locale sur la dernière page.
Ouvre le PDF dans un autre lecteur et compare-le aux images numérotées.
Vérifie aussi l’abandon d’une session confidentielle.

### Mesures et charte graphique — #136 à #142

- Appuyer sur M à la sélection ou ouvrir **Mesurer** dans le menu de l'éditeur.
  Tracer 24 px avec les champs A et B, étalonner à 2 puis à 1,5 et vérifier
  12 puis 16 unités, y compris au zoom maximal. Conserver, revenir à l'éditeur,
  annuler, rétablir, enregistrer et rouvrir la cote.
- Prélever deux couleurs sur la capture. Traverser un masque, vérifier le
  nombre de pixels pris et essayer un prélèvement entièrement masqué.
  Dans Contraste, confirmer le texte courant. Le gris #767676 sur blanc
  atteint AA et reste sous AAA. Comparer les simulations et revenir à l'original.
- Ouvrir les règles de `regles.json`. Confirmer le système, étalonner la
  prise à 1× et vérifier la couleur du fond. Enregistrer la revue dans un
  dossier neuf. Vérifier le refus en mode Confidentiel.
- Depuis le répertoire de la livraison, essayer les trois contextes fictifs.

```sh
ccraft inspecter essai/regles.json --vue macos 2 essai/capture.json --vue windows 1.5 essai/capture.json --vue linux 1 essai/capture.json --rapport schemas
```

### Studio de présentation — #143 à #150

Dans l’éditeur, ouvrir le Studio de présentation. Dans la bibliothèque,
sélectionner plusieurs captures et choisir le Studio au clic droit.
Ouvrir `essai/studio.json` avec **Ouvrir** dans le Studio. Ses deux
captures fictives restent à côté du fichier.

1. Passer du paysage au carré puis au portrait anglais. Le titre
   « Then send it again » tient grâce à une correction locale. Dans Éléments,
   sélectionner le titre et rétablir son placement partagé. Vérifier le lot,
   puis annuler et contrôler à nouveau les six visuels.
2. Essayer de changer un fond, d’ajouter une page, de déplacer un groupe avec
   les flèches et d’enregistrer un modèle. Ouvrir le modèle et vérifier
   l’absence de captures et de textes privés.
3. Depuis la livraison, exécuter deux fois la commande suivante. Au second
   passage les six fichiers doivent rester inchangés.

```sh
ccraft studio exporter essai/studio.json --sortie visuels
```

### Bibliothèque privée — #151 à #159

1. Dans une bibliothèque d’essai, capture une fenêtre Terminal et un formulaire dans deux projets. Visite un autre projet sans changer « Prochaines prises ». Choisis Liste puis Chronologie. Ouvre l’aperçu avec Espace, passe à la prise suivante, examine le rendu à 1:1 et reviens avec Échap. Répète à 100 %, 150 % et 200 % et dans le tiroir étroit.
2. Sélectionne deux captures, ajoute un favori et les étiquettes « Incident » et « Été ». Examine le bilan avant de confirmer. Mets une note sur une seule capture. Crée une collection et vérifie que le filtre « ete » retrouve « Été ». Reconstruis l’index depuis le menu ••• et vérifie la note. Les copies et glissés ne doivent contenir que des pixels.
3. Dans Classer, propose une règle pour Terminal. Simule-la avant de l’activer. Vérifie le sort d’une correction manuelle, de deux règles concurrentes et d’une destination occupée. Essaie une pile, son dépliage et la comparaison. Un filtre qui isole un seul membre doit le montrer.
4. Enregistre un guide réutilisant l’une des prises, conserve une version protégée puis ajoute un masque. Vérifie la collection « À revoir », l’indisponibilité de l’ancien aperçu et le refus du nettoyage. Teste le bilan et son annulation sur des fichiers fictifs. Ne vide pas la corbeille.
5. Avec le ccraft du paquet et le chemin de cette bibliothèque à la place de RACINE, essaie les commandes suivantes. Le dernier appel simule le classement du seul identifiant choisi. Un résultat partiel rend le code 3.

```sh
ccraft aide bibliotheque
ccraft bibliotheque inventaire RACINE --limite 10
ccraft bibliotheque rechercher RACINE --criteres essai/filtres-bibliotheque.json
ccraft bibliotheque usages RACINE
ccraft bibliotheque doublons RACINE
ccraft bibliotheque stockage RACINE
ccraft bibliotheque classer RACINE --id ID --modification essai/classement.json
```

## Déjà disponible dans la version précédente

**Sous Linux, l'icône attend la barre du bureau**
([issue #240](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/240)). Sur la machine Omarchy,
Capture-Craft quitté depuis son icône :

1. arrête la barre, lance `linux/capture-craft` : l'accueil dit « Icône indisponible » ;
2. relance la barre : l'icône y paraît, et la ligne s'efface de l'accueil sans que tu y touches ;
3. ferme l'accueil : l'application reste, son icône aussi.

À me dire : si l'icône manque après une ouverture de session. Vu sur un vrai bus D-Bus avec une barre
factice, par `scripts/banc-linux/icone.py`. **Jamais vu** : la vraie barre d'Omarchy.

**Une nouvelle allure pour toute l'application : la maquette A de RelyoHub**
([issue #89](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/89),
[issue #87](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/87)). Des icônes au trait,
d'un seul gris ; la couleur pour ce qui est choisi. Sur le Mac, sur un PC et sous Linux :

1. ouvre Capture-Craft : « Capturer une zone » en grand, la bibliothèque et l'éditeur dessous, puis tes
   quatre dernières captures. Clique l'une d'elles : elle s'ouvre dans l'éditeur ;
2. dans l'éditeur, une seule barre en haut. Sur le Mac, les boutons rouge, jaune et vert sont dedans :
   déplace la fenêtre en tirant un vide de la barre, et double-clique dessus ;
3. prends la flèche, puis le texte, puis le masque : leurs styles, couleurs et épaisseurs sont sur un
   panneau posé sur l'image. Un clic suffit. Rétrécis la fenêtre : une partie passe dans un menu ;
4. ouvre la petite flèche à droite de « Copier » : « Enregistrer » et « Copier et fermer » y sont ;
5. ouvre la bibliothèque. Cherche, choisis plusieurs captures, copie, glisse une capture vers une autre
   application en tirant son image ; un clic droit la montre dans le Finder ;
6. ouvre les réglages : dix rubriques à gauche. Passe-les toutes ; change un interrupteur, une
   glissière, et le filigrane, dont l'aperçu suit ;
7. lance une capture et trace une zone : la barre des modes en haut, puis les outils contre la zone et
   leurs réglages dessous ;
8. appuie plusieurs fois sur Tab : un contour bleu avance de contrôle en contrôle, Entrée déclenche
   celui qu'il entoure.

À me dire : si l'impression de « bon marché » a disparu, et sinon quel écran la donne encore ; si une
icône ne se comprend pas ; si la nuit te gêne sur un bureau clair.

Essayé par Yves sur le Mac le 2026-12-20 (`913187b`). **Jamais vu** : un vrai écran Windows, un vrai
Hyprland.

**Les boutons près de la zone, et la zone qui se déplace**
([issue #87](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/87)). Sur ton plus grand
écran, puis sur un autre :

1. trace une petite zone loin des bords : les outils paraissent juste dessous. Trace-la tout en bas
   de l'écran : ils passent dessus ;
2. tiens `Espace` et glisse, de n'importe où : la zone se déplace, à la même taille, et les outils
   reviennent contre elle quand tu lâches. `Ctrl+Z` (`⌘Z` sur le Mac) la remet ;
3. pose une flèche, puis déplace encore la zone : la flèche reste sur ce qu'elle montre ;
4. recommence une capture et, sans lâcher la souris, tiens `Espace` pendant le tracé : la zone suit
   le pointeur ; lâche `Espace` : tu reprends le tracé ;
5. relance une capture, appuie sur `L`, puis tiens `Espace` et glisse : la dernière zone se déplace
   et attend `Entrée`.

**Annoter sur l'écran figé**
([issue #83](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/83)). Sur le Mac, sur un PC
et sous Linux. C'est ce qui suit chaque capture, même si tu avais coché « Copier l'image » avant la
0.17.0. Si la vignette paraît quand même : réglages, « Après la capture », « Annoter sur l'écran » :

1. lance une capture et trace une zone : au relâché, elle reste où elle est, à sa taille, le reste
   de l'écran se voile, et les outils paraissent contre elle ;
2. prends une flèche (`F`), un rectangle (`R`), un texte (`T`), et pose-les dans la zone. Tire un
   coin de la zone sans changer d'outil : elle s'agrandit, tes annotations ne bougent pas ;
3. tiens `Espace` : les contrôles s'effacent, et reviennent quand tu lâches ;
4. `Entrée` : l'image est copiée, rangée, et l'écran est rendu. Colle-la ailleurs : elle n'a que la
   zone ;
5. recommence, annote, puis `Échap` : il te demande avant de perdre ce que tu as fait ;
6. recommence, puis l'épingle de la barre, ou `Ctrl+P` (`⌘P` sur le Mac) : l'image s'épingle
   exactement où elle était ;
7. trace une zone de toute la hauteur de l'écran : les outils sont dessus, en haut.

Essayé par Yves sur le Mac le 2026-12-19 (`4bc47c4`). **Jamais vu** : un vrai Hyprland, et un vrai
Windows. Sur le Mac, quitte d'abord la version d'essai qui tourne, par le menu de son icône : elles
ont toutes le même identifiant, et macOS peut ramener l'ancienne au lieu d'ouvrir la nouvelle.

**La capture sous Linux** ([issue #82](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/82)).
Sur la machine Omarchy, `linux/capture-craft`. Omarchy donne `Impr. écran` à son propre outil :
l'accueil le dit. Pour la donner à Capture-Craft, ajoute à `~/.config/hypr/bindings.lua` la ligne
`hl.unbind("PRINT")` : l'application la prend seule, sans être relancée. Puis :

0. dans les réglages, « Après la capture », coche « Montrer la vignette » à la place d'« Annoter
   sur l'écran » : les gestes qui suivent partent d'elle ;
1. `Impr. écran`, trace une zone : la vignette paraît dans un coin, le bureau reste clair, et la
   flèche du pointeur n'est pas dans l'image ;
2. recommence, avec `W` pour une fenêtre, `F` pour l'écran, `T` pour lire le texte, `C` pour la
   couleur sous le pointeur ;
3. colle l'image dans une application, et glisse la vignette dans un dossier ou un navigateur ;
4. épingle une capture : la molette change sa taille, `Alt` et la molette son opacité, les flèches
   la déplacent ;
5. clique sur l'icône, dans la barre : chaque capture s'y lance aussi ;
6. ouvre l'éditeur et lâche une image dessus.

Vu sur un Hyprland à part, avec les réglages d'Omarchy et deux écrans, par
`scripts/banc-linux/verifier.py`. Essayé par Yves sur t470 le 2026-12-19 : la capture d'une zone, la
vignette et l'icône de la barre marchent. **Jamais vu** : deux vrais écrans de densités différentes.

**L'éditeur et la sélection, à la manière de l'outil de capture d'Omarchy**
([issue #83](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/83)). À comparer avec
l'image de l'issue, sur le Mac, sur un PC et sous Linux :

1. ouvre `essai/capture.json` dans l'éditeur : les boutons sont séparés, sans bande derrière ;
   « Copier » est le seul plein, à la couleur d'accent de ton système ; un pointillé cerne
   l'image ; le nom et les dimensions sont dans une pastille, en bas ;
2. rétrécis la fenêtre jusqu'au bout : les outils se rangent dans un menu, rien ne se
   chevauche. Sur le Mac, regarde aussi la barre de titre, au-dessus des boutons ;
3. lance une capture : les modes sont en haut de l'écran, la consigne en bas. Trace une zone :
   la consigne s'efface, et la zone s'annote sur place quand tu lâches ;
4. relance une capture et appuie sur **L** : la dernière zone revient avec huit poignées.
   Tire un coin, puis un bord ; `Entrée` la prend.

La bibliothèque, les réglages et l'accueil n'ont pas changé. Sous Linux, la sélection se voit
sous Hyprland ; ailleurs, par `--factice`, sur deux écrans inventés.

**Recadrer une capture dans l'éditeur** (même issue) :

1. ouvre une capture annotée et appuie sur **X**, ou clique les deux équerres, au bout des
   outils : huit poignées entourent l'image ;
2. tire un bord, puis un coin : la part ôtée s'assombrit, et la taille se lit en bas. Glisse la
   zone par le milieu ; les flèches la déplacent d'un pixel ;
3. `Entrée`, ou la coche : la capture est recadrée. Pose une flèche, copie, colle ailleurs :
   l'image collée n'a que ce que tu as gardé ;
4. reprends **X** : l'image entière est encore là. Change la zone, puis `Échap` : elle revient à
   ce qu'elle était. « Garder toute l'image » ôte le recadrage ;
5. enregistre, rouvre depuis la bibliothèque : le recadrage est resté, et se modifie encore ;
6. avec un cadre : il entoure ce que tu as gardé, et disparaît pendant que tu recadres.

**Les dialogues de fichiers ne figent plus l'application** (A-23). Essayé sur le Mac le
2026-12-18. Reste Windows, sur un PC :

1. ouvre une capture dans l'éditeur, pose une annotation, puis `Ctrl+E` : le dialogue reste devant
   l'éditeur. Enregistre : l'export s'écrit ;
2. `Ctrl+O`, et sans répondre, lance une capture par ton raccourci : elle doit se faire. Reviens
   au dialogue, choisis une image : l'éditeur demande d'enregistrer, puis l'ouvre ;
3. sur une vignette, *Enregistrer sous…* (`Ctrl+S`) : le dialogue paraît devant elle, et la
   vignette ne se ferme pas pendant que tu choisis.

**Les fichiers s'écrivent jusqu'au disque** (A-24). Une coupure de courant juste après un
enregistrement ne laisse plus un fichier vide. Rien ne doit se voir : capture, annote,
enregistre comme d'habitude, et dis si la vignette ou l'enregistrement te paraît plus lent. Si
tu as un partage réseau, exporte une image dedans : elle doit s'y écrire.

**Une mise à jour coupée se retente dans l'heure**
([issue #28](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/28)). Avant, un
téléchargement coupé en route attendait le lendemain. Rien à faire pour l'essayer au
quotidien : si l'accueil dit un jour que la mise à jour a échoué, laisse l'application ouverte,
elle doit réessayer seule au bout d'une heure.

**Capturer Capture-Craft avec Capture-Craft**
([issue #78](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/78)). Sur le Mac et
sur le PC :

1. Ouvre une capture dans l'éditeur, puis lance le raccourci : `⇧⌘4` sur le Mac, `Impr. écran`
   sur le PC. L'éditeur doit être dans l'image figée.
2. Appuie sur **W**, ou Espace, et survole l'éditeur : il s'éclaire, avec le nom « Capture-Craft ». Clique :
   la capture est la fenêtre seule, coins et ombre compris.
3. Refais-le avec la bibliothèque, puis avec les réglages.
4. Laisse une vignette à l'écran et épingle une image, puis capture tout l'écran depuis le menu
   de l'icône. La vignette et l'épingle ne doivent pas y être ; l'éditeur, si.

Sur le Mac, c'est un changement : un éditeur resté ouvert devant ce que tu captures n'est plus
effacé de l'image. Dis si cela te gêne.

**L'image d'en-tête de l'article LinkedIn**
([issue #80](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/80)). La page
`docs/article-linkedin/a-copier.html` porte la nouvelle couverture : le titre, les deux
raccourcis, l'éditeur et `ccraft`. Dépose-la dans un article LinkedIn et regarde l'aperçu,
puis la carte dans le fil : rien ne doit y être coupé.

**La vidéo de présentation en anglais**
([issue #79](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/79)). Ouvre
`docs/presentation/presentation.en.mp4` : la voix, la fiche d’atelier et l’éditeur sont en
anglais. Écoute surtout la voix de synthèse, et dis si elle te convient. Pour la publier,
`docs/presentation/youtube.en.md` donne les textes à coller.

**Les captures de l'application pour le site**
([issue #78](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/78)). L'application n'a
pas changé. Six images — l'éditeur, la bibliothèque et les réglages, en français et en
anglais — sont dans `site/actifs/images/captures/`, à regarder depuis GitLab. Dis si ce
qu'elles montrent te convient pour le site et les articles : elles montrent l'allure de Linux,
et des captures inventées. `scripts/captures/README.md` dit comment les refaire.

**L'article LinkedIn se colle d'un bouton**
([issue #76](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/76)). Télécharge
`docs/article-linkedin/a-copier.html` depuis GitLab et ouvre-le dans le navigateur. Sur
LinkedIn, *Écrire un article*, puis suis les étapes de la page. Après chaque *Copier le
passage*, colle : les intertitres doivent arriver en titres, les listes en listes, le gras
en gras et les liens cliquables, sans `##` ni `**`, et sans retour à la ligne au milieu
d'une phrase. Essaie aussi *Copier l'image* puis un collage dans l'article : si LinkedIn ne
la prend pas, *Télécharger l'image* et son bouton image restent.

**Les styles de flèche de CleanShot**
([issue #75](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/75))

1. Ouvre `essai/capture.json` dans l’éditeur. La flèche rouge qui part de « Commande
   perdue » est du style **Courbe** : un arc, et une pointe ouverte en chevron. La bleue qui
   désigne « Relancer la commande » est **Élégante** : un fût qui s’affine jusqu’à presque
   rien, et une pointe aux ailes recourbées.
2. Choisis l’outil Flèche et ouvre son menu de style. La section *Style* propose
   **Classique**, puis les quatre styles de CleanShot : **Standard**, **Élégante** (Fancy),
   **Courbe** (Curved) et **Double**. Trace une flèche de chacun. Si tu as CleanShot sous la
   main, compare : le fût de Standard et d’Élégante, les ailes d’Élégante, le chevron de
   Courbe et de Double, à une taille fine comme à une grande.
3. Choisis une flèche déjà tracée, puis un autre style. Elle le prend en entier (profil,
   courbure, double pointe) et le menu le coche. `⌘Z` sur le Mac, `Ctrl+Z` sur le PC, le
   défait d’un seul coup.
4. Sous les styles, les bascules *Flèche courbe* et *Double pointe* restent : elles font une
   Standard courbe, ou une Élégante à deux pointes. Le menu ne coche alors aucun style, c’est
   voulu.
5. Copie ou exporte : l’image porte les flèches telles que l’éditeur les montre.
6. La *Pointe ouverte* de la 0.13 n’est plus proposée, le chevron la remplace. Un document
   qui l’emploie s’ouvre et se dessine comme avant.

Sur le Mac, le menu de style est celui du système : dis-moi si l’icône d’un style manque ou
se lit mal.

**Un thème avec ces styles** fait passer la configuration en version 10 : ton Capture-Craft
habituel la refuserait en entier, filigrane compris. Pour en enregistrer un, quitte-le et
lance celui-ci sur une configuration à part, comme pour le presse-papiers plus bas, avec un
autre dossier : `~/essai-styles-de-fleche` sur le Mac, `$HOME\essai-styles-de-fleche` sur
le PC.

## Améliorations précédentes

**Copier et fermer** ([issue #74](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/74)).
Sur la vignette, au survol et dans son menu au clic droit, et dans l’éditeur : l’image est
copiée, puis la vignette ou la vue se ferme. **Copier** les laisse ouvertes. Dans l’éditeur,
enregistre avant de copier et fermer si tu veux garder le document modifiable.

**La capture pour le presse-papiers seulement**
([issue #73](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/73)). ⌃ sous macOS,
Ctrl sous Windows, tenue au moment où la capture se prend : l'image est copiée, rien n'entre
dans la bibliothèque. Sa vignette propose de l'annoter ou de l'enregistrer, puis se ferme d'elle-même.

**Une configuration à part.** Changer le délai dans les réglages fait passer la configuration
en version 8 : ton Capture-Craft habituel la refuserait en entier, filigrane compris.
Quitte-le, puis lance celui-ci :

- **sur le Mac**, dans le Terminal, depuis le dossier de cette version dans Téléchargements —
  `capture-craft-` suivi du commit que dit « Construite depuis », en tête de ce fichier. Pas
  `capture-craft-*` : d'autres versions déposées y répondent aussi, et la première serait
  lancée sans un mot :

  ```sh
  mkdir -p ~/essai-presse-papiers
  CAPTURE_CRAFT_CONFIGURATION=~/essai-presse-papiers/configuration.json \
    ./Capture-Craft.app/Contents/MacOS/capture-craft
  ```

- **sur le PC**, dans PowerShell, depuis le dossier de cette version testable :

  ```powershell
  New-Item -ItemType Directory -Force $HOME\essai-presse-papiers
  $env:CAPTURE_CRAFT_CONFIGURATION = "$HOME\essai-presse-papiers\configuration.json"
  & .\windows\capture-craft.exe
  ```

Garde ouverte une application où coller une image, une note ou un message, et
la fenêtre de la bibliothèque, pour voir que rien n'y entre. Puis :

- **la consigne** : `⇧⌘4` ou `Impr. écran`. La barre du haut dit « ⌃ : presse-papiers seul »
  sur le Mac, « Ctrl : presse-papiers seul » sur le PC ;
- **une zone** : trace-la, et tiens ⌃ ou Ctrl avant de relâcher. L'étiquette de la taille
  ajoute « Presse-papiers seulement ». Relâche : la vignette dit « Copiée, pas enregistrée »,
  un fil se vide au bas de l'image, et elle se ferme au bout de 5 secondes. Sans
  cliquer nulle part, colle (`⌘V`, `Ctrl+V`) dans ton application : l'image y est. La
  bibliothèque n'a rien reçu ;
- **le clavier reste où il était** : juste après la capture, la frappe va encore à ton
  application, pas à Capture-Craft. Sur le PC surtout, dis-moi si ce n'est pas le cas ;
- **le survol** : refais-en une, et pose le pointeur sur la vignette. *Annoter* et
  *Enregistrer* paraissent, et le fil reste plein tant que tu y es. Retire le pointeur : les
  5 secondes repartent. Sur le Mac surtout, dis-moi si les boutons ne paraissent pas au
  survol ;
- **annoter** : *Annoter* ouvre l'éditeur. La barre d'état dit « Presse-papiers seulement ».
  Pose une flèche, puis ferme l'éditeur : aucune question. Colle : c'est l'image fléchée. La
  bibliothèque n'a toujours rien ;
- **enregistrer depuis l'éditeur** : une autre capture, *Annoter*, une flèche, puis `⌘S` ou
  `Ctrl+S` : elle entre dans la bibliothèque, au nom de l'application capturée, sans dialogue.
  La fermer ne demande plus rien ;
- **enregistrer depuis la vignette** : une autre capture, survole, *Enregistrer*. La vignette
  dit « Enregistrée », suivi du nom de l'image, perd son fil, et devient une vignette ordinaire :
  elle se glisse et s'épingle, et ne se ferme plus seule ;
- **une fenêtre, un écran** : `Espace` puis un clic sur une fenêtre, `F` puis un clic sur un
  écran, chaque fois ⌃ ou Ctrl tenue : même vignette, rien dans la bibliothèque. Sans ⌃ ni Ctrl, une
  capture entre dans la bibliothèque comme avant ;
- **le délai** : *Paramètres… › Vignette › Presse-papiers seul*, mets 15 s : la vignette suivante
  reste 15 secondes. Le fichier :

  ```sh
  cat ~/essai-presse-papiers/configuration.json
  ```

  ```powershell
  Get-Content $HOME\essai-presse-papiers\configuration.json
  ```

  `"version": 8`, et `"delai_du_presse_papiers": 15` sous `"vignette"`. Remets 5 s : le
  champ disparaît, et la version redescend ;
- **après la fermeture** : une capture ⌃ ou Ctrl tenue, laisse la vignette se fermer, puis
  quitte Capture-Craft depuis son icône. Colle : dis-moi si l'image est encore là.

**La mise en ligne sur YouTube** ([issue #72](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/72))
est dans `docs/presentation/youtube.md` : titre, description, tags, réglages, sous-titres,
écran de fin, commentaire épinglé et post d'annonce, dans l'ordre de YouTube Studio. Sur le
Mac ou le PC, mets la vidéo en ligne en *Non répertoriée* en suivant la page, puis regarde
sur la page de la vidéo : les trois chapitres sous le lecteur, les sous-titres français dans
la roue dentée, les liens de la description cliquables.

**L'article LinkedIn** ([issue #71](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/71))
est dans `docs/article-linkedin/` de la demande de fusion : `article.md` et ses six images,
et `README.md`, qui dit comment le publier et donne la publication qui le partage. Sur le
Mac ou le PC, lis `article.md` dans GitLab, qui en montre les images à leur place.
Vérifie que chaque fait te ressemble, en particulier le passage sur Lineside, et ouvre les
liens du site depuis l'article.

**La vidéo de présentation** dure 49 secondes. Sur le Mac ou le PC, ouvre le MP4 de
`docs/presentation/` depuis la demande de fusion liée à [l’issue #70](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/70).
Vers 20 secondes, regarde l’adresse disparaître sous la mosaïque. Vers 37 secondes,
retrouve la même mosaïque et la flèche dans l’image collée. Pour un essai sans le son,
charge `presentation.fr.srt` dans le lecteur.

**Les thèmes et l'ombre** (issue #64). Chaque outil de l'éditeur garde son style — la
couleur de la flèche ne va plus au rectangle —, et un thème, le style de chaque outil sous un
nom, se rappelle d'un geste. L'ombre se pose sous la flèche, le trait, le rectangle,
l'ellipse, le crayon, le texte, l'étape et le tampon, plus seulement sous la bulle. À essayer
sur le z4 ou le xps, avec `windows\capture-craft.exe`.

**Une configuration à part.** Un thème enregistré fait passer la configuration en version 7 :
ton Capture-Craft habituel la refuserait en entier, filigrane compris. Et une capture
enregistrée avec une ombre passe en version 7 : il ne la rouvrirait pas. Quitte-le, puis, en
PowerShell, depuis le dossier de cette version testable :

```powershell
New-Item -ItemType Directory -Force $HOME\essai-themes
Copy-Item windows\capture-craft.exe $HOME\essai-themes
$env:CAPTURE_CRAFT_CONFIGURATION = "$HOME\essai-themes\configuration.json"
& $HOME\essai-themes\capture-craft.exe
```

Puis, sur une capture dont tu n'as pas besoin :

- **chaque outil garde son style** : flèche en bleu, puis le rectangle — il est rouge —, puis
  la flèche à nouveau : elle est restée bleue ;
- **la sélection** : choisis une flèche et un rectangle, prends le vert. Les deux passent au
  vert, et l'outil rectangle aussi, pas seulement celui que tu as en main ;
- **un thème** : le menu *Thème* — la palette, juste après les outils — › *Nouveau thème…*.
  Tape « Notice », Entrée : « Thème « Notice » enregistré. » Rouvre *Nouveau thème…*, tape
  « notice » : le dialogue dit que le nom est pris, et *Créer* s'éteint ; `Échap`. La flèche
  en vert : *Enregistrer dans « Notice »* s'allume, il était éteint ;
- **en changer** : *Capture-Craft* dans le menu *Thème* : la flèche redevient rouge. Choisis
  des annotations, puis *Notice* : elles prennent son style, et un seul `Ctrl+Z` le leur
  retire. Un masque choisi avec elles ne change pas ;
- **l'ombre** : la flèche, menu *Style* › *Ombre portée* : une ombre douce, tombée vers le bas.
  Même chose sur un texte sans fond — l'ombre est sous les lettres —, une étape, un tampon.
  Rien de tel dans le menu du surligneur, du masque, du projecteur ou de la loupe ;
- **les réglages** : *Paramètres… › Thèmes*, l'éditeur ouvert à côté. Renomme « Notice » en
  « Manuel » : le menu *Thème* de l'éditeur suit, la coche aussi. *Retirer* : l'éditeur revient à
  *Capture-Craft*. Un nom déjà pris est dit sous le champ ;
- **la barre** : sur le xps, si son écran est à 150 %, choisis une étape numérotée : la barre
  tient sur une rangée, aucun outil ne se replie ;
- **le fichier** : les thèmes, tels qu'ils sont écrits :

  ```powershell
  Get-Content $HOME\essai-themes\configuration.json
  ```

  `"version": 7`, un objet par thème sous `"themes"`, et `"theme"`, celui où s'ouvre
  l'éditeur.

Ce qu'il faut me rendre : ce qui t'a surpris, et si un thème t'a manqué en vrai — sur quel
manuel, avec quelle charte. Le Mac n'a pas eu d'écran : son menu *Thème* natif n'a été vu que
par ses tests.

**Le masquage assisté** (issue #62). Avec l'outil masque, un bouton lit l'image et propose les
zones à masquer : courriels, adresses IP, jetons et mots de passe, numéros. Rien n'est masqué
avant que tu coches. À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe` :

- **l'image nue** : à côté de son `capture.json`, `capture.png` s'ouvre comme le document, ses
  masques compris. Copie-la seule ailleurs, dans PowerShell, sur le z4 ou le xps, depuis le
  dossier de cette version testable :

  ```powershell
  Copy-Item essai\capture.png "$env:TEMP\capture-nue.png"
  ```

  Dans l'éditeur, `Ctrl+O`, ouvre `capture-nue.png` dans `%TEMP%` (tape `%TEMP%` dans la barre
  d'adresse du dialogue). Prends l'outil masque, **M**. Au bout de la barre, un bouton nouveau — une ligne de texte dont un mot est
  sous une mosaïque, une étincelle au-dessus ; sa bulle dit *Masquage assisté*. Clique : un
  panneau s'ouvre à droite, *Lecture de l'image…*, puis « 3 zones proposées » —
  `10.20.30.40:5432` sous *Adresses IP*, `exploitation@exemple.test` sous *Courriels*,
  `sk_test_4f9a2c7e1b5d` sous *Jetons et mots de passe*. Sur la capture, trois zones bordées
  de tirets, et **rien de masqué**. Rien d'autre ne doit venir : ni les dates et les heures,
  ni la version 3.4.1, ni « 2 400 ms », ni « n° 48213 ». La lecture de Windows n'est pas celle
  du Mac, où ces trois-là ont été vus : si un secret manque ou si autre chose s'ajoute,
  dis-moi lequel ;
- **cocher** : coche le courriel dans la liste, puis clique dans la zone de l'IP, sur la
  capture : elle se remplit. Survole une ligne de la liste : sa zone se détache d'un liseré
  blanc. La case d'un genre coche ou décoche toutes ses zones ;
- **masquer** : choisis *Aplat noir*, puis *Masquer 2 zones*. Deux aplats paraissent, le
  bandeau dit « 2 masques posés — Annuler les retire… », et le jeton reste seul dans la liste.
  Les aplats couvrent-ils **tout** le courriel et toute l'adresse, sans mordre sur « alerte
  envoyée à » ni sur « base » plus que de quelques pixels ? `Ctrl+Z` : les deux partent
  ensemble, et leurs zones reviennent dans la liste, décochées ; `Ctrl+Y` : les aplats
  reviennent, et les zones repartent. Chacun se choisit, se déplace et se supprime comme un
  masque tracé à la main ;
- **le document de l'essai** : ouvre `essai\capture.json`, qui masque déjà les trois secrets
  à la main, et clique le bouton : « Aucune zone proposée ; 3 déjà sous un masque » ;
- **une vraie capture** : un terminal, les réglages réseau, un mail avec une adresse et un
  numéro de téléphone. Ce qui est proposé à tort m'intéresse, ce qui manque plus encore ;
- **ce que rien ne dit** : nulle part « tout est masqué » — le panneau rappelle toujours que
  la lecture ne voit pas tout.

Vu sous Linux, sur un écran virtuel : le bouton qui dit dans sa bulle, puis dans le panneau,
qu'il n'y a pas de lecture du texte ; puis, la lecture simulée le temps d'un essai, la liste,
les cases, le clic sur une zone, un lot masqué, annulé et rétabli. Vu sur le Mac, par ses
essais natifs : Vision sur `capture.png` propose les trois secrets et rien d'autre, chacun
reconnu sous les masques de `capture.json`. **Jamais vu** : l'application sur le PC, et les
mots que rend la lecture de Windows — contrôlés en types seulement.

**Les projets** (issue #68). La bibliothèque range aussi par projet : un dossier par projet
dans `Images\Capture-Craft`, à côté des mois, qui ne contient que des images aplaties. Les
originaux et les documents restent dans le dossier caché `.originaux` : copier ou compresser
le dossier d'un projet pour le remettre à un client n'emporte rien d'autre que les images.

**Avant d'essayer** : choisir un projet écrit la configuration en version 7, que la 0.10.0
installée **refuse en entier, filigrane compris** — elle le dit à l'accueil. Avant de revenir
à la version installée, choisis *Sans projet* dans le menu de l'icône de l'essai : la
configuration redevient lisible. La 0.10.0 ne voit pas les captures des projets ; elles ne
craignent rien, elle les ignore.

À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe` :

- **le menu de l'icône** : *Projet : aucun ▸* montre *Sans projet*, coché, puis *Nouveau
  projet…*. Choisis *Nouveau projet…* : la fenêtre de la bibliothèque s'ouvre, un champ *Nom
  du projet* en bas de la colonne de gauche, le curseur dedans. Tape « Client A », `Entrée` ;
- **la colonne** : « Client A » y est, avec un point de couleur — les nouvelles captures y
  vont — et la grille est vide, qui le dit. Le pied de la colonne dit « Nouvelles captures :
  Client A ». Rouvre le menu de l'icône : il s'appelle *Projet : Client A*, et « Client A »
  y est coché ;
- **une capture** : `Impr. écran`, une zone. Dans l'Explorateur, elle est dans
  `Images\Capture-Craft\Client A\2026-12\`, **seule** : ni `.json` ni original à côté,
  même avec les fichiers cachés affichés. Dans la fenêtre, elle est dans « Client A », dans
  *Toutes les captures*, et pas dans *Sans projet* ;
- **déplacer** : clic droit sur une ancienne capture, *Déplacer vers ▸ Client A*. Elle quitte
  *Sans projet*, entre dans « Client A » ; ouvre-la dans l'éditeur : ses annotations sont
  là, modifiables. Dans l'Explorateur, fichiers cachés affichés, `.originaux\Client A\<mois>\`
  a ses deux PNG, son `.json` et son `.txt` — le texte lu (issue #63) —, et il n'en reste rien
  sous `.originaux\<mois>\`. Cherche dans la fenêtre un mot que l'image montre : elle répond,
  sans que le compte « texte de N à lire » remonte. *Déplacer vers ▸ Sans projet* la remet ;
- **la capture ouverte dans l'éditeur** : ouvre une capture dans l'éditeur, puis, dans la
  fenêtre, essaie de la déplacer : le bandeau refuse, et dit pourquoi. Ferme-la dans
  l'éditeur : le déplacement passe ;
- **changer de projet** : dans le menu de l'icône, *Sans projet*, puis une capture : elle va
  dans le mois de la racine, comme avant. Dans la fenêtre, choisis « Client A » dans la
  colonne : le bouton *Y ranger les nouvelles captures* le refait ;
- **un nom refusé** : *Nouveau projet* (le `+` de la colonne), « 2026-11 » puis `Entrée` : le
  bandeau refuse un nom en forme de mois, et le champ garde ce que tu as tapé ; `Échap` le
  ferme. « con » est refusé aussi : Windows réserve ce nom ;
- **un projet renommé dans l'Explorateur** : renomme `Client A` en `Client Z`. Reviens dans la
  fenêtre : « Client Z » y est, ses captures s'ouvrent, mais sans leurs annotations, et
  l'avis en tête parle d'originaux sans image — restés sous l'ancien nom. *Restaurer les
  images* refait « Client A » et ses images annotées, à côté de « Client Z », qui garde ses
  copies sans annotations. C'est le prix connu de l'ADR 0045 : dis-moi s'il est trop cher.

Vu sous Linux : les tests — la bibliothèque, la configuration, la fenêtre et le menu, sans
écran. **Jamais vu** : tout le reste, sur le PC — la colonne dessinée, le champ du nom, le
sous-menu coché de la zone de notification, l'Explorateur.

**La sélection : l'écran entier, la dernière zone, le carré, les proportions** (issue #59).
La barre en bas de la sélection montre maintenant quatre modes, chacun avec sa lettre —
*Zone*, *Fenêtre* `W`, *Écran* `F`, *Texte* `T` —, puis le bouton des proportions, *Libre* ˄.
**F ne mène plus à la fenêtre** : c'est l'écran entier. La fenêtre se prend par `Espace`,
comme avant, ou `W`. Une règle : ce que la souris pose part au relâché, ce que le clavier pose
attend `Entrée`.

À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe`, au clavier AZERTY
belge. `Impr. écran` ouvre la sélection :

- **l'écran entier** : `F`. L'écran sous le pointeur s'éclaire, avec son nom et sa taille ; un
  clic le capture tout entier. `Entrée`, au lieu du clic, prend celui du pointeur. Avec un
  écran externe sur le xps : passe de l'un à l'autre, l'éclairage suit ; capture l'externe ;
- **la fenêtre** : `W`, puis `Espace` : les deux passent en mode fenêtre et la même touche
  ramène à la zone. `F` ne doit plus y mener ;
- **un carré** : en mode zone, tiens `⇧` pendant le tracé. La zone reste carrée, dans les
  quatre directions ; la capture rangée a deux côtés égaux. En mode texte (`T`), `⇧` garde son
  sens : tenue au relâché, le texte tient sur une ligne ;
- **la dernière zone** : relance `Impr. écran` et tape `L`. La zone de la capture précédente
  revient, entourée, et la consigne parle des flèches. `→` la déplace d'un pixel, `⇧+↓` de dix ;
  tiens une flèche : elle doit glisser sans à-coups. `Entrée` la capture. Recommence : un clic
  dedans la capture aussi ; un glisser dedans la déplace, puis la capture au relâché ; un
  tracé ailleurs la remplace. Juste après le lancement de Capture-Craft, `L` dit qu'il n'y a
  pas encore de zone à reprendre ;
- **les proportions** : un clic sur *Libre* ˄ ouvre le menu — *Libre*, 1:1, 4:3, 3:2, 16:10,
  16:9, et deux champs, largeur × hauteur, avec *Imposer*. Choisis 16:9 et trace : la zone
  garde le rapport, même contre le bord de l'écran. Tape 800 et 600, puis `Entrée` : une zone
  de 800 × 600 suit le pointeur, un clic la capture. Tape une taille plus grande que l'écran :
  la zone est rognée, et son étiquette dit que l'écran est plus petit. `Échap`, menu ouvert, le
  ferme sans annuler la capture. La capture suivante garde le rapport ou la taille ; *Libre* le
  retire ;
- **le clavier sur deux écrans**, avec l'écran externe : pose la dernière zone par `L` sur un
  écran, puis passe le pointeur sur l'autre et tape `Entrée` : c'est la zone posée qui doit
  partir, de son écran.

Dis-moi si une lettre ne répond pas, ou en tape une autre, et si les flèches tenues se
répètent.

Vu sous Linux : les tests, et l'application sur deux écrans simulés (Xvfb) — la barre en
français et en anglais, `F` puis un clic sur le second écran (1600 × 1200 à la densité 2), un
carré de 200 × 200, `L` puis `⇧+↓`, `→` et `Entrée`, 16:9, une taille de 320 × 240 imposée.
**Jamais vu** : Windows et macOS, un vrai clavier AZERTY, la répétition des flèches, deux
vrais écrans.

**Le zoom et le défilement de l'éditeur** (issue #56). La toile montrait toujours l'image
entière : une grande capture s'y voyait réduite, et un masque pouvait laisser dépasser un bord
de lettre sans que rien ne le montre. À essayer sur le z4 ou le xps, avec
`windows\capture-craft.exe` : ouvre `essai\capture.png` dans l'éditeur (`Ctrl+O`), ou mieux,
une capture de tout l'écran (`Impr. écran`, puis *Annoter*). La barre d'état, en bas à droite,
dit à quelle échelle elle est montrée — « 62 % », par exemple.

- **`Ctrl` et la molette**, la souris sur l'image : elle grandit ou rapetisse **autour du
  pointeur** — le mot qu'il désigne reste sous lui. Sur le pavé tactile du xps, **le
  pincement** fait de même ;
- **au clavier**, `Ctrl+=` — la touche `=` en bas à droite, à côté de `:` — et `Ctrl+-` — la
  dernière de la rangée des chiffres —, sans Maj : 50 %, 67 %, 100 %, 150 %, 200 %… jusqu'à
  3 200 %. Toute l'interface, elle, **garde sa taille** : avant, ces touches agrandissaient les
  boutons et les textes de toutes les fenêtres. `Ctrl+0` ne fait plus rien ;
- **un clic sur le pourcentage** ouvre un menu : *Ajuster* — l'image entière, comme avant —,
  *100 %* — un pixel de l'image sur un pixel de l'écran —, *Zoom avant*, *Zoom arrière* ;
- **zoomée, l'image défile** : la molette en hauteur, `Maj` et la molette en largeur, deux
  doigts sur le pavé tactile dans tous les sens. Elle ne se décolle jamais d'un bord ;
- **Espace tenu**, le pointeur devient une main : un glisser déplace l'image, et **ne trace
  rien**, même avec la flèche ou le masque en main. Lâche Espace avant le bouton : le glisser
  va jusqu'au bout. Pendant la saisie d'un texte, Espace écrit une espace ;
- **de près**, à 800 % sur un texte masqué : les pixels sont des carrés nets, pas un flou. On
  voit si un bord de lettre dépasse du masque ;
- **les tracés à toute échelle** : zoomé à 400 %, trace une flèche, un rectangle, un masque ;
  choisis-les, tire leurs poignées, tourne-les. Avec *Grille* et *Aimant* dans la barre d'état,
  la grille reste sur les bords des pixels, et ce que tu poses s'y aimante. Les *Règles*
  suivent le zoom. Un texte posé zoomé garde son champ de saisie dessous ;
- **la fenêtre** : agrandis-la ou réduis-la. Ajustée, l'image suit ; zoomée, elle garde son
  échelle ;
- **accoler**, zoomé : lâche une autre capture près d'un bord de ce que tu vois de l'image.
  Elle s'accole de ce côté, et la toile remontre l'image entière.

Vu sous Linux : les tests, dont ceux qui font passer le clavier, le pincement, la molette et
Espace par l'éditeur ; et sur un écran virtuel du P720, clavier américain, le menu du
pourcentage, `Ctrl+=`, `Ctrl` et la molette autour d'un mot, la main, la grille à 800 %.
**Jamais vu** : tout le reste, sur le PC — `Ctrl+=` et `Ctrl+-` sur le clavier belge, le
pincement du xps, la molette d'une vraie souris, le curseur de la main.

**Exporter un mode opératoire** (issue #67). Plusieurs captures se choisissent à la fois dans
la bibliothèque, et sortent en un dossier : `README.md`, puis l'image de chaque étape à côté.
À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe`. Fais trois ou quatre
captures, `Impr. écran`, dont une où tu poses un masque dans l'éditeur, puis ouvre la
bibliothèque :

- **choisir** : un clic sur une capture, puis `Ctrl` et un clic sur deux autres. La barre du bas
  dit « 3 captures choisies » ; la corbeille, le crayon et *Copier* sont grisés. `Ctrl` et un
  clic sur l'une d'elles la retire. Un clic, puis `Maj` et un clic plus loin : toutes celles
  d'entre deux. `Ctrl+A` : toutes celles que montre la grille ;
- **ouvrir le dialogue** : le bouton à la flèche qui sort d'une boîte, dans la barre, ou un
  clic droit sur l'une des captures choisies — le menu n'a alors que *Exporter un mode
  opératoire…*. Les étapes vont de la plus ancienne à la plus récente, chacune avec son
  aperçu ;
- **légender** : tape un titre, puis dans une légende `1. Ouvre <Réglages>`, `Entrée`, puis
  `*valide*`. `↑`, `↓` et `✕` changent l'ordre et retirent ; la légende suit son étape.
  `Échap` et un clic à côté ne ferment **pas** le dialogue ; `Suppr` dans une légende efface
  une lettre, jamais une capture ;
- **exporter** : *Exporter…*, choisis tes Documents. L'Explorateur s'ouvre sur le dossier
  neuf, au nom du titre, `README.md` choisi. Il contient `README.md`, `01.png`, `02.png`… :
  ouvre l'image de la capture masquée, le masque y est ; si le filigrane est réglé pour
  l'enregistrement, il est sur chaque image. Exporte une seconde fois sous le même titre :
  le dossier s'appelle « Titre 2 », le premier n'a pas bougé ;
- **lire** : ouvre `README.md` dans un lecteur de Markdown — l'aperçu de VS Code,
  `Ctrl+K V`, ou déposé dans une issue de GitLab. La légende paraît **telle que tu l'as
  tapée** : `1. Ouvre <Réglages>` sur une ligne, `*valide*` avec ses étoiles, sur la
  suivante ; les images dans l'ordre.

Vu sous Linux : les tests, et le dialogue sur un écran virtuel. **Jamais vu** : l'export de
bout en bout dans l'application, et tout sur le PC — `Ctrl` et un clic, le sélecteur de
dossier, l'Explorateur.

**Chercher dans le texte des captures** (issue #63). La recherche de la bibliothèque trouve
une capture par ce que l'image montre, plus seulement par son application, sa fenêtre ou sa
date. Le texte se lit une fois, en tâche de fond, la capture la plus récente d'abord ; les
anciennes suivent, à mi-vitesse. À essayer sur le z4 ou le xps, avec
`windows\capture-craft.exe` :

- **l'arriéré** : lance cette version sur ta bibliothèque de tous les jours. Ouvre la
  bibliothèque, cherche un mot que tu sais dans une capture ancienne. Au début, le bas de la
  fenêtre dit « texte de N à lire », et N baisse. Si rien ne répond, la fenêtre dit combien
  de captures restent à lire. Dis-moi le temps qu'il a fallu pour tout lire, et combien de
  captures tu as : ce temps n'a jamais été mesuré ;
- **une capture neuve** : ouvre le Bloc-notes, écris « girafe orange 4217 », capture la
  fenêtre (`Impr. écran`). Tout de suite, dans la bibliothèque, cherche `girafe` puis
  `ORANGE 4217` : la capture répond en quelques secondes. Même recherche dans le tiroir de
  l'éditeur (`Ctrl+F`) ;
- **un masque** : masque « 4217 » dans l'éditeur, enregistre. `4217` trouve encore la capture,
  parce que le texte est celui de l'original. La vignette de la bibliothèque, elle, montre le
  masque, et aucun extrait du texte n'est affiché ;
- **un assemblage** : accole à cette capture une autre qui montre « zèbre », enregistre. En
  quelques secondes, `zebre` la trouve ;
- **une langue absente** : dans *Paramètres… › Texte reconnu*, choisis une langue dont Windows
  n'a pas la reconnaissance, puis capture. La bibliothèque dit en tête « Le texte des images
  ne se lit pas — … », avec la raison de Windows. Remets *Automatique*, capture encore :
  l'avis s'en va ;
- **le fichier** : dans PowerShell, sur le z4 ou le xps, le texte de la dernière capture :

  ```powershell
  $originaux = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Capture-Craft\.originaux'
  Get-ChildItem $originaux -Recurse -Filter *.txt | Sort-Object LastWriteTime | Select-Object -Last 1 | Get-Content
  ```

  La première ligne commence par `capture-craft/texte 1 sha256=`, et le texte suit ;
- **la corbeille** : jette une capture depuis la fenêtre de la bibliothèque. Dans la Corbeille
  de Windows, quatre fichiers de même nom : les deux PNG, le `.json` et le `.txt`.

Vu sous Linux : les tests, avec un moteur d'essai. **Jamais vu** : `Windows.Media.Ocr` sur une
vraie bibliothèque, sa durée, et la machine pendant qu'il lit l'arriéré.

**La signature sous Windows** (issue #58). Rien à essayer dans cette version-ci : les
exécutables d'une version testable ne sont pas signés, et ne le seront pas. Seule une version
publiée se signe, au nom d'Yves Godart. Le pipeline de cette demande de fusion a signé une
copie de l'archive d'un certificat jetable, pour éprouver le chemin. L'essai viendra avec la
première version publiée après le certificat
([Signer sous Windows](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/publier-une-version.md#signer-sous-windows)).
Sur le z4 ou le xps, `Get-AuthenticodeSignature` doit dire `Valid` et `CN=Yves Godart`. Puis
le premier lancement, sur un poste géré aussi : dis-moi si SmartScreen avertit encore, et
quels boutons il propose.

**La couleur sous le pointeur** (issue #66). Dans la sélection, la loupe cerne un pixel et
écrit sa couleur dessous, `#rrvvbb` ; `C` la copie, sans rien capturer. À essayer sur le PC,
le z4 ou le xps, avec `windows\capture-craft.exe` :

- **une couleur connue** : ouvre Paint, prends le rouge de sa palette et peins un trait épais.
  `Impr. écran`, la souris sur le trait : la bande sous la loupe dit **`#ed1c24`**. Appuie
  sur `C` : la sélection se ferme, et rien n'entre dans la bibliothèque. Paint doit revenir
  devant ; dis-moi s'il ne revient pas. Colle dans le Bloc-notes : `#ed1c24`. Si tu lis une
  autre valeur, dis-la-moi, et dis-moi si le HDR est allumé sur cet écran (*Paramètres ›
  Système › Écran*) ;
- **le pixel cerné** : la loupe avance d'un pixel entier, et le petit carré au milieu, là où
  s'arrête la croix rouge, est le pixel copié. Approche-toi d'un filet d'un pixel — le bord
  d'une fenêtre — : quand le carré est à côté du filet, c'est la couleur d'à côté qui s'écrit ;
- **sans loupe, rien** : passe en mode fenêtre, `W`, puis `C` — rien ne se passe, la
  sélection reste ouverte ; de même en mode écran, `F`. Sur la barre des modes non plus. `Ctrl+C` ne copie rien ;
- **depuis l'accueil** : *Capture-Craft…* dans le menu de l'icône, *Capturer une zone*, puis
  `C` sur une couleur : l'accueil revient et dit « Couleur copiée : #… » ;
- **deux écrans**, si le xps a un écran externe à une autre mise à l'échelle : la couleur
  sur chacun. Une ligne fine d'un pixel doit s'y lire comme sur l'écran du xps ;
- **le bas de l'écran** : la loupe et sa bande passent au-dessus du pointeur près du bord bas,
  et restent entières ; près de la barre des modes, la bande se lit par-dessus elle.

**Ctrl+Q ne ferme plus de fenêtre** (issue #65). Il fermait celle qui avait le clavier :
l'éditeur, sans rien demander si le document était enregistré. À essayer sur le PC, le z4 ou
le xps, avec `windows\capture-craft.exe` :

- **l'éditeur** : ouvre une capture, enregistre (`Ctrl+S`), puis `Ctrl+Q` : l'éditeur reste
  ouvert. Fais de même dans la bibliothèque et dans *Paramètres…* : rien ne se ferme ;
- **les fermetures qui restent** : `Alt+F4` ou la case ✕ ferment l'éditeur, qui demande
  d'enregistrer si le document a changé ; *Quitter Capture-Craft*, dans le menu de l'icône,
  quitte.

Vu sous Linux : le test, rouge tant que le raccourci d'egui reste, vert sans lui. **Jamais
vu** : Windows.

**La version d'essai a son propre nom sur le Mac** (issue #69). Elle s'appelle « Capture-Craft
essai » et n'enlève plus l'autorisation d'enregistrer l'écran à la version installée dans
`/Applications`. Rien à essayer : l'issue est fermée sur ce qui a été vu sans l'écran du Mac
(A-45). Les essais plus anciens, dans `~/Downloads/capture-craft-…`, portent encore l'ancien
identifiant : ne les autorise pas.

**La vignette : enregistrer sous, rouvrir, clic droit** (issue #60). À essayer sur le PC, le
z4 ou le xps, avec `windows\capture-craft.exe`. Fais deux ou trois captures, `Impr. écran` :

- **Enregistrer sous…** : la souris sur la plus récente, `Ctrl+S`. Le dialogue de Windows
  s'ouvre, le nom de la capture déjà écrit (« 2026-12-01 14.02.11 Code.png »). Choisis le
  Bureau : la carte dit « Enregistrée : … ». Ouvre le fichier : c'est l'image de la vignette,
  annotations comprises. Annote une capture dans l'éditeur, enregistre, puis `Ctrl+S` sur sa
  carte : le fichier écrit porte l'annotation. Dis-moi si le dialogue paraît **devant** les
  vignettes et l'application où tu étais ;
- **le clic droit** : sur l'image d'une carte, puis sur son bouton *Copier* — les deux ouvrent
  le menu de Windows : *Copier (Ctrl+C)*, *Enregistrer sous… (Ctrl+S)*, *Annoter*, *Épingler*,
  *Fermer (Échap)*, et *Tout fermer* s'il y a plusieurs cartes. Choisis chacune sur une carte
  qui **n'est pas** la plus récente : c'est elle qui est copiée, annotée, épinglée, fermée. Sur
  la carte d'une zone lue en mode *Texte*, le menu a *Copier* et *Sur une ligne* ;
- **rouvrir** : ferme une carte par sa croix, puis une autre par `Échap`. Le menu de l'icône
  a *Rouvrir la dernière vignette fermée* — grisé avant la première fermeture. Choisis-le deux
  fois : la carte d'`Échap` revient d'abord, puis l'autre, chacune en bas de la pile. Fais
  *Tout fermer* sur trois cartes : trois *Rouvrir* les ramènent, la plus récente d'abord ;
- **à l'accueil** : *Capture-Craft…* dans le menu de l'icône. Après une fermeture, une ligne
  dit « Vignette fermée : 1 déc. · 14:02 — Code », et son bouton *Rouvrir* la ramène ;
- **une capture jetée** : ferme une carte, jette sa capture dans la bibliothèque, puis
  *Rouvrir* : l'accueil dit que la vignette ne se rouvre pas, et pourquoi ;
- **un écran débranché**, si le xps a un écran externe : capture sur l'écran externe, ferme
  la carte, débranche l'écran, puis *Rouvrir* : la carte doit paraître **sur l'écran du xps**,
  là où Windows la pose — pas forcément dans le coin de la pile. Si rien ne paraît, dis-le :
  c'est la panne que cet essai cherche.

Vu sous Linux : les tests. **Jamais vu** : tout le reste, sur le PC — le menu du clic droit, le
dialogue, `Ctrl+S`, la liste des écrans branchés.

**Le menu de l'icône** (issue #61). Il ne capturait qu'une zone. Il capture maintenant une
zone, une fenêtre, l'écran entier ou du texte, et lance chaque préréglage. *Copier une capture
récente* montre les cinq dernières ; un clic en copie une, comme *Copier* de la bibliothèque.
Un raccourci n'est affiché à droite d'une entrée que s'il marche.

À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe`. Le menu s'ouvre d'un
clic sur l'icône de Capture-Craft dans la zone de notification — sous la flèche `^` si elle
y est cachée :

- **les quatre captures** : *Capturer une fenêtre* ouvre la sélection en mode fenêtre, *Capturer
  du texte* en mode texte. *Capturer l'écran entier* range tout l'écran principal, sans
  sélection. Dans les trois cas, **le menu ne doit pas être dans l'image** : regarde la
  vignette, ou ouvre la capture dans l'éditeur ;
- **le raccourci affiché** : *Capturer une zone* porte `Impr. écran`, aligné à droite ;
- **les préréglages** : dans *Paramètres…*, fais-en deux — « Zone puis copier » sur
  `Ctrl+Maj+C`, *Copier l'image* seule, et « Fenêtre puis éditeur », sans raccourci, en mode
  *Fenêtre*, *Ouvrir dans l'éditeur* seule. Rouvre le menu : les deux y sont, dans cet ordre,
  `Ctrl+Maj+C` à droite du premier, rien à droite du second. Choisis « Fenêtre puis éditeur » :
  la sélection s'ouvre en mode fenêtre, puis l'éditeur. Supprime-le dans *Paramètres…* : il
  quitte le menu ;
- **un raccourci qui ne marche pas** : si une autre application garde `Ctrl+Maj+C`, l'accueil
  le dit, et l'entrée du menu reste, sans raccourci ;
- **les captures récentes** : après quelques captures, *Copier une capture récente ▸* montre
  les cinq dernières, la plus récente en haut : « 1 déc. · 14:02 — Code ». Choisis-en une,
  puis colle (`Ctrl+V`) dans Paint ou une conversation : c'est elle, avec ses annotations s'il
  y en a. Dis-moi si `Ctrl+V` colle directement dans l'application où tu étais, ou s'il faut
  d'abord la recliquer ;
- **une capture jetée** : jette la plus récente dans la bibliothèque, ferme celle-ci, rouvre
  le menu : elle n'y est plus. Sans aucune capture, la ligne grisée *Aucune capture pour
  l'instant* le dit.

Vu sous Linux : les tests — le menu n'existe pas sous Linux. **Jamais vu** : tout le reste, sur
le PC — le menu lui-même, le temps qu'il met à s'effacer avant que l'écran soit figé, le
raccourci aligné à droite.

**Les tampons** (issue #53). L'outil *Tampon*, `I`, le sceau de la barre, ouvre un tiroir à
droite : tes tampons, des icônes, et des encreurs — « APPROUVÉ », « CONFIDENTIEL »… Un clic
sur la capture pose le tampon choisi à sa taille ; un glissé lui donne la sienne, sans le
déformer. *Style* ▾ règle son opacité. Un tampon se fait aussi d'une capture : son fond
s'en va, et il rejoint *Mes tampons*. Le document contient le dessin de chaque tampon posé :
il se rend pareil sur un poste qui n'a pas tes tampons.

`essai/capture.json` est passé en version 6 : « CONFIDENTIEL » y est posé de biais, à 85 %,
sous la pensée en nuage ; à droite, une copie du bouton vert est un tampon détouré de la
capture.

À essayer sur le PC, le z4 ou le xps, avec `windows\capture-craft.exe` :

- **le document d'essai** : ouvre-le (`Ctrl+O`). Choisis « CONFIDENTIEL » : tire un coin,
  il grandit sans se déformer, le coin opposé immobile ; tire un côté, il s'étire. *Style* ▾
  montre son opacité ; passe-le à 50 %. Annule (`Ctrl+Z`) ;
- **poser** : outil *Tampon* (`I`), clique la coche verte du tiroir, puis la capture. Choisis
  « URGENT », glisse sur la capture : sa largeur suit le pointeur, sa hauteur ses proportions.
  Sans tampon choisi, un clic le rappelle dans le bandeau du bas ;
- **détourer** : *Détourer dans la capture*, puis trace une zone autour du bouton vert, son bord
  sur le fond sombre seulement. Le dialogue montre le bouton sur un damier : le fond est
  parti. Joue de la *Tolérance* ; *Ajouter à mes tampons* — il est dans *Mes tampons*, en main.
  Pose-le. `Échap` renonce à tracer ;
- **ce qu'un masque cache le reste** : détoure la ligne « alerte envoyée à », son aplat noir
  compris. L'adresse ne doit jamais paraître dans le tampon : au plus le noir, ou rien là où
  il était, s'il est parti avec le fond ;
- **importer et jeter** : *Importer une image…*, un PNG de ton choix ; puis clic droit sur lui
  dans le tiroir, *Mettre à la corbeille* : il part dans la Corbeille de Windows. Une capture
  qui le porte le garde ;
- **le dossier des tampons** : dans PowerShell, `explorer "$env:APPDATA\Capture-Craft\tampons"`.
  Déposes-y un PNG, puis reprends l'outil *Tampon* : il est dans *Mes tampons* ;
- **la ligne de commande**, depuis le dossier de cette version testable :

  ```powershell
  windows\ccraft.exe tampons
  Copy-Item essai\capture.png, essai\capture.json $env:TEMP
  windows\ccraft.exe tamponner "$env:TEMP\capture.json" --tampon approuve --zone 900,40,120 --rotation 6
  windows\ccraft.exe rendre "$env:TEMP\capture.json" --sortie "$env:TEMP\tamponnee.png"
  ```

  Le JSON rendu dit `"version": 6` ; l'image a un « APPROUVÉ » vert en haut à droite.
- **la 0.9.1** doit refuser ce document, en le disant trop récent.

Vu sous Linux, sur un écran virtuel : le tiroir, un clic et un glissé, l'opacité, un
détourage jusqu'à *Mes tampons*, la mise à la corbeille ; et le rendu de chaque tampon par
`ccraft`. **Jamais vu** : Windows — le tiroir à sa densité, le dialogue de fichier, la
Corbeille ; et macOS, où l'icône de l'outil est le symbole du système `seal`.

**La mise à jour sur un réseau d'entreprise, sous Windows** (issue #51). Sur un PC de bureau,
la 0.9.0 échouait à chaque recherche : « CRYPT_E_NO_REVOCATION_CHECK », et des accents
perdus — « r�vocation ». Le réseau ne laisse pas lire la liste de révocation du certificat
du GitLab, et Schannel, sous `curl.exe`, refusait alors la connexion. `curl.exe` vérifie
désormais la révocation au mieux : un certificat connu révoqué reste refusé, une liste
injoignable ne bloque plus. Le message d'un outil du système se lit dans la page de code de
Windows, accents compris. **À essayer sur le PC du réseau où l'échec se produit**, dans
PowerShell.

- **le réseau, sans Capture-Craft** : la première commande doit échouer comme la 0.9.0, la
  seconde ne rien dire :

  ```powershell
  $release = 'https://gitlab.yg-devworks.com/api/v4/projects/yves%2Fcapture-craft/releases/permalink/latest'
  curl.exe -sS -o NUL $release
  curl.exe -sS -o NUL --ssl-revoke-best-effort $release
  ```

- **la copie d'essai** : quitte ton Capture-Craft habituel, puis, depuis le dossier de cette
  version testable :

  ```powershell
  New-Item -ItemType Directory -Force $HOME\essai-mise-a-jour
  Copy-Item windows\capture-craft.exe, windows\ccraft.exe $HOME\essai-mise-a-jour
  $env:CAPTURE_CRAFT_CONFIGURATION = "$HOME\essai-mise-a-jour\configuration.json"
  $env:CAPTURE_CRAFT_VERSION_INSTALLEE = '0.8.0'
  ```

- **les accents, d'abord** : une adresse dont le certificat a expiré fait parler Schannel
  en français. L'accueil doit dire l'échec de `curl` avec ses accents intacts, sans « � ».
  Quitte ensuite par le menu de l'icône :

  ```powershell
  $env:CAPTURE_CRAFT_MISES_A_JOUR = 'https://expired.badssl.com/'
  & $HOME\essai-mise-a-jour\capture-craft.exe
  ```

- **la mise à jour, ensuite** : une quinzaine de secondes après le lancement, l'accueil doit
  dire qu'il télécharge et installe la 0.9.0, puis proposer **Relancer**, sans échec :

  ```powershell
  Remove-Item Env:CAPTURE_CRAFT_MISES_A_JOUR
  & $HOME\essai-mise-a-jour\capture-craft.exe
  ```

La copie devient la 0.9.0 publiée, qui n'a pas la correction : sur ce réseau, sa propre
recherche échouera de nouveau. C'est attendu. La version qui portera la correction
s'installera une fois à la main sur ce PC ; les suivantes viendront seules. Vu sous Linux, et
sous Wine pour la lecture d'un message en page 1252. Jamais vu : Schannel sur ce réseau.

**La barre de l'éditeur sur une rangée** (issue #50). Comme celle de CleanShot X : les
outils, puis les réglages de l'outil en menus — *Couleur*, *Style*, *Taille* ou *Texte*, et
*Disposition* quand des annotations sont choisies. Un menu montre ses choix en images — le nom
passe en bulle au survol —, et le bouton du menu la couleur ou le style en cours. La rangée des
réglages, dessous, n'existe plus.

- **les images** : chaque choix se comprend-il sans lire son nom ? Sur le Mac, ce sont des
  palettes du système : le choix en cours s'y voit-il ?
- **la flèche** : *Couleur* ▾ — la pastille du bouton suit-elle ? *Style* ▾ — courbe, double
  pointe : le choix en cours suit-il ? Puis l'épaisseur ;
- **la bulle** : *Style* ▾ a la forme, la queue, le bord et l'ombre ; *Texte* ▾ les tailles et
  l'alignement des lignes ;
- **l'étape** : le numéro suivant. Sur le Mac, il est à côté du bouton *Style*, dans la barre ;
  sur le PC, dans le menu, qui reste ouvert pendant qu'on le règle ;
- **la disposition** : choisis deux annotations — *Disposition* ▾ aligne, répartit, règle
  l'écart ;
- **le cadre** : *Couleur* ▾ a les dégradés et les couleurs, *Style* ▾ les options et les bords
  déchirés ;
- **une fenêtre étroite** : rétrécis l'éditeur — depuis l'issue #87, les outils tiennent jusqu'à la
  plus petite largeur, sur leur propre rangée. Rien ne clignote au passage ?

Vu sous Linux, sur un écran virtuel, à l'allure de Windows : les menus en images de la flèche,
de la bulle, du cadre et d'une sélection, le repli à 900 et 1 100 points de large et sa grille.
Sur le Mac, sans écran : les palettes, les clics des menus, leurs coches, le compteur, les
menus changés sans refaire la barre. **Jamais vu** : la barre d'AppKit à l'écran — ses menus, ses
pastilles, ses compteurs ; et le PC.

**La mise en page : poignées, alignement, règles, phylactère, loupe reliée** (issues #45 à
#49). De quoi poser une page de manuel au cordeau :

- **les poignées** : choisis une annotation. Huit carrés l'étirent ; le rond au-dessus la
  fait tourner — rectangle, ellipse, texte ;
- **la sélection multiple** : Maj et clic ajoute ou retire, Maj et une zone étend, ⌘A / Ctrl+A
  choisit tout. Les flèches poussent d'un pixel, de dix avec Maj ;
- **aligner et répartir** : à droite de la barre d'une sélection — six alignements, deux
  répartitions, l'*Écart* (0 : des vides égaux), et la référence : la sélection, l'image ou
  les repères ;
- **les règles**, ⌘R / Ctrl+R, et **la grille**, ⌘G / Ctrl+G : aussi en bas à droite, dans la
  barre d'état, avec le pas de la grille et l'*Aimant*. Tire un repère d'une règle ;
- **le phylactère**, outil *Bulle*, `D` : appuie sur ce qu'elle désigne, relâche où elle
  s'écrit. Sa barre règle la forme, la queue, le bord, l'ombre et l'alignement des lignes ;
- **la loupe reliée** : la barre de la loupe choisit le lien — rien, net, pointillé, faisceau,
  bulle, éclair.

`essai/capture.json` est passé en version 5 : la loupe y est reliée en faisceau, une pensée
en nuage désigne le jeton, « Commande perdue » est centré, la bulle bleue est ovale à queue
courbe et ombrée, la mention d'essai penche un peu, et trois repères y sont posés.

À essayer, sur le Mac puis sur le PC :

- **le document d'essai** : ouvre-le, et allume les règles. Les trois repères sont-ils là,
  cyan, avec leur marque sur les règles ? Tire-en un nouveau de la règle du haut ; rends-le à
  sa règle : il s'en va. Annule ;
- **une rotation** : choisis l'ellipse jaune, tire le rond au-dessus d'elle. Près de 45°,
  sent-on l'accroche ? Puis étire-la par le carré de droite, qui a tourné avec elle : elle
  s'allonge dans son sens à elle ;
- **un texte** : étire « Commande perdue » par un coin — les lettres grandissent-elles sans
  que le coin opposé bouge ?
- **aligner** : choisis les trois étapes numérotées (Maj et clic), puis *Aligner à gauche*.
  Puis *Répartir verticalement* ; *Annuler* les défait une à une ;
- **l'aimant** : la grille allumée, tire un rectangle près d'une ligne de la grille ou d'un
  repère. Une ligne magenta montre-t-elle où il s'accroche ? ⌘ / Ctrl tenu : plus d'accroche ;
- **une bulle** : outil *Bulle*, appuie sur le bouton vert, relâche plus haut à droite, écris
  *Cliquez ici* au clavier. Passe-la en *Nuage*, *Cri*, queue *Pensée*, *Trait* ; *Bord* et
  *Ombre*. Sur Retina, le bord est-il net, l'ombre douce ?
- **une loupe reliée** : trace une loupe sur un mot ; la lentille naît-elle à côté, reliée ?
  Passe les six liens, puis tire la lentille : le lien suit-il ?
- **la barre** : sur le Mac, la rangée d'une bulle choisie est longue — couleurs, formes,
  queues, habillage, alignement, tailles. Tient-elle dans la fenêtre ? Les icônes d'alignement
  sont-elles des symboles du système ?
- **le document** : enregistre, rends-le avec `ccraft rendre` — la même image que l'éditeur ?
  La 0.7.0 doit le refuser, en le disant trop récent.

Vu sous Linux : le rendu de chaque ajout par `ccraft`, et sur un écran virtuel les règles, la
grille, les repères, les poignées, une rotation, les barres de la bulle et de la loupe. **Jamais
vu** : sur le Mac ou le PC — la rangée native, ses symboles, le rendu sur Retina. **Jamais vu
nulle part** : une bulle écrite au clavier — sur l'écran virtuel, le clavier n'atteint pas la
fenêtre ; les tests du modèle la couvrent.

**La notice : projecteur, loupe, bulle, fond dégradé** (issue #44). De quoi faire d'une
capture une page de manuel ou de guide :

- **le projecteur**, `P`, la lampe de la barre : trace une zone, tout le reste se voile. Sa
  barre choisit le rectangle ou l'ellipse, et la densité du voile — légère, moyenne, dense ;
- **la loupe**, `G` : trace le détail à agrandir, la lentille naît dessus ; tire-la où elle
  ne cache rien. Sa barre choisit la couleur du trait, la forme, ×2, ×3 ou ×4 ;
- **la bulle**, quatrième style du **texte** : un clic pose sa pointe, et le texte s'écrit en
  haut à droite ;
- **le fond**, septième style du **cadre** : la capture sur un dégradé — six au choix —, coins
  arrondis et ombre douce.

`essai/capture.json` les porte tous les quatre : ouvre-le (`⌘O` / `Ctrl+O`).

À essayer, sur le Mac puis sur le PC :

- **le document d'essai** : deux zones éclairées — les lignes WARN et ERROR, et le bouton —,
  le reste voilé. La loupe, en haut à droite, agrandit le numéro de commande : **elle doit
  montrer la mosaïque, jamais les chiffres**. Choisis la mosaïque du numéro, supprime-la : la
  loupe montre les chiffres. Annule (`⌘Z` / `Ctrl+Z`) ;
- **le voile n'est pas un masque** : la ligne « démarrage du service », voilée, se lit-elle
  encore ? Elle doit se lire. Ce qu'on veut cacher reçoit un aplat ou une mosaïque, même sous
  le voile ;
- **un projecteur de plus**, sur la ligne « connexion à la base » : le voile ne fonce pas
  deux fois, et la nouvelle zone s'éclaire. Change sa densité : tous les projecteurs en
  changent ;
- **la loupe** : choisis-la. Le détail qu'elle agrandit est-il cerné de pointillés, bien
  visibles ? Tire-la, change sa forme et son grossissement. Trace-en une nouvelle près d'un
  bord : la lentille reste-t-elle dans l'image ?
- **une bulle** : *Texte*, style *Bulle* ; clique sur un bouton de la capture, puis écris
  *Ouvrir la fenêtre*, le *ê* par la touche morte `^`. La queue va-t-elle jusqu'à ton clic ? Tire le rond de la pointe : la queue suit. Tire la bulle : la pointe part avec elle ;
- **le fond** : *Cadre* reconnaît-il *Fond* et le dégradé *Aurore* ? Passe les six, les trois
  tailles, les coins. Sur l'écran Retina et sur l'écran externe, vois-tu des bandes dans le
  dégradé ? `Copier`, puis colle dans Mail ou Teams ;
- **une capture accolée** (avec l'assemblage, #37) : le document d'essai ouvert, lâche une
  autre capture près de son bord droit. Elle doit rester claire : seul l'essai est voilé, et
  la bande vide au-dessus ou au-dessous d'elle reste transparente. Puis supprime les deux
  projecteurs de l'essai : **l'essai s'assombrit en entier, flèche et bulle comprises** —
  c'est attendu, les zones qui éclairent la pièce et la marge sont des projecteurs, et
  portent le voile. Les vois-tu, et les comprends-tu, en les choisissant ? Annule ;
- **le document** : enregistre, rends-le avec `ccraft rendre` — la même image que l'éditeur ?
  La 0.6.0 doit le refuser, en le disant trop récent.

Vu sous Linux : chaque ajout rendu par `ccraft`, et sur un écran virtuel les barres du
projecteur, de la loupe, du cadre *Fond* et des quatre styles de texte, un projecteur et une
loupe tracés, le pointillé de la loupe choisie, un dégradé posé. **Jamais vu** : sur le Mac
ou le PC — la barre native et ses symboles, l'ombre de la lentille sur Retina. **Jamais vu
nulle part** : une bulle écrite au clavier — sur l'écran virtuel, le clavier n'atteint pas la
fenêtre ; seuls les tests du modèle la couvrent.

**Assembler des captures** (issue #37). Dans l'éditeur, une image lâchée près d'un bord de la
capture ouverte s'y accole : deux écrans d'une même démarche en une seule image. Lâchée au
milieu, elle s'ouvre, comme avant. Pendant que tu la tiens au-dessus de la capture, la toile
montre le bord où elle irait, ou dit qu'elle l'ouvrira.

À essayer, sur le Mac puis sur le PC :

- **le survol** : glisse un PNG depuis le Finder ou l'Explorateur et promène-le sur la
  capture. Le bord éclairé suit-il le pointeur, sans retard ni décalage ? Au milieu, le
  message dit-il *Dépose pour ouvrir* ? Essaie aussi la fenêtre sur un autre écran ;
- **les quatre bords** : lâche une capture en haut, à droite, en bas, à gauche. Elle se
  pose contre ce bord, centrée ; autour, la transparence ;
- **une capture de la bibliothèque** : glisse une vignette du tiroir sur un bord de la
  capture ouverte. Ses annotations viennent avec elle, masques compris ;
- **Annuler** (`⌘Z` / `Ctrl+Z`) : l'assemblage disparaît, la capture redevient celle d'avant.
  Rétablir le remet ;
- **enregistrer** : dans la bibliothèque, l'image du tiroir montre l'assemblage, et la capture
  se rouvre assemblée. Hors de la bibliothèque, `capture-assemblee.png` et son document
  paraissent à côté de l'image ouverte, qui ne change pas ;
- **`ccraft accoler`** : `ccraft accoler essai/capture.json --piece essai/capture.json --cote
  droite --sortie assemblage.json`, puis `ccraft rendre assemblage.json --sortie vue.png`. Deux
  fois la capture d'essai côte à côte, chacune avec ses masques et ses annotations, dans un
  seul cadre déchiré ; `ccraft` avertit que le cadre de la pièce n'est pas repris. La 0.6.0
  doit relire ce document.

Vu sous Linux : l'assemblage au pixel près, `ccraft accoler`, et sur un écran virtuel X11 un
fichier glissé depuis une autre application — le bord éclairé, le dépôt, Annuler, Rétablir,
l'enregistrement à côté. **Jamais vu** : sur le Mac ni sur le PC, où le pointeur se lit
autrement — c'est là que le bord éclairé pourrait ne pas suivre.

**Le texte reconnu, et les codes QR** (issue #35). Dans la sélection, **T** — ou le bouton
*Texte* de la barre — passe en mode texte. Trace autour d'un texte : il va au presse-papiers,
avec ses sauts de ligne ; tiens **⇧** en lâchant, il y va sur une seule ligne. Une carte
paraît dans le coin, qui le montre ; au survol, *Copier*, et *Sur une ligne* ou *Ligne à
ligne* le recopie de l'autre façon. Une zone qui montre un code QR donne son contenu. Les
réglages ont un groupe *Texte reconnu* : *Automatique*, *Français*, *English*.

À essayer, sur le Mac puis sur le PC :

- **un paragraphe** : un mail, une page web. Colle-le : les lignes sont-elles dans l'ordre,
  les accents justes ? Puis avec ⇧ : une seule ligne ?
- **un tableau** : une ligne d'*Informations système* ou du Gestionnaire des tâches, libellé et
  valeur. Sortent-ils sur la même ligne, le libellé d'abord ?
- **une grande zone** : une fenêtre entière, puis un petit libellé seul au milieu d'une grande
  zone vide — le cas où, sans précaution, Vision ne rendait rien ;
- **un code QR** : celui d'une page web, d'un réglage Wi-Fi. Le contenu collé est-il le bon ?
  Tracé au ras du code, puis large autour ;
- **la langue** : choisis *English* dans les réglages et lis un texte français ; puis, sous
  Windows, une langue que le PC n'a pas — la carte doit le dire, en nommant celles qu'il lit,
  et ne rien copier. Sous Windows, *Automatique* prend la première de tes langues qu'il sait
  lire : lit-il bien ton français ?
- **la vitesse** : sous macOS, la première lecture peut prendre quelques secondes, le temps
  que Vision charge son modèle ; la carte dit *Lecture du texte…* jusque-là.

Vu sous Linux, sur un écran virtuel : la barre à trois modes, la zone tracée en mode texte, la
carte qui dit que Linux n'a pas de reconnaissance, le réglage écrit en version 6. Vu sur le
Mac, par ses essais natifs : Vision relit un texte dessiné, un écran Retina plein de texte, un
petit texte dans une grande zone, une langue choisie, une langue absente qui se dit. **Jamais
vu** : l'application elle-même sur le Mac ; tout ce qui touche Windows, contrôlé en types
seulement.

**L'image épinglée** (issue #36). Une capture gardée au-dessus de tout, pendant que tu
travailles ailleurs. Survole une vignette : le bouton à la punaise, en haut à droite,
l'épingle, au milieu de l'écran, à sa taille d'écran. Le menu de l'icône a aussi *Épingler
un fichier…* — une image PNG ou un document `.json` — et *Épingler le presse-papiers*.

À essayer, sur le Mac puis sur le PC :

- **épingler depuis la vignette** : l'épingle a-t-elle des coins arrondis et une ombre, comme
  la vignette ? La capture d'un écran Retina ou à 150 % a-t-elle la taille qu'elle avait à
  l'écran, ni double ni floue ?
- **les gestes** : glisse-la ; la molette ou le pincement la grandit — l'indication en pour-cent
  se lit-elle ? ⌥ et la molette sous macOS, Alt et la molette sous Windows, règlent son
  opacité. Les flèches la déplacent d'un point, de dix avec ⇧. Double-clic : l'éditeur
  s'ouvre-t-il sur sa capture ? ⌘C ou Ctrl+C, puis colle-la ailleurs. Échap, ou la croix au
  survol, la ferme ;
- **le clic droit** : le menu est-il celui du système, en entier, même sur une petite épingle ?
  Essaie chaque taille et chaque opacité ; décoche *Coins arrondis*, *Ombre*, coche
  *Bordure* — l'épingle change-t-elle aussitôt, et le menu suivant les montre-t-il cochés ?
- **le verrou** : *Verrouiller*, puis clique au travers, sur ce qui est dessous. Le clic y
  arrive-t-il ? L'épingle est-elle restée à la même opacité ? Puis *Déverrouiller les
  épingles* dans le menu de l'icône, ou dans l'accueil ;
- **Windows et l'opacité** : à 60 %, l'épingle est-elle translucide — ou noire, ou disparue ?
  Verrouille-la, déverrouille-la : garde-t-elle son opacité ?
- **masquer** : deux épingles, puis *Masquer les épingles* dans le clic droit — toutes
  disparaissent. Le menu de l'icône dit alors *Montrer les épingles* ;
- **une capture** : avec une épingle posée, capture la zone où elle se trouve — elle ne doit
  pas être dans l'image ; elle reparaît ensuite ;
- **un fichier** : *Épingler un fichier…* sur une image de la bibliothèque, puis sur son
  original, dans `.originaux` — les deux montrent l'image aplatie, masques compris, jamais
  l'original ;
- **le presse-papiers** : copie une image depuis un navigateur, puis *Épingler le
  presse-papiers*. Puis copie un fichier PNG dans le Finder ou l'Explorateur, et recommence.

`essai/capture.json` ne change pas : une épingle n'est pas dans le document.

Vu sous Linux, sur un écran virtuel : l'épingle posée depuis la vignette, au milieu de son
écran, à sa taille ; la molette ; le menu d'egui — sans opacité, ni coins, ni ombre ; la
bordure ; le verrou, et un clic qui la traverse jusqu'au bouton dessous ; le déverrouillage et
*Montrer* depuis l'accueil ; *Masquer* ; la croix ; *Annoter* au double-clic ; l'épingle
cachée pendant la capture. **Jamais vu** : sur le Mac ou le PC — le menu du système, les
coins, l'ombre et la bordure posés par le système, l'opacité, le presse-papiers, le clavier
d'une épingle.

**Les préréglages de capture** (issue #34). Dans les réglages, le groupe *Après la capture*
dit ce qui suit chaque capture — *Montrer la vignette*, *Copier l'image*, *Ouvrir dans
l'éditeur* — et tient les préréglages : un nom, un raccourci, le mode où s'ouvre la sélection,
et des actions qui **remplacent** celles de chaque capture. Le raccourci se choisit en deux
listes : ⇧⌘ ou ⌥⇧ sous macOS, Ctrl+Maj ou Alt+Maj sous Windows, puis la touche — les lettres
à la même place en AZERTY et en QWERTY, les chiffres du haut, F1 à F12.

À essayer, sur le Mac puis sur le PC :

- **« zone puis copier »** : un préréglage sur ⇧⌘C (Ctrl+Maj+C), *Copier l'image* seule.
  Depuis une autre application — un éditeur de texte —, presse-le, trace une zone. Aucune
  vignette ne paraît ; ⌘V colle l'image. Sous macOS : la main est-elle revenue à l'éditeur de
  texte, sans clic ?
- **« fenêtre puis éditeur »** : un préréglage en mode *Fenêtre*, *Ouvrir dans l'éditeur*
  seule. La sélection s'ouvre-t-elle en mode fenêtre ? W la ramène-t-elle à la zone ?
- **ce qui suit chaque capture** : coche *Copier l'image* en plus de la vignette, puis ⇧⌘4
  (Impr. écran) — la vignette paraît, et l'image est déjà copiée. Décoche tout : la capture
  entre dans la bibliothèque sans rien montrer ;
- **un raccourci pris** : ⇧⌘3 ou ⇧⌘5 sous macOS, s'ils sont encore cochés dans les réglages
  du système — l'accueil et la ligne sous le préréglage doivent dire que macOS les garde.
  Sous Windows, un raccourci d'une autre application — Greenshot, ShareX : l'accueil le dit,
  et *Réessayer* le reprend une fois l'autre fermée ;
- **les listes** : avec ⇧⌘ (Ctrl+Maj), le 4 est grisé. A, M, Q, W, Z n'y sont pas. Deux
  préréglages au même raccourci : la ligne le dit, et rien ne s'enregistre ;
- **la configuration** : avec un préréglage, elle passe en version 6 — la 0.6.0 doit la
  refuser en le disant.

Vu sous Linux, sur un écran virtuel : un raccourci gardé par un autre client X, dit à
l'accueil puis repris par *Réessayer* ; « zone puis copier » — rangée, copiée, sans vignette ;
« fenêtre puis éditeur » ; un raccourci changé dans les réglages, l'ancien ne répondant plus.
**Jamais vu** : sur le Mac ou le PC — l'enregistrement des raccourcis, la lecture des
raccourcis de macOS, la main rendue à l'application d'avant.

**Les styles de flèche et de texte** (issue #43). Avec la flèche, la barre a deux bascules :
*Courbe* et *Double pointe*. Avec le texte, trois styles : *À liseré* — celui d'avant —,
*Simple*, et *Encadré*, sur un fond aux coins arrondis de la couleur choisie. Le style
s'applique à ce qui est choisi, et reste choisi pour les suivants.

À essayer, sur le Mac puis sur le PC :

- **une flèche de chaque sorte** : droite, courbe, double, courbe et double. La pointe d'une
  courbe suit-elle la courbe, sans montrer à côté ?
- **la poignée** : choisis une flèche courbe seule — un rond paraît en son milieu. Tire-le :
  la flèche se plie, sans sauter sous le pointeur. Saisie ailleurs, elle se déplace ;
- **un texte encadré** : en rouge, puis en jaune — les lettres restent-elles lisibles ? Change
  sa couleur, son style, rouvre-le d'un double-clic : il reste encadré ;
- **le document** : enregistre, rouvre-le, puis rends-le avec `ccraft rendre` — la même image
  que l'éditeur ? La 0.5.0 doit refuser ce document, en le disant trop récent.

Vu sous Linux : chaque style rendu par `ccraft`, et sur un écran virtuel la barre, la poignée
qui plie une courbe, la double pointe, un texte encadré recoloré puis simple. **Jamais vu** :
sur le Mac ou le PC — la barre native et ses icônes dessinées, la poignée sous le trackpad.

**Les vignettes empilées** (issue #40). Une nouvelle capture ne remplace plus la vignette
d'avant : sa carte se pose dans le coin, les précédentes montent au-dessus. Quand la pile
atteindrait le haut de l'écran, la plus ancienne se ferme ; la capture reste dans la
bibliothèque. Survole une carte quand d'autres sont posées : *Tout fermer*, en haut à droite,
les ferme toutes.

À essayer, sur le Mac puis sur le PC :

- **trois captures de suite** : la plus récente en bas, les autres au-dessus, sans se couvrir ?
  Chacune a-t-elle ses coins arrondis et son ombre ? Les autres montent-elles en glissant ?
- **celle du milieu** : *Copier* — la confirmation se lit-elle sur elle, pas sur la dernière ?
  Glisse-la vers une autre application ; avec *Fermer la vignette après un glisser*, seule
  elle se ferme, et celles d'au-dessus redescendent ;
- **⌘C ou Ctrl+C** : le pointeur sur une carte, elle est copiée ; ailleurs, c'est la plus
  récente. Avant cette version, le raccourci ne copiait pas ;
- **Échap** : il ferme la plus récente ;
- **l'éditeur** : *Annoter* la plus ancienne, pose-lui un cadre, enregistre. Sa carte change
  de taille, pas celle de la dernière ;
- **beaucoup de captures** : la pile s'arrête-t-elle sous le haut de l'écran ?
- **deux écrans** : une capture sur chacun, chaque écran a-t-il sa pile ?
- ***Tout fermer***.

Vu sous Linux, sur un écran virtuel : trois puis cinq cartes empilées, la plus ancienne
fermée en haut ; Échap, ⌘C sur une autre carte que la dernière, la croix, *Tout fermer*,
*Annoter* sur la plus ancienne. **Jamais vu** : sur le Mac ou le PC — l'ombre et les coins
d'une carte qui n'est plus la fenêtre principale, ses glissements, le clavier.

**Un cadre sur chaque capture** (issue #42). Les réglages ont, sous *Captures*, un *Cadre de
chaque capture* : *Aucun*, ou l'un des styles de l'éditeur, avec ses réglages. Ton CleanShot X
pose un filet d'un pixel : prends *Filet*, *Filet fin*, la couleur qui te convient.

À essayer, sur le Mac puis sur le PC, le filet fin choisi :

- **une zone** : la vignette, la copie collée dans une application, le fichier de la
  bibliothèque ont-ils le filet ? Est-il fin sur l'écran Retina, et pas d'un demi-pixel flou ?
- **une fenêtre** : le filet suit-il ses coins arrondis, avec l'ombre de la fenêtre dessous ?
- **l'éditeur** : ouvre la capture. *Cadre* montre-t-il le filet ? Retire-le, puis remets-en
  un autre ;
- **un autre style** : l'ombre, puis la déchirure, sur une zone et sur une fenêtre.

Vu sous Linux, sur un écran virtuel : le formulaire, la configuration qu'il écrit en
version 5, une zone et une fenêtre capturées avec le filet. **Jamais vu** : sur le Mac ou le
PC. L'aperçu des réglages ne montre pas le cadre, seulement le filigrane.

**La fenêtre avec son ombre** (issue #41). Une fenêtre prise en mode fenêtre — **Espace** ou
**W** dans la sélection — sort détourée : ses coins arrondis, sur un fond transparent, et
une ombre portée, comme une capture de fenêtre de CleanShot X. C'est un cadre : l'éditeur le
montre dans *Cadre*, style *Ombre*, et le retire. Les réglages ont une case *Détourer les
fenêtres capturées*, cochée.

À essayer, sur le Mac puis sur le PC :

- **les coins** : capture une fenêtre du Finder, de Safari, de l'Explorateur, puis ouvre
  l'image dans Aperçu ou la visionneuse. Les coins suivent-ils ceux de la fenêtre, sans
  liseré du bureau ni bout de fenêtre rogné ? Regarde de près, à 400 % ;
- **l'ombre** : colle l'image dans Pages, Word, Teams, une issue GitLab, sur fond clair puis
  sombre. L'ombre et les coins sont-ils transparents, ou sur du noir ou du blanc ?
- **ce qui ne se détoure pas** : une zone tracée sur une fenêtre ; une fenêtre à cheval sur
  le bord de l'écran ; une fenêtre en plein écran, ou maximisée sous Windows. Toutes doivent
  sortir sans cadre ;
- **le réglage** : décoche la case, capture une fenêtre ; elle sort telle que l'écran la
  montrait.

Vu sous Linux : les tests rangent la fenêtre de la mire détourée, et ni sa zone tracée, ni le
bureau factice coupé par le bord. Relevé sur le Mac, par AppKit : 16 points de rayon aux
fenêtres titrées de macOS 27. **Jamais vu** : une fenêtre détourée à l'écran, sur le Mac comme
sur le PC.

**La vignette en carte** (issue #39). Après une capture, la vignette est l'image seule : coins
arrondis, ombre, plus de barre d'icônes. Survole-la : un voile porte *Copier* et *Annoter*, et
une croix dans le coin haut gauche. Glisse la carte elle-même vers une autre application. Elle
entre en glissant depuis le bord de l'écran.

À essayer, sur le Mac puis sur le PC :

- **la carte** : ses coins arrondis et son ombre ont-ils l'air de ceux d'une fenêtre du
  système ? Sous macOS, l'ombre suit-elle les coins, ou reste-t-elle carrée ?
- **l'entrée** : glisse-t-elle depuis le bord, sans saccade ni éclair sur ton autre écran ?
  Si ton autre écran touche ce bord, elle doit paraître à sa place, sans glisser ;
- **le survol** : *Copier* copie, *Annoter* ouvre l'éditeur, la croix ferme ; un glisser
  commencé sur un bouton ne doit rien envoyer ;
- **un message** : après *Copier*, la confirmation se lit-elle en bas de la carte sans la
  survoler ?
- **l'accueil ensuite** : ouvre l'accueil après une vignette ; sa fenêtre doit être normale,
  sans coins coupés.

Vu sous Linux, sur un écran virtuel : la carte, son voile, ses boutons et sa légende — en
angles droits, comme sous Linux. Vu sur le Mac : un essai AppKit, sur une fenêtre jamais
montrée, donne à la vue sa forme de carte et la rend à l'accueil. **Jamais vu** : la carte sur
l'écran du Mac ou du PC, son ombre, son entrée.

**La vignette à gauche, et fermée après un glisser** (issue #33). Les réglages ont une
section **Vignette** : *À gauche* ou *À droite* — ton CleanShot X la met à gauche —, et
*Fermer la vignette après un glisser-déposer*.

À essayer, sur le Mac puis sur le PC, les deux réglages choisis :

- **le côté** : la vignette paraît-elle en bas à gauche, sur l'écran de la capture — sur
  chacun de tes écrans ?
- **un glisser réussi** vers Mail, Teams, le Finder ou l'Explorateur : la vignette se
  ferme-t-elle, une fois la capture déposée ?
- **un glisser abandonné** — lâché sur le bureau vide, sur une application qui refuse
  l'image, ou annulé par Échap pendant le geste : la vignette doit **rester**.

Vu sous Linux, sur un écran virtuel : la vignette en bas à gauche. Vu sur le Mac : un
glisser abandonné ne compte pas pour un dépôt, au niveau de la bibliothèque de glisser.
**Jamais vu** : un vrai glisser, sur le Mac comme sur le PC.

**Copier pose aussi le fichier** (issue #32). Copier — vignette, bibliothèque, tiroir,
éditeur — pose l'image, comme avant, **et** un fichier qui la porte, au nom de la capture :
ce que fait ton CleanShot X, *File & Image*. Les destinations qui ne prennent qu'un fichier
le prennent
([ADR 0029](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0029-copier-pose-l-image-et-un-fichier-ecrit-pour-chaque-copie.md)).
Le fichier s'écrit dans `~/Library/Caches/Capture-Craft/copies` — `%LOCALAPPDATA%` sous
Windows —, un par copie ; ceux de plus d'un jour s'effacent à la copie suivante.

À essayer, sur le Mac puis sur le PC, une capture copiée depuis la vignette, puis la même
annotée et copiée depuis l'éditeur :

- **le Finder, l'Explorateur** : colle dans un dossier. Un fichier au nom de la capture
  apparaît-il ? Ouvre-le : est-ce l'image copiée, annotations comprises ?
- **un champ de téléversement** : colle dans un commentaire d'issue GitLab. L'image se
  téléverse-t-elle ?
- **Mail, Pages, Notes ; Word, Teams** : l'image s'y montre-t-elle comme avant, ou en pièce
  jointe ? Une pièce jointe là où tu voulais l'image, dis-le : un réglage *l'image seule*
  suivrait ;
- **la corbeille** : copie une capture, mets-la à la corbeille depuis la bibliothèque, puis
  colle dans le Finder. Le fichier vient-il encore ?
- **un filigrane à la copie seulement** : le fichier collé porte-t-il le filigrane ?

Vu sur le Mac, sur un presse-papiers à part : un seul élément, le PNG en tête, le TIFF
encore offert, et l'adresse d'un fichier qui porte les octets mêmes du PNG. **Jamais vu** :
la copie sous Windows, seulement compilée ; une vraie application qui colle.

**Les captures Retina à leur taille** (issue #31). Une capture d'un écran Retina garde tous
ses pixels, deux fois plus de chaque côté que de points. Elle ne le disait pas, et une
application qui l'affichait la montrait au double de sa taille d'écran. Elle le dit
maintenant dans son PNG — 144 ppp —, de la capture à la copie, au glisser-déposer, à la
bibliothèque et à l'export. Les réglages ont une section **Captures** : *Réduire à 1× les
captures d'un écran haute densité*, pour les pages web, les issues et les messageries, qui ne
lisent pas la densité — ton réglage de CleanShot X. L'original, lui, garde tous ses pixels
([ADR 0028](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md)).

À essayer :

- **sur le Mac, sans le réglage** : capture une boîte de dialogue, copie-la depuis la
  vignette, colle-la dans Mail, dans Pages et dans Notes ; glisse-la aussi. A-t-elle la taille
  qu'elle avait à l'écran ? Avant, elle prenait le double ;
- **avec le réglage** : la même, collée dans une issue GitLab et dans Teams. A-t-elle la
  taille de l'écran ? Ouvre-la dans l'éditeur et zoome : il travaille encore sur tous les
  pixels ;
- **le réglage retiré** : la capture suivante sort avec tous ses pixels, et celle d'avant
  aussi, la prochaine fois qu'on la copie ;
- **sur le PC, avec un écran à 150 %** : une capture collée dans Word et dans Teams. A-t-elle
  sa taille d'écran ? Puis avec la réduction ;
- **l'essai porte maintenant 144 ppp** : `sips -g dpiWidth attendu/aplatie.png` doit dire
  144 ; l'empreinte que rend ton `ccraft` la compte.

Vu sur le Mac au niveau d'AppKit : un PNG à 144 ppp y est deux fois moins grand, par le
presse-papiers aussi. Jamais vu : Mail, Pages, Word, Teams eux-mêmes.

**Un skill pour Claude Code** (issue #29). Ta question — skill ou MCP ? — a sa réponse : un
skill, qui fait appeler `ccraft` à Claude Code. Pas de serveur MCP : il n'apporterait rien à
un agent qui a un terminal, et ce qui fait échouer un agent n'est pas d'appeler `ccraft`, mais
de savoir où poser un masque et de vérifier qu'il couvre
([ADR 0027](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)). Le skill apprend à
Claude à annoter une capture — flèches, encadrés, textes, étapes, cadre —, à en passer les
secrets en revue sans qu'on le lui demande, à les masquer en aplat ou en mosaïque, à
**vérifier chaque masque de près**, à monter un mode opératoire en plusieurs captures, et à
retrouver une capture dans ta bibliothèque sans y toucher.

Pour cela, `ccraft` a deux commandes de plus, à essayer aussi seules :

- `ccraft reperer IMAGE.png --sortie grille.png` : l'image quadrillée, chaque ligne marquée
  de sa coordonnée. Claude voit tes captures réduites ; il lit ses coordonnées sur la grille
  au lieu de les deviner. `--zone X,Y,LARGEUR,HAUTEUR` agrandit une région — c'est ainsi
  qu'il vérifie un masque. Sur un document, la grille passe sur le document rendu ;
- `ccraft aide document` : le format du document, tel que ce `ccraft` le lit. Le skill le
  fait lire là plutôt que d'en garder une copie, qui vieillirait.

**L'installer**, une fois, depuis le dossier de cette version :

- sur le Mac : `mkdir -p ~/.claude/skills && cp -R skills/capture-craft ~/.claude/skills/` ;
- sur le PC, dans PowerShell :

  ```powershell
  New-Item -ItemType Directory -Force $HOME\.claude\skills | Out-Null
  Copy-Item -Recurse skills\capture-craft $HOME\.claude\skills\
  ```

Claude doit trouver `ccraft` : mets-le dans un dossier de ton `PATH`, ou dis-lui où il est en
début de conversation — sinon, le skill lui fait te le demander. Le skill se charge au
**démarrage** d'une session de Claude Code : ouvre-en une nouvelle après l'avoir copié.

À essayer, dans une session neuve, sans nommer le skill :

- **la preuve de bug** : une vraie capture de ton travail, en PNG — « prépare cette capture
  pour une issue publique : qu'on voie l'erreur ». Claude passe-t-il par le skill ? Passe-t-il
  les secrets en revue sans qu'on le lui demande ? Ouvre l'image rendue et **zoome sur chaque
  masque** : un morceau de lettre dépasse-t-il ? La flèche et le texte tombent-ils juste ?
- **masquer seulement** : « floute le jeton sur cette capture » — il doit proposer la
  mosaïque, et dire pourquoi un flou n'est pas un masque ;
- **un mode opératoire** : trois ou quatre captures d'un geste réel — « fais-en un mode
  opératoire ». Les numéros des pastilles sont-ils ceux du texte, sur le bon élément ?
- **la bibliothèque** : « retrouve la capture que j'ai faite de … hier, et donne-la-moi pour
  l'issue » — il doit la trouver sans rien écrire dans `Images/Capture-Craft` ;
- **la grille seule** : `macos/ccraft reperer essai/capture.json --sortie grille.png` —
  `windows\ccraft.exe` sur le PC —, puis la même avec `--zone 470,250,270,50`, et avec
  `--zone 40,205,800,60`, une bande : les chiffres se lisent-ils ? La grille gêne-t-elle ?

Vu sous Linux seulement, et par un agent qui n'avait que le skill, sur la capture d'essai.
Jamais vu : le skill chargé par Claude Code sur ton Mac ou ton PC, ni `ccraft.exe` appelé par
lui sous Windows.

**Capture-Craft se met à jour** (issue #28). Une version publiée cherche la suivante dans
les releases du projet — au lancement, puis chaque jour —, la télécharge, la vérifie, et se
remplace, elle et `ccraft` s'il est posé à côté d'elle. La nouvelle version prend **au
relancement**, que toi seul déclenches
([ADR 0026](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)).
Les réglages ont une section **Mises à jour**, sous *Langue* : *Automatiques*, par défaut,
*Proposées*, qui demandent avant d'installer, *À la demande*, qui ne contacte aucun serveur ;
puis la version installée, où en est la recherche, et *Rechercher maintenant*.

La **0.4.0**, publiée le 2026-11-20, est la première version qui se met à jour : la première
vraie mise à jour viendra avec la suivante. Pour l'éprouver dès maintenant, une copie de la
0.4.0 **publiée** se fait passer pour une 0.3.0, et va chercher la dernière release — la
0.4.0 elle-même, telle que GitLab la sert. Prends-la sur la
[page de la release](https://gitlab.yg-devworks.com/yves/capture-craft/-/releases/v0.4.0),
pas dans une version testable : une version d'essai ne se met pas à jour. **Sur une copie** :
la mise à jour remplace l'application de la copie. Quitte d'abord ton Capture-Craft habituel
— deux ne se partagent pas le raccourci.

- **sur le Mac**, dans le Terminal, depuis le dossier `capture-craft-0.4.0-macos-arm64` de
  l'archive, dans Téléchargements :

  ```sh
  mkdir -p ~/essai-mise-a-jour
  ditto Capture-Craft.app ~/essai-mise-a-jour/Capture-Craft.app
  cp ccraft ~/essai-mise-a-jour/
  CAPTURE_CRAFT_VERSION_INSTALLEE=0.3.0 \
  CAPTURE_CRAFT_CONFIGURATION=~/essai-mise-a-jour/configuration.json \
    ~/essai-mise-a-jour/Capture-Craft.app/Contents/MacOS/capture-craft
  ```

- **sur le PC**, dans PowerShell, depuis le dossier `capture-craft-0.4.0-windows-x86_64` de
  l'archive :

  ```powershell
  New-Item -ItemType Directory -Force $HOME\essai-mise-a-jour
  Copy-Item capture-craft.exe, ccraft.exe $HOME\essai-mise-a-jour
  $env:CAPTURE_CRAFT_VERSION_INSTALLEE = '0.3.0'
  $env:CAPTURE_CRAFT_CONFIGURATION = "$HOME\essai-mise-a-jour\configuration.json"
  & $HOME\essai-mise-a-jour\capture-craft.exe
  ```

`CAPTURE_CRAFT_CONFIGURATION` tient ta vraie configuration hors de l'essai : un autre mode
qu'*Automatiques* écrit le fichier en version 3, que la 0.3.0 refuse en entier, filigrane
compris.

À essayer :

- **les réglages** : *Mises à jour* dit « Version 0.4.0, qui se fait passer pour la 0.3.0
  publiée », en *Automatiques* ;
- **une quinzaine de secondes après le lancement**, rien à faire : l'accueil dit qu'il
  télécharge et installe la 0.4.0, puis qu'elle est installée, avec **Relancer** ; le menu de
  l'icône porte en tête *Relancer pour passer à la version 0.4.0*. Rien ne se ferme de
  soi-même. Sous Windows, l'accueil grandit-il assez pour sa ligne et son bouton ?
- **Relancer**, une capture annotée ouverte dans l'éditeur sans être enregistrée : l'alerte
  « Enregistrer ? » d'abord, puis Capture-Craft se ferme et se rouvre. Ses réglages disent
  *Version installée : 0.4.0* et *À jour*, sans plus rien simuler : c'est la version
  téléchargée. Le raccourci marche-t-il après la relance ? Sous Windows, l'ancien exécutable
  attend dans un dossier `.capture-craft-mise-a-jour`, que la version relancée efface : ce
  dossier a-t-il disparu ?
- **Proposées** : refais la copie, relance, ouvre tout de suite les réglages et choisis
  *Proposées* — trop tard, elle s'installe : recommence, le choix est gardé. La 0.4.0 est
  alors *disponible*, avec **Installer** à l'accueil, dans les réglages et dans le menu ;
  rien ne s'installe sans toi. *À la demande* : plus aucune recherche de soi-même,
  *Rechercher maintenant* trouve la 0.4.0 sans l'installer ;
- **les échecs** — réseau coupé : l'accueil et les réglages disent l'échec de `curl`, et
  *Rechercher maintenant* réessaie ; sur le Mac, `chmod a-w ~/essai-mise-a-jour` avant de
  lancer : la mise à jour dit qu'elle ne peut pas écrire dans le dossier, et qu'il faut
  installer à la main (`chmod u+w` pour le rendre) ;
- **sans la variable de version**, la 0.4.0 se sait à jour et ne télécharge rien ; une
  version testable dit seulement qu'elle est d'essai.

Vu sous Linux, sur un écran virtuel, avec la 0.4.0 publiée contre la vraie release :
l'installation, l'accueil, la relance, les réglages de la version relancée. Vu sur le Mac,
par un test : la 0.4.0 publiée téléchargée, sa signature vérifiée, installée. Jamais vu : le
menu de l'icône, la relance sous macOS, et tout ce qui se passe sous Windows — `curl.exe` et
`tar.exe` du système, l'exécutable qui tourne remplacé.

**Capture-Craft parle anglais** (issue #27). Toute l'interface existe en français et en
anglais britannique : accueil, vignette, sélection, éditeur, bibliothèque, réglages, menu de
l'icône, messages d'erreur. L'application prend la langue de ton système si elle la parle,
l'anglais sinon
([ADR 0025](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0025-l-interface-parle-par-des-catalogues-types-et-sa-langue-se-d.md)).
Les réglages — *Réglages…* sous macOS, *Paramètres…* sous Windows — ont une section
**Langue** en tête : *Système*, *Français*, *English*. Le choix prend **au lancement
suivant** : la langue ne change jamais dans une fenêtre ouverte, et les réglages le disent
tant que ce n'est pas fait.

Pour passer en anglais, au choix :

- dans les réglages, *English*, puis quitte Capture-Craft par le menu de son icône et
  relance-le ;
- sous macOS, *Réglages Système › Général › Langue et région › Applications* : ajoute
  Capture-Craft, *English*. C'est le chemin qui traduit aussi les textes que macOS pose
  lui-même dans l'application, comme le menu du clic droit dans un champ de texte.

À essayer, en anglais puis de retour en français :

- **chaque fenêtre**, de l'accueil à la sélection : reste-t-il du français quelque part ?
  Note où ;
- **les textes qui débordent** : l'anglais est plus court ou plus long selon la phrase.
  Les boutons de l'accueil, les contrôles segmentés de la barre des réglages et des
  réglages eux-mêmes, la barre d'état — rien de coupé, rien qui chevauche ?
- **les tournures** : une phrase qui sonne traduite, un terme qui n'est pas celui du site
  anglais (*region*, *thumbnail*, *library*, *drawer*, *watermark*, *frame*, *bin*) ;
- **la section Langue** : choisis l'autre langue, la phrase « au prochain lancement »
  paraît ; reviens à celle en vigueur, elle part ;
- **la recherche de la bibliothèque** : `novembre` et `November` trouvent les mêmes
  captures, quelle que soit la langue de l'interface ;
- **sous macOS**, en anglais par le réglage de macOS : le clic droit dans le champ de
  recherche de la bibliothèque donne-t-il *Cut, Copy, Paste* ?

Ce qui reste en français, voulu : les messages de `ccraft`, et le détail de quelques erreurs
qui viennent du cœur — un document illisible, par exemple. Sous macOS, une langue choisie
dans *nos* réglages, différente de celle du système, ne gagne pas les textes de macOS : ils
suivent le système. Choisir une langue écrit `configuration.json` en version 2 : la 0.2.0 ne
le lirait plus, filigrane compris — elle le dirait. Revenir à *Système* le rend lisible.


**Sur le Mac, les vrais contrôles de macOS** (issue #16). Ton essai de la 0.2.0 : tout
sonnait faux. L'application imitait macOS en dessinant ; elle prend maintenant les contrôles
de macOS eux-mêmes, et egui ne dessine plus que le contenu — la capture, la grille de la
bibliothèque, le tiroir, la vignette
([ADR 0024](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)).

- **la barre d'outils** de l'éditeur et de la bibliothèque est celle de macOS : le titre à
  gauche, les boutons dans le verre de macOS 26, les SF Symbols pour icônes, les outils au
  centre en contrôle segmenté, `Copier` teinté de ta couleur d'accentuation ;
- **la barre des réglages**, sous la barre d'outils, est faite de contrôles segmentés, de
  pastilles de couleur et, pour l'étape, d'un compteur à flèches ;
- **la recherche** de la bibliothèque est le champ de recherche de macOS (`⌘F`) ;
- **l'alerte** « Enregistrer avant de fermer ? » est celle de macOS, en feuille sous la
  barre de titre ;
- **le titre** de l'éditeur est le nom de la capture ; un point dans le bouton rouge dit
  qu'elle n'est pas enregistrée ;
- **l'accueil** est fait de textes et de boutons de macOS.

Rien de cela n'a été vu sur un écran : les essais passent sur ton Mac, mais sur des fenêtres
jamais montrées. À essayer :

- **l'impression d'ensemble** : l'éditeur ressemble-t-il maintenant à Aperçu ou au Finder ?
  Qu'est-ce qui sonne encore faux ? Le contenu dessiné — la toile, le tiroir, la barre d'état
  en bas — détonne-t-il à côté des barres de macOS ?
- **chaque bouton de la barre d'outils** fait ce que dit sa bulle. Les outils : un clic en
  prend un, et la barre des réglages suit ;
- **la barre des réglages**, outil par outil : les pastilles, les épaisseurs, les tailles,
  les formes du masque ; pour le **Cadre** (`B`), les coins, le fond blanc et le creux —
  un clic les met, un deuxième les ôte ; pour le **Numéro** (`N`), les flèches du compteur ;
- **une fenêtre étroite** : réduis l'éditeur. Les boutons qui ne tiennent plus passent-ils
  dans le menu `»` au bout de la barre ?
- **l'alerte** : annote une capture, ferme la fenêtre sans enregistrer. `↩` enregistre,
  `Échap` annule, `⌘D` n'enregistre pas ;
- **le titre** : annote, le point paraît dans le bouton rouge ; enregistre, il part.
  `⌘`-clic sur le titre montre le dossier de la capture ;
- **la bibliothèque** : `⌘F` met le curseur dans la recherche ; `Copier` montre une coche
  un instant après la copie. Glisser n'est plus un bouton de la barre — macOS ne sait pas
  glisser depuis une barre d'outils : glisse la vignette de la capture, dans la grille ;
- **l'accueil**, au lancement : `↩` lance-t-il la capture ? Les textes tiennent-ils dans la
  fenêtre ?
- **le thème sombre** et une **couleur d'accentuation** claire, Capture-Craft relancé après
  chaque réglage.

Encore dessinés par egui, à juger aussi : la fenêtre des réglages, la vignette, le bandeau
de la sélection, le tiroir et son champ de recherche. Pas encore faite : la barre des menus.

**Plusieurs écrans : la capture commence sous le pointeur** (issue #23). Le raccourci fige
toujours chaque écran, mais c'est celui où est le pointeur qui prend la main : la barre des
modes y paraît tout de suite, et `Échap`, `Espace` et `W` vont à lui. Passe sur un autre
écran : la barre, le réticule et la loupe le suivent ; en mode fenêtre, la fenêtre sous le
pointeur s'éclaire, sur n'importe quel écran. Sous macOS, la sélection de chaque écran
reçoit maintenant les mouvements du pointeur sans être au premier plan : avant, un seul
écran les recevait — le premier que liste le système —, et l'écran où tu voulais capturer
restait inerte, sans réticule ni fenêtre éclairée.

À essayer, avec deux écrans — l'écran du Mac et un écran externe ; sur le PC, deux écrans,
à des échelles différentes si tu peux :

- **le raccourci, le pointeur sur l'écran externe** : la barre des modes paraît-elle en bas
  de cet écran-là, et seulement là ? Le réticule et la loupe sont-ils sous le pointeur dès
  qu'il bouge, sans cliquer ? Puis la même chose, le pointeur sur l'écran principal ;
- **une zone tracée tout de suite** sur l'écran du pointeur, sans cliquer ailleurs avant :
  l'image rangée est-elle celle que tu as tracée, et la vignette paraît-elle dans le coin de
  cet écran ?
- **d'un écran à l'autre** avant de tracer : la barre quitte-t-elle l'écran d'où tu viens —
  une seule barre à la fois ? Sous macOS, le curseur devient-il un réticule dès l'entrée sur
  l'autre écran ?
- **le mode fenêtre** (`W`) : sur chacun des deux écrans, la fenêtre sous le pointeur
  s'éclaire-t-elle au survol, et un clic la prend-il ?
- **`Échap`, `W` et `Espace`**, le pointeur sur l'écran externe : répondent-ils, sans clic
  préalable ?
- **une zone commencée sur un écran et relâchée sur l'autre** : elle s'arrête au bord du
  premier, comme avant, et l'autre écran ne doit pas prendre la main pendant le tracé.

Si un écran reste inerte, dis lequel — principal ou externe, à gauche, à droite, au-dessus —,
sur quel système, et le message de l'accueil s'il y en a un après la capture.

**Le masque prend d'autres formes, et pixelise** (issue #20). La barre de l'outil
**Masque** (`M`) a trois groupes de boutons : la forme de la zone, le motif, le grain.

- **le motif** : *mosaïque* et *aplat noir*, comme avant, qui ne gardent rien de ce qu'ils
  couvrent ; et la **pixelisation**, nouvelle : chaque carreau prend la teinte moyenne de ce
  qu'il couvre. Elle garde l'allure de la zone — les couleurs d'une photo, la forme d'un
  logo —, mais **elle ne détruit pas** : un texte court pixelisé se reconstitue en essayant
  des candidats. La bulle du bouton le dit. Pour un mot de passe, un jeton, une adresse : la
  mosaïque ou l'aplat
  ([ADR 0022](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md)) ;
- **la forme de la zone** : rectangle, ellipse, **lasso** et **main levée**
  ([ADR 0023](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md)).
  Le lasso se pose un clic par sommet. Un double-clic, `↩` ou un clic sur le premier sommet
  — plus gros que les autres — le referme. `⌫` (Retour arrière sous Windows) retire le
  dernier sommet, `Échap` l'abandonne. À main levée, le tracé se referme au relâché.

**La sélection** (`V`) prend les mêmes formes. Tracée hors des annotations, la zone choisit
toutes celles qu'elle entoure **entièrement** ; la barre dit alors « 3 annotations
choisies ». Saisir l'une d'elles les déplace toutes. Un clic dans la barre change leur
couleur ou leur taille ; `⌫` les efface ; un seul `⌘Z` / `Ctrl+Z` défait chacune de ces
actions. Un clic garde son effet : il choisit l'annotation qu'il touche, ou rien. Le lasso
de la sélection commence par un glissé hors des annotations, puis continue au clic.

À essayer :

- **un masque au lasso** autour d'un mot penché, puis à main levée autour d'une signature :
  la zone masquée est-elle celle que tu as tracée, dans l'éditeur comme dans l'image copiée ?
- **la pixelisation** d'un visage, d'un graphique, d'un paragraphe, à chacun des trois
  grains. Garde-t-elle assez de l'allure pour que l'image reste parlante ? Un texte pixelisé
  se lit-il encore, de loin, en plissant les yeux ? Dis-le : c'est ce qui décidera si elle
  reste, et avec quels grains ;
- **un aplat posé sur une pixelisation**, puis une pixelisation posée sur un aplat : rien de
  ce que l'aplat couvre ne doit se deviner autour de lui ;
- **un long lasso** — une vingtaine de sommets — sur ta plus grande capture : l'éditeur
  suit-il sans à-coup ? `⌫` pendant le lasso retire-t-il bien un sommet, et non l'annotation
  choisie ?
- **choisir à plusieurs** : un rectangle de sélection autour de trois annotations, puis
  déplace-les, recolore-les, efface-les, et annule : tout revient-il d'un coup ? Avec un
  masque dans le groupe, pousse-le contre un bord : le groupe s'arrête-t-il d'un bloc ?
- **le clavier** : `↩`, `⌫` et `Échap` tombent-ils sous la main en AZERTY, sur le MacBook
  comme sur le Magic Keyboard ?

Le document passe en **version 2** du format dès qu'il porte un masque en ellipse, au lasso
ou à main levée, ou une pixelisation ; les masques rectangulaires en aplat ou en mosaïque
restent en version 1. La 0.1.0, si elle est installée, dira illisible une capture qui en
porte, comme une capture à étapes.

L'essai de `ccraft`, plus bas, porte maintenant une pixelisation en ellipse sur les trois
boutons de la fenêtre — leurs couleurs restent —, une autre sur le titre, et une mosaïque au
lasso sur le numéro de commande.

**Le filigrane** (issue #21). *Réglages…* sous macOS, *Paramètres…* sous Windows — dans le
menu de l'icône, ou le rouage en haut à droite de l'accueil — ouvre une fenêtre qui règle un
filigrane : un texte d'une à cinq lignes, un logo PNG à sa gauche, ou les deux. Il se pose
**à la copie**, **à l'enregistrement**, ou aux deux :

- *à la copie* : l'image copiée depuis la vignette, la bibliothèque, le tiroir et l'éditeur ;
- *à l'enregistrement* : l'image de la bibliothèque — celle que le Finder montre et que le
  glisser-déposer emporte — et l'image exportée.

L'original, dans `.originaux`, et les annotations ne le portent jamais : retirer le
filigrane, c'est changer le réglage, pas retoucher les captures
([ADR 0020](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md)).
Son allure : graisse, couleur, liseré, opacité, hauteur — selon la taille de l'image, ou en
pixels —, angle. Sa place : un des neuf coins et bords, avec une marge, ou en mosaïque sur
toute l'image. L'aperçu, à droite, est rendu comme l'image qui sortira. Un réglage
s'applique tout de suite, et s'enregistre dans
`~/Library/Application Support/Capture-Craft/configuration.json` sous macOS,
`%APPDATA%\Capture-Craft\configuration.json` sous Windows
([ADR 0019](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)).
À essayer :

- **à la copie seulement** : règle un texte, coche « À la copie ». `Copier` depuis la
  vignette, la bibliothèque, l'éditeur, puis colle dans Mail ou Teams : l'image porte-t-elle
  le filigrane, et le message dit-il « avec le filigrane » ? Le fichier de la bibliothèque,
  lui, ne le porte pas ;
- **à l'enregistrement** : coche-le, prends une capture. Son image, dans le Finder ou
  l'Explorateur, le porte-t-elle ? Glissée vers Mail ? Exportée depuis l'éditeur ?
- **les deux** : l'image copiée porte-t-elle le filigrane **une seule fois** — pas plus
  opaque que celle de la bibliothèque ?
- **change le réglage**, puis copie ou glisse une capture prise avant : porte-t-elle le
  nouveau ? Une capture qu'on ne sort pas garde l'ancien dans le Finder : c'est voulu ;
- **un logo** : *Choisir une image PNG…*, puis déplace ou efface le fichier choisi. Le
  logo reste-t-il ? Net, petit comme grand ?
- **la mosaïque**, un angle : l'aperçu suit-il les curseurs sans traîner ? Sur l'écran
  Retina et sur un écran externe, la hauteur « selon l'image » tient-elle la même place ?
- **un cadre** — *ombre*, *déchiré*, *passe-partout* — sur une capture, puis copie-la : le
  filigrane reste-t-il sur la capture, sans déborder dans la marge, l'ombre ou au-delà des
  dents ? Garde-t-il la même taille qu'avant le cadre ?
- **un texte que la police n'a pas** — du japonais, un emoji : les réglages refusent-ils, en
  disant quel caractère, et le filigrane d'avant reste-t-il posé ?
- **quitte et relance** : le réglage est-il resté ? Le menu dit-il bien « Réglages… » sous
  macOS, « Paramètres… » sous Windows ?

`essai/configuration.json` est un filigrane tout fait : copié à l'emplacement ci-dessus,
Capture-Craft éteint, il te fait partir d'un filigrane réglé, logo compris. Il remplace le
tien. `ccraft` le pose aussi sur l'essai, plus bas : son empreinte dit si ta machine dessine
le filigrane au pixel près.

**Chaque système chez lui** (issue #16). L'application prend l'allure du système qui la fait
tourner : sur le Mac celle de macOS 26, sur le PC celle de Windows 11. Elle a ses mesures, sa
police, ses dialogues, et la couleur d'accentuation choisie dans les réglages
([ADR 0021](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)).
Rien de cela n'a encore été vu sur un vrai écran : les tests passent sur le Mac, et les
écrans n'ont été regardés que sous Linux, l'allure imposée.

Sur le **Mac**, cette allure dessinée est remplacée par les contrôles de macOS : voir plus
haut. Ce qui suit ne se voit plus que dans les fenêtres encore dessinées — les réglages, la
vignette —, ou avec `CAPTURE_CRAFT_SYSTEME=macos` sur un autre système. Dans l'éditeur et la
fenêtre de la bibliothèque, telle qu'elle était dessinée :

- **la barre de titre** est fondue dans la barre d'outils. Les trois boutons de la fenêtre
  sont dedans, à gauche, et il n'y a plus de bande de titre séparée. À essayer :
  - la fenêtre se tire par un vide de la barre ;
  - un double-clic sur ce vide agrandit ou réduit, comme le règle *Réglages Système ›
    Bureau et Dock* ;
  - **chaque bouton de la barre répond au clic**, jusqu'à son bord du haut : c'est le point
    le moins sûr ;
- **les capsules** : les boutons de la barre vont par groupes, dans des capsules claires ;
  les outils forment un contrôle segmenté, l'outil en main sur une pastille grise ; `Copier`
  est une capsule bleue. Le tout ressemble-t-il à la barre du Finder ou d'Aperçu sous
  macOS 26 ? Qu'est-ce qui détonne ?
- **`Copier` répond** : après une copie — bouton, `⌘C` ou la vignette —, son icône devient
  une coche un instant ;
- **le dialogue** : ferme une capture annotée sans l'enregistrer. L'alerte doit être celle
  de macOS, étroite, avec l'icône et trois boutons empilés : *Enregistrer*, *Annuler*,
  *Ne pas enregistrer*. `↩` enregistre, `Échap` annule.

Sur le **PC** :

- **la barre de titre** prend le gris du reste de la fenêtre, et non le blanc de Windows,
  en clair comme en sombre ;
- **la vignette** a les coins arrondis de Windows 11 ;
- **l'allure de Fluent** : Segoe UI Variable, des boutons nus aux coins de 4, l'outil en
  main plein de la couleur d'accentuation ;
- **le dialogue** : *Enregistrer*, *Ne pas enregistrer*, *Annuler*, côte à côte, dans une
  bande grise en bas ;
- **la barre des modes** de la sélection est en haut de l'écran, et les messages paraissent
  en carte, en bas de la toile.

Sur **les deux machines**, ce que le système dit est lu **au lancement** : quitte
Capture-Craft depuis le menu de son icône, et relance-le après chaque réglage.

- **la couleur d'accentuation** :
  - Mac : *Réglages Système › Apparence* ;
  - PC : *Paramètres › Personnalisation › Couleurs*.

  Prends-en une claire, jaune par exemple : `Copier` et la sélection la prennent-ils, et
  leur texte reste-t-il lisible ?
- **moins d'animations** :
  - Mac : *Accessibilité › Réduire les animations*, sous *Mouvement* ou *Affichage* selon
    la version ;
  - PC : *Accessibilité › Effets visuels › Effets d'animation*.

  Les icônes ne font plus leur geste, et la coche de `Copier` paraît sans bouger ;
- **Mac seulement** : *Accessibilité › Affichage › Augmenter le contraste*. Les textes
  seconds et les filets sont-ils plus marqués ?
- **le thème sombre**, dans les deux cas.

Pour voir l'allure d'un autre système, quitte d'abord Capture-Craft, puis lance-le ainsi :

- Mac, dans le Terminal :
  `CAPTURE_CRAFT_SYSTEME=windows ~/Downloads/capture-craft-*/Capture-Craft.app/Contents/MacOS/capture-craft` ;
- PC, dans PowerShell :
  `$env:CAPTURE_CRAFT_SYSTEME='macos'; .\windows\capture-craft.exe`.

Les valeurs possibles sont `macos`, `windows` ou `linux`. La police d'un autre système n'est pas
cherchée : sur le Mac, l'allure de Windows s'écrit en Inter. Depuis l'issue #89, les couleurs sont
les mêmes partout : il n'y a plus de thème à imposer.

**Les étapes numérotées** (issue #17). Dans l'éditeur, l'outil **Numéro** — le cercle marqué
1, avant-dernier de la barre, touche `N` — pose d'un clic une pastille numérotée : 1, puis 2, puis
3… La barre de réglages donne sa couleur, sa forme — ronde ou carrée —, sa taille, et le
numéro **suivant**. À essayer :

- **pose** trois étapes : 1, 2, 3 ? Change le numéro suivant — `+`, `−`, ou tape-le dans le
  champ — à 10 : la suivante porte-t-elle 10, puis 11 ? Reviens à 1 : la suite repart-elle de
  là ?
- **annule** (`⌘Z`, `Ctrl+Z`) une étape posée au mauvais endroit : la suivante reprend-elle
  le même numéro ?
- **choisis** une étape (outil Sélection, `V`) : la barre dit « Numéro » ; change-le, ou sa
  couleur, sa forme, sa taille. Elle se déplace comme le reste ;
- **un numéro long** — 10, 100 — : la pastille s'allonge-t-elle proprement, les chiffres
  gardant leur taille ? Sur le jaune et le blanc, le numéro est-il sombre, et blanc sur les
  autres couleurs ?
- **enregistre, ferme, rouvre** : les étapes reviennent-elles, et le suivant reprend-il après
  la dernière ?

Le document passe en **version 2** du format dès qu'il porte une étape ou un cadre
([ADR 0017](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)).
Sans l'une ni l'autre, il reste en version 1. Si la 0.1.0 publiée est aussi installée, elle partage la
bibliothèque : une capture qui porte une étape ou un cadre y sera dite illisible — « document en version
2 du format, inconnue de cet outil » —, sans qu'elle y touche ; les autres s'ouvrent comme
avant.

L'essai de `ccraft`, plus bas, porte trois étapes et un cadre : son empreinte dit aussi si ta
machine dessine les numéros et le cadre au pixel près.

**Le cadre** (issue #18). Le dernier outil, **Cadre** — `B`, le carré dans un carré au bout
de la barre —, ne dessine rien sur l'image : sa barre choisit un style, puis ce qui le règle.

- **six styles** : *sans cadre* ; *filet*, un trait autour ; *ombre*, la capture flotte
  au-dessus de la page ; *déchiré*, des bords arrachés ; *relief*, un cadre en biseau ;
  *passe-partout*, une large marge colorée ;
- **leurs réglages**, selon le style : la couleur, trois tailles, les coins arrondis, les
  côtés déchirés, un fond blanc plutôt que transparent, le relief en creux ;
- le cadre **s'enregistre** avec les annotations, se rouvre, s'annule (`⌘Z` / `Ctrl+Z`), et
  sort avec l'image : `Copier`, l'export, l'image de la bibliothèque ;
- dans l'éditeur, un **damier** montre ce qui sera transparent, et la barre d'état la
  taille de l'image encadrée.

À essayer :

1. **Les styles.** Ouvre `essai/capture.json` dans l'éditeur (`⌘O` / `Ctrl+O`) : il porte un
   fond dégradé, que la barre du cadre doit reconnaître. Passe en revue les six styles,
   leurs tailles, leurs options. Lesquels gardes-tu ? Lequel manque ? Les tailles sont-elles
   les bonnes ?
2. **La transparence au collage.** Style *ombre*, sans fond blanc : `Copier`, puis colle dans
   Teams, Mail, une issue GitLab — et sous Windows, dans Paint et Word. L'ombre reste-t-elle
   une ombre, ou devient-elle un rectangle noir ? Recommence avec le fond blanc.
3. **Deux écrans.** Sur l'écran du Mac et sur un écran externe ordinaire, un filet moyen
   a-t-il la même épaisseur à l'œil ?
4. **Une grande capture.** Sur ta plus grande capture, change de style : combien de temps
   avant de voir le cadre ? Annoter ensuite reste-t-il fluide ?
5. **Rouvrir.** Enregistre, ferme l'éditeur, rouvre la capture depuis la bibliothèque : le
   cadre est-il là, et la barre montre-t-elle son style ?

**La bibliothèque dans l'éditeur** (issue #15) : un tiroir, à gauche, sous les barres
d'outils. Il s'ouvre et se ferme par le premier bouton de la barre, ou `⌘B` / `Ctrl+B` ; on
l'élargit en tirant son bord, et le tirer tout à gauche le referme.

- **un clic** sur une capture l'ouvre dans l'éditeur. Des annotations non enregistrées ?
  L'éditeur demande d'abord ;
- **chercher** : `⌘F` / `Ctrl+F` ouvre le tiroir et va au champ ;
- **au clic droit** : ouvrir, copier, *Afficher dans le Finder* ; et l'on glisse une capture
  du tiroir vers une autre application ;
- **pas de corbeille** dans le tiroir : la capture jetée pourrait être celle qu'on annote. Le
  bouton à droite du champ ouvre la fenêtre de la bibliothèque, où elle est.

**`Copier` donne un PNG** (issue #19). Sous macOS, l'image copiée — depuis la vignette, la
bibliothèque ou l'éditeur — arrivait en TIFF non compressé : collée dans Mail ou Teams, elle
pouvait devenir un fichier `.tiff` de quatre octets par pixel. Le presse-papiers reçoit
désormais du PNG, le format de l'export. Sous Windows, il en recevait déjà.

À regarder, sur le Mac : `Copier`, puis colle dans Mail, Teams, une issue GitLab, Aperçu
(*Fichier › Nouveau depuis le presse-papiers*). La pièce jointe est-elle un `.png`, et de
quel poids, comparé au fichier de la bibliothèque ? Puis `Copier` et `⌘V` dans l'éditeur :
l'image s'y ouvre-t-elle encore ?

**La fenêtre de la bibliothèque** (issue #10), toujours à essayer. *Ouvrir la bibliothèque*,
depuis le menu de l'icône ou l'accueil, ne montre plus le dossier dans le Finder : une
fenêtre s'ouvre, les captures par mois, la plus récente en tête.

- **chercher** : l'application, le titre de la fenêtre, la date — « safari », « novembre »,
  « releve » trouve « Relevé ». Pas encore le texte *dans* les images ;
- **d'une capture**, ce que fait la vignette : copier, glisser, annoter (double-clic ou `↩`),
  plus *Afficher dans le Finder* ; tout cela aussi au clic droit ;
- **la corbeille** : une capture y va entière — son image, son original et ses annotations
  ([ADR 0014](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0014-supprimer-une-capture-ses-trois-fichiers-a-la-corbeille-l-or.md)) ;
- **ce qu'on a effacé ailleurs** : une image supprimée dans le Finder laisse son original,
  masques ôtés, dans le dossier caché. La fenêtre le dit, et offre de restaurer l'image ou
  de jeter le reste.

**Le premier retour** (issue #9), toujours à essayer :

- **la barre des menus en double**, après `⇧⌘4` : les fenêtres de sélection passent
  désormais au-dessus de tout, barre des menus comprise, et si elles n'y arrivent pas, la
  fenêtre d'accueil le dit ;
- **une fenêtre seule** : dans la sélection, `W` — ou `Espace`, comme après `⇧⌘4` sous
  macOS — passe en mode fenêtre ; la fenêtre sous le pointeur s'éclaire, un clic la prend.
  Une barre, en bas de l'écran, montre le mode et se clique. La fenêtre se découpe dans
  l'écran figé : sans ombre, et ce qui la couvre est dans l'image
  ([ADR 0013](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0013-la-capture-d-une-fenetre-se-decoupe-dans-l-ecran-fige.md)) ;
- **une icône**, dans le Dock et le Finder, la barre des tâches et l'Explorateur ;
- **plus près de macOS** : la police de l'interface est celle du système — SF Pro sous
  macOS, Segoe UI sous Windows —, l'accueil porte l'icône et range ses boutons à la façon
  du système, et le menu de l'icône montre le raccourci comme les menus d'Apple.

**La chaîne** (issue #8) reste à essayer en entier. **Tout ce qui touche au système —
capture, raccourci, icône, glisser, police — n'a jamais tourné ailleurs que chez toi** : sous
Linux, il se compile et se contrôle, et le parcours entier tourne avec une capture factice ;
sur le Mac, les tests passent, mais personne n'a regardé l'écran. Attends-toi à ce qu'un
essai échoue ; un échec doit se dire, à l'écran ou dans la fenêtre d'accueil.

La bibliothèque : une image par capture, déjà aplatie, au nom daté —
`2026-11/2026-11-19 14.02.11 Safari.png`. L'original et ses annotations sont à part, dans
`.originaux`, un dossier caché ([ADR 0011](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)).

## Préparer, une fois

**macOS** — rien à débloquer si la version a été déposée sur le Mac. Deux réglages :

- **le raccourci** : `⇧⌘4` appartient au système. Dans *Réglages Système › Clavier ›
  Raccourcis clavier… › Captures d'écran*, décoche « Enregistrer une image de la zone
  sélectionnée dans un fichier ». La fenêtre d'accueil de Capture-Craft dit si c'est fait ;
  `Réessayer` relit le réglage ;
- **l'enregistrement de l'écran** : à la première capture, macOS le demande. Accorde-le dans
  *Réglages Système › Confidentialité et sécurité › Enregistrement de l'écran et de l'audio
  du système*, puis quitte Capture-Craft et relance-le. La version d'essai s'y appelle
  **« Capture-Craft essai »** : « Capture-Craft » est la version installée dans
  `/Applications`, qui garde sa propre autorisation (ADR 0044).

**Windows**, dans PowerShell, depuis le dossier décompressé :

```powershell
Unblock-File windows\capture-craft.exe, windows\ccraft.exe
```

Puis **le raccourci** : Windows 11 garde `Impr. écran` pour son outil Capture. Dans
*Paramètres › Accessibilité › Clavier*, désactive « Utiliser la touche Impr. écran pour
ouvrir la capture d'écran », puis `Réessayer` dans la fenêtre d'accueil.

## Essayer la chaîne

Lance Capture-Craft : double-clic sur `Capture-Craft.app`, ou sur `windows\capture-craft.exe`.
La fenêtre d'accueil s'ouvre : l'état du raccourci, le dossier de la bibliothèque, ce qui a
échoué. Ferme-la : Capture-Craft reste, son icône dans la barre des menus ou la zone de
notification.

1. **Le raccourci.** `⇧⌘4`, ou `Impr. écran`. Chaque écran se fige-t-il, entièrement —
   barre des menus et Dock compris, barre des tâches comprise ? **La barre des menus
   paraît-elle une seule fois**, l'image figée, sans la vraie par-dessus — y compris avec
   plusieurs écrans, et une application en plein écran ? L'image figée est-elle **nette**,
   indiscernable de l'écran d'avant ? Une bordure jaune paraît-elle sous Windows ? `Échap`
   doit tout annuler, sans rien ranger.
2. **Une zone.** Trace-la. La loupe montre-t-elle des pixels francs, et dessous la couleur du
   pixel qu'elle cerne ? `C` la copie, sans rien ranger. Les dimensions annoncées pendant le
   tracé sont-elles celles de l'image rangée ?
3. **Une fenêtre.** `W` ou `Espace`, puis survole les fenêtres : celle qu'on voit sous le
   pointeur s'éclaire-t-elle — pas une autre, derrière ou à côté —, avec son application ?
   Un clic : l'image rangée est-elle exactement la fenêtre, et porte-t-elle le nom de son
   application ? Essaie aussi la barre en bas de l'écran, et un tap du pavé tactile.
4. **Deux écrans de densités différentes** — l'écran du Mac et un écran externe, par exemple.
   La barre des modes paraît sur l'écran du pointeur, et le suit. Une zone s'arrête au bord
   de l'écran où elle commence : c'est voulu, une image composée
   des deux serait floue d'un côté. Commence une zone sur chacun des deux : chaque image
   rangée est-elle nette, et découpée exactement où tu as tracé ?
5. **La vignette**, dans le coin de l'écran de la capture. `Copier`, puis colle dans Teams,
   Mail, une issue GitLab. Puis **glisse** l'image de la vignette — ou le bouton à côté de
   `Copier` — vers les trois mêmes. L'image arrive-t-elle, et est-ce bien l'image, pas un
   lien ni un fichier vide ?
6. **Annoter.** Le crayon de la vignette ouvre l'éditeur sur la capture. Une flèche, un
   masque, deux étapes numérotées, puis enregistre (`⌘S`, `Ctrl+S`). La vignette
   montre-t-elle l'image annotée ?
7. **La bibliothèque.** *Ouvrir la bibliothèque*, depuis le menu de l'icône ou l'accueil.
   - Les captures y sont-elles toutes, par mois, la plus récente en tête, avec leur
     application ? Les aperçus sont-ils nets ? Avec beaucoup de captures, la fenêtre
     reste-t-elle fluide quand on la fait défiler ?
   - Cherche une application, un mot du titre d'une fenêtre, un mois. `⌘F` / `Ctrl+F`
     va au champ, `Échap` l'efface.
   - Choisis une capture : `Copier` (ou `⌘C`), colle dans Teams ou Mail ; puis **glisse**
     l'aperçu vers les mêmes. Une capture masquée arrive-t-elle **masquée** ?
   - Double-clic : l'éditeur s'ouvre-t-il sur elle ? Enregistre une flèche : l'aperçu
     suit-il ?
   - *Afficher dans le Finder* (ou l'Explorateur) : montre-t-il l'image, sans le dossier
     `.originaux` ?
   - *Mettre à la corbeille* (`⌘⌫`, `Suppr`) : dans la Corbeille, trouves-tu **trois**
     fichiers — l'image, l'original, le `.json` ? Sous macOS, *Remettre* marche-t-il ?
   - Efface une image **dans le Finder**, puis reviens à la fenêtre : dit-elle qu'un
     original reste ? *Restaurer les images* la rend-il, masques compris ?
8. **Le tiroir de l'éditeur.** Ouvre l'éditeur, depuis la vignette ou le menu de l'icône.
   - Le tiroir est-il là, à gauche, la capture ouverte mise en évidence ? `⌘B` le
     ferme-t-il et le rouvre-t-il, en glissant ? Et le premier bouton de la barre ?
   - Clique une autre capture : s'ouvre-t-elle ? Trace une flèche, puis clique-en une
     troisième : l'éditeur demande-t-il d'enregistrer ? Après `Enregistrer`, l'aperçu de
     la première montre-t-il la flèche ?
   - Glisse une capture du tiroir vers Teams ou Mail : arrive-t-elle, masques compris ?
   - Prends une capture pendant que l'éditeur est ouvert : entre-t-elle dans le tiroir ?
   - Le tiroir te gêne-t-il pour annoter, sur l'écran du Mac sans écran externe ?
9. **Le filigrane**, réglé à la copie et à l'enregistrement : les points 5 à 8 refaits — la
   vignette, l'éditeur, la bibliothèque, le tiroir —, l'image collée et l'image glissée
   portent-elles le filigrane, une seule fois ? Puis décoche les deux : plus rien ne le
   porte, même une capture prise pendant qu'il était coché, une fois copiée ou glissée ?
10. **Quitter**, depuis le menu de l'icône, l'éditeur ouvert avec une annotation non
   enregistrée : Capture-Craft doit demander d'enregistrer, et `Annuler` doit le garder ouvert.
11. **L'icône et l'allure.** L'icône de Capture-Craft paraît-elle dans le Dock — l'éditeur
   ouvert — et dans le Finder, dans la barre des tâches et l'Explorateur ? L'accueil et
   l'éditeur te semblent-ils encore « hors de l'univers Apple », et où ?
12. *macOS* — **la version suivante** : quand une nouvelle version sera déposée, la première
   capture doit marcher sans redonner l'autorisation d'enregistrer l'écran
   ([ADR 0012](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/main/docs/adr/0012-les-versions-de-developpement-pour-macos-se-signent-d-une-id.md)).
   Dans celle-ci, note seulement si l'autorisation a été demandée une fois, et une seule.

L'éditeur s'ouvre aussi seul, depuis le menu de l'icône : tout ce qu'il faisait avant — les
outils et leurs lettres, le texte au clavier AZERTY, les accents par touches mortes,
`Copier`, l'export — est toujours là, et toujours à essayer.

Et dis ce qui gêne : ce qui manque, ce qui est lent, ce qui surprend.

## Vérifier le rendu

```sh
macos/ccraft rendre essai/capture.json --sortie aplatie.png          # macOS
windows\ccraft.exe rendre essai\capture.json --sortie aplatie.png    # Windows
```

Le JSON affiché doit avoir pour `sha256` :

```
{{EMPREINTE}}
```

Puis le même essai, avec le filigrane d'`essai/configuration.json` :

```sh
macos/ccraft rendre essai/capture.json --filigrane essai/configuration.json --sortie filigranee.png
windows\ccraft.exe rendre essai\capture.json --filigrane essai\configuration.json --sortie filigranee.png
```

Son `sha256` doit être :

```
{{EMPREINTE_FILIGRANE}}
```

Si c'est le cas, ta machine dessine exactement les mêmes pixels que celle qui a construit la
version — annotations, filigrane, puis cadre. `filigranee.png` montre la mosaïque arrêtée
aux coins arrondis de la capture : le dégradé n'en porte pas. Sinon, rends les deux JSON, et
`filigranee.png`.

## Ce qu'il faut rendre

Dans l'issue que cite la demande de fusion, pour chaque machine :

- pour le skill, à chaque essai : s'il s'est chargé de lui-même, l'image rendue, ce qui
  clochait — et si c'est ce que tu attendais de l'issue, ou s'il te faut aussi un serveur
  MCP, pour Claude Desktop par exemple ;
- tes réponses aux trois essais des dialogues sous Windows, aux six essais des deux écrans, aux six
  essais du masque, aux douze points et aux cinq essais du cadre ;
- tes réponses aux essais de la notice — projecteur, loupe, bulle, fond ;
- l'essai du mode opératoire : le choix, le dialogue, le dossier écrit, et `README.md` tel
  que le montre ton lecteur de Markdown ;
- ce qui gêne, les deux `sha256`, et tout message d'erreur — ceux de la fenêtre d'accueil
  compris.
