# Vérification des issues 255 à 266

Le lot privé `27903f6` contient **Faire relire**. Pour l’essayer, ouvre le
menu **•••** de la bibliothèque sans sélectionner de capture. L’exemple
utilise une réservation fictive. Voir le [manuel](relecture.md) et le
[parcours d’essai](../essai/NOTES-PAR-VERSION.md).

## Parcours à essayer

| Issue | Manipulation et résultat attendu |
| --- | --- |
| [255](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/255) | Ouvrir depuis l’éditeur, une sélection de la bibliothèque, un guide ou une maquette approuvée. Vérifier les vues et les légendes, changer l’ordre puis rouvrir le dossier privé. |
| [256](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/256) | Contrôler chaque image et ses textes. Modifier une légende et constater que l’accord est à renouveler. Essayer de partager après un changement de profil. |
| [257](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/257) | Ouvrir le HTML hors ligne. Passer en anglais, changer de vue avec les flèches et régler le zoom avec +, − et 0. |
| [258](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/258) | Commenter la vue entière, le prix et la zone du bouton. Sélectionner la remarque depuis le numéro, puis retrouver le numéro depuis la remarque. Vérifier la lisibilité du tarif. |
| [259](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/259) | Ajouter un blocage et une réponse. Demander une précision, puis créer un lecteur incluant les discussions ouvertes. Vérifier ce que voit la personne qui répond. |
| [260](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/260) | Télécharger un retour, le reprendre dans le lecteur et vérifier son contenu sans image. Essayer de le charger dans une autre révision. |
| [261](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/261) | Importer deux fois le fichier d’essai. Vérifier les quatre messages, dont une réponse, et les trois discussions. Le deuxième import doit ajouter zéro message. |
| [262](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/262) | Filtrer sur Noé. Retrouver sa question et sa réponse à Lou. Combiner les filtres et parcourir les résultats avec F6 et Maj + F6. |
| [263](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/263) | Accepter un avis et vérifier qu’il reste ouvert. Essayer un refus sans motif. Reporter, rouvrir et consulter l’historique des décisions. |
| [264](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/264) | Charger `essai/recette/correction.png`. Rechercher le bouton Réserver. Vérifier la suggestion, puis tester le tracé manuel sur la nouvelle vue. |
| [265](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/265) | Comparer les deux vues, rattacher la zone et valider la correction. Charger une autre version et vérifier que le point revient à l’état « À revoir ». |
| [266](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/266) | Relire le Markdown, les positions et la dernière image. Vérifier que les versions précédentes restent privées et qu’une sortie existante est préservée. |

## Du lecteur au compte rendu

Sur un bureau Linux isolé, le scénario de réservation a été ouvert depuis
la bibliothèque. Avec les deux fichiers de l’essai, l’éditeur a indiqué
quatre ajouts, puis zéro au deuxième import. Le filtre « No » a retenu
deux discussions sur trois, y compris celle de Lou où Noé répond.
F6 et Maj + F6 ont servi à passer de l’une à l’autre.

La recherche a proposé une seule zone pour le bouton. Le compte rendu
conserve les deux positions, de (220, 262) à (220, 250), et la même taille
de 151 × 53 pixels. Le point est resté ouvert jusqu’à la validation
explicite de la correction. Les deux autres remarques restent à examiner.
Le PNG du compte rendu est identique à `essai/recette/correction.png`,
octet pour octet. Dans le lecteur de cette deuxième version, une remarque
et sa réponse ont été téléchargées puis réimportées dans l’éditeur.
L’éditeur a ajouté deux messages puis zéro au second import.

La première vérification visuelle du lecteur a révélé que le repère du
prix recouvrait le montant de 64 €. Le numéro d’un point est maintenant
décalé et relié au détail par un trait. Dans Chromium, un appui tactile
simulé au même endroit à 320, 390, 800 et 1 200 pixels de large a donné
les mêmes coordonnées (300, 120). Le contrôle du repère après zoom a
réussi aux quatre largeurs.

Le lecteur a également été essayé en français et en anglais à 320, 390,
875 et 1 320 pixels de large. Il n’a émis aucune requête HTTP. Sur deux
vues, deux fichiers de retour et un doublon ont donné huit messages dans
six discussions. La reprise du même fichier deux fois dans le navigateur
a conservé quatre messages. Un accord antérieur aux nouveaux avis et un
répertoire de destination existant ont tous deux entraîné un refus.

La réouverture d’un lecteur comportant les discussions d’exemple permet
de répondre à Lou. Le fichier téléchargé contient uniquement la nouvelle
réponse. Elle rejoint les trois discussions existantes à l’import.

Six essais de refus ont couvert une réponse orpheline, une cible hors
image, un identifiant réutilisé avec un contenu différent, une autre
révision, un champ de fichier inattendu et un retour de plus de 4 Mio.
Aucun n’a créé de dossier partiel.

## Guide du site

Les 24 tests du site passent. Les 100 fiches par langue comprennent
69 fiches en essai. Les six nouvelles couvrent la préparation, le lecteur,
la collecte, les décisions, le suivi et le compte rendu. Dans Chromium,
les liens directs, le passage entre langues, la recherche et les filtres
ont été vérifiés à 320, 390, 875 et 1 440 pixels. Les 100 fiches restent
accessibles sans JavaScript. Le site public n’a pas changé pendant cet atelier.

## Contrôles de livraison

`sh scripts/verifier.sh` réussit, y compris les contrôles de compilation
Windows MSVC et macOS ARM64. Les 18 nouveaux tests se répartissent entre
le moteur (12), l’éditeur (4) et la commande (2). Les totaux comprennent
les ateliers précédents.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 552 réussis | 694 réussis, 1 ignoré |
| macOS sur Apple Silicon | 552 réussis | 667 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 551 réussis | 656 réussis, 1 échec, 1 ignoré |

La commande des trois systèmes a importé les mêmes fichiers d’essai.
Les quatre empreintes du dossier traité, du lecteur avec discussions,
du compte rendu Markdown et de son PNG sont identiques entre systèmes.
Les deux images de référence du lot Mac ont les mêmes empreintes que
celles de l’archive Windows et Linux.

Dans l’éditeur Windows sous Wine, la palette en anglais a ouvert
**Request feedback**. Le chargement du dossier privé, le double import
(quatre ajouts puis zéro), le passage au deuxième point avec F6 et
l’affichage du prix avec le numéro décalé ont été vérifiés.

Le test `apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`
échoue sous Wine comme lors de [l’atelier précédent](verification-243-254.md).
Les fichiers de Segoe UI y sont absents. L’éditeur utilise sa police de
secours. L’utilisation sur Windows natif et la manipulation de l’interface
sur le Mac restent à vérifier.

L’archive privée `Capture-Craft-27903f6.zip` a passé `unzip -t` et le
contrôle des empreintes des cinq exécutables. L’application d’essai est
déposée dans `~/Downloads/capture-craft-27903f6/Capture-Craft.app` sur
le Mac. La signature locale et les deux empreintes du lot Mac sont valides.
Le fichier `relecture-27903f6.html` placé à côté de l’application Mac
ouvre directement le billet de train avec les trois discussions d’exemple.
