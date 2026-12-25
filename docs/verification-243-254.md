# Vérification des issues 243 à 254

Le commit `3e9bccf` contient **Données d’exemple** et le correctif de
collision des noms. Ouvrir la commande de la bibliothèque sans sélection
pour retrouver le scénario E42. Voir le [manuel](donnees-exemple.md) et le
[parcours d’essai](../essai/NOTES-PAR-VERSION.md).

| Issue | Point à vérifier |
| --- | --- |
| [243](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/243) | Dans une sélection de captures, inspecter les cadres proposés pour les noms, courriels, numéros, adresses, références et identifiants. Tracer un rectangle sur un oubli. |
| [244](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/244) | Dans Tutoriel, distinguer Client A et Client B. Saisir Fournisseur B dans les correspondances et vérifier le changement sur les autres vues. |
| [245](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/245) | Renouveler les exemples. Contrôler que nom et adresse changent ensemble et qu’aucune identité présente dans la source ne revient avec un numéro ajouté. |
| [246](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/246) | Comparer le rendu sur fond uniforme et sur un fond complexe. Sur une zone trop étroite, constater le repli opaque. |
| [247](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/247) | Dans la série fictive, passer de 24 à 68 %. Les deux personnes changent de place et gardent leurs noms d’exemple et leurs adresses. |
| [248](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/248) | Choisir deux captures de la bibliothèque, contrôler leur ordre et vérifier les deux copies et les originaux après sortie. |
| [249](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/249) | À 2,8 s, associer L. Martin à une personne ou garder un masque. Contrôler le cas de deux courriels pour un seul nom. |
| [250](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/250) | Charger la grille de l’essai. Sauver les règles et vérifier l’absence de correspondances et de textes personnels dans le fichier. |
| [251](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/251) | Appliquer la correction de la légende de la deuxième vue. Créer le guide privé. Vérifier les fichiers, les textes et les pixels des bases. |
| [252](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/252) | Reprendre le film dans Démo courte. Relire le GIF et le MP4 silencieux. Vérifier la notification et le marquage après zoom. |
| [253](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/253) | Vérifier le refus de sortie avant relecture. Modifier le modèle puis s’assurer que les validations ne sont plus acquises. |
| [254](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/254) | Contrôler le bandeau, les trois noms neutres, les pixels opaques et le refus d’écraser un dossier existant. Changer de profil et vérifier le refus de sortie. |

## Lecture de deux images dans un guide

Sur un bureau Linux isolé, deux PNG fictifs ont été ajoutés dans la
bibliothèque sous des noms contenant « Martin ». Les fichiers ne contenaient
aucun cadre de lecture préétabli. Tesseract a retrouvé deux noms et deux
courriels dans chaque image. La seconde image inverse les deux lignes.

L’essai a mis en évidence deux erreurs de remplacement, corrigées avant
la livraison. Une personne présente dans la liste des noms fictifs pouvait
recevoir son propre nom suivi d’un chiffre. La série exclut maintenant
cette identité de son répertoire de possibilités, adresse comprise. Dans
un texte commençant par une majuscule, le moteur pouvait prendre le premier
mot et le prénom pour un nom complet. Le rapprochement avec les autres
vues permet de repérer le nom entier, même si un accent manque.

| Entrée de la séance privée | Copie contrôlée |
| --- | --- |
| Camille Roy et son courriel | Alex Lenoir et alex.lenoir@example.org |
| Noé Vidal et son courriel | Lou Robin et lou.robin@example.org |
| Compte de Camille Roy | Données d’exemple · Compte de Alex Lenoir |
| Contacter Noe Vidal | Contacter Lou Robin |

Les deux PNG numérotés ont été relus par Tesseract. Les personnes gardent
leur identité après permutation et le bandeau n’est présent qu’une fois.
La recherche dans les fichiers JSON du nouveau brouillon ne retrouve
aucun des noms de départ. Le guide de départ retrouve son titre et sa
légende en quittant l’atelier. Les deux originaux comparés octet par octet
sont inchangés.

## Contrôle de la démo

Dans **Saisir l’instant**, l’exemple de démo courte donne cinq états.
Le premier masque est présent dès l’entrée dans l’atelier. Sur la vue
à 2,8 s, le déplacement de la cible laisse deux zones opaques et entraîne
un avertissement de suivi incertain. Le retour retrouve le film de départ.

Avec l’exécutable Linux livré, la série fictive bloque la validation sur
deux points. La légende de la deuxième vue est corrigée et la notification
de la troisième reste masquée. Les trois PNG ont été relus avec Tesseract.
Le brouillon contient la légende de Camille Roy et aucune mention de
Martin dans les quatre fichiers JSON. Le dossier de démo comporte six
fichiers. Son GIF est identique à celui enregistré séparément.

FFmpeg a décodé intégralement les deux animations. Chacune comporte une
seule piste vidéo de 800 × 346 pixels. Le contrôle des pixels retrouve le
bandeau sur les trois images et l’aplat opaque à l’emplacement de la
notification sur la dernière.

| État | GIF | MP4 H.264 |
| --- | --- | --- |
| Envoi à 24 % | 0 s | 0 s |
| Échec à 68 % | 1,1 s | 1,1 s |
| Relance à 82 % | 2,8 s | 2,8 s |
| Fin | 4,2 s | 4,2 s |

Avec l’exécutable Windows sous Wine, en anglais, la notification a été
associée au courriel de Louis Martin. L’aperçu final affiche Noé Vidal.
La création du guide privé et les aperçus encodés GIF et MP4 ont abouti.

## Contrôles de livraison

Les contrôles de `sh scripts/verifier.sh` passent, y compris les compilations
de contrôle Windows MSVC et macOS ARM64. Les 18 nouveaux tests couvrent
la détection, les collisions, les textes de guide, les sorties et le rendu
du marquage après zoom. Les totaux incluent les ateliers précédents.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 538 réussis | 689 réussis, 1 ignoré |
| macOS sur Apple Silicon | 538 réussis | 663 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 537 réussis | 652 réussis, 1 échec, 1 ignoré |

La lecture de la police système échoue sous Wine. Le même test
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`
échouait déjà lors de l’atelier 18. Les fichiers de Segoe UI sont absents
du préfixe de test. L’interface de secours s’ouvre. L’essai Windows natif
et les lectures de captures réelles sur Mac et Windows restent à faire.

L’archive privée `Capture-Craft-3e9bccf.zip` a été contrôlée avec
`unzip -t`. Les empreintes des cinq exécutables sont correctes.
L’application d’essai du Mac se trouve dans
`~/Downloads/capture-craft-3e9bccf/Capture-Craft.app`. La vérification
stricte de sa signature locale et les deux empreintes du lot Mac passent.
Les deux lots contiennent la même grille `essai/exemples.json` et leurs
images de référence ont les mêmes empreintes.

## Guide du site

Les 24 tests du site passent. Il compte 94 fiches par langue, dont 63
en essai. Les six nouvelles fiches couvrent les douze issues. Les essais
dans Chromium ont contrôlé les renvois, les filtres, la recherche et le
changement de langue aux largeurs 320, 390, 875 et 1 440 pixels. Le guide
complet reste accessible sans JavaScript. La version publique du site
n’a pas été modifiée pendant cet atelier.
