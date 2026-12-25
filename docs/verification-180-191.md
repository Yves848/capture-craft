# Vérifier les issues 180 à 191

L’[atelier de recette](recette.md) et les versions d’essai correspondent au
commit `48b11a8`. Les fichiers de la réservation Paris–Lyon accompagnent
le [parcours de prise en main](../essai/NOTES-PAR-VERSION.md). Ils sont fictifs.

## Parcours à essayer

| Issue | Vérification |
| --- | --- |
| [180](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/180) | Dans l’éditeur puis la bibliothèque, épingler une zone contenant un masque. Le détail reste masqué. |
| [181](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/181) | Donner le même nom à deux épingles, masquer le groupe, le rappeler et le restaurer après retrait d’un écran. |
| [182](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/182) | Attacher la référence à une application, déplacer la fenêtre, la réduire et la rouvrir. Une fenêtre différente ne doit pas prendre sa place. |
| [183](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/183) | Utiliser la barre flottante pour passer du volet aux contours, à l’alternance et à la transparence si disponible. Cliquer dans la cible puis revenir à Image. Les écarts correspondent à la dernière prise. |
| [184](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/184) | Comparer les réservations. Retrouver 24 px de déplacement global avec le calage automatique puis avec deux repères indépendants du bouton. |
| [185](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/185) | Faire varier le zoom sans modifier le verdict. Vérifier qu’une règle stricte refuse une observation rééchantillonnée. |
| [186](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/186) | Régler la sensibilité du tracé. Vérifier que le détail d’une zone confidentielle n’apparaît pas. |
| [187](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/187) | Sur le bouton de réservation, retrouver le cadre attendu à y = 224 et le cadre recalé à y = 236. |
| [188](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/188) | Changer une règle, essayer un chevauchement, distinguer une zone ignorée d’une zone confidentielle. |
| [189](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/189) | Poser un repère sur le bouton lui-même, relancer et constater le refus. Déplacer le repère sur un détail fixe puis relancer. |
| [190](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/190) | Exporter les preuves et vérifier les trois images, les mesures et le brouillon de ticket. |
| [191](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/191) | Conserver le défaut puis la correction. Reprendre les règles et rouvrir la livraison défectueuse pour obtenir une régression. |

## Contrôles effectués

`sh scripts/verifier.sh` a réussi, y compris les contrôles de types Windows MSVC
et macOS ARM64. Les deux variantes de la maquette d’exemple ont produit les
mêmes pixels avant et après le changement du titre de provenance.

| Environnement | Cœur et CLI | Éditeur |
| --- | ---: | ---: |
| Linux x86-64 | 504 réussis | 649 réussis, 1 ignoré |
| macOS sur Apple Silicon | 504 réussis | 624 réussis, 2 ignorés |
| Exécutables Windows x86-64 sous Wine | 503 réussis | 613 réussis, 1 échec, 1 ignoré |

Sous Wine, le test existant `apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`
échoue car le préfixe n’a pas les fichiers de Segoe UI. Il échouait aussi
[lors du lot précédent](verification-168-179.md). Aucun test du nouvel atelier
n’a échoué dans ces trois environnements. Sous Wine, l’exécutable du paquet
a ouvert l’atelier en anglais depuis la palette d’actions avec la recherche
« pins ».

Sous Linux avec Xvfb et le bureau factice, le parcours a couvert le lancement
depuis les actions et depuis la bibliothèque, le tracé d’un rectangle,
la création d’une épingle, le volet réglé à 50 % sur la barre flottante
et l’enregistrement du groupe. Le panneau anglais a été affiché à 150 %.
Les essais de réservation ont piloté l’interface avec des réponses simulées
au sélecteur de fichiers. Le parcours de la version Linux du ZIP a produit
un dossier d’export et deux dossiers d’historique. Les deux contrôles ont
conservé exactement la même image de référence.

Le mouvement brut du bouton vaut +36 px, le déplacement de la fenêtre +24 px
et l’écart local +12 px. La correction ramène cet écart à zéro. Les deux
contrôles restent dans des dossiers distincts. Un autre export masque le
prix dans les trois images. Le pixel (482, 165) vaut alors RGBA (27, 30, 42, 255).

La signature d’essai du Mac, les sommes de contrôle des exécutables et
l’intégrité du ZIP ont été vérifiées. Les trois PNG de l’essai sur le Mac
et dans le paquet Windows et Linux ont les mêmes empreintes.

## Vérifications physiques restantes

Les tests de fenêtre sous Xvfb utilisent un bureau factice. La composition
des transparences, le passage des clics, le changement de densité entre deux
moniteurs et l’occultation d’une fenêtre externe demandent un essai sur les
bureaux réels. Le suivi Linux utilise Hyprland. Les tests sous Wine ne
couvrent pas un bureau Windows natif. Aucune publication n’a été effectuée.
