# ADR 0011 — La bibliothèque sur disque : l'image aplatie à la vue, l'original et le document à l'écart

- **Date** : 2026-11-19
- **Statut** : accepté, complété par ADR 0045 (les projets) et ADR 0048 (le texte lu)
- **Portée** : où et sous quel nom vivent les fichiers d'une capture —
  `coeur/src/bibliotheque.rs`, `app/src/bibliotheque.rs` —, et tout ce qui les lira : la
  vignette, l'éditeur, le futur index de recherche. Tranche le point 6 de
  l'[ADR 0002](0002-architecture.md).

## Contexte

La spécification laissait ouverte « la forme de la bibliothèque sur disque » (§ 7). Le
document d'une capture est décidé : un JSON qui désigne son image d'origine
([ADR 0005](0005-le-document-d-une-capture-annotee.md)). Trois exigences de la
spécification (§ 5) pèsent sur sa place :

- **2. Ce qui sort de l'outil est aplati** — les fichiers de la bibliothèque compris. Or
  l'image d'origine porte, sous les masques, ce que les masques cachent ;
- **3. Un masque détruit l'information** — à condition que l'original ne voyage pas avec
  l'image masquée ;
- **6. La bibliothèque se lit sans l'outil** — un index se reconstruit des fichiers, il
  n'est jamais la source.

Le parcours de l'issue #8 ajoute un usage : on glisse une capture depuis la vignette, mais
aussi depuis le Finder ou l'Explorateur, vers Teams, Mail ou une issue GitLab. Ce qu'on y
trouve doit donc être ce qu'on a le droit d'envoyer.

Le 2026-11-19, dans l'issue #8, Yves décide : `Images/Capture-Craft/`, un dossier par mois,
une image aplatie par capture au nom daté — `2026-11/2026-11-19 14.02.11 Safari.png` —,
l'original et ses annotations rangés à part, dans un dossier caché.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| L'image aplatie à la vue ; l'original et le document sous `.originaux/`, au même nom | Le Finder et l'Explorateur ne montrent que ce qui se partage ; chaque fichier s'ouvre sans l'outil | Les pixels deux fois sur le disque ; une image renommée à la main perd son document | **retenue** |
| L'image aplatie, avec l'original et le document dans des blocs du PNG (`iTXt`, `zTXt`) | Un seul fichier par capture, qui se déplace et se renomme sans rien perdre, et qui reste une image ordinaire | L'original voyage avec chaque copie de l'« image aplatie » : un masque se défait en lisant un bloc du fichier qu'on vient de glisser dans Teams | écartée : viole l'exigence 3 sans que rien ne le montre |
| Un paquet par capture (`.ccraft`, un dossier ou une archive) | Les fichiers d'une capture restent ensemble | Ni le Finder ni l'Explorateur ne le montrent comme une image, ni ne le glissent comme telle ; illisible sans l'outil (exigence 6) | écartée |
| Le document et l'original à la vue, l'image aplatie produite à la demande | Rien en double | Le fichier qu'on trouve et qu'on glisse est l'original, masques en dessous | écartée : viole l'exigence 2 |

La deuxième option était la plus tentante : elle règle le seul vrai défaut de la retenue,
le lien qui casse quand on renomme. Elle a été écartée parce que la panne qu'elle crée est
silencieuse et irréversible : l'image envoyée paraît masquée, et ne l'est pas.

## Décision

Une capture vit sous la racine `Images/Capture-Craft/` en trois fichiers de même nom,
`AAAA-MM-JJ HH.MM.SS Application` à l'heure locale :

```text
Capture-Craft/
  2026-11/
    2026-11-19 14.02.11 Safari.png       l'image aplatie : la seule qui se voit et se partage
  .originaux/
    2026-11/
      2026-11-19 14.02.11 Safari.png     l'image d'origine
      2026-11-19 14.02.11 Safari.json    le document qui la désigne (ADR 0005)
```

L'image visible et son document se retrouvent par leur nom — même mois, même nom —, sans
index. Deux captures de la même seconde et de la même application prennent un rang à la fin
du nom (` 2`, ` 3`…) ; un nom existant n'est jamais remplacé.

L'ordre des écritures fait partie de la décision. Ranger écrit l'original et le document
avant l'image visible : une image visible a toujours son document. Enregistrer dans
l'éditeur réécrit l'image visible avant le document : si elle échoue, le document reste tel
qu'il était et l'échec se dit — dans l'ordre inverse, un masque ajouté pourrait entrer dans
le document et manquer au fichier qu'on partage.

## Conséquences

- **Ce que ça coûte** : chaque capture occupe deux fois ses pixels. Une image visible
  renommée ou déplacée à la main perd son document : l'éditeur la rouvre comme une image
  quelconque, sans rien perdre de ce qu'elle montre, mais ses annotations ne se modifient
  plus. Rien ne les rapproche aujourd'hui.
- **Le dossier caché l'est deux fois** : le point le cache sous macOS ; sous Windows, qui
  l'ignore, l'attribut « caché » s'y ajoute à sa création. Si ce réglage échoue, la capture
  est rangée quand même, et `.originaux` reste visible dans l'Explorateur.
- **Le nom de l'application est nettoyé** pour les trois systèmes : sans `/ \ : * ? " < > |`
  ni caractère de contrôle, sans espace ni point aux bouts, coupé à soixante caractères.
  Sans application connue, le nom s'arrête à l'heure.
- **Ce que ça ferme** : ces noms deviennent un contrat — ceux d'Yves, ses scripts, et le
  futur index s'y appuient. Changer de disposition demandera de migrer la bibliothèque
  existante.
- **Ce qui la remettrait en cause** : une donnée de la capture qui ne tiendrait pas dans le
  document — le texte reconnu y a sa place, la version 1 du format restant ouverte
  ([ADR 0007](0007-la-version-1-du-format-reste-ouverte.md)) ; ou un service de
  synchronisation du dossier Images qui ignorerait les dossiers cachés, et séparerait une
  image de son original.
