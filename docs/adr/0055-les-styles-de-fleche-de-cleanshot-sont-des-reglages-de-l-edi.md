# ADR 0055 — Les styles de flèche de CleanShot sont des réglages de l'éditeur ; l'élégante et le chevron, la version 9 du document

- **Date** : 2026-12-13
- **Statut** : proposé
- **Portée** : le menu de style de l'outil Flèche (`app/src/appli.rs`, `app/src/modele.rs`,
  `app/src/icones.rs`) ; les profils de flèche du cœur (`coeur/src/fleche.rs`,
  `coeur/src/rendu.rs`, `coeur/src/boite.rs`) ; la version 9 du document
  (`coeur/src/document.rs`) et la version 10 de la configuration
  (`coeur/src/configuration.rs`).

## Contexte

L'issue #74 demandait d'enrichir les styles de flèche en s'inspirant du menu de CleanShot.
La 0.13.0 a livré, à côté des bascules *Flèche courbe* et *Double pointe* de l'ADR 0034, un
choix de profil : Classique, Effilée, Pointe ouverte (version 8 du document, version 9 de la
configuration). Le lendemain, après l'avoir essayée, Yves ouvre l'issue #75 avec la même
capture : « ajouter ces styles de flèche, comme dans CleanShot », proposés dans l'éditeur et
rendus dans la capture exportée.

Le menu de CleanShot a quatre entrées, chacune un dessin complet d'un seul clic :

- **Standard** : un fût qui s'élargit vers une pointe pleine ;
- **Fancy** : un fût plus fin, effilé jusqu'à presque rien, et une pointe aux ailes recourbées
  en arrière ;
- **Curved** : un arc, et une pointe ouverte faite de deux branches de l'épaisseur du trait ;
- **Double** : le même arc, une pointe ouverte à chaque bout.

Ce que la 0.13 en donnait : Standard, c'est le profil effilé. Fancy n'existe pas. Pour Curved
et Double, il faut trois gestes (le profil ouvert, puis les deux bascules), et la pointe
ouverte de la version 8 n'est pas celle de CleanShot : des ailes en lame, creusées jusqu'au
fût à 40 % de la pointe, presque invisibles à 4 pixels de trait.

Deux contraintes viennent du dépôt. La version 8 est figée par la 0.13.0 (AGENTS.md) : un
profil de plus ouvre la version 9. Et ce code tient qu'**une version figée fige aussi le
dessin de ce qu'elle a apporté** : « les proportions de l'ombre sont figées par cette
version » (ADR 0046), et une bulle de la version 4 « donne les mêmes octets » en version 5
(ADR 0040). Des documents en version 8 existent depuis la 0.13.0, dont `essai/capture.json`.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Les styles sont des réglages de l'éditeur : chacun pose d'un geste un profil, une courbure et une double pointe. Deux profils nouveaux, `elegant` et `chevron`, en version 9. Le menu propose Classique puis les quatre de CleanShot, et garde les bascules** | Les quatre styles d'un clic, dessinés comme ceux de CleanShot. Le document ne gagne qu'un mot de vocabulaire, sur un champ qui existe. Rien de ce que la 0.13 savait faire ne se perd, sauf le choix de la pointe ouverte | Deux profils de plus à dessiner et à borner, et un format qui avance encore. Une flèche que les bascules ont modifiée ne correspond à aucun style : le menu n'en coche aucun | **retenue** |
| Redessiner `ouvert` en chevron et ramener `effile` aux proportions de CleanShot, sans profil nouveau pour le chevron | La plus tentante : `ouvert` voulait déjà dire « pointe ouverte », et son dessin de la 0.13 est le défaut que l'issue #75 relève. Une variante de moins, seule `elegant` s'ajoute | Chaque document de la version 8 qui l'emploie change d'image sans rien dire, et `ccraft` rendrait le même fichier autrement selon sa version. C'est l'inverse de la règle des ADR 0040 et 0046. Rien ne permettrait de retrouver l'image d'avant | écartée : une version figée ne se redessine pas |
| Un champ `style` dans le document (`standard`, `fancy`, `curved`, `double`) | Le document dit le style tel que l'utilisateur l'a choisi | Deux vérités sur un même fait : `style` et `profil`, `milieu`, `double` pourraient se contredire, et une poignée qui redresse une courbe devrait penser à changer le style. C'est l'état en double que l'ADR 0017 écarte déjà | écartée |
| Garder le menu de la 0.13 et n'y ajouter que le profil élégant | Moins de changements dans l'éditeur | Curved et Double restent à trois gestes, avec une pointe qui ne ressemble pas à celle de CleanShot. C'est ce que la 0.13.0 livrait, et ce que l'issue #75 redemande | écartée |
| Le menu de CleanShot, rien que lui : quatre styles, sans Classique ni bascules | La copie exacte | La flèche classique disparaît du menu, alors qu'elle est l'outil par défaut depuis la 0.1.0 et celle de chaque thème enregistré. La flèche droite à double pointe et la courbe à pointe pleine ne se font plus | écartée |

## Décision

**Le menu de style de la flèche propose cinq styles exclusifs, chacun un profil, une courbure
et une double pointe posés d'un seul geste : Classique (`classique`, droite), Standard
(`effile`, droite), Élégante (`elegant`, droite), Courbe (`chevron`, courbe) et Double
(`chevron`, courbe, deux pointes). Les bascules *Flèche courbe* et *Double pointe* restent
dessous.** Le document ne porte pas de style : il garde `profil`, `milieu` et `double`, et le
menu coche le style dont la flèche a exactement les trois.

- **Version 9 du document** : les profils `elegant` et `chevron`. L'élégante a un fût qui
  passe de 0,1 à 1,2 épaisseur. Les coins de sa pointe sont ceux de la pointe pleine, et sa
  base se creuse jusqu'à une encoche sur l'axe, aux trois quarts de la longueur. Le chevron a
  deux branches de l'épaisseur du trait, à 45° de l'axe, sur 2,8 épaisseurs. Son sommet est
  exactement en `vers`, et le fût s'arrête sous la jonction des branches. Pour l'un comme pour
  l'autre, sur une courbe, le fût ne se retire pas de moitié : il finit déjà loin des bords.
- **Version 10 de la configuration** : un thème qui enregistre l'un de ces profils la demande.
- **Les profils de la version 8 gardent leur dessin, à l'octet.** Un test le fige
  (`les_profils_de_la_version_8_gardent_leurs_octets`). `ouvert` se lit et se dessine
  toujours, mais le menu ne le propose plus.

## Conséquences

- **Ce que ça coûte** : le format avance encore. Une 0.13 refuse tout document qui emploie une
  élégante ou un chevron, et toute configuration dont un thème les enregistre, et le dit.
  Deux formes de plus à borner dans la boîte de l'éditeur : le chevron déborde l'axe de
  2,8 épaisseurs, contre 2 pour une pointe pleine. Le menu passe de cinq à sept articles.
- **Ce que ça ferme** : le profil `ouvert` devient un héritage, qu'on lit sans pouvoir le
  choisir. Son dessin, comme celui de `effile`, ne peut plus s'ajuster à CleanShot : une
  autre allure serait un profil de plus. Les proportions de `elegant` et de `chevron` se
  figent au tag qui fermera la version 9.
- **Ce qui la remettrait en cause** : une demande de retrouver, dans le document, le style
  choisi tel quel, par exemple pour qu'un changement de taille ou de couleur le garde. Le
  champ écarté plus haut reviendrait alors en question, avec sa règle de cohérence. Autre
  cas : CleanShot qui changerait son menu, et une demande de le suivre encore. Il faudrait
  alors de nouveaux profils, jamais retoucher ceux qui existent.

## Suites

- Essayer sur le Mac et sur le PC (`essai/A-ESSAYER.md`) : les icônes du menu, natives sous
  macOS, et l'allure des quatre styles à côté de celles de CleanShot.
- Le tag qui publiera ce travail fige la version 9 du document et la version 10 de la
  configuration (AGENTS.md).
