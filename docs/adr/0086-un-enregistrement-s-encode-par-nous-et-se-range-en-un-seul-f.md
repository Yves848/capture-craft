# ADR 0086 — Un enregistrement s'encode par nous et se range en un seul fichier

- **Date** : 2026-12-31
- **Statut** : proposé
- **Portée** : l'enregistrement d'une région en GIF ou en vidéo (#317) — l'encodage, le son, le
  rangement, et ce que les profils en permettent. Applique
  l'[ADR 0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md) et complète
  l'[ADR 0069](0069-controle-du-partage.md).

## Contexte

L'application savait déjà écrire une courte démo : trente secondes, 1 920 pixels au plus, sans
son, toutes les images en mémoire. L'issue demande une vidéo sans limite de durée, avec le son du
bureau, et un GIF animé. Aucun montage : ni coupe, ni annotation, ni masque. C'est la décision
d'Yves du 31 décembre 2026.

Une bibliothèque sous GPL, AGPL ou LGPL est exclue. Cela écarte FFmpeg, x264 et gifski.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Un seul encodeur, en Rust, dans l'application | Les mêmes fichiers partout ; les essais les relisent sur les trois systèmes | Le processeur encode, pas la carte graphique | **retenue** |
| Les encodeurs des systèmes (AVAssetWriter, Media Foundation) | L'encodage matériel | Trois écritures à tenir, et rien sous Linux : Hyprland n'en fournit pas | écartée |
| Appeler un `ffmpeg` installé | Tous les formats | Il manque sous Windows et macOS, et l'enregistrement échouerait selon la machine | écartée |

Pour le GIF, une palette par image et une réduction des couleurs écrites ici. La bibliothèque
`gif` propose NeuQuant : trop lent pour suivre l'écran, et il altère les aplats d'une interface.

## Décision

**Le fichier s'écrit pendant qu'on enregistre.** Entre l'écran et l'encodeur, une seule image
attend : si l'encodeur prend du retard, la suivante la remplace. La mémoire ne dépend donc pas de
la durée. La vidéo est en H.264 (`rusty_h264`) et AAC (`ruaac`, MIT), dans un MP4 écrit par
morceaux d'une seconde.

**Le son vient du système, par sa voie officielle** : ScreenCaptureKit sous macOS, WASAPI en
boucle sous Windows, le moniteur de la sortie par défaut de PipeWire ou PulseAudio sous Linux.
L'heure de chaque bloc le place dans la piste. Un trou se comble de silence, une dérive se corrige.

**Une vidéo muette ne se fait jamais sans prévenir.** Si le son demandé ne se capte pas, rien ne
commence : l'application le dit et demande. S'il se perd en route, le panneau le dit aussitôt, et
la carte à la fin.

**Le contour et le panneau restent hors du fichier.** Le contour entoure la région sans la toucher.
Le panneau se pose à côté. S'il n'y a pas la place, macOS et Windows l'excluent de l'image. Linux ne
sait pas exclure une fenêtre : le panneau ne paraît pas, et le raccourci de capture ou l'icône
arrêtent l'enregistrement. Il ne commence pas si aucun des trois ne peut l'arrêter.

**Un enregistrement est un seul fichier**, `.gif` ou `.mp4`, dans le mois et le projet de la
capture, sous le même nom. Il n'a ni document ni original : rien ne s'y annote. Il a sa vue dans la
bibliothèque, **Enregistrements**. Tant qu'il s'écrit, il vit dans `.originaux` sous un nom
provisoire. Abandonner l'efface ; le lancement suivant efface celui d'un arrêt brutal.

**Le profil Confidentiel n'enregistre pas.** Il promet que rien ne reste sur le disque, et un film
s'y écrit par nature.

**Un profil qui contrôle le partage garde le fichier sans le laisser sortir.** Le contrôle cherche
des données sensibles dans une image ; il ne sait pas lire un film. La copie et le glisser sont donc
refusés, avec la raison. Le fichier reste dans la bibliothèque, et le dossier s'ouvre : la personne
décide alors elle-même.

**La cadence, la largeur et le son se gardent tant que l'application tourne.** Les écrire dans la
configuration en ouvrirait une version 13, que les applications déjà installées refuseraient.

## Conséquences

- La qualité est la même partout, et un défaut se corrige une fois.
- Au-delà de 4 096 pixels de côté ou de 36 864 blocs de 16 pixels, la vidéo se réduit. Une dimension
  impaire perd une ligne ou une colonne : H.264 n'en veut pas.
- Une très grande région demande du processeur. La vidéo perd des images, jamais son heure.
- Un MP4 coupé brutalement — machine éteinte, application tuée — est perdu : sa table s'écrit à la
  fin.
- Quatre dépendances de plus pour le son et l'écran, toutes sous MIT ou Apache-2.0.
