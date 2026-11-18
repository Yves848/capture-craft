# Analyse — Snagit (Windows et macOS)

- **Date de l'analyse :** 2026-11-18 (issue #1)
- **Version regardée :** Snagit 2026 — Windows 2026.4.0 du 6 octobre 2026, Mac 2026.4.3 du
  22 octobre 2026
- **Méthode :** lecture des notes de version et des articles d'assistance de TechSmith, et de
  retours d'utilisateurs. **Aucune prise en main sur une machine** : cette analyse a été
  écrite depuis le P720, sous Linux, où Snagit ne tourne pas. Les sites d'avis G2, Capterra et
  Reddit ont refusé la lecture automatique : la matière sur le ressenti des utilisateurs est
  plus mince que pour [CleanShot X](cleanshot-x.md). Ce qui n'a pas pu être recoupé est rangé
  sous [Non vérifié](#non-vérifié).

## Ce que c'est

L'outil de capture de TechSmith, sur Windows et sur macOS, rebaptisé « Camtasia Snagit » en
janvier 2026. Depuis la version 2025 il ne se vend plus qu'**à l'abonnement annuel** — autour
de 39 $ par an, sans formule mensuelle —, et demande une activation en ligne **tous les
90 jours**. Snagit 2024 est la dernière version à licence perpétuelle ; ses correctifs de
sécurité s'arrêtent le 31 décembre 2026 (le 2 octobre 2027 avec la maintenance).

Snagit existe donc déjà sur les deux plateformes. Ce n'est pas l'outil commun cherché pour
autant : les deux versions n'ont pas les mêmes fonctions, leurs raccourcis diffèrent, et leur
format de fichier commun perd des propriétés d'une plateforme à l'autre — voir
[Limites](#limites).

## Le geste central

Là où CleanShot X s'arrête à la vignette, Snagit **amène la capture dans un éditeur**, et
c'est dans cet éditeur que tout se passe :

1. une capture — la touche Impr. écran sous Windows — ;
2. l'éditeur s'ouvre sur l'image, déjà rangée dans la bibliothèque ;
3. on annote, on corrige, on assemble, on applique un gabarit ;
4. on envoie vers une destination — un fichier, Word, une conversation Teams.

Rien ne s'enregistre à la main : la capture est conservée d'office, avec la date,
l'application et le site d'où elle vient. L'outil est pensé pour **produire un document**,
pas pour passer une image.

## Inventaire

| Domaine | Ce que l'outil fait |
|---|---|
| **Modes de capture** | Zone, fenêtre, plein écran, avec aimantation aux fenêtres et aux éléments d'interface ; capture défilante manuelle (dite « panoramique » jusqu'en 2023) et automatique, verticale, horizontale ou les deux ; capture de menus, y compris en cascade ; retardateur ; capture à intervalle programmé. |
| **Tout-en-un** | Une barre dans la sélection : image, vidéo ou défilement, choisis après avoir tracé la zone. |
| **Préréglages de capture** | Des profils nommés — mode, effets, destination — chacun avec son raccourci. |
| **Dimensions** | Taille exacte imposée ; rapport d'aspect verrouillé au clavier sous Windows. |
| **Propres à Windows** | Capture d'objet d'interface, capture par imprimante virtuelle, capture HDR. |
| **Propres à macOS** | Image fixe de la webcam, capture de Mission Control, choix d'une fenêtre précise (2026). |
| **Reconnaissance de texte** | *Grab Text* à la capture ou sur une image existante ; *Edit Text* reconnaît le texte d'une capture pour le retaper, le remplacer ou l'effacer **dans l'image**. Moteur de Microsoft par défaut sous Windows depuis la 2026.4.0, celui d'Apple sous macOS. |
| **Éditeur — outils** | Flèche, ligne, texte, bulle, forme, tampon, remplissage, déplacement, sélection, flou, simplification, baguette magique, rognage, découpe, crayon, surligneur, étape, gomme, loupe. |
| **Smart Move** | Détecte les éléments d'interface d'une capture aplatie pour qu'on puisse les déplacer ou les supprimer. |
| **Simplify** | Remplace le texte et les détails d'une capture par des formes simples, en reprenant jusqu'à quatre couleurs de l'image. |
| **Cut Out** | Retire une bande verticale ou horizontale et recolle les deux bords. |
| **Smart Redact** | Détecte adresses, numéros de carte, dates, courriels, visages, adresses IP, téléphones, URL — chaque catégorie activable — et les masque. |
| **Styles** | *Quick Styles* : des styles d'outil enregistrés et rappelés d'un clic ; thèmes qui les regroupent. |
| **Gabarits** | Créer une image depuis un gabarit, ou y combiner plusieurs captures : c'est le chemin pour assembler des images. |
| **Step Capture** | Enregistre clics et glissers, capture chaque étape et rédige son texte ; export vers Word, PowerPoint, Keynote, et, sous macOS seulement, Markdown et HTML. Les frappes clavier ne sont pas enregistrées. |
| **Bibliothèque** | Tout est conservé d'office ; date, application et site relevés automatiquement ; étiquettes, recherche, filtres, tri. Plateau des captures récentes au bas de l'éditeur. |
| **Format éditable** | `.snagx`, commun aux deux plateformes depuis 2022 : les objets restent modifiables, plusieurs pages possibles. Non documenté publiquement. |
| **Vidéo** | Écran et webcam, son du système et micro, réduction du bruit, 60 images par seconde, mise en évidence du curseur, dessin à l'écran pendant l'enregistrement. Montage réduit : couper, assembler, exporter en GIF, tirer une image, diaporama commenté à partir d'images. |
| **Destinations** | Fichier, Word, PowerPoint, Excel, Slack, Teams, Google Drive, Dropbox, Box, FTP, Screencast ; sous Windows encore OneDrive, SharePoint, courriel, presse-papiers, un programme au choix. |
| **Traitement par lot** | Conversion et effets appliqués à une série d'images. |

Tout ce que TechSmith nomme « IA » dans Snagit tourne sur la machine, sans modèle génératif,
selon l'éditeur : reconnaissance de texte, détection de visages, détection d'éléments
d'interface, réduction de bruit.

## Points forts

Classés par ce qu'ils changent pour quelqu'un qui écrit de l'analyse et de la documentation.

1. **Les préréglages de capture.** Un raccourci par usage — « fenêtre avec bordure, vers le
   presse-papiers », « zone, vers le dossier du projet » — plutôt qu'un raccourci par mode,
   suivi des mêmes gestes à refaire. C'est ce qui fait de l'outil un instrument de travail
   répétable.
2. **L'outil Étape et les bulles.** Numéroter une séquence, commenter chaque point : la base
   d'un mode opératoire. Les numéros se suivent seuls.
3. **Les styles enregistrés et les thèmes.** La même flèche, la même bulle, la même couleur
   d'une capture à l'autre et d'un mois sur l'autre. C'est ce qui manque à CleanShot X pour
   tenir une charte.
4. **L'édition du contenu de la capture.** *Smart Move*, *Edit Text*, *Cut Out* : corriger une
   capture au lieu de la refaire — retirer une ligne hors sujet, raccourcir une fenêtre trop
   haute, remplacer un libellé.
5. **Simplify.** Une capture réduite à ses formes ne périme pas quand un libellé change, et
   n'expose ni données ni noms. Précieux pour une documentation d'architecture ou un support
   qui doit durer.
6. **L'expurgation assistée.** *Smart Redact* trouve ce qu'il faut masquer avant qu'on
   l'oublie — une adresse IP dans une trace, un courriel dans un en-tête.
7. **La bibliothèque.** Rien ne se perd, et la provenance est notée sans effort : retrouver
   « la capture de telle application, le mois dernier » est une recherche, pas une fouille.
8. **La capture défilante automatique**, dans les deux sens, jugée mieux réalisée que celle de
   CleanShot X par au moins un utilisateur des deux.
9. **Les destinations.** La capture part là où elle sert, sans passer par un fichier.
10. **Step Capture.** Le mode opératoire écrit pendant qu'on fait le geste — avec export
    Markdown, sous macOS.

## Limites

- **Deux versions qui ne se valent pas.** Capture d'objet, imprimante et plusieurs
  destinations sous Windows seulement ; projecteur, dégradé, export Markdown et HTML, favoris
  de bibliothèque sous macOS seulement. Les pages de TechSmith se contredisent elles-mêmes
  sur la capture de zones multiples.
- **Un format commun qui perd en route.** Un `.snagx` passé de macOS à Windows peut perdre des
  effets, des verrous d'objet, des pointillés — avec un avertissement, mais la perte est là.
- **Lent à la capture.** « Désespérément lent » sur un Mac M2 Pro, « pesant » : le reproche
  revient chez les utilisateurs des deux outils, qui donnent CleanShot X « très supérieur »
  en vitesse. Le détour obligé par l'éditeur y est pour beaucoup.
- **Abonnement et activation.** Plus de licence perpétuelle depuis 2025, pas de formule
  mensuelle, des tarifs hérités qui montent chaque année, et une vérification en ligne tous
  les 90 jours.
- **Une dépendance qui peut couper une fonction.** Une licence de moteur de reconnaissance de
  texte a expiré le 1ᵉʳ mai 2026 : les versions non mises à jour ont perdu *Grab Text*,
  *Edit Text* et *Smart Redact* d'un coup.
- **Des raccourcis pensés pour QWERTY.** L'éditeur l'écrit lui-même. Sous Windows, les outils
  s'appellent par Ctrl+1 à Ctrl+9 — sur AZERTY, la rangée des chiffres demande Maj.
- **Stabilité.** Chaque version de 2026 corrige plusieurs plantages — démarrage,
  bibliothèque, capture défilante, Step Capture. La bibliothèque a eu des défauts au-delà de
  5 000 éléments.
- **La dérive vers Camtasia.** Changement de nom, intégrations répétées avec Camtasia Online,
  hébergement Screencast plafonné à 25 vidéos : l'outil devient une porte d'entrée vers une
  suite.
- **Ni image épinglée, ni vignette d'après-capture** comparable à celle de CleanShot X dans
  la documentation lue : le plateau des captures récentes vit dans l'éditeur, pas sur le
  bureau. Une absence constatée dans des pages, pas sur l'outil — à confirmer par toi.
- **Pas de destination vers une forge ou un wiki** — ni GitLab, ni Confluence, ni Jira.

## Ce que Capture-Craft doit en retenir

Reportés dans la [synthèse](synthese.md), où ils sont confrontés à CleanShot X.

- Les **préréglages de capture**, chacun avec son raccourci.
- Les **styles enregistrés et les thèmes**.
- L'**outil Étape**, les **bulles**, la **découpe de bande**.
- L'**expurgation assistée** par détection.
- La **bibliothèque** avec provenance automatique et recherche.
- Un **format éditable** — mais documenté et identique sur toutes les plateformes, ce que
  `.snagx` n'est pas.
- Des **destinations** — mais ouvertes, ce que les siennes ne sont pas.

## Non vérifié

- **Les tarifs en dollars** des offres Business et Étudiant ; l'offre individuelle a été lue
  à 39,56 € par an sur la page officielle.
- **La structure interne de `.snagx`** — une archive ZIP de quelques fichiers JSON, selon des
  sources tierces ; aucun fichier d'exemple n'a été ouvert.
- **Les lenteurs de la bibliothèque autour de 1 000 éléments** et les échecs de démarrage
  après mise à jour : résumés d'avis, sans source directe.
- **L'effet filigrane propre à Windows** : Wikipédia seulement.
- Aucune version 2027 n'a été trouvée à la date de l'analyse, alors que TechSmith annonce une
  version majeure chaque automne.

## Sources

- Notes de version 2026 : Windows
  <https://support.techsmith.com/hc/en-us/articles/42674936732685>, Mac
  <https://support.techsmith.com/hc/en-us/articles/41975263481613>
- Notes de version 2025 : Windows
  <https://support.techsmith.com/hc/en-us/articles/39102293598349>, Mac
  <https://support.techsmith.com/hc/en-us/articles/37938520706957>
- Fonctions et nouveautés : <https://techsmith.com/snagit/features>,
  <https://www.techsmith.com/snagit/whats-new/>
- Outils de l'éditeur : <https://www.techsmith.com/learn/tutorials/section/snagit/snagit-tools/>
- Raccourcis : <https://www.techsmith.com/learn/tutorials/snagit/snagit-hotkeys/>
- Capture défilante : <https://www.techsmith.com/learn/tutorials/snagit/scrolling-capture/>
- Step Capture : <https://www.techsmith.com/learn/tutorials/snagit/step-capture/>
- Bibliothèque : <https://www.techsmith.com/learn/tutorials/snagit/snagit-library/>
- Compatibilité entre versions et format :
  <https://www.techsmith.com/learn/tutorials/snagit/version-compatibility/>,
  <https://www.techsmith.com/learn/tutorials/snagit/file-save-tips/>
- Destinations : <https://www.techsmith.com/learn/tutorials/snagit/share/>
- Fonctions dites « IA » : <https://support.techsmith.com/hc/en-us/articles/26140574750861>
- Licence de reconnaissance de texte expirée :
  <https://support.techsmith.com/hc/en-us/articles/45409168722445>
- Abonnement et licences héritées :
  <https://support.techsmith.com/hc/en-us/articles/27009223314701>,
  <https://support.techsmith.com/hc/en-us/articles/31112245401229>
- Configuration requise : <https://support.techsmith.com/hc/en-us/articles/41688606378637>
- Retours d'utilisateurs : <https://talk.macpowerusers.com/t/cleanshot-x-vs-snagit/38223>,
  <https://talk.tidbits.com/t/why-i-use-multiple-screenshot-utilities-on-the-mac/32618>,
  <https://josephnilo.com/blog/cleanshot-x-vs-snagit/>
