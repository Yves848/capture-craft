# Vérifier les issues 216 à 227

Les versions d’essai de **Démo courte** correspondent au commit `7ee2d86`.
Dans la **Bibliothèque**, ouvrir **Saisir l’instant** puis **Essayer la démo
courte**. Le scénario intégré ne nécessite aucune permission de capture.
Voir la [prise en main](../essai/NOTES-PAR-VERSION.md) et le [manuel](demo-courte.md).

## Parcours à essayer

| Issue | Geste et résultat attendu |
| --- | --- |
| [216](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/216) | Choisir une fenêtre entière, puis tracer une zone sur une vue en Différé. Essayer les durées de 5, 10, 15 et 30 secondes. Contrôler le cadre et la partie du masque conservée. |
| [217](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/217) | Ouvrir une pellicule de plusieurs prises dans Démo courte. Utiliser Espace, les flèches, Début et Fin. Vérifier la position de l’incident. |
| [218](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/218) | Suspendre et reprendre. Pendant la pause, le compteur et la progression restent fixes. Arrêter avant la fin puis recommencer et abandonner. |
| [219](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/219) | Basculer le pointeur, le halo et la trajectoire. Placer un clic manuel puis le retirer. Le halo manuel est orange. |
| [220](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/220) | Choisir le zoom de 150 % ou 200 %. Revenir sur Avant et Après pour retrouver le cadre entier. Retirer le zoom à 100 %. |
| [221](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/221) | Passer du temps réel à la lecture guidée avec un maintien de 2 000 ms. La bande sous l’image indique +1,600 s sur l’incident E42. |
| [222](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/222) | Dans Masques, ouvrir l’état 5. Contrôler le rectangle initial et la copie à droite. Couvrir un autre détail à la main. |
| [223](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/223) | Vérifier le refus avant validation. Confirmer l’état 5 et la série. Changer la sélection ou la protection et vérifier l’invalidation de la sortie. |
| [224](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/224) | Réduire à une image par seconde. Conserver l’incident et la reprise aux temps prévus, y compris les clics intermédiaires. |
| [225](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/225) | Préparer et relire le GIF. Comparer les octets du fichier enregistré et ceux de la copie du dossier. |
| [226](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/226) | Choisir MP4. Relire le H.264 sans piste audio dans un lecteur distinct. Contrôler les horodatages et les dimensions. |
| [227](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/227) | Exporter le dossier complet, vérifier ses trois PNG et ses deux documents Markdown. Refaire la même opération et vérifier le refus de remplacement. |

## Contrôles effectués

`sh scripts/verifier.sh` réussit sur la révision livrée. Il comprend les
vérifications de compilation pour Windows MSVC et macOS ARM64. Les résultats
ci-dessous incluent les autres ateliers. Les onze nouveaux tests passent
dans les trois environnements. La seconde exécution ciblée sous Wine couvre
cinq tests du moteur, cinq tests de l’atelier et le test de recadrage.

| Environnement | Moteur et ligne de commande | Éditeur |
| --- | --- | --- |
| Linux x86-64 | 530 réussis | 667 réussis, 1 ignoré |
| macOS sur Apple Silicon | 530 réussis | 642 réussis, 2 ignorés |
| Windows x86-64 sous Wine | 529 réussis | 631 réussis, 1 échec, 1 ignoré |

La vérification des empreintes des exécutables, de l’intégrité du ZIP privé
et de la signature locale de l’application macOS a réussi. Le Mac a reçu
l’application dans `~/Downloads/capture-craft-7ee2d86/`. Le scénario E42 est
intégré dans les trois éditeurs. Les deux livraisons donnent les mêmes
empreintes pour l’image d’essai, avec et sans filigrane.

## Scénario de lecture

Sur un bureau isolé sous Linux, le banc lance l’éditeur avec `--factice`.
Le panneau flottant reste à 37 prises pendant la pause, puis atteint 55
prises après la reprise. La comparaison des pixels des deux vues en pause
ne relève aucune différence. Un arrêt anticipé ramène à la lecture.

Dans la simulation intégrée, le clic manuel est signalé à côté de la durée
ajoutée, dans une bande séparée sous la capture. À 150 %, la flèche droite
quitte l’incident et rétablit le cadre complet. Les rectangles protègent
les deux emplacements du nom. La flèche gauche retrouve l’image précédente
au pixel près. Fin affiche la même vue que la reprise.

| État | Début dans la source | Début en lecture guidée |
| --- | --- | --- |
| Transfert à 12 % | 0 s | 0 s |
| Transfert à 31 % | 1 s | 1 s |
| Avant | 2 s | 2 s |
| Alerte E42 | 2,400 s | 2,400 s |
| Reprise | 2,800 s | 4,400 s |
| Fin | 5 s | 6,600 s |

## Sorties de l’éditeur

Sous Linux, l’éditeur a produit un GIF de 35 113 octets et un MP4 H.264
de 28 599 octets. La relecture indépendante par FFmpeg et FFprobe retrouve
les cinq images de 800 × 314 pixels aux horaires du tableau, pour une durée
totale de 6,600 s. Le MP4 contient une seule piste vidéo. Le bandeau occupe
36 pixels sous les 278 pixels de la fenêtre.

Sur les cinq images de chaque animation décodées par FFmpeg, le contrôle des
pixels confirme la couverture du nom à son emplacement initial et à droite
sur la dernière vue. Le GIF du dossier est identique à l’export individuel.
Les trois PNG sont identiques pixel par pixel aux images 3, 4 et 5 décodées
du GIF. La lecture par Tesseract retrouve E42 et la reprise. Le nom fictif
de l’archive est absent des textes reconnus et des deux fichiers Markdown.

Dans l’éditeur Windows en anglais sous Wine, la préparation d’un MP4 avec
une cadence de base de 1 image/s conserve les cinq images et les deux
bornes de l’alerte. L’aperçu relu annonce 26 803 octets. La vue de reprise
affiche les deux masques, 2,800 s en temps source et 4,400 s en lecture.

## Guide

Les 24 tests du site passent. Le guide contient 82 fiches par langue, dont
51 en essai. Les six nouvelles fiches couvrent les douze issues. Les essais
Chromium en français et en anglais vérifient les liens directs, les repères
de version, les renvois, les filtres et le changement de langue à 320, 390,
875 et 1 440 pixels. Le guide reste lisible sans JavaScript.

## Limites des essais

Les interactions graphiques ont utilisé des fenêtres simulées sur des bureaux
Xvfb. La capture d’une fenêtre réelle, les autorisations, le pointage du
système, les déplacements entre écrans et la perte de la cible restent à
essayer sur macOS, sur Windows natif et sous Hyprland. Sous Linux, les clics
se placent manuellement. Un événement plus bref que le pas peut échapper aux
prises. La recherche d’un déplacement utilise des copies exactes du motif
masqué de la première vue. Une relecture de toute la série reste nécessaire.

Sous Wine, le seul test en échec est le test existant
`apparence::tests::la_police_du_systeme_se_lit_et_remplace_inter`.
Le préfixe de test ne fournit ni `segoeui.ttf` ni `seguisb.ttf`.
