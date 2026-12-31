# Enregistrer une région en GIF ou en vidéo

Pendant une capture, appuie sur **G** pour un GIF animé ou sur **V** pour une vidéo. Trace la
région, puis `Entrée` ou **Enregistrer**. L'écran figé s'en va, l'écran réel revient, et
l'enregistrement commence.

La région reste posée tant que tu n'as pas lancé. Tu peux la déplacer, l'étirer ou la retracer.
**L** reprend la dernière.

## Avant de commencer

| Réglage | Où | Valeurs |
| --- | --- | --- |
| Cadence d'un GIF | menu de la barre | 5, 10, 15, 20 ou 25 images par seconde |
| Largeur d'un GIF | menu de la barre | 480, 640, 960 ou 1 280 pixels au plus, ou celle de la région |
| Son du bureau d'une vidéo | bouton de la barre, ou **S** | **oui** ou **non**, écrit sur le bouton |

Ces choix durent tant que l'application tourne. Au départ, le bouton dit **Son du bureau : non**.

Si le son ne peut pas être pris, rien ne commence. L'application dit pourquoi et propose
d'enregistrer sans le son ou de renoncer.

## Pendant

Un contour rouge entoure la région. Un panneau montre la durée, le poids du fichier et, pour une
vidéo avec son, le niveau du son. Une vidéo sans son y porte **Muet**. Ni le contour ni le panneau
n'entrent dans le fichier.

- **Arrêter** garde le fichier. Le raccourci de capture et le menu de l'icône font de même.
- **La corbeille** abandonne, après une confirmation. Aucun fichier ne reste.

Sous Linux, une région qui couvre tout l'écran ne laisse pas de place au panneau. Arrête alors par
le raccourci de capture.

## Après

Le fichier rejoint la bibliothèque, dans le mois et le projet de tes captures, sous un nom comme
`2026-12-31 14.02.11 Safari.gif`. Sa carte paraît dans le coin de l'écran : **Lire**, **Copier**,
ou glisse-la vers une autre application. C'est le fichier qui se copie.

Dans la bibliothèque, la vue **Enregistrements** les montre tous. Un double-clic lit un GIF sur
place, en boucle. Une vidéo s'ouvre dans le lecteur du système.

Un enregistrement ne se retouche pas : ni coupe, ni annotation, ni masque. Ce qui passe à l'écran
est dans le fichier. Vérifie-le avant de l'envoyer.

## Selon le profil

- **Confidentiel** n'enregistre pas, et le dit dès la sélection.
- Un profil qui contrôle ce que tu partages garde le fichier dans la bibliothèque, mais refuse de le
  copier ou de le glisser : l'application ne sait pas chercher des données sensibles dans un film.
  Le menu de la carte ouvre toujours son dossier.

## Les fichiers

| | GIF | Vidéo |
| --- | --- | --- |
| Format | GIF animé, en boucle | MP4, H.264, et AAC pour le son |
| Cadence | celle que tu choisis, au plus | 30 images par seconde, au plus |
| Taille | la largeur choisie, au plus | celle de la région, au pixel, jusqu'à 4 096 pixels de côté |
| Durée | sans limite | sans limite |

Rien ne s'écrit quand rien ne bouge : une région fixe pèse peu. Un GIF pèse vite plus lourd qu'une
vidéo : préfère la vidéo dès que beaucoup de choses bougent.

## Par système

| Système | Écran | Son du bureau |
| --- | --- | --- |
| macOS 14 ou plus récent | ScreenCaptureKit, avec l'autorisation des captures | la même autorisation, rien d'autre à installer |
| Windows 11 | Windows Graphics Capture | la sortie par défaut |
| Linux | Hyprland, par `wlr-screencopy` | la sortie par défaut de PipeWire ou de PulseAudio |

## Limites connues

- Une vidéo perd une ligne ou une colonne de pixels si une dimension de la région est impaire.
- Au-delà de 4 096 pixels de côté, ou d'une surface de 4 096 × 2 304, la vidéo est réduite.
- Une très grande région demande du processeur. Si la machine ne suit pas, des images manquent ;
  l'heure et le son restent justes.
- Si la machine s'éteint ou si l'application est tuée pendant l'enregistrement, le fichier est
  perdu. Quitter l'application normalement l'achève.
- Le disque presque plein arrête l'enregistrement et garde ce qui précède.
- Si l'écran est débranché, ou change de taille ou de sens, l'enregistrement s'arrête et garde ce
  qui précède.
- Sous Linux, un écran tourné demande Hyprland 0.54 ou plus récent.
- Un changement de sortie du son en route se suit ; le son peut manquer un instant.
- Sur un Windows sans carte graphique, la sélection ne s'ouvre pas, donc rien ne s'enregistre
  (issue #319). La variable d'environnement `WGPU_DX12_PRESENTATION_SYSTEM=Visual` l'évite.

## Ce qui a été mesuré

Le 31 décembre 2026, avec la version de production, dans deux machines virtuelles sans carte
graphique :

| Mesure | Hyprland 0.57 | Windows 11 24H2 |
| --- | --- | --- |
| Mémoire, vidéo de 10 minutes avec le son | 276 Mo à la 4ᵉ minute, 278 Mo à la 10ᵉ (1 280 × 720) | de 319 à 323 Mo, de la 1ʳᵉ à la 10ᵉ (880 × 600) |
| Écart entre un éclair et son bip, sur 10 minutes | médiane de −15 à −57 ms, la même au début et à la fin | médiane de 4 ms ; −6 ms la première minute, −4 ms la dernière |
| Le même écart quand la sortie du son change en route | inchangé | pas mesuré |
| Contour et panneau dans le fichier | aucun pixel, en GIF comme en vidéo | absents d'une vidéo de tout l'écran, panneau posé dessus |

Un écart négatif veut dire que l'image suit le son. Sous Hyprland, il a atteint −400 ms pendant une
minute où la machine hôte était surchargée, puis il est revenu à sa valeur.

Sur un Mac, le GIF et la vidéo avec le son ont été faits et relus à la main, le même jour.

Le banc sans interface enregistre une vraie région sous Hyprland :

```sh
BANC=Virtual-1,1,0,100,50,800,600,1920,1080,mp4,son,12,/chemin/essai.mp4 \
  cargo test --release -p ccraft-app --bin capture-craft \
  enregistrement::source::tests::banc -- --ignored --nocapture
```

Dans l'ordre : l'écran, son échelle, sa rotation ; `x`, `y`, la largeur et la hauteur de la région ;
la largeur et la hauteur de l'écran, en pixels ; `gif` ou `mp4` ; `son` ou `sans` ; la durée en
secondes ; le fichier à écrire.

La décision et ses raisons : [ADR 0086](adr/0086-un-enregistrement-s-encode-par-nous-et-se-range-en-un-seul-f.md).
