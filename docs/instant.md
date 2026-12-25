# Saisir l’instant

Dans la **Bibliothèque**, clique sur le viseur **Saisir l’instant**, à côté du
dossier des guides, ou ouvre le menu **•••**. Tu peux commencer sans sélectionner
de capture. Pour découvrir le fonctionnement sans autoriser la prise d’écran,
utilise **Essayer avec une alerte**.

## Retrouver une erreur qui vient de disparaître

1. Clique sur **Actualiser**. Choisis la fenêtre qui affichera l’erreur.
   Laisse-la entièrement dégagée. Place la bibliothèque et les commandes
   flottantes à côté. Donne-toi un délai si nécessaire.
2. Choisis **Retour manuel**, puis 5, 10 ou 30 secondes. Clique sur **Démarrer**
   avant de reproduire le problème. La pellicule se remplit à partir de ce moment.
3. Quand le message disparaît, clique sur **Arrêter et relire**. La barre
   d’espace fait de même si le panneau a le clavier. **Pause** suspend la prise.
   **Reprendre** reprend la série, sans compter le temps de pause. La première
   vue à la reprise sert de nouveau point de départ pour la détection en direct.
4. Parcours les miniatures avec les flèches gauche et droite, **Début** et **Fin**.
   Les prises identiques consécutives occupent une case avec leur nombre et
   les horaires de début et de fin. À 100 % et à 200 %, fais défiler l’image
   pour vérifier un détail. **Ajuster** remet la vue entière à l’écran.
5. Pour garder une image seule, applique tes masques puis choisis **Copier
   cette vue** ou **Exporter cette vue**. Pour une séquence, garde la
   pellicule ouverte et sélectionne l’image de l’incident.

**Tout effacer** ferme la session et oublie le contenu de l’atelier, y compris
le témoin et les réglages temporaires. Pendant l’acquisition, **Échap** dans
le panneau de capture a le même effet. En relecture, utilise **Tout effacer**.
Fermer le panneau flottant arrête les prises et laisse la série à relire.
Fermer la bibliothèque ou quitter l’application arrête aussi les prises. Si
rien n’est sorti de la série, la fenêtre reste et te le demande. **Continuer**
te laisse exporter ce que tu veux garder. **Fermer et effacer**, ou fermer
de nouveau pendant la question, abandonne la série. Les copies et fichiers que tu
as déjà créés restent à leur destination.

## Planifier des prises

| Mode | Réglage initial | Arrêt |
| --- | --- | --- |
| Retour manuel | 5 s d’historique, 200 ms entre prises | Sur demande |
| Au changement | Même historique et critère local | Après l’événement ou sur demande |
| Différé | 3 s de délai | Après une prise |
| Rafale | 5 prises à 100 ms | Au nombre demandé |
| Intervalles | 5 prises à 2 s | Au nombre demandé |

Le délai initial va de 0 à 600 secondes. La rafale et les intervalles
acceptent 2 à 600 prises. L’intervalle demandé va de 50 à 2 000 ms, jusqu’à
3 600 000 ms en mode Intervalles. À partir d’une seconde,
le panneau dit quand vient la prochaine prise. Une seule prise peut être en cours. Si la
capture ou la lecture prend plus longtemps, le panneau indique la cadence
demandée adaptée à la mémoire. Une série indique aussi les prises faites sur
le nombre demandé, comme 2 / 5. Les horaires des prises montrent la cadence
obtenue. Un état très court peut tomber entre deux prises.

## Régler un déclencheur

Pour cibler un élément, commence par **Différé**. Une fois la vue affichée,
ouvre **Déclencheur** et trace le cadre **Zone à observer**. Sans cadre, toute
la fenêtre est analysée. **Ignorer** écarte par exemple un compteur animé.
Ses pixels restent visibles. **Masquer** couvre les données privées d’un
aplat opaque dans chaque aperçu, dans le texte envoyé au moteur de lecture
et dans les sorties. Les pixels masqués sont exclus des comparaisons.
Le cadre est unique. On peut ajouter 32 exclusions et 32 masques. Pour corriger
le dernier rectangle d’un type, sélectionne l’outil et retire ce rectangle.

| Critère | Condition |
| --- | --- |
| Changement visuel | La proportion de pixels modifiés atteint la surface minimale. La dernière vue confirmée sert ensuite de référence. |
| Image témoin | Affiche l’état à reconnaître et clique sur **Prendre cette vue comme témoin**. Le motif correspond si la proportion de pixels différents reste sous la limite, aux mêmes coordonnées. |
| Couleur | Choisis une couleur ou saisis ses trois composantes. La surface minimale s’applique aux pixels de cette couleur. |
| Texte reconnu | Saisis un fragment. Le moteur local lit la zone protégée et cherche ce fragment sans tenir compte de la casse. Une erreur de lecture est signalée. |

**Apparition** attend le passage d’absent à présent. **Disparition** fait
l’inverse. Le premier échantillon établit l’état initial. La tolérance
s’applique séparément au rouge, au vert et au bleu. Une surface de 5 ‰ vaut
0,5 % des pixels analysés. La durée minimale exige plusieurs observations
si elle dépasse zéro. L’événement garde l’heure de la première observation
confirmée. Le moteur ne remplit aucun trou entre deux images.

Clique sur **Préparer la capture automatique**, puis **Remplacer la série et
démarrer**. La fenêtre et la règle restent choisies. La série précédente est
libérée. Une fois le changement confirmé, l’outil cherche l’état suivant
pendant au plus 2,5 secondes, dans la limite de l’historique disponible et
au rythme des prises. Il signale les voisins manquants.

## Rejouer sans refaire le geste

**Tester sur la pellicule** applique le même détecteur à la série conservée.
Clique sur les horaires proposés pour revoir les prises. Un changement de
règle annule les résultats précédents. Une série arrêtée avant un événement
ne permet pas de retrouver cet événement.

**Enregistrer la règle** crée un nouveau fichier JSON. Il contient les
critères, le texte recherché pour une règle de texte, les dimensions et les
rectangles. Traite ce fichier comme privé. Il ne contient ni pixels, ni nom de
fenêtre, ni autorisation. **Charger une règle** requiert une prise de mêmes
dimensions et conserve les masques déjà présents. Désigne à nouveau le témoin.
Vérifie les positions, même sur une fenêtre de dimensions identiques.

## Préparer le ticket et le guide

Choisis **Retenir comme incident**. Les deux états voisins sont proposés
automatiquement. Dans **Séquence**, clique sur les trois rôles pour les
relire. Pour élargir le contexte, choisis une autre miniature et affecte-la
à **Avant** ou **Après**. Une seule prise donne une durée observée de 0 ms.
Une image finale sans transition ultérieure indique une fin inconnue.

**Montrer les écarts** encadre les pixels modifiés et en affiche le nombre.
Chaque endroit qui change a son cadre : ce qui se trouve entre deux cadres n’a pas bougé.
Des changements dispersés partout se regroupent en quelques cadres plus larges.
Pour ne suivre qu’un détail, trace **Zone à observer** autour de lui.
La comparaison tient compte de la tolérance, du cadre et des exclusions.
Vérifie les masques sur les trois vues, notamment si les informations se
déplacent. Coche la confirmation et choisis le dossier parent. Les contrôles
de partage et le filigrane du profil s’appliquent aux images.

- **Exporter le ticket** crée `ticket-instant/ticket.md` et trois PNG aplatis.
  Le ticket indique les temps et le nombre de pixels modifiés sur la fenêtre
  entière hors exclusions et masques. Relis le texte avant de le transmettre.
- **Exporter le guide** crée `guide-instant/README.md` et les trois images
  dans le format Markdown des modes opératoires.

Ces dossiers doivent être nouveaux. Aucune destination automatique n’est
déclenchée. Si une étape manque, change d’incident ou exporte une vue seule.

## Périmètre et mémoire

Chaque prise vérifie la fenêtre désignée avant et après lecture. La série
s’arrête si son identité, sa géométrie ou sa visibilité ne peuvent plus être
confirmées. Le système peut exclure un menu dans une fenêtre séparée.
Sous Linux, la capture exige Hyprland et une cible identifiable par le
compositeur. Voir les [prérequis par système](guides.md#enregistrer-une-procédure).
Le profil Confidentiel désactive l’atelier.

La pellicule garde en mémoire au plus 256 Mio de pixels RGBA et 601
échantillons. À 3 840 × 2 160, huit vues distinctes tiennent dans ce budget.
Sur 5 secondes, l’intervalle est alors d’au moins 715 ms. L’affichage, le
témoin, les comparaisons et les traitements en cours utilisent de la mémoire
supplémentaire. Une série programmée s’arrête avec un avertissement si une
nouvelle image dépasserait le budget. La pellicule glissante laisse expirer
les vues les plus anciennes.

Les sources sont réutilisables en mémoire pendant la session, y compris sous
les masques. L’application n’écrit pas de fichier temporaire de capture. Une
opération native déjà commencée peut se terminer après l’arrêt. Sa réponse
est alors ignorée. L’effacement ne garantit pas la purge de la mémoire
virtuelle du système.
