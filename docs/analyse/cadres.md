# Analyse — Les cadres d'une capture

- **Date de l'analyse :** 2026-11-19 (issue #18)
- **Méthode :** lecture des pages publiques et des documentations des outils voisins, et de
  retours d'utilisateurs. **Aucune prise en main** : écrite depuis le P720, sous Linux. Ce qui
  n'a pas pu être recoupé est dit tel.
- **Ce qui en découle :** l'[ADR 0018](../adr/0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md)
  pour le format, et les six styles de l'éditeur décrits plus bas.

L'issue demande d'« encadrer » la capture suivant des styles sélectionnables et configurables
— simple, déchiré, ombres, relief. C'est le palier *habiller* de la
[synthèse](synthese.md#questions-pour-le-brainstorming) (question 4), que le brainstorming
avait laissé après la première version.

## Ce que font les outils voisins

| Outil | Ce qu'il propose | Ce qui se règle |
|---|---|---|
| **Outil Capture de Windows 11** | Une bordure autour de chaque capture, désactivée par défaut ([Neowin](https://www.neowin.net/guides/how-to-add-borders-to-snipping-tool-captures-in-windows-11/)) | La couleur — rouge par défaut — et l'épaisseur — 2 par défaut. Un réglage de l'outil, qui vaut pour toutes les captures, pas un choix par image |
| **Snagit** | Des effets : bordure, bords découpés (dont le bord déchiré), ombre d'un côté ou tout autour, perspective, page cornée — celle-ci sous Windows seulement ([TechSmith](https://www.techsmith.com/learn/tutorials/snagit/effects/)) | Le style et la taille du bord, et les côtés où il s'applique — ce dernier point lu dans un résumé, pas recoupé |
| **Greenshot** | Bords déchirés et ombre ([aide](https://getgreenshot.org/help/)) | Le déchiré prend les quatre côtés : une demande ouverte réclame d'en déchirer un seul ([FEATURE-718](https://greenshot.atlassian.net/browse/FEATURE-718)) |
| **ShareX** | Des effets d'image — bordure, ombre, coins arrondis, bord déchiré, reflet ([effets d'image](https://getsharex.com/image-effects)) — et une tâche « embellir » ([journal des versions](https://getsharex.com/changelog)) | Pour l'embellissement : marge, coins arrondis, ombre (rayon, opacité, distance, angle, couleur), fond en couleur, dégradé, image, bureau ou transparent |
| **CleanShot X** | L'outil *Fond* de l'éditeur ([fonctions](https://cleanshot.com/features)) | Marge, ombre, alignement, rayon des coins ; fond en couleur, dégradé ou papier peint ; préréglages. Un utilisateur lui reproche des coins carrés autour de fenêtres aux coins ronds ([leancrew](https://leancrew.com/all-this/2025/10/mac-screenshots-for-the-nth-time/)) |
| **Screenpresso** | Un effet de bordure, dont un bord déchiré ([2.1.7](https://screenpresso.com/releases/screenpresso-2-1-7)) | La profondeur de la déchirure |
| **MadCap Capture** | Un bord déchiré ([aide](https://help.madcapsoftware.com/capture7/Content/Capture/Appearance/Effects/Torn-Edge-Effects/Adding-Torn-Edge-Effects.htm)) | La hauteur des vagues — la profondeur |

## Ce qui revient partout

Sous des noms différents, les mêmes cinq choses :

1. **Un trait autour** — la bordure de Windows, de Snagit, de ShareX.
2. **Une ombre portée** — partout, réglée par son flou, sa distance, son opacité.
3. **Un bord découpé** — arrondi (ShareX, CleanShot X) ou déchiré (tous les outils
   Windows). La déchirure se règle par sa profondeur ; choisir les côtés est demandé là où
   ça manque.
4. **Une marge et un fond** — l'habillage de CleanShot X et de ShareX, qui pose la capture
   sur un aplat, un dégradé ou un papier peint.
5. **Un relief** — le biseau, le cadre de tableau. Demandé par l'issue ; aucun des outils
   regardés ne le met en avant aujourd'hui.

Le reste — perspective, page cornée, reflet — **déforme** la capture plutôt que de
l'entourer.

## Le modèle : des éléments, et des styles qui les règlent

Ces cinq choses se combinent : un bord déchiré porte une ombre, un passe-partout pose une
capture ombrée sur une marge colorée, un relief suit des coins arrondis. Le cœur les décrit
donc comme cinq éléments facultatifs — **le bord** (droit, arrondi, déchiré), **la bordure**
(éventuellement en relief), **l'ombre**, **la marge**, **le fond** — et l'éditeur propose des
**styles** qui ne sont que des réglages de ces éléments. Le document n'enregistre que les
éléments : un style peut changer d'allure, ou un nouveau style s'ajouter, sans que le format
change ni qu'un document existant se rende autrement (ADR 0018).

## Les styles proposés

Six, dans la barre de l'outil **Cadre** (touche `B`). Les mesures se donnent en points
d'écran, comme l'épaisseur des traits : une capture Retina a un filet aussi visible qu'une
capture ordinaire.

| Style | Pour quoi | Ce qu'il pose | Ce qui se règle |
|---|---|---|---|
| **Sans cadre** | La capture telle qu'annotée | Rien | — |
| **Filet** | Qu'une capture claire se détache d'une page blanche — un mode opératoire, un ticket | Un trait autour de la capture, dans sa marge | Couleur ; épaisseur 1, 2 ou 4 pt ; coins arrondis (8 pt) |
| **Ombre** | Une capture qui flotte au-dessus de la page — un document d'analyse, une présentation | Une ombre noire, sous la capture | Intensité : flou 12, 24 ou 40 pt, chute 3, 8 ou 14 pt, opacité 25, 35 ou 45 % ; coins arrondis (10 pt) ; fond blanc |
| **Déchiré** | Un extrait d'un écran plus grand — la ligne d'un journal, le haut d'une page | Des bords arrachés, une ombre légère | Les côtés déchirés (le bas par défaut) ; profondeur 5, 9 ou 14 pt ; fond blanc |
| **Relief** | Un cadre de tableau, saillant ou en creux | Une bordure en biseau, éclairée d'en haut à gauche | Couleur (bois par défaut) ; largeur 6, 12 ou 20 pt ; en creux ; coins arrondis (6 pt) |
| **Passe-partout** | Une capture posée sur un carton — une illustration, une diapositive | Une large marge colorée, une ombre légère sous la capture | Couleur (crème par défaut) ; marge 16, 32 ou 56 pt |

Les couleurs d'un cadre sont six : gris, noir, blanc, crème, bois, bleu. Des neutres
d'abord : un cadre accompagne la capture, il ne l'annote pas.

Les dents d'une déchirure sont tirées d'une graine que l'éditeur prend à l'empreinte de
l'image : elles restent les mêmes quand on change la profondeur ou les côtés, et diffèrent
d'une capture à l'autre.

## Ce qui n'est pas proposé, et pourquoi

- **Perspective, page cornée, reflet.** Ils déforment la capture, ce qui ne sert pas une
  preuve ou un mode opératoire. Leur dessin demande des sinus et des exponentielles, que
  chaque système arrondit à sa façon : la même capture ne donnerait plus les mêmes octets
  sous macOS et sous Windows (spécification, exigence 1 ; `coeur/src/cadre.rs`).
- **Dégradés et papier peint.** Ils servent à présenter plutôt qu'à documenter, et le papier
  peint dépend de la machine. Un fond dégradé s'ajouterait comme une variante du fond, sans
  rien changer au reste.
- **Cadres d'appareil** — la capture dans un téléphone ou un portable dessiné. Des images de
  marques, et un autre métier.
- **Une ombre qui suit la transparence de l'image**, comme celle d'une fenêtre détourée.
  Elle devrait lire l'image, et le cadre ne la lit pas : rien de ce qu'un masque couvre ne
  doit pouvoir passer dans le cadre (ADR 0018).

## Ce qui casse en silence

1. **La transparence au collage.** Coins arrondis, déchirure, ombre et marge sans fond
   laissent des pixels transparents. Une application qui ignore la transparence d'une image
   collée les rend noirs : l'ombre devient un rectangle sombre, sans message. Le **fond
   blanc** de l'ombre et du déchiré l'évite ; ce qu'en font Teams, Mail et les applications
   de Windows reste à essayer.
2. **La déchirure coupe ce qu'on a annoté.** Une flèche qui touche le bord perd sa pointe
   sur la profondeur de la déchirure. L'éditeur le montre — il affiche le rendu exact —, mais
   rien ne le signale.
3. **Le cadre agrandit l'image.** Une capture de 1280 × 560 en ressort à 1344 × 624 avec un
   passe-partout moyen. La barre d'état de l'éditeur montre les deux tailles.
4. **La version 0.1.0 refuse un document encadré.** Elle le dit trop récent (version 2) ;
   un document dont on retire le cadre s'écrit de nouveau en version 1 et redevient lisible
   par elle.
5. **L'ombre sur un thème sombre.** Une ombre noire sur une marge transparente ne se voit
   pas sur la toile sombre de l'éditeur : un damier y montre la transparence, comme les
   logiciels de dessin.
6. **Le coût de l'ombre.** Sur une capture de 5120 × 2880, préparer un cadre complet prend
   0,5 s sur le P720 (dont 0,3 s pour estomper l'ombre), et le poser sur l'image 0,09 s.
   L'éditeur garde le cadre préparé tant qu'on ne le change pas : annoter n'en paie que la
   pose ; changer de réglage paie la préparation.
