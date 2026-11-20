# ADR 0034 — La flèche courbe passe par son milieu, le texte encadré a son fond : la version 3 du format

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** : les styles de la flèche et du texte (issue #43) — leurs champs dans le document
  (`coeur/src/document.rs`), la géométrie de la flèche (`coeur/src/fleche.rs`), leur rendu et
  leur boîte (`coeur/src/rendu.rs`, `coeur/src/boite.rs`, `coeur/src/texte.rs`), et l'éditeur
  qui les pose et les règle (`app/src/modele.rs`, `app/src/appli.rs`). Ouvre la version 3 du
  format, selon l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md).

## Contexte

L'éditeur n'avait qu'une flèche, droite, et un texte, simple ou à liseré. CleanShot X a
quatre styles de flèche et sept de texte ; l'analyse de son application recommandait la
flèche courbe, la double, et le texte encadré
([analyse](../analyse/cleanshot-x-application.md), § « L'éditeur »).

Le document dit tout ce qui se dessine, et il n'y a qu'un rendu
([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)) : un style est donc
un champ du document, et `ccraft` le rend comme l'éditeur. La 0.2.0 a figé la version 2 du
format, la 0.5.0 l'a encore publiée : tout champ nouveau ouvre la version 3. Un document de
version 3 doit être refusé par la 0.5.0 — il l'est, version inconnue —, jamais rendu sans ses
styles.

## Options pesées

**La courbe.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`milieu` : le point par où la flèche passe à mi-chemin** ; la courbe est la quadratique de Bézier qui le traverse | Le point se lit dans le document : la flèche y passe. C'est le point que l'éditeur fait tirer, posé sur la courbe. Absent, la flèche est droite, et son milieu serait celui de la corde : un seul champ, un seul sens | Le point de contrôle se calcule : `2 × milieu − (de + vers) / 2`. Un milieu très écarté donne une courbe très tendue | **retenue** |
| `controle` : le point de contrôle de la quadratique | La forme que connaît tout moteur de dessin | Le point est hors de la courbe : qui lit le document ne sait pas où passe la flèche, et la poignée de l'éditeur flotterait à côté du trait | écartée |
| Un style nommé, `"courbe": true`, d'une courbure fixe | Un champ booléen, rien à tirer | Une courbure imposée ne se plie pas pour contourner ce qu'elle ne doit pas cacher — l'usage même d'une flèche courbe | écartée |

**La double pointe** : `double: true`, indépendant de `milieu`. Une flèche droite ou courbe
porte une ou deux pointes ; l'éditeur en fait deux bascules, *Courbe* et *Double pointe*,
plutôt que trois styles qui laisseraient la double courbe au seul document.

**Le texte encadré.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`fond` : une couleur ; la marge et l'arrondi se déduisent de `taille`** | Un champ, comme le `fond` d'un rectangle. Les lettres gardent leur `couleur` : le document dit l'encre, il ne la devine pas | La marge — 0,35 et 0,15 cadratin — et l'arrondi — 0,25 cadratin — sont fixés par la version 3 : les changer demandera une autre version | **retenue** |
| `fond` avec sa marge et son rayon | Tout se règle | Deux champs qu'aucun réglage de l'éditeur ne montre, et autant de façons d'écrire un texte qu'on ne distingue pas à l'œil | écartée |
| Un style nommé, `"style": "encadre"`, l'encre déduite du fond | Le document dit l'intention | Le format ne connaît pas les noms de style ([ADR 0018](0018-le-cadre-est-un-champ-du-document-fait-de-cinq-elements-pose.md)) ; déduire l'encre au rendu ferait d'une règle de l'éditeur une règle du format | écartée |

## Décision

La version 3 du format ajoute trois champs facultatifs, chacun écrit seulement quand il sert :

- `fleche.milieu` — la flèche est courbe, et passe par ce point à mi-chemin ;
- `fleche.double` — une pointe en `de` aussi ;
- `texte.fond` — un fond plein aux coins arrondis sous le texte.

Un document s'écrit toujours dans la plus ancienne version qui le contient : sans ces champs,
il reste en version 1 ou 2. Un document qui les emploie en se déclarant plus ancien est
refusé, en nommant l'annotation.

**La pointe d'une flèche courbe suit la tangente de la courbe à son bout**, la droite qui va
du point de contrôle à ce bout — pas la corde. Son fût s'arrête à mi-pointe, sous elle ; fût
et pointes se dessinent opaques sur un calque, posé ensuite avec l'opacité de la couleur :
une flèche translucide ne fonce pas où ils se recouvrent. Une flèche droite à une pointe se
dessine comme avant, au pixel près.

Dans l'éditeur, les bascules *Courbe* et *Double pointe* de la barre de la flèche, et les
styles *À liseré*, *Simple* et *Encadré* de celle du texte, s'appliquent à ce qui est choisi
et restent choisis pour les suivants. Une flèche courbe se trace arquée d'un cinquième de sa
longueur ; choisie seule, elle montre la poignée de son milieu, qui la plie. Un texte encadré
prend la couleur choisie pour fond, et l'encre qui s'y lit pour ses lettres.

## Conséquences

- **Ce que ça coûte** :
  - La géométrie de la flèche vit dans le cœur (`fleche.rs`) : le rendu, la boîte et
    l'éditeur — qui la touche et l'entoure d'une zone — partagent la même courbe. Elle ne se
    calcule que par les quatre opérations et la racine carrée : les mêmes octets partout.
  - La boîte d'une flèche courbe compte les coins de ses pointes : une pointe qui suit la
    tangente peut sortir de l'englobant de la courbe.
  - `Annotation::version_requise` regarde désormais des champs, plus seulement des types :
    un champ ajouté plus tard doit s'y dire à la main, aucun `match` ne l'oblige.
- **Ce qui s'est trouvé en chemin** : `docs/format-document.md` disait encore la version 2
  « ouverte », alors que la 0.2.0 l'a figée. C'est corrigé.
- **Ce qui reste incertain** :
  - Rien n'a été vu sur l'écran du Mac ni sur celui du PC : la barre, la poignée, le texte
    encadré y ont été vus sur un écran virtuel du P720 seulement.
  - Les icônes des styles sont dessinées : aucun SF Symbol ne dit *texte encadré* ni *double
    pointe* sous ce nom ; sous macOS, la barre native les montre dessinées.
  - La poignée ne se saisit que sur une flèche courbe choisie seule : une flèche droite se
    courbe par la bascule, puis se plie.
- **Ce qui la remettrait en cause** : un autre dessin d'un style existant — une autre marge
  de fond, une autre pointe. La version la plus ancienne qui « contient » le champ ne dirait
  plus comment le dessiner ; il faudrait une version 4 et l'ancien dessin à côté.
