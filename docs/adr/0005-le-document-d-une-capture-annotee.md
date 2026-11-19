# ADR 0005 — Le document d'une capture annotée : un JSON qui désigne son image et refuse l'inconnu

- **Date** : 2026-11-18
- **Statut** : accepté, précisé par ADR 0007
- **Portée** : le format du document éditable — ce qu'il contient, comment il désigne son
  image, ce qu'un lecteur fait de ce qu'il ne connaît pas. La forme de la bibliothèque sur
  disque n'en est pas.

## Contexte

La [spécification](../specification.md#41-première-version) veut qu'une capture annotée se
rouvre et que ses annotations se modifient, et que **tout ce qui sort de l'outil soit aplati**
(§ 5.2). Une capture ré-éditable garde donc l'image d'origine sous ses masques : c'est la
première des [pannes silencieuses](../proposition.md#les-pannes-silencieuses-à-tenir-en-respect)
de la proposition — on partage une capture masquée, le destinataire retire le masque.

L'existence d'un format éditable n'a pas été posée en séance : la question 8 du brainstorming
la tient pour acquise, « à confirmer » ([synthèse](../analyse/synthese.md#réponses-du-brainstorming)).
Cette décision la prend pour acquise elle aussi.

L'issue #4 écrit le cœur, qui aplatit un document : il faut donc savoir ce qu'est un
document. Trois questions, liées au point qu'on ne peut pas trancher l'une sans les autres :
où vit l'image d'origine, comment le document s'assure qu'elle est bien la sienne, et ce
qu'un lecteur fait d'une annotation qu'il ne connaît pas.

## Options pesées

**Où vit l'image d'origine**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un document JSON à part, qui désigne l'image par un chemin relatif et son empreinte** | Le document ne contient aucun pixel : il peut circuler sans rien révéler de ce qu'il masque. Il se lit, se compare et se corrige dans un éditeur de texte, sans l'outil (§ 5.6) | Deux fichiers qui doivent rester ensemble : déplacer l'un sans l'autre casse le document — mais le casse bruyamment, voir plus bas | **retenue** |
| Un fichier-conteneur — une archive avec l'image, le JSON et un aperçu —, à la façon du `.snagx` de Snagit | Un seul fichier à déplacer ; l'image ne peut ni se perdre ni être remplacée | Le conteneur porte l'image d'origine sous les masques, et il a l'air d'un fichier qu'on envoie : la panne 1, livrée dans un format fait pour circuler. Illisible sans l'outil | écartée : rend la panne la plus grave plus facile à commettre |
| L'image aplatie est le document : les annotations, et l'origine, rangées dans un bloc du PNG | Un seul fichier, qui s'affiche partout | Le fichier partagé est le fichier éditable : chaque partage d'une capture masquée livre l'original. Le pire cas de la panne 1, et sans aucun signe visible | écartée sans appel |

Le conteneur était la tentante : c'est ce que fait Snagit, et c'est le plus simple pour
l'utilisateur. Il est écarté parce que la commodité qu'il apporte — un seul fichier qui
circule — est exactement ce qui fait fuir les masques.

**Comment le document s'assure que l'image est la sienne**

Sans contrôle, un document posé à côté d'une autre image de même taille se rend sans
erreur, ses masques là où le secret était dans la première image, pas là où il est dans la
seconde. Le document porte donc l'empreinte SHA-256 de l'image d'origine. Elle porte sur
**les octets du fichier** plutôt que sur ses pixels décodés : elle se vérifie sans l'outil,
avec `sha256sum`, et elle ne dépend d'aucun décodeur. Le prix : une image ré-encodée sans
perte — par un optimiseur de PNG, par exemple — n'est plus reconnue, et le document refuse
de se rendre. C'est un refus, pas un rendu faux.

**Ce qu'un lecteur fait de ce qu'il ne connaît pas**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Refuser** : un champ, un type d'annotation, une version inconnus, et rien n'est rendu | Un document se rend en entier ou pas du tout | Une version plus ancienne de l'outil n'ouvre pas un document plus récent ; ajouter un type d'annotation oblige à changer de version | **retenue** |
| Ignorer ce qu'on ne connaît pas, et rendre le reste | L'usage des formats JSON tolérants : une version ancienne ouvre un document récent | Une annotation sautée peut être un masque. L'image sort alors sans lui, et rien ne le dit | écartée : c'est la panne 1 par une autre porte |

Cette seconde option est l'usage courant, et pour de bonnes raisons dans la plupart des
formats. Elle est écartée ici parce qu'un format dont une partie des éléments protège une
information ne peut pas laisser le lecteur décider de ce qui compte.

## Décision

Une capture annotée est un document JSON, `"format": "capture-craft/document"`, en version 1.
Il désigne son image d'origine par un chemin relatif à son propre dossier, séparé par des
`/`, et par l'empreinte SHA-256 des octets de ce fichier ; il ne contient aucun pixel. Ses
coordonnées sont des pixels de l'image d'origine. Un lecteur refuse tout document dont il
ne connaît pas la version, un champ ou un type d'annotation, et ne rend jamais un document
sur une image dont l'empreinte diffère.

Le détail des champs est dans [le format du document](../format-document.md).

## Conséquences

- **Ce que ça coûte** : le document et son image doivent voyager ensemble, et la
  bibliothèque devra les garder ensemble. Chaque nouveau type d'annotation fait passer le
  format à la version suivante, et les versions précédentes de l'outil refusent les
  documents qui l'emploient.
- **Ce que ça ferme** : un fichier qui sort de l'outil ne porte jamais l'image d'origine —
  ni dans un bloc du PNG, ni dans une archive. Un format « tolérant » ne pourra plus être
  introduit sans un nouvel ADR.
- **Ce qui la remettrait en cause** : si l'usage montre que les images d'origine sont
  souvent ré-encodées par d'autres outils, il faudrait une empreinte des pixels décodés, au
  prix d'un décodeur figé ; et si Yves répond non à la question 8 du brainstorming — pas de
  format éditable —, ce document n'a plus d'objet.
- **Ce qui la garde** : les tests du cœur refusent une version, un champ et un type
  d'annotation inconnus, une image d'autre empreinte, et vérifient qu'une image qui ne
  diffère que sous les masques donne la même image aplatie ; ceux de la commande `ccraft`
  vérifient qu'elle refuse d'écrire sur l'image d'origine. Chacun a été vu échouer, sa garde
  neutralisée dans une copie jetable.

## Suites

- La forme de la bibliothèque sur disque — où vivent les images d'origine, les documents et
  les images aplaties — reste à décider, avec la bibliothèque.
- La question 8 du brainstorming est à confirmer par Yves.
