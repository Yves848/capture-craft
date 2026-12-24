# Vérifier les issues 204 à 215

Les versions d’essai de **Saisir l’instant** correspondent au commit
`7ed52e4`. Depuis la bibliothèque, ouvrir le viseur, puis **Essayer avec une
alerte**. Ce parcours utilise un transfert fictif et fonctionne sans accès au
bureau. Voir la [prise en main](../essai/NOTES-PAR-VERSION.md), la [règle fournie](../essai/instant.json)
et le [manuel](instant.md).

## Parcours à essayer

| Issue | Geste et résultat attendu |
| --- | --- |
| [204](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/204) | Activer le retour manuel pour 5, 10 puis 30 secondes. Laisser passer le délai et vérifier la durée disponible et le retrait des premières prises. |
| [205](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/205) | Utiliser les flèches, Début et Fin, puis les zooms à 100 % et 200 %. Copier ou exporter la vue sélectionnée. |
| [206](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/206) | Dans l’exemple, retrouver cinq états pour 26 prises sur 5 secondes. La quatrième miniature regroupe six occurrences de l’alerte. |
| [207](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/207) | Annuler un décompte, refaire le différé, puis lancer une rafale et une série à intervalles. Vérifier le nombre de prises à l’arrêt. |
| [208](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/208) | Utiliser l’alerte comme témoin. Rejouer l’apparition à 3 s, puis la disparition à 4,2 s. |
| [209](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/209) | Rechercher la couleur de l’alerte, puis le texte E42 avec le moteur local. Le changement visuel signale aussi le retour à la normale. |
| [210](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/210) | Charger la règle fournie. Le cadre exclut la progression du transfert. L’alerte passe à 400 ms de durée minimale et disparaît des résultats à 2 000 ms. |
| [211](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/211) | Enregistrer et recharger la règle sur la série. Elle conserve les critères et les rectangles. Avec une règle de texte, le fragment recherché est enregistré. Il faut redésigner la fenêtre et le témoin. |
| [212](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/212) | Retenir E42 comme incident. Vérifier les trois vues, remplacer la vue précédente puis choisir le premier état comme incident. L’export du triplet incomplet est bloqué. |
| [213](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/213) | Afficher les écarts. La durée observée de l’incident est de 1 000 ms. La dernière vue indique que la fin n’a pas été observée. |
| [214](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/214) | Vérifier le masque du nom sur tous les états, confirmer puis comparer les trois PNG du ticket à ceux du guide. Réutiliser le même dossier doit échouer sans écrasement. |
| [215](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/215) | Tester la pause, la reprise et l’oubli. Sur une fenêtre sans données privées, modifier sa géométrie pendant la prise et vérifier l’arrêt. Le profil Confidentiel empêche l’usage de l’atelier. |

## Contrôles effectués

`sh scripts/verifier.sh` réussit, y compris les contrôles de compilation
pour Windows MSVC et macOS ARM64. Les quinze nouveaux tests passent dans
les trois environnements. Les résultats incluent les autres ateliers.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 525 réussis | 661 réussis, 1 ignoré |
| macOS sur Apple Silicon | 525 réussis | 636 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 524 réussis | 625 réussis, 1 échec, 1 ignoré |

La vérification des empreintes des exécutables, de l’intégrité du ZIP et de la
signature locale de l’application macOS a réussi. Le fichier `essai/instant.json`
est identique dans les deux livraisons. Sur Mac, le premier passage a rencontré
une collision de fichier dans le test existant
`mode_operatoire::tests::actualiser_une_seule_copie_puis_refuser_un_readme_retouche`.
La suite complète de l’éditeur est passée à la relance sur la même révision.

Sur le bureau de test Linux, une fenêtre simulée en français a servi à vérifier
le différé, la rafale, la pause et la reprise. Dans la version livrée, après un
délai de 3 secondes, la détection locale de E42 a retenu l’incident à 6,141 s
et la reprise à 7,245 s. Ces horaires dépendent de la cadence des prises.
La relecture de l’exemple fixe place toujours l’incident à 3 s.

Après masquage du nom, les trois PNG du ticket et du guide sont identiques
deux à deux, octet pour octet. Tesseract a lu « Transferts » et « Connexion
perdue E42 » dans l’image de l’incident. Les tests contrôlent aussi les
pixels opaques, le refus d’un dossier existant et l’absence du texte recherché
dans le Markdown.

Sous Wine, l’exécutable en anglais a ouvert **Catch the moment** depuis la
bibliothèque. Un masque tracé sur le nom est visible sur les cinq miniatures.
Les flèches permettent de vérifier les trois vues. Dans la zone surveillée,
**Show changes** compte 52 416 pixels modifiés à chaque transition de l’alerte.
Pendant la prise simulée, Espace ouvre la relecture et Échap efface la série.

Les 24 tests du site passent. Les cinq nouvelles fiches sont marquées
« En essai » ou « In testing ». Les essais dans Chromium couvrent le changement
de langue avec conservation du lien direct, la recherche, les filtres et la
lecture sans JavaScript. Les largeurs contrôlées sont 320, 390, 875 et 1 440 px.

## Durée réellement disponible

Le banc d’essai injecte des images RGBA entièrement différentes pendant deux
fois la durée demandée. La première prise est à 0 ms. Le pas suivant est celui
de `Film::pas_ms` avec une demande de 200 ms. Le tableau donne l’état après
la dernière prise. Il mesure le stockage des images avec une horloge simulée.

| Dimensions | Demande | Pas calculé | Vues conservées | Durée couverte | Pixels en mémoire |
| --- | --- | --- | --- | --- | --- |
| 1 920 × 1 080 | 5 s | 200 ms | 26 | 5 s | 205,66 Mio |
| 3 024 × 1 964 | 10 s | 1 000 ms | 11 | 10 s | 249,22 Mio |
| 3 840 × 2 160 | 5 s | 715 ms | 7 | 4,29 s | 221,48 Mio |
| 5 120 × 2 880 | 5 s | 1 667 ms | 3 | 3,334 s | 168,75 Mio |

La limite de 256 Mio porte sur les pixels de la pellicule. L’affichage,
le témoin et les opérations en cours utilisent de la mémoire supplémentaire.
Une alerte plus brève que le pas peut passer entre deux prises. Pour garder
davantage de détails dans le temps, réduire la fenêtre ou la durée demandée.

## Limites des essais

Les interactions ont eu lieu sur des bureaux Xvfb avec des données fictives.
La capture de fenêtres réelles, les demandes d’autorisation, la perte de
la cible et le comportement du panneau flottant sur plusieurs écrans restent
à essayer sur macOS, sur Windows natif et sous Hyprland.

Sous Wine, le test existant
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter` échoue.
Le préfixe utilisé ne fournit ni `segoeui.ttf` ni `seguisb.ttf`.
