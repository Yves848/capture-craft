# ADR 0080 — Un arrêt imprévu s'écrit sur la machine et l'application se relance

- **Date** : 2026-12-24
- **Statut** : proposé
- **Portée** : la fin du processus de l'application, sous les trois systèmes (issue #85)

## Contexte

L'application vit en tâche de fond. Quand elle meurt, le raccourci ne répond plus et rien ne le
dit : ni fenêtre, ni message, ni trace.

L'issue #85 rapportait une panique d'`egui-wgpu` (`renderer.rs:1033`, « Failed to create staging
buffer »), une ouverture sur dix sous Wine, sans sa cause. Elle se reproduit à l'identique — même
ligne, mêmes 36 index et 144 octets — avec un pilote Vulkan de banc qui se met à répondre
`VK_ERROR_DEVICE_LOST`. `wgpu` 30 traite comme une perte de la carte la perte elle-même, la mémoire
épuisée et toute erreur imprévue du pilote (`wgpu-core`, `handle_hal_error`). Il invalide alors
tout, et ne le dit qu'à un rappel que personne n'avait posé. Le premier dessin suivant panique,
loin de la cause.

Le même banc a montré un second silence. Sous Linux, où la boucle d'événements est la nôtre
([ADR 0057](0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)), eframe garde pour
son journal l'erreur qui l'arrête : un lancement sans carte graphique se terminait en succès,
code 0, sans un mot.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Écrire l'incident, relancer un nouveau processus | Couvre la carte perdue, la panique et l'échec au lancement par un seul chemin ; le raccourci revient seul | Ce qui n'est pas enregistré dans l'éditeur est perdu ; l'accueil se montre au retour | **retenue** |
| Recréer la carte et les textures dans le même processus | Garderait l'annotation en cours | eframe 0.37 ne sait pas remplacer sa carte : il faudrait porter son moteur de fenêtres. Et le processus resterait bâti sur un pilote dont l'état n'est plus sûr | écartée : la seule qui sauverait le travail en cours, mais elle demande de maintenir une copie d'eframe |
| Un second processus veilleur | Verrait aussi un arrêt brutal, tué de l'extérieur | Un processus de plus en permanence, à installer, signer et mettre à jour sous trois systèmes | écartée : hors de proportion avec une panne rare |
| Dire l'arrêt sans relancer | Le plus simple | Le raccourci reste mort jusqu'à ce qu'on rouvre l'application à la main | écartée, sauf quand les relances échouent |

## Décision

Un arrêt imprévu du fil principal, une carte graphique perdue ou une fenêtre qui ne s'ouvre pas au
lancement s'écrit dans `incidents.log`, à côté de la configuration, rend l'écran, puis lance une
nouvelle instance qui le dit à l'accueil.

Une relance qui s'arrête dans la minute en lance une autre, tout de suite, puis après 5 s, puis
après 20 s : un pilote qu'on remplace met quelques secondes à revenir. La troisième qui échoue le
dit par un message du système, et rien ne se relance plus.

Le journal garde 64 Kio, les incidents les plus récents. Il porte la cause, la version, le système
et les derniers avertissements des bibliothèques. Il ne quitte pas la machine, et n'est joint à
rien de lui-même.

## Conséquences

- **Ce que ça coûte** : une annotation non enregistrée est perdue, et l'accueil le dit. La panne la
  perdait déjà. Les bibliothèques graphiques écrivent maintenant leurs avertissements dans une
  mémoire de 40 lignes.
- **Ce que ça ferme** : le processus s'arrête sans dérouler sa pile (`_exit`, `TerminateProcess`),
  parce qu'un pilote perdu peut ne jamais rendre la main à sa fermeture. Un nettoyage à faire en
  partant ne peut donc pas compter sur `Drop` : il va dans `incident::finir`.
- **Ce qui ne passe pas par ici** : un processus tué de l'extérieur, une erreur mémoire du pilote
  lui-même, et la panique d'un fil de travail, dont l'application signale déjà le résultat manquant.
- **Ce qui la remettrait en cause** : une version d'eframe qui recrée elle-même sa carte graphique.
  La reprise se ferait alors sur place, et l'annotation en cours serait gardée.
