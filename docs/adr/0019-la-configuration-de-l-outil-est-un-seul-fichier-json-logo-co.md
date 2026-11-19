# ADR 0019 — La configuration de l'outil est un seul fichier JSON, logo compris, dans le dossier de configuration du système

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : où et sous quelle forme l'application garde ce que l'utilisateur règle une
  fois pour toutes ses captures — aujourd'hui le filigrane (issue #21), demain les autres
  réglages. Le format du document ([ADR 0005](0005-le-document-d-une-capture-annotee.md))
  n'est pas concerné.

## Contexte

Jusqu'ici, rien ne se règle durablement : l'application ne persiste aucun réglage — pas de
stockage d'eframe, pas de fichier ; la seule mémoire est celle d'egui, le temps d'une
session (`get_temp`, `app/src/appli.rs`). L'issue #21 demande un filigrane qui « fera
l'objet d'une configuration complexe et poussée dans la partie configuration de
l'application » : un
texte, un logo, une allure, une place, et les sorties qui le portent. C'est le premier
réglage qui survit à l'application ; il en appelle d'autres (les préréglages de capture,
spécification § 4.1).

Trois contraintes pèsent :

- **le même outil partout** (spécification § 5.1) : mêmes réglages sous macOS et Windows ;
- **un filigrane qui manque doit se voir** : une configuration lue de travers, ou un champ
  ignoré, ferait sortir sans filigrane une image qu'on croit marquée — la panne la plus
  chère du lot, parce que personne ne la remarque avant que l'image soit partie ;
- **le logo** est une image choisie quelque part sur le disque, qui peut ensuite bouger ou
  disparaître.

## Options pesées

**Où et sous quelle forme**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un fichier JSON à soi, `configuration.json`, dans le dossier de configuration du système** (`dirs::config_dir()/Capture-Craft`) | Le même fichier sur les trois systèmes, lisible et comparable sans l'outil, copiable d'une machine à l'autre ; lu et écrit par le cœur (`coeur/src/configuration.rs:67`), qui le contrôle comme un document : en-tête `format`/`version`, champs inconnus refusés | Un fichier de plus à écrire soi-même, de façon atomique (`app/src/fichiers.rs:260`), et un format à versionner | **retenue** |
| Le stockage d'eframe (`persistence`, un RON géré par la boîte à outils) | Rien à écrire : la boîte à outils sauve et relit | Un format qui appartient à egui et change avec ses versions ; illisible par `ccraft` ; écrit à la fermeture, donc perdu sur un arrêt brutal ; aucun contrôle des champs inconnus | écartée : la panne silencieuse qu'on cherche à fermer |
| Les préférences du système (`NSUserDefaults`, le registre de Windows) | L'usage de chaque plateforme | Deux implémentations, deux formats, aucun moyen de dire « le même réglage » sur les deux ; `ccraft` n'y a pas accès sans code système, contre l'[ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md) | écartée |
| Le dossier de la bibliothèque (`Images/Capture-Craft/.configuration.json`) | Suit la bibliothèque si elle est partagée entre deux machines | Mêle un réglage d'utilisateur aux captures ; la bibliothèque se lit sans l'outil et ne doit contenir que des captures (§ 5.6) ; un dossier Images synchronisé imposerait le filigrane d'une machine à l'autre sans qu'on l'ait choisi | écartée |

Le stockage d'eframe était le tentant : il est déjà là, et une ligne l'active. Il est écarté
parce qu'il ignore en silence ce qu'il ne connaît pas et n'écrit qu'à la fermeture — les
deux manières dont un filigrane disparaît sans que personne le voie.

**Le logo**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Contenu dans le fichier, en PNG base64 (`data:image/png;base64,…`)** | Le fichier se suffit : il se copie, se sauvegarde, se compare ; un logo déplacé ou effacé ne manque pas au filigrane | Le fichier grossit d'un tiers de plus que le PNG ; il faut borner le logo (4 Mio, 4 096 pixels de côté, `coeur/src/filigrane.rs:32`) | **retenue** |
| Un chemin vers le fichier choisi | Un fichier de configuration court | Un logo déplacé, renommé, ou sur un disque démonté : le filigrane sort sans lui, ou pas du tout — et l'erreur ne se voit qu'à la copie suivante | écartée |
| Une copie du PNG à côté, dans le dossier de configuration | Un fichier de configuration court, un logo qui ne disparaît pas | Deux fichiers qui doivent rester d'accord ; copier la configuration seule sur une autre machine perd le logo, sans un mot | écartée |

## Décision

La configuration de l'outil est un seul fichier JSON, `configuration.json`, dans le dossier
`Capture-Craft` du dossier de configuration du système — ou le fichier que désigne
`CAPTURE_CRAFT_CONFIGURATION` —, lu et écrit par le cœur. Elle porte un en-tête
`format`/`version`, refuse tout champ inconnu, et contient le logo du filigrane en PNG
base64.

## Conséquences

- **Ce que ça coûte** : un format de plus à faire vivre, versionné comme le document
  (`VERSION_CONFIGURATION`) ; un réglage ajouté en change la version, et la version
  précédente de l'outil refuse alors le fichier entier plutôt que de l'appliquer à moitié.
  Le refus se dit — à l'accueil, dans les réglages, et à chaque sortie de l'image —, et le
  fichier illisible est mis de côté, jamais écrasé, au premier réglage
  (`Partage::enregistrer`, `app/src/configuration.rs`).
- **Ce que ça ferme** : des réglages différents selon le système, et des réglages qui
  suivent la bibliothèque d'une machine à l'autre. Les deux demanderaient un nouvel ADR.
- **Ce qui la remettrait en cause** : des réglages lourds ou nombreux — plusieurs logos,
  des gabarits d'images — que l'on ne voudrait plus réécrire en entier à chaque changement ;
  ou le besoin d'administrer les réglages d'un parc, qui passe par les préférences du
  système.

## Suites

- Le filigrane lui-même, et où il se pose : [ADR 0020](0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md).
