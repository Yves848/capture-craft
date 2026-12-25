# Vérification des issues 267 à 278

Le lot privé `0d370d4` ajoute **Répercuter une correction**. Ouvre la
bibliothèque sans choisir de capture, puis **••• → Répercuter une correction**.
Les deux vues d’exemple sont chargées. Copie `essai/diffusion` à un endroit
où tu peux écrire et choisis cette copie comme dossier de documents.

Le [manuel](diffusion.md) détaille les destinations, les règles de sélection,
la ligne de commande et les limites de l’analyse. Les [consignes d’essai](../essai/NOTES-PAR-VERSION.md)
donnent le parcours court.

## Points à contrôler

| Issue | Essai et résultat attendu |
| --- | --- |
| [267](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/267) | Ouvre `essai/capture.json` et dépose une copie avec bordure à côté de la fiche support. Vérifie les masques et l’intégrité du document. |
| [268](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/268) | Nomme l’image « billet été » et saisis une description contenant des crochets. Le lien doit rester relatif et désigner une seule image. |
| [269](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/269) | Enregistre puis rappelle le favori. Le nom, le dossier, la destination et le style reviennent. La description reste privée. Retire le favori et retrouve le PNG intact. |
| [270](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/270) | Essaie GitLab, GitHub puis Jira. Ouvre le brouillon et le PNG. Les deux premiers utilisent Markdown et le troisième la notation wiki. L’envoi reste manuel. Voir la [vérification détaillée](verification-270.md). |
| [271](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/271) | Cherche les usages dans la copie d’essai. Trois documents pointent vers le billet. La première image figure à la ligne 7 de la fiche d’achat. |
| [272](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/272) | Déplace le PNG dans un sous-dossier puis duplique-le. Vérifie le passage de « Déplacement possible » à « Plusieurs images possibles ». Le rattachement exige un choix. |
| [273](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/273) | Accepte « Choisir ma place » à la place de « Réserver ». Compare le texte alternatif et le paragraphe précédent. Essaie aussi une saisie manuelle. |
| [274](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/274) | Déplie la révision proposée, compare les liens et reviens aux réglages. Vérifie qu’aucune sortie n’existe encore. |
| [275](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/275) | Coche seulement l’achat, puis les deux articles dans une autre copie. Un seul PNG est créé par dossier dans les deux cas. |
| [276](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/276) | Change l’article ou occupe le nom prévu après l’aperçu. Vérifie le refus, relance l’analyse et préserve le changement extérieur. |
| [277](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/277) | Parcours le ticket 84 figé et crée un complément avec la nouvelle image. Le premier signalement et ses pièces restent disponibles. |
| [278](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/278) | Retire le lot intact. Recommence après avoir modifié la révision, puis après avoir utilisé sa nouvelle image dans une autre fiche. Chacun de ces changements bloque le retrait. |

## Exemple reproductible

Dans une copie du dossier de test, depuis son dossier parent, essaie ces commandes.

```sh
ccraft diffusion examiner diffusion/billet.png diffusion/correction.png diffusion --details
ccraft diffusion actualiser diffusion/billet.png diffusion/correction.png diffusion \
  --nom billet --choix 1 --ancien Réserver --nouveau "Choisir ma place" --details
```

Après vérification, reprends la deuxième commande avec `--confirmer` et la
valeur de `confirmation` obtenue localement. Le lot crée deux fichiers.
Les empreintes SHA-256 attendues sont les suivantes.

| Fichier | Empreinte |
| --- | --- |
| `achat-v2.md` | `50743310cef2dca5ffb54911a7071c6d4b2879ac8f7f7366a982f172e19500a2` |
| `billet-v2.png` | `00f7ec041932403a78f7c59d96daa61f4e45a1cb3103b1b8fe6094236d71bd36` |

La lecture locale en français sous Linux retrouve « Réserver » puis
« Choisir ma place » pour les deux articles. La preuve reste figée. L’essai
dans l’interface de la bibliothèque a permis de modifier le seul achat,
d’ouvrir son historique et de retirer les deux fichiers. L’essai en anglais
a produit le brouillon GitLab et la pièce jointe avec bordure.

## Guide

Les 24 contrôles du site passent. Sur 106 fiches par langue, 75 sont marquées
**En essai** ou **In testing**. Les six nouvelles couvrent le dépôt, les
tickets, la recherche d’usages, les légendes, la révision et le retrait.
Les vues du billet et de la pièce jointe proviennent de l’application avec
des données fictives. Les deux langues ont été contrôlées dans Chromium,
aux largeurs de 320, 390, 875 et 1 440 pixels. Les essais couvrent les liens
directs, le changement de langue, les filtres, la recherche, l’agrandissement
des captures et le guide sans JavaScript.

## Versions testables

Le contrôle général `sh scripts/verifier.sh` a réussi. Lors d’un premier
passage à forte concurrence, un essai du catalogue et un essai de révisions
de guide ont échoué dans deux exécutions différentes. Les deux tests ont
ensuite réussi douze fois de suite et les suites complètes sont passées
sous Linux avec huit tests simultanés. La cause a été trouvée depuis, avec
l’[issue 270](verification-270.md#un-verrou-qui-survivait).

L’atelier ajoute quinze tests sous Linux et macOS. Cinq couvrent le moteur,
trois l’éditeur et sept la ligne de commande. Le test des liens symboliques
est réservé aux systèmes Unix. Les totaux ci-dessous incluent les ateliers
précédents.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 564 réussis | 697 réussis, 1 ignoré |
| macOS sur Apple Silicon | 564 réussis | 670 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 562 réussis | 659 réussis, 1 échec, 1 ignoré |

La commande des trois systèmes a créé les deux fichiers attendus, avec les
mêmes empreintes, puis les a retirés après une confirmation distincte. Les
trois articles de départ ont conservé leurs empreintes.

Dans l’éditeur Linux du lot d’essai, une note ajoutée depuis un autre logiciel
après l’aperçu a empêché la création. Une nouvelle analyse a préservé la note
dans la révision. Un autre article faisant référence au PNG a bloqué le
retrait jusqu’au déplacement de cet article hors du dossier. Le favori et
la copie du lien relatif ont également été vérifiés. Le presse-papiers
contenait `![Billet du matin](billet%20ete.png)`, pour une image avec bordure
de 620 × 384 pixels.

Dans l’éditeur Windows sous Wine, la palette **Apply a correction** a ouvert
l’atelier en anglais. Le sélecteur de dossier a permis de préparer puis de
créer un complément GitHub, avec un PNG réduit à 300 × 182 pixels et un
fichier Markdown. Le retrait a été confirmé dans **History**.

Comme pour [l’atelier précédent](verification-255-266.md), le test
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter` échoue sous
Wine. Il attend Segoe UI, absente de cet environnement. L’éditeur utilise
sa police de secours. L’utilisation sur Windows natif et la manipulation
de l’interface macOS restent à vérifier.

L’archive privée `Capture-Craft-0d370d4.zip` a passé le contrôle d’intégrité
et la vérification des empreintes des cinq exécutables. Sur le Mac,
`~/Downloads/capture-craft-0d370d4/Capture-Craft.app` a passé la vérification
de sa signature locale. Les empreintes de l’éditeur et de la commande
macOS correspondent à celles du lot.
