# Vérification du suivi 303

Le [suivi 303](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/303) reprend
229 tickets ouverts, critère par critère. Le départ est la révision `8e9d639`, celle de la 1.0.2.
Chaque ticket porte la note de ses critères : le résultat, la preuve, le système et ce qui reste.

Un critère **conforme** l'était déjà. Un critère **corrigé** montrait un écart, reproduit puis
réparé ici. Un critère **ouvert** attend un geste, une machine ou une décision, nommés dans sa note.

## Où en est chaque lot

| Lot | Tickets réglés | Conformes | Corrigés | Remplacés par une décision | Encore ouverts |
| --- | --- | --- | --- | --- | --- |
| 01 · Barre d’annotation et profils | 1 sur 3 | 15 | 0 | 0 | 3 |
| 02 · Vérification avant partage | 1 sur 4 | 15 | 4 | 0 | 4 |
| 03 · Comparaison et régression visuelle | 2 sur 5 | 25 | 1 | 0 | 5 |
| 04 · Maintenance des guides | 2 sur 6 | 25 | 7 | 0 | 5 |
| 05 · Enregistrement de procédures et lecture guidée | 1 sur 7 | 24 | 7 | 0 | 12 |
| 06 · Simplification et illustrations multilingues | 4 sur 7 | 17 | 22 | 0 | 3 |
| 07 · Retouche et suivi des corrections | 2 sur 7 | 25 | 13 | 0 | 5 |
| 08 · Capture défilante | 0 sur 7 | 7 | 18 | 0 | 17 |
| 09 · Inspection graphique | 5 sur 7 | 33 | 8 | 0 | 2 |
| 10 · Studio de présentation | 5 sur 8 | 32 | 14 | 0 | 3 |
| 11 · Bibliothèque et classement | 5 sur 9 | 42 | 9 | 0 | 4 |
| 12 · Objets et espaces de travail | 0 sur 8 | 23 | 1 | 0 | 10 |
| 13 · Extraction de texte, tableaux et données | 12 sur 12 | 31 | 5 | 0 | 0 |
| 14 · Épingles et recette graphique | 0 sur 12 | 15 | 7 | 0 | 14 |
| 15 · Raccourcissement et synthèse visuelle | 12 sur 12 | 34 | 2 | 0 | 0 |
| 16 · Saisir l’instant | 10 sur 12 | 31 | 3 | 0 | 2 |
| 17 · Démo courte | 10 sur 12 | 31 | 2 | 0 | 3 |
| 18 · Présentation en direct | 12 sur 12 | 32 | 4 | 0 | 0 |
| 19 · Données d’exemple et confidentialité | 11 sur 12 | 31 | 4 | 0 | 1 |
| 20 · Relecture collaborative hors ligne | 11 sur 12 | 34 | 1 | 0 | 1 |
| 21 · Répercuter une correction | 10 sur 11 | 28 | 4 | 0 | 1 |
| Sujets techniques | 4 sur 7 | 0 | 14 | 0 | 7 |
| Demandes antérieures | 17 sur 35 | 61 | 4 | 9 | 28 |
| ArtCraft | 0 sur 2 | 2 | 2 | 1 | 3 |
| **Total** | **137 sur 229** | **613** | **156** | **10** | **133** |

## Ce qui a changé

Le détail est dans le [journal des modifications](../CHANGELOG.md). Critères corrigés, par lot :

| Lot | Tickets et critères |
| --- | --- |
| 01 · Barre d’annotation et profils | [92](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/92) (4) |
| 02 · Vérification avant partage | [93](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/93) (5), [94](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/94) (2, 5, 6), [95](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/95) (1, 6), [96](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/96) (5) |
| 03 · Comparaison et régression visuelle | [97](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/97) (2), [99](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/99) (1, 6), [100](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/100) (2) |
| 04 · Maintenance des guides | [103](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/103) (1, 2, 3, 6), [104](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/104) (1, 6), [105](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/105) (2, 4, 5), [106](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/106) (1) |
| 05 · Enregistrement de procédures et lecture guidée | [108](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/108) (3, 5), [109](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/109) (1, 2, 5), [110](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/110) (2, 5, 6), [111](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/111) (3, 4, 6), [113](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/113) (6), [114](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/114) (7) |
| 06 · Simplification et illustrations multilingues | [115](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/115) (3), [116](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/116) (1, 2, 6), [117](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/117) (1, 2, 3, 4, 5, 6), [118](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/118) (1, 2, 3, 4, 5), [119](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/119) (2, 3, 6), [120](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/120) (2, 3, 6), [121](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/121) (3) |
| 07 · Retouche et suivi des corrections | [123](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/123) (1, 3, 4), [124](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/124) (2, 3), [125](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/125) (2, 3, 5), [126](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/126) (3), [127](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/127) (3, 5, 6), [128](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/128) (2) |
| 08 · Capture défilante | [129](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/129) (1, 2, 4, 5), [130](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/130) (1, 2, 4, 5), [131](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/131) (1, 2, 4, 5), [133](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/133) (1, 2, 3), [134](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/134) (2, 3, 4, 6), [135](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/135) (1, 2, 4) |
| 09 · Inspection graphique | [136](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/136) (1), [139](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/139) (2, 3, 6), [140](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/140) (5), [141](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/141) (4, 5), [142](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/142) (7) |
| 10 · Studio de présentation | [143](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/143) (3), [145](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/145) (2, 4, 6), [146](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/146) (1, 2, 3), [147](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/147) (1, 3, 4, 6), [148](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/148) (3, 4), [149](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/149) (3, 6) |
| 11 · Bibliothèque et classement | [152](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/152) (6), [153](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/153) (5), [154](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/154) (5), [155](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/155) (2), [156](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/156) (2, 5), [157](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/157) (2, 3, 5, 6), [159](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/159) (4) |
| 12 · Objets et espaces de travail | [165](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/165) (1), [166](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/166) (2) |
| 13 · Extraction de texte, tableaux et données | [170](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/170) (1), [172](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/172) (1), [173](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/173) (1), [178](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/178) (1), [179](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/179) (1) |
| 14 · Épingles et recette graphique | [182](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/182) (1), [183](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/183) (1, 2), [185](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/185) (2), [187](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/187) (2), [190](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/190) (2), [191](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/191) (2) |
| 15 · Raccourcissement et synthèse visuelle | [196](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/196) (1), [198](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/198) (1) |
| 16 · Saisir l’instant | [207](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/207) (2), [209](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/209) (1), [213](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/213) (1), [214](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/214) (3) |
| 17 · Démo courte | [225](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/225) (3), [227](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/227) (3) |
| 18 · Présentation en direct | [228](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/228) (1, 2), [231](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/231) (1), [237](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/237) (2) |
| 19 · Données d’exemple et confidentialité | [243](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/243) (1), [246](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/246) (1), [247](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/247) (1), [249](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/249) (1) |
| 20 · Relecture collaborative hors ligne | [257](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/257) (2), [266](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/266) (1) |
| 21 · Répercuter une correction | [271](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/271) (1), [273](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/273) (2), [274](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/274) (1), [275](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/275) (1), [278](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/278) (2) |
| Sujets techniques | [242](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/242) (1, 2), [85](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/85) (1, 3), [81](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/81) (1, 2), [22](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/22) (1, 2, 3), [57](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/57) (1, 2, 3, 4, 5) |
| Demandes antérieures | [27](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/27) (2), [29](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/29) (2), [44](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/44) (3), [52](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/52) (1) |
| ArtCraft | [25](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/25) (4, 5) |

Un critère corrigé qui demande encore un essai figure aussi plus bas.

Des défauts qu'aucun ticket ne nommait sont corrigés aussi :

- en français, un nombre tapé avec une virgule était ignoré sans un mot ;
- le choix courant d'une liste s'écrivait en bleu sur bleu ;
- fermer, quitter ou ouvrir une autre capture jetait un travail en cours sans le demander, dans la
  capture en défilant, les guides et six ateliers ;
- **Actualiser la capture** et **Mode opératoire** acceptaient une image que le profil devait arrêter.

## Remplacés par une décision

| Critère | Décision |
| --- | --- |
| [2](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/2), critère 5 | Prototype retiré sans avoir été essayé (ADR 0010). Ses questions passent à A-15 et A-16. |
| [5](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/5), critère 2 | **Raccourcir** ([192](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/192) à [203](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/203)) remplace la bande découpée : il retire des lignes et des colonnes dans un projet à part, réversible. |
| [7](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/7), critère 2 | Les icônes ne font plus le geste de leur outil au survol, leur gris s'éclaircit (ADR 0067). |
| [8](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/8), critère 9 | `ccraft diffusion` écrit le lien et le brouillon du ticket. L'envoi reste manuel. |
| [9](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/9), critère 3 | La même allure de nuit sur les trois systèmes (ADR 0066 et 0067), au lieu des contrôles de chacun. |
| [12](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/12), critère 4 | Refonte du site décidée pour [52](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/52) le 2026-11-27. L'attrait reste un jugement. |
| [16](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/16), critère 1 | La même application partout (ADR 0058, 0065, 0066 et 0067). Restent natifs la police, l'ordre des boutons et les dialogues de fichiers. |
| [19](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/19), critère 2 | Le PNG est le seul format de l'image copiée (ADR 0029). L'abandon du JPEG n'y est pas motivé : à confirmer au prochain brainstorm. |
| [25](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/25), critère 3 | Deux séries de paquets (ADR 0081) : renommer ceux de GitLab couperait les versions installées de leur mise à jour. |
| [27](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/27), critère 3 | Les messages du moteur restent en français (ADR 0025). Ils sont bien plus nombreux qu'alors : à revoir au prochain brainstorm. |

## Encore ouverts

Le numéro renvoie à un geste de l'[essai court](../essai/A-ESSAYER.md). Un même geste répond à
plusieurs tickets. Il se rend par système : la capture, le presse-papiers, le clavier et les
fenêtres passent par un code différent sur le PC et sur le Mac.

| Geste | Tickets et critères |
| --- | --- |
| 1 | [16](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/16) (2), [44](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/44) (2) |
| 3 | [18](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/18) (2), [31](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/31) (3, 4), [41](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/41) (2), [42](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/42) (2) |
| 4 | [32](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/32) (2), [33](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/33) (2), [39](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/39) (3) |
| 6 | [6](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/6) (5), [37](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/37) (2) |
| 7 | [35](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/35) (4) |
| 8 | [40](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/40) (3) |
| 9 | [34](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/34) (2) |
| 10 | [8](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/8) (1, 2, 3, 11, 12) |
| 11 | [129](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/129) (3, 5, 6), [130](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/130) (6), [131](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/131) (6), [132](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/132) (1, 2, 3, 4, 5, 6), [133](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/133) (1, 6), [134](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/134) (1, 6), [135](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/135) (1, 6) |
| 12 | [108](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/108) (1, 3, 5, 6), [109](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/109) (1, 6), [110](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/110) (2, 6), [112](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/112) (6), [114](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/114) (2, 3) |
| 13 | [97](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/97) (2, 6), [99](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/99) (6), [100](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/100) (2, 6), [102](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/102) (6), [103](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/103) (2, 6), [104](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/104) (6), [106](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/106) (6), [115](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/115) (6), [118](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/118) (6), [121](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/121) (5) |
| 14 | [180](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/180) (1, 3), [181](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/181) (3), [182](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/182) (3), [183](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/183) (3), [184](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/184) (3), [185](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/185) (3), [186](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/186) (3), [187](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/187) (3), [188](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/188) (3), [189](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/189) (2, 3), [190](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/190) (3), [191](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/191) (3) |
| 15 | [207](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/207) (2), [215](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/215) (1), [216](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/216) (1, 2), [219](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/219) (2) |
| 17 | [252](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/252) (3) |
| 18 | [122](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/122) (6), [123](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/123) (6), [124](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/124) (6), [125](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/125) (6), [128](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/128) (6) |
| 19 | [266](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/266) (1), [271](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/271) (1) |
| 20 | [2](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/2) (1, 2, 3, 4), [9](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/9) (1, 4), [84](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/84) (1, 2, 3, 4), [90](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/90) (6), [113](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/113) (6) |
| 21 | [85](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/85) (2) |
| 22 | [160](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/160) (4), [161](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/161) (5), [162](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/162) (5), [163](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/163) (4), [164](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/164) (4), [165](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/165) (1, 4), [166](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/166) (4), [167](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/167) (3, 4) |
| 23 | [92](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/92) (4, 6), [93](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/93) (6), [94](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/94) (6), [95](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/95) (1, 6) |
| 24 | [136](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/136) (6), [137](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/137) (6), [143](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/143) (6), [147](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/147) (3), [150](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/150) (6) |
| 25 | [10](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/10) (2), [151](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/151) (6), [152](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/152) (6), [157](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/157) (5), [159](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/159) (6) |
| PC du réseau d’entreprise | [51](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/51) (1, 2) |
| demande au lanceur | [13](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/13) (3) |
| décision | [8](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/8) (10) |
| dépôt GitHub | [25](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/25) (1, 2) |

## Contrôles automatiques

| Environnement | Moteur | Ligne de commande | Application |
| --- | --- | --- | --- |
| Linux | 649 réussis | tout réussit | 1 031 réussis, 2 à demander à la main |
| Windows 11 natif | 649 réussis | tout réussit | 973 réussis, 2 demandent un bureau, 9 à demander à la main |
| macOS, le 24 décembre | tout réussit | tout réussit | 787 réussis, 3 échecs |

Sous Linux, `sh scripts/verifier.sh` passe en entier, avec les 25 contrôles du site. Le banc de la
carte graphique perdue passe aussi : l'application se relance, puis renonce si la carte ne revient pas.

Sur le Mac, les trois échecs venaient des tests eux-mêmes et sont corrigés depuis. Ni ce correctif
ni les corrections suivantes n'y ont tourné : à la révision finale, seuls les types du code du Mac
sont vérifiés. À refaire dès que le Mac répond, avec `sh scripts/construire-sur-mac.sh`.

Sous Windows, l'application tourne sur un vrai Windows 11, sans bureau ouvert : c'est pourquoi deux
essais, qui créent une vraie fenêtre, y échouent. Ils passent sous Wine. La lecture de texte de
Windows, que Wine n'a pas, y réussit ses sept essais : les trois secrets de `essai/capture.png`
sont trouvés, et eux seuls.

## Contrôles sur machine

| Où | Ce qui y a été fait |
| --- | --- |
| Linux, bureau X11 simulé | L'interface maniée au clavier et à la souris, avec des captures factices |
| Linux, vrai Hyprland en machine virtuelle, écrans à 1× et 2× | Captures, comparaison, guides, procédures, défilement, épingles, démo et présentation en direct, maniés avec de vraies fenêtres. Banc `scripts/banc-linux` : 43 vérifications sur 43 à la révision finale |
| Windows 11 natif, sans bureau ouvert | Toutes les suites, la lecture de texte du système et les [mesures de la bibliothèque](mesures-bibliotheque.md) |
| Windows sous Wine | L'écran figé au pixel près, première et dernière ligne comprises, et les deux essais qui demandent un bureau |
| Mac, processeur Apple | Construction, suites et lecture de texte du système, le 24 décembre. Pas à la révision finale : le Mac était en veille |
| Partage réseau SMB monté sur le Mac | `ccraft` y enregistre, même quand le partage refuse l'écriture forcée jusqu'au disque |
| Firefox, WebKit, Chromium et Edge | La page produite par **Faire relire** |

Aucune fenêtre n'a été maniée sur un vrai bureau Mac ou Windows pendant ce suivi. Les critères qui
le demandent restent ouverts : un test automatique n'y répond pas.

## Limites connues

**Capture et écrans**

- Une capture à 1× ne porte pas sa densité ([ADR 0028](adr/0028-une-image-dit-sa-densite-dans-son-png-et-l-image-qui-sort-se.md)). L'échelle des annotations se déduit
  alors des dimensions, et l'auteur la vérifie.
- L'endroit d'une capture ordinaire reste en mémoire. Après un redémarrage, sa zone se retrace.
- Au seuil 0, une image à 1× et la même à 2× diffèrent par le lissage des lettres.
- En défilant, une page sans repère commun entre deux vues est refusée : 7 sur 120 dans l'essai.
- Au-delà de 67 millions de pixels, l'affichage est réduit. L'enregistrement reste entier.

**Guides et illustrations**

- Une illustration commune se déduit des formes que deux étapes au moins partagent.
- Les titres d'un tableau se reconnaissent à leur place, leur encre et leur fond.
- Un libellé mal lu échappe à la recherche des boutons renommés.
- L'image propre à une langue ne suit ni **Actualiser** ni **Simplifier la série**
  ([ADR 0083](adr/0083-une-langue-montre-sa-propre-capture-dans-l-etape-du-guide.md)).

**Lecture et données**

- **Données d'exemple** ne relève ni « ID client : 4521 », ni un numéro de TVA belge, ni des
  initiales. La relecture par l'auteur reste obligatoire.
- Un mot de plus de 1 024 pixels peut rester coupé à la lecture d'une très grande image.
- Dans un ticket, « #12 » crée un renvoi sur la forge.

**Compatibilité**

Une version plus ancienne de l'application refuse, sans les abîmer, les fichiers qui se servent de
ces ajouts : un format de données avec son descriptif, un préréglage de simplification modifié, un
guide où une langue a sa propre image.
