# Publier la vidéo sur YouTube

[Le film](presentation.mp4) · [Les sous-titres](presentation.fr.srt) · [La miniature](miniature.jpg)

Tout ce qu'il faut pour mettre en ligne la présentation de 49 secondes (issue #72), dans
l'ordre de YouTube Studio : les champs, le texte à coller, les réglages, puis le commentaire
épinglé et le post qui annonce la vidéo.

Les textes à coller sont dans des blocs : le bouton de copie de GitLab les prend tels quels.
YouTube n'interprète pas le Markdown, d'où les adresses en clair dans la description.

## Mettre en ligne

YouTube Studio, *Créer* › *Importer des vidéos*, puis [`presentation.mp4`](presentation.mp4).

### Détails

**Titre** (73 caractères sur 100) :

```text
Capture-Craft en 49 secondes — montrer où cliquer sur une capture d’écran
```

**Description** (1 295 caractères sur 5 000) :

```text
« Où est-ce qu’on réserve sa place ? » Sur la fiche d’un atelier, on masque l’adresse de contact, on trace une flèche vers le bouton de réservation et on copie l’image dans un message. La démonstration montre les gestes dans l’éditeur de Capture-Craft et le PNG obtenu dans le presse-papiers.

Capture-Craft est un outil de capture d’écran et d’annotation, le même sous macOS et sous Windows. Sans compte, sans nuage, sans abonnement, et au code ouvert.

0:00 Figer l’écran et choisir la fiche
0:16 Masquer l’adresse, flécher le bouton
0:31 Copier, puis coller dans un message

Télécharger Capture-Craft : https://capture-craft.yg-devworks.com/fr/telecharger/
Le guide : https://capture-craft.yg-devworks.com/fr/guide/
Le code source : https://gitlab.yg-devworks.com/yves/capture-craft

La fiche d’atelier, l’affiche et la musique ont été créées pour le film. La narration française est synthétisée avec la voix SIWIS de Piper : https://huggingface.co/rhasspy/piper-voices/blob/main/fr/fr_FR/siwis/medium/MODEL_CARD
Le corpus de Junichi Yamagishi, Pierre-Edouard Honnet, Philip Garner et Alexandros Lazaridis est publié par l’Université d’Édimbourg. Corpus SIWIS : https://doi.org/10.7488/ds/1705 · Licence CC BY 4.0 : https://creativecommons.org/licenses/by/4.0/

#CaptureDEcran #macOS #Windows
```

Les trois lignes horodatées font les chapitres : YouTube en demande au moins trois, le
premier à `0:00`, chacun d'au moins 10 secondes. Ceux-ci durent 16, 15 et 18 secondes, et
suivent les sous-titres : la sélection finit à 15,3 s, la flèche à 29,3 s, le clic sur
*Copier* commence à 31,5 s. Un chapitre de moins de 10 secondes les ferait tous disparaître,
sans message : ne pas en ajouter.

L'attribution du corpus SIWIS est celle que demande sa licence CC BY 4.0 : elle reste dans la
description, quelle que soit la retouche du reste.

**Miniature** : *Importer une miniature*, [`miniature.jpg`](miniature.jpg) (1280 × 720,
111 Kio). Une miniature personnalisée demande une chaîne validée ; sans elle, YouTube en
choisit une dans le film.

**Playlist** : aucune, ou *Capture-Craft* si la chaîne en a une.

**Public** : *Non, elle n'est pas conçue pour les enfants*.

**Contenu modifié ou synthétique** : *Non*. YouTube demande la mention pour une personne
réelle qui dirait ou ferait ce qu'elle n'a pas fait, une scène réelle altérée, une scène
réaliste inventée, ou une musique générée qui fait l'objet de la vidéo. Rien de cela ici : la
voix de synthèse n'imite personne, la fiche d'atelier est un décor dessiné, la musique reste
en fond.

### Plus d'options

| Champ | Valeur |
|---|---|
| Langue de la vidéo | Français |
| Certification des sous-titres | Ce contenu n'a jamais été diffusé à la télévision aux États-Unis |
| Licence | Licence YouTube standard |
| Catégorie | Science et technologie |
| Commentaires | Activés |

**Tags**, à coller dans le champ, qui les sépare aux virgules :

```text
Capture-Craft, capture d'écran, capture d'écran annotée, annoter une capture, masquer une information, flèche sur une capture, outil de capture d'écran, macOS, Windows, logiciel libre
```

### Éléments vidéo

**Sous-titres** : *Ajouter* › *Importer un fichier* › *Avec minutage*,
[`presentation.fr.srt`](presentation.fr.srt), langue Français.

**Écran de fin** : un seul élément, *S'abonner*, posé sur le motif de cadres à droite, de
0:44 à la fin. L'image de fin, l'adresse du site à gauche, reste lisible ; tout élément de
plus la couvrirait.

**Fiches** : aucune. Le film ne dure pas assez pour qu'une fiche y serve.

### Visibilité

Choisir *Non répertoriée* d'abord : la vidéo est en ligne, son adresse marche, personne ne la
trouve. Relire la page de la vidéo — chapitres sous le lecteur, sous-titres français dans la
roue dentée, miniature, liens cliquables —, puis passer en *Publique*, ou programmer la date.

## Après la mise en ligne

### Le commentaire épinglé

Le poster depuis la chaîne, puis *⋮* › *Épingler* :

```text
Capture-Craft se télécharge sans compte, pour macOS et Windows : https://capture-craft.yg-devworks.com/fr/telecharger/
Une question, un geste qui manque ? Dites-le ici.
```

### Le post qui annonce la vidéo

YouTube Studio, *Créer* › *Créer un post*, si la chaîne le propose. Joindre la vidéo, avec ce
texte :

```text
Une capture d’écran pour montrer où cliquer, en 49 secondes : on fige l’écran, on masque l’adresse de contact, on flèche le bouton, on colle l’image dans un message.

Capture-Craft, le même outil sous macOS et sous Windows.
```

### Dans le dépôt

Une fois la vidéo publique, son adresse rejoint le lien *Voir la démonstration vidéo* du
[README du dépôt](../../README.md), à côté du MP4.
