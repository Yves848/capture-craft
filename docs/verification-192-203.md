# Vérifier les issues 192 à 203

La [prise en main](../essai/NOTES-PAR-VERSION.md), le [manuel](raccourcir.md) et
les versions d’essai de Raccourcir correspondent au commit `8c4727c`.
Ouvrir `essai/capture.json` puis, dans l’atelier, `essai/extraits.json`.
Le journal, les personnes et les commandes de cet exemple sont fictifs.

## Parcours à essayer

| Issue | Geste et résultat attendu |
| --- | --- |
| [192](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/192) | Sur un nouvel extrait, tracer deux bandes horizontales et une verticale. Déplacer une poignée, puis saisir une valeur. Une bande vide ou la suppression de toute l’image est refusée. |
| [193](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/193) | Choisir Garder, tracer le passage du bas avant celui du haut. Vérifier l’ordre de lecture et les intersections avec une sélection de colonnes. |
| [194](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/194) | Essayer les six raccords. Documentation doit laisser une marque. Preuve impose les coordonnées d’origine, y compris en bordure. |
| [195](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/195) | Annuler, enregistrer sous un nouveau nom, rouvrir le projet avec la même capture et rétablir. Vérifier le refus sur une autre capture. |
| [196](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/196) | Examiner Espaces et répétitions sur une page à grandes marges. Cocher une seule proposition et vérifier les hachures avant de poursuivre. |
| [197](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/197) | Déplacer un bord près d’une séparation avant et après lecture locale du texte. Maintenir Alt pour se placer librement. |
| [198](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/198) | Sur le journal, régler une ligne de contexte et vérifier que les passages proches autour de WARN et ERROR sont regroupés. |
| [199](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/199) | Ouvrir une commande de l’essai. Vérifier les propositions de Tableau, activer les protections et corriger la colonne de référence en pixels. |
| [200](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/200) | Ouvrir depuis la bibliothèque puis la palette d’actions. Dupliquer Incident, renommer la copie et la supprimer. Vérifier que Preuve reste intact. |
| [201](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/201) | Supprimer les lignes 234 à 238. La loupe bloque le rendu. Tester séparément la restauration de la cible et le retrait des loupes. Vérifier les avertissements de troncature et les masques opaques. |
| [202](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/202) | Appliquer le modèle à plusieurs prises. Un repère décalé unique suit le contenu. Plusieurs correspondances imposent une correction. Vérifier chaque résultat, le valider puis modifier un bord pour invalider l’accord. |
| [203](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/203) | Copier, exporter vers le Studio et créer un guide. Vérifier les deux PNG et l’absence de noms privés. Comparer au résultat de `ccraft raccourcir exporter`. |

## Contrôles effectués

Les deux variantes de la maquette de démonstration donnent exactement les
mêmes pixels après mise à jour du titre de provenance de la capture.
Les tests couvrent les coupes, les masques et les loupes, le suivi des
variantes, le recalage, les changements de source, le refus d’un fichier
existant et les sorties en mode confidentiel. Le guide français et anglais
associe chaque issue à une seule fiche « En essai ». Les 24 tests du site passent.

`sh scripts/verifier.sh` réussit, y compris les contrôles de types
Windows MSVC et macOS ARM64. Les versions d’essai incluent le projet et
le modèle. La vérification de la signature de l’application d’essai du Mac
et celle des sommes de contrôle réussissent.

Sur le bureau de test Linux, la palette ouvre l’atelier. Un glisser sur
les lignes 206 à 252 bloque la diffusion. **Conserver les cibles** remet
en place les lignes 226 à 251 et déverrouille l’export. L’application du
modèle demande une validation sur le résultat.

L’ouverture du projet depuis l’éditeur et la génération du guide Markdown
sous Xvfb produisent deux images. Après désactivation du filigrane de la
configuration de démonstration, les deux fichiers sont identiques octet pour
octet aux exports de la ligne de commande. Avec le filigrane activé, l’éditeur
l’applique aux deux images. La commande ne charge pas le profil utilisateur.

| Extrait | Dimensions | Omissions | SHA-256 du PNG sans filigrane |
| --- | --- | --- | --- |
| Incident | 1 228 × 492 | 2 | `81918fa35207dd4dd0f4c863b84b3fb604922fdf02f7a48b98021ac50db93bfe` |
| Preuve | 1 280 × 255 | 3 | `dc482d07a5e8b07e9aa8445ef18e86fbb2d83c387d0aca9ecf183858fa683823` |

La commande renvoie les refus attendus pour une loupe en conflit, une
suppression totale, une confirmation périmée et un lot dont une source
ne correspond pas au modèle. Aucune image n’est livrée dans ces quatre cas.

Après lecture du journal avec Tesseract en français, les propositions arrivent
sans qu’il faille cliquer. Avec deux lignes de contexte, le moteur a proposé
l’intervalle [84, 395[, soit 311 pixels. La reconnaissance dépend du moteur
installé sur le poste. Le raccourci d’annulation a rétabli le blocage de la
loupe après conservation de sa cible.

Un premier passage sur Mac a rencontré une collision de fichier dans
`mode_operatoire::tests::actualiser_une_seule_copie_puis_refuser_un_readme_retouche`.
La suite complète de l’éditeur est passée à la relance sur la même révision.

Le même extrait Incident produit le même PNG sur les trois systèmes. Le
ZIP des exécutables Windows et Linux et de la commande pour macOS a passé
le contrôle d’intégrité. Le clic droit dans la bibliothèque ouvre bien
Raccourcir en français. La recherche « Shorten » dans la palette ouvre
le même atelier en anglais sous Wine.

Sur la commande 48214, le moteur local a proposé l’en-tête, deux lignes
de total et une colonne de référence. Sur le journal de l’essai, le cycle
appliquer, annuler, rétablir redonne successivement 311, 560 et 311 pixels
de hauteur.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 518 réussis | 653 réussis, 1 ignoré |
| macOS sur Apple Silicon | 518 réussis | 628 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 517 réussis | 617 réussis, 1 échec, 1 ignoré |

## Limites des essais

Les interactions Linux utilisent un bureau Xvfb et une bibliothèque de
démonstration. La sélection des fichiers est automatisée. Les tests automatisés de
l’éditeur macOS tournent sur le Mac Apple Silicon. Les interactions avec les
fenêtres et les gestes du pavé tactile restent à essayer sur ce Mac.

Windows est testé sous Wine, sans bureau Windows natif. Le test existant
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter` échoue
dans ce préfixe, qui ne contient ni segoeui.ttf ni seguisb.ttf. Cet échec
est aussi documenté dans la [vérification précédente](verification-180-191.md).
Il n’a pas été désactivé.
