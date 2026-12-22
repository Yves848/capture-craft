# 0069 — Contrôler l’image aplatie avant le partage

## Décision proposée pour essai

L’éditeur et la capture sur écran figé utilisent le même aperçu. Il détache la sélection,
rend les annotations et le cadre avec le filigrane de la destination, puis réduit l’image
si demandé. Il encode le PNG pour mesurer son poids. La simulation de largeur et les
contours sont des indications à l’écran. La copie et l’export reçoivent le rendu vérifié.

L’OCR examine les pixels de ce rendu. Seules les coordonnées des propositions reviennent
à la fenêtre. Une mosaïque peut ressembler à du texte pour le moteur. On écarte les zones
entièrement détruites par les masques, sauf si une annotation peut s’y superposer. La
correction est un geste de l’historique, suivi d’un nouveau contrôle. Modifier le document,
la destination ou les réglages rend le contrôle précédent caduc. Une erreur de lecture
et une absence d’alerte restent distinctes.

Un blocage vaut aussi pour les sorties indirectes. Une vignette, une épingle, un glisser ou
un guide qui exige une décision renvoie vers l’éditeur. Un contrôle de lot précède la
création du dossier de sortie.

Le profil Confidentiel impose l’annotation en mémoire, même à la place d’une action rapide.
Une capture passée en mode confidentiel le reste jusqu’à sa fermeture. La chaîne refuse le
rangement, y compris si l’ouverture de la session échoue. Pour une copie autorisée, la
plateforme pose les formats image seuls. L’utilisateur peut aussi choisir un fichier PNG.
Le mode ne supprime aucun fichier existant et ne contrôle pas les copies du système ni
celles des applications destinataires. Le traitement en mémoire ne garantit pas
l’effacement physique de la mémoire ou du fichier d’échange.

## Portée

Issues #93 à #96. La configuration reste en version 12, encore non publiée.
Le document reste inchangé. Le profil de l’application ne modifie pas les commandes
autonomes de la CLI.
