# Vérifier les issues 160 à 167

La version d’essai vient de la révision `0ae3d6d`. Le [parcours guidé](../essai/NOTES-PAR-VERSION.md)
utilise uniquement les fichiers fictifs fournis. Le [choix du format et des emplacements](adr/0078-espaces-et-objets.md)
explique ce qui suit le document et ce qui reste sur le poste.

| Issue | Contrôle |
| --- | --- |
| 160 | Sélectionner une bulle, vérifier sa couleur et sa taille, corriger son texte. Dans Propriétés, retoucher la sélection puis vérifier le style de l’outil suivant. |
| 161 | Vérifier les 19 annotations et 6 masques de l’exemple. Filtrer par nom, masquer, verrouiller, enregistrer une copie et la rouvrir. Les contours de repérage restent hors du PNG. |
| 162 | Déplacer le groupe « Erreur de commande », dissocier, ordonner, annuler et rétablir. Vérifier l’alignement et la répartition sur trois groupes ou objets. |
| 163 | Taper une requête sans accents avec ⌘ + K ou Ctrl + K, parcourir avec les flèches et valider. Vérifier qu’Échap et Suppr dans la palette laissent la sélection intacte. |
| 164 | Passer par les six espaces. Une capture déjà confidentielle doit garder sa protection, même dans Express. |
| 165 | Ancrer les panneaux à gauche, à droite ou en bas, les redimensionner avec le menu et rétrécir la fenêtre. Les panneaux partagent alors un emplacement. |
| 166 | Rouvrir le poste sur le même écran, changer d’écran et réinitialiser seulement l’espace actif. Un fichier inconnu, tronqué ou modifié ailleurs doit rester intact. |
| 167 | Sélectionner et zoomer, entrer avec F10, quitter avec Échap. Retrouver la sélection, la vue et l’historique puis ajuster à la fenêtre depuis Actions. |

## Contrôles effectués

`sh scripts/verifier.sh` a réussi, y compris les contrôles de types pour
Windows MSVC et macOS ARM64. Les suites exécutées dépendent du système.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | ---: | ---: |
| Linux x86-64 | 473 réussis | 633 réussis, 1 ignoré |
| macOS sur Apple Silicon | 473 réussis | 607 réussis, 2 ignorés |
| Exécutables Windows x86-64 sous Wine | 472 réussis | 597 réussis, 1 échec, 1 ignoré |

La seule erreur sous Wine vient du test existant
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`.
Ce préfixe ne contient pas Segoe UI. L’éditeur y emploie la police de secours
Inter. Les tests ajoutés pour les huit issues passent sur les trois cibles.
Le script du Mac a construit et signé l’application d’essai. La vérification
de sa signature et des empreintes de ses exécutables a réussi.

Le contrôle du clavier dans une fenêtre de 780 points envoie Suppr et les flèches
à la palette. Il vérifie la sélection et le document avant et après Échap,
puis lance la concentration par son nom et essaye les deux sens de F10.
Les tests de mémoire simulent deux configurations d’écran, les six espaces,
la suspension des écritures, un conflit, une version inconnue et des dimensions
hors limites. Le test d’assemblage remet en correspondance les propriétés de
deux groupes portant le même numéro et vérifie les pixels autour des projecteurs
cachés. La découpe teste le cas d’un seul membre conservé.

Les trois exécutables de `ccraft` ont produit les mêmes octets pour 19 sorties.
Aux [17 sorties du parcours précédent](verification-90-159.md) s’ajoutent deux
PNG produits à partir de la capture d’essai sans illustration. Dans le premier,
les 19 annotations ordinaires forment un groupe caché. Le PNG est identique à
celui d’un document qui ne conserve que les six masques. Dans le second, les 19
annotations sont verrouillées et le PNG est identique à celui des annotations
libres. Les deux PNG diffèrent bien entre eux. Ajouter une propriété de visibilité
au premier masque entraîne un refus et ne crée aucun fichier.

Sous Linux, les essais visuels en français à 100 % et en anglais à 150 % ont
vérifié la recherche, les repères et la concentration. Le même parcours en anglais
sous Wine à 150 % a utilisé l’éditeur Windows. Pour chacune de ces trois fenêtres,
la comparaison des pixels avant F10 et après Échap ne relève aucune différence.
À 200 % sous Linux, le filtre « Erreur » a permis de retrouver le groupe du
document fourni, de le dissocier puis de rétablir son appartenance par annulation.

Les interactions à la souris ont aussi couvert la correction du texte d’une
bulle, le renommage, la sélection multiple, le verrouillage et la visibilité
d’un groupe. Un redémarrage avec la même configuration a rendu le panneau
Objets à son ancrage du bas. La réinitialisation de Documentation l’a replacé
à droite.

## À confirmer sur les postes physiques

- Tester le branchement puis le retrait d’un écran et le passage entre deux densités.
  Sans identifiant de sortie, deux écrans de mêmes dimensions et densité peuvent
  partager une disposition. Une modification de résolution ou d’échelle peut
  créer une nouvelle disposition.
- Sous Windows natif, vérifier Segoe UI et les raccourcis depuis l’éditeur.
  Sous macOS, vérifier F10 avec le réglage de la rangée de touches du clavier.
- Essayer une capture réelle sur un bureau de test et contrôler le PNG aplati
  avant de partager. Le document privé conserve le texte des objets cachés.

Le contrôle du dépôt se lance avec `sh scripts/verifier.sh`. Le job GitLab
`version-testable` reste à contrôler lors de la demande de fusion.
