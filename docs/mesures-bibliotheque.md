# Mesure reproductible du catalogue

Le test ignoré pendant les contrôles ordinaires fabrique deux bibliothèques synthétiques, sans accès aux captures personnelles. Prévoir au moins 3 Go temporaires et 380 000 entrées de répertoire libres. Une exécution normale retire son seul dossier temporaire à la fin.

```sh
cargo test --locked --release -p ccraft-app --bin capture-craft mesurer_la_bibliotheque -- --ignored --nocapture
```

Le test emploie vingt projets, un mois, des images unies de 320 × 180 pixels, un original et un rendu par entrée. Le PNG d’origine occupe 1 605 octets. Chaque prise a son document. Une sur dix porte un masque et trois sur quatre un texte OCR synthétique. Le premier inventaire sans cache et la recherche d’origine servent de référence. L’essai compare ensuite les mêmes rangées à froid puis à chaud, vérifie le nombre de correspondances et ajoute une capture. Le nombre d’entrées réanalysées doit être exactement un après l’ajout et zéro à la réouverture sans modification. Ce sont des contrôles de correction reproductibles.

Les mesures isolent la sélection des lignes visibles sur 120 positions, sans décodage de miniature ni peinture GPU. Elles n’évaluent ni le débit d’images de l’interface ni les temps d’un écran 4K. Le changement de projet mesure le parcours de sélection seul. Les données viennent d’être écrites, le système peut les avoir gardées en mémoire. Le cache local, lui, est absent au départ. Les résultats d’un passage ne constituent aucune garantie de latence.

## Linux x86-64

Xeon Gold 6154 à 3 GHz, 141 Gio de mémoire, SSD NVMe Samsung MZVLB1T0HALR. Le dossier temporaire se trouve sur ce SSD, sous `target/mesures-catalogue`. Le pic résident du processus de test, mesuré avec `/usr/bin/time -v`, atteint 584 208 Kio pour l’ensemble du scénario.

| Captures | Inventaire direct | Premier index | Ouverture à chaud | Recherche directe / indexée | Projet direct / indexé | Ajout puis contrôle | Index |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 000 | 438 ms | 690 ms | 379 ms | 21,82 / 2,28 ms | 0,22 / 0,19 ms | 464 ms | 7 285 564 o |
| 100 000 | 4 370 ms | 7 254 ms | 4 020 ms | 221,38 / 24,13 ms | 2,37 / 2,53 ms | 4 638 ms | 73 043 419 o |

Pour 100 000 captures, le parcours synthétique de toutes les cases prenait 0,135 ms par position. L’accès aux trente rangs visibles seuls tombe sous la microseconde. Le coût dominant à l’ouverture reste l’inventaire et le contrôle de présence des quatre fichiers. L’index évite la réinterprétation des documents et du texte inchangés. Sa première création est plus coûteuse. Une nouvelle capture évite de réanalyser les autres mais implique encore un parcours et une écriture du cache.

Le filtrage bascule hors du fil d’interface dès 5 000 entrées. Le seuil laisse une marge avant la latence directe observée à 10 000, déjà supérieure à une image de 16,7 ms. Les limites de 120 000 entrées, 256 Mio de cache et 240 textures bornent les données conservées. Les contrôles par contenu, la suppression d’une entrée du cache et sa reconstruction sont testés indépendamment des durées.

## macOS sur Apple Silicon

MacBook Pro, Apple M4 Max, 128 Gio, stockage SSD APFS, macOS 27.0.1. Le pic résident donné par `/usr/bin/time -l` est de 804 732 928 octets, soit environ 767 Mio. Le test complet, fabrication et suppression comprises, dure 72,85 secondes.

| Captures | Inventaire direct | Premier index | Ouverture à chaud | Recherche directe / indexée | Projet direct / indexé | Ajout puis contrôle | Index |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 000 | 318 ms | 433 ms | 162 ms | 7,35 / 0,38 ms | 0,02 / 0,02 ms | 187 ms | 7 284 081 o |
| 100 000 | 12 886 ms | 9 037 ms | 3 604 ms | 71,81 / 6,96 ms | 0,49 / 0,48 ms | 3 940 ms | 73 040 121 o |

À 100 000 captures, la sélection des lignes passe de 0,024 ms à moins d’une microseconde par position. Sur les deux machines, le changement de projet isolé varie peu. Le gain le plus net et le plus régulier vient de la réutilisation des textes normalisés pendant la recherche.

## Windows 11 natif

Intel Xeon W-2155 à 3,3 GHz, 64 Gio, SSD Samsung 970 EVO Plus, NTFS, Windows 11 (26300). Révision `1a4ec4c`. Le pic résident atteint 678 023 168 octets, soit environ 647 Mio. Le test complet, fabrication et suppression comprises, dure 361 secondes.

| Captures | Inventaire direct | Premier index | Ouverture à chaud | Recherche directe / indexée | Projet direct / indexé | Ajout puis contrôle | Index |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 000 | 2 441 ms | 2 823 ms | 1 579 ms | 23,89 / 1,55 ms | 0,14 / 0,17 ms | 1 651 ms | 7 284 028 o |
| 100 000 | 25 443 ms | 29 570 ms | 16 635 ms | 239,21 / 16,01 ms | 1,78 / 2,03 ms | 17 247 ms | 73 041 864 o |

La lecture des fichiers coûte quatre fois plus que sous Linux : à 100 000 captures, l’ouverture à chaud prend 17 secondes. Elle se fait hors du fil d’interface, la fenêtre répond pendant ce temps. Une fois la bibliothèque ouverte, la recherche est la plus rapide des quatre environnements après le Mac. Le seuil de 5 000 entrées tient : la recherche directe dépasse déjà une image de 16,7 ms à 10 000.

## Exécutable Windows sous Wine

Sur la machine Linux, l’exécutable x86-64 retrouve les mêmes 75 000 textes sur 100 000 prises. Il ne réanalyse aucun document à chaud et réanalyse exactement la nouvelle prise après ajout. La traduction des accès aux fichiers par Wine influe fortement sur ce scénario. Ces durées ne disent rien de celles d’un vrai PC : l’ouverture y est dix-huit fois plus courte.

| Captures | Inventaire direct | Premier index | Ouverture à chaud | Recherche directe / indexée | Projet direct / indexé | Ajout puis contrôle | Index |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 000 | 21 804 ms | 22 473 ms | 15 798 ms | 32,51 / 3,23 ms | 0,37 / 0,41 ms | 16 057 ms | 7 283 956 o |
| 100 000 | 363 065 ms | 369 849 ms | 303 062 ms | 338,82 / 37,54 ms | 2,61 / 12,60 ms | 305 876 ms | 73 040 915 o |

La sélection des rangs visibles à 100 000 passe de 0,134 ms à moins d’une microseconde. Le changement de projet isolé est plus lent avec l’index dans cet essai. Le pic résident du processus mesuré sous Wine par `/usr/bin/time -v` atteint 714 312 Kio.

Les mesures Linux, macOS et Windows à 10 000 ont été prises sur la révision `a4f610f`. La première session Wine s’est interrompue après la création du jeu de 100 000 captures. Le test a repris sur la révision `abfa765` avec ces mêmes fichiers, sans cache. La copie de test a sauté la génération déjà terminée et journalisé la durée de chaque phase. Les quatre phases de lecture et les assertions sont inchangées. Ces mesures n’incluent ni classement, ni mise à la corbeille, ni validation d’aperçus.
