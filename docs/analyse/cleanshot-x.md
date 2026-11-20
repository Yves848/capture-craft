# Analyse — CleanShot X (macOS)

- **Date de l'analyse :** 2026-11-18 (issue #1)
- **Version regardée :** 5.0.2 du 26 octobre 2026 (5.0 sortie le 1ᵉʳ septembre 2026)
- **Méthode :** lecture des pages publiques de l'éditeur (fonctions, journal des versions,
  documentation de l'API, FAQ, tarifs) et de retours d'utilisateurs. **Aucune prise en main
  sur une machine** : cette analyse a été écrite depuis le P720, sous Linux, où CleanShot X ne
  tourne pas. Tout ce qui tient au ressenti — vitesse, fluidité — vient des retours cités, pas
  d'une mesure. Ce qui n'a pas pu être recoupé est rangé sous [Non vérifié](#non-vérifié).

## Ce que c'est

Un outil de capture **pour macOS seulement** — l'éditeur écrit qu'aucune version Windows
n'existe ni n'est prévue. Il remplace les raccourcis de capture du système, vit dans la barre
de menus, et se vend 35 $ une fois (un an de mises à jour, 19 $ par an ensuite pour continuer à
en recevoir), ou par abonnement pour l'offre Cloud Pro. Une licence vaut pour un seul Mac.

## Le geste central

Ce qui distingue CleanShot X n'est pas une fonction, c'est **ce qui se passe après la
capture** :

1. un raccourci, une sélection ;
2. une vignette apparaît dans un coin de l'écran — le *Quick Access Overlay* ;
3. depuis cette vignette, sans ouvrir de fenêtre : copier, enregistrer, annoter, épingler,
   téléverser, ou **glisser-déposer directement** dans l'application de destination.

La capture n'est ni perdue dans le presse-papiers, ni imposée dans un éditeur. Elle reste à
portée de main le temps de décider quoi en faire, puis disparaît. Tout le reste de l'outil
est construit autour de cette vignette.

## Inventaire

| Domaine | Ce que l'outil fait |
|---|---|
| **Modes de capture** | Zone, fenêtre, plein écran ; capture défilante verticale et, depuis la 4.8, horizontale, avec défilement automatique en option ; retardateur ; reprise de la zone précédente ; « capturer et épingler » en un geste. |
| **Aides à la sélection** | Réticule, loupe, gel de l'écran pendant la sélection, taille imposée, rapport d'aspect verrouillé, mémoire de la dernière sélection. |
| **Tout-en-un** | Un seul raccourci ouvre tous les modes ; des touches basculent de l'un à l'autre pendant la sélection (4.8). |
| **Capture de fenêtre** | Fond au choix — papier peint, image, couleur, transparent —, ombre activable, et ce fond **reste modifiable après coup** (4.8). |
| **Bureau** | Masquage des icônes du bureau, à la demande ou pendant la capture. |
| **Vignette d'après-capture** | Copier, enregistrer, annoter, téléverser, épingler, fermer, glisser-déposer ; restaurer une vignette fermée par erreur ; position, taille et fermeture automatique réglables ; plusieurs écrans. |
| **Historique** | Un mois de captures, filtrables par type, restaurables. |
| **Éditeur d'annotation** | Flèche (4 styles, dont courbe), rectangle plein ou vide, ligne, ellipse, texte (7 styles), crayon lissé, surligneur qui s'ajuste à la hauteur du texte, flou, pixellisation à motif aléatoire, projecteur (*spotlight*), compteur d'étapes, rognage avec aimantation, redimensionnement, rotation, pipette. |
| **Habillage** | Outil « fond » : 20 fonds et les siens, marge, alignement, rapports d'aspect, équilibrage automatique, préréglages applicables d'office. |
| **Assemblage** | Glisser une autre capture dans l'éditeur pour les assembler. |
| **Format éditable** | Fichier projet `.cleanshot`, dont les annotations restent modifiables. |
| **Reconnaissance de texte** | Sur la machine, plus de 30 langues, détection automatique de la langue, lecture des codes QR. Déclenchée par son propre raccourci, depuis le tout-en-un, ou depuis une image épinglée. Résultat dans le presse-papiers. |
| **Images épinglées** | Toujours au premier plan, taille et opacité réglables, déplacement aux flèches, et un mode verrouillé où **les clics traversent l'image** vers l'application du dessous. |
| **Enregistrement vidéo** | Zone, fenêtre ou plein écran ; MP4 (H.264) ou GIF ; micro et son du système sans pilote tiers ; clics et frappes clavier affichés ; incrustation de la webcam ; « Ne pas déranger » automatique. |
| **Studio (5.0)** | Montage après coup : zooms qui suivent le curseur, coupes, lissage du curseur, fond et marges, flou de mouvement. |
| **Nuage** | Téléversement en un geste, lien copié ; mot de passe, expiration ; commentaires, transcription des vidéos, recherche. Domaine personnalisé et SSO réservés à l'offre Pro. |
| **Automatisation** | Un schéma d'URL `cleanshot://` : une commande par mode, avec zone, écran et action d'arrivée (`copy`, `save`, `annotate`, `upload`, `pin`). |
| **Réglages utiles** | Gabarit de nom de fichier, réduction des captures Retina à 1×, conversion sRGB, formats WebP et HEIC (4.8). |

## Points forts

Classés par ce qu'ils changent au quotidien, pas par leur visibilité sur la page produit.

1. **La vignette d'après-capture.** C'est la fonction la plus citée par les utilisateurs, et
   la raison pour laquelle l'outil paraît rapide : le chemin le plus fréquent — capturer,
   déposer dans un ticket ou une conversation — ne passe par aucune fenêtre. Le
   glisser-déposer y compte autant que le presse-papiers.
2. **L'image épinglée.** Garder sous les yeux une trace d'erreur, un extrait de maquette ou un
   schéma pendant qu'on écrit dans une autre fenêtre. Le mode où les clics la traversent en
   fait un calque de référence plutôt qu'une fenêtre de plus.
3. **La reconnaissance de texte comme mode de capture.** On sélectionne une zone, le texte
   arrive dans le presse-papiers : aucune image intermédiaire à gérer. Elle lit ce qui ne se
   copie pas — une boîte de dialogue, une vidéo, un PDF scanné.
4. **Des annotations sobres et homogènes.** Peu d'outils, des styles par défaut qui vont bien
   ensemble, un compteur d'étapes, un surligneur qui épouse le texte. Une capture annotée a
   l'air soignée sans réglage.
5. **L'expurgation soignée.** Flou « sûr » et pixellisation à motif aléatoire : la zone
   masquée n'est pas reconstituable à partir du motif.
6. **La capture de fenêtre propre.** Fond, ombre, marges, masquage des icônes du bureau :
   l'image est présentable telle quelle dans un document.
7. **Les aides à la précision.** Réticule, loupe, gel de l'écran — ce dernier permet de saisir
   un menu ouvert ou une infobulle, qui disparaîtraient au premier clic.
8. **L'habillage en un geste.** Le fond et les marges, avec préréglages : utile pour une
   documentation ou une présentation, sans passer par un outil de mise en page.
9. **Un prix d'achat, pas un loyer.** L'outil continue de fonctionner sans renouvellement.

## Limites

- **macOS seulement.** C'est la raison d'être de Capture-Craft.
- **Une automatisation à sens unique.** Le schéma d'URL lance une commande et ne rend rien :
  ni chemin du fichier produit, ni code de retour, ni rappel. Un script ne peut pas enchaîner
  sur le résultat. Aucun dictionnaire AppleScript, aucune action Raccourcis native.
- **Un historique d'un mois, sans bibliothèque.** Ni étiquettes, ni recherche dans le contenu
  des captures locales, ni classement. Retrouver une capture de la saison dernière n'est pas
  prévu.
- **Pas de gabarits ni de thèmes partagés.** Sept styles de texte prédéfinis, des couleurs
  favorites, mais rien qui garantisse qu'un jeu de captures suive une charte.
- **Pas d'outil de mesure** — règle, distance entre deux éléments —, que des concurrents
  offrent.
- **La capture défilante vieillit mal sur les très longues pages** : texte minuscule à
  l'arrivée, export PDF signalé en échec en 2024. L'impression multipage de la 4.8 corrige en
  partie.
- **Pas d'annotation sur la vidéo.** Le mode Studio monte, zoome et habille ; il ne pose ni
  flèche ni texte sur l'image.
- **Le nuage est celui de l'éditeur, ou rien.** 1 Go et des plafonds mensuels sur l'offre de
  base ; pas de destination personnelle — un dépôt, un serveur à soi, une forge.
- **Fragile aux versions de macOS.** Chaque version majeure du système amène une série de
  correctifs de compatibilité, et la reconnaissance de texte a cassé sur macOS 27 avant la
  5.0.2. Les invites mensuelles d'autorisation de capture introduites par macOS 15 touchent
  ses utilisateurs.

## Ce que Capture-Craft doit en retenir

Reportés dans la [synthèse](synthese.md), où ils sont confrontés à Snagit.

- La **vignette d'après-capture** comme centre de l'outil, glisser-déposer compris.
- L'**image épinglée**, avec le mode traversé par les clics.
- La **reconnaissance de texte en mode de capture**, sans image intermédiaire.
- Le **gel de l'écran**, le réticule et la loupe.
- La **sobriété de l'éditeur** : peu d'outils, de bons défauts.
- Un **schéma de commande** — mais qui rende un résultat, ce que le sien ne fait pas.

## Non vérifié

L'[analyse de l'application installée](cleanshot-x-application.md),
du 2026-11-20, lève une partie de ce qui suit : la façon dont les raccourcis s'enregistrent,
les lettres du tout-en-un, le gabarit de nom, l'emplacement d'enregistrement. Restent non lus
les raccourcis d'usine et les touches d'outil de l'éditeur.

- **Les raccourcis globaux par défaut.** Les sources se contredisent au-delà de ⌘⇧3 (plein
  écran) et ⌘⇧4 (zone), que l'outil reprend au système. À lire dans *Réglages › Raccourcis*
  sur ton Mac. Vérifiés en revanche, dans la vignette : ⌘C copier, ⌘S enregistrer, ⌘W fermer,
  ⌘U téléverser, ⌘E annoter.
- **Les touches d'outil de l'éditeur** (A flèche, T texte, R rectangle, C compteur…) : une
  seule source tierce.
- Le gabarit de nom de fichier, l'emplacement d'enregistrement par défaut, la cadence
  maximale d'enregistrement, le comportement exact des préréglages d'enregistrement.
- La hausse de prix de 2026 (29 $ → 35 $) : source secondaire seulement.

## Sources

- Fonctions : <https://cleanshot.com/features>
- Journal des versions : <https://cleanshot.com/changelog>
- API par schéma d'URL : <https://cleanshot.com/docs-api>
- FAQ et tarifs : <https://cleanshot.com/faq>, <https://cleanshot.com/pricing>
- Nuage : <https://cleanshot.com/product/cloud>, <https://cleanshot.com/fair-use>
- Retours d'utilisateurs : <https://setapp.com/apps/cleanshot/customer-reviews>,
  <https://talk.macpowerusers.com/t/cleanshot-and-scrolling-capture/37142>,
  <https://leancrew.com/all-this/2025/10/mac-screenshots-for-the-nth-time/>
- Comparaisons : <https://setapp.com/app-reviews/cleanshot-x-vs-shottr>,
  <https://www.layerpath.com/compare/cleanshot-vs-screen-studio>
- Invites d'autorisation de macOS 15 :
  <https://tidbits.com/2024/09/23/how-to-avoid-sequoias-repetitive-screen-recording-permissions-prompts/>
