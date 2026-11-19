# ADR 0006 — Le texte des annotations : une police embarquée, façonnée par harfrust et dessinée par le cœur

- **Date** : 2026-11-18
- **Statut** : accepté
- **Portée** : tout ce qui écrit du texte dans une image — les annotations texte, bulle et
  étape numérotée, et celles qui viendront —, et les polices qui entrent dans le dépôt

## Contexte

Trois des six annotations qui manquent au cœur portent du texte : le texte, la bulle,
l'étape numérotée (issue #5). Le cœur n'en dessine aucune : il n'a ni police, ni de quoi
placer des glyphes.

Trois faits bornent la décision.

**Un même document doit donner la même image partout.** C'est la première exigence de la
[spécification](../specification.md#5-exigences-qui-ne-se-négocient-pas), et
l'[ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md) en a tiré un seul
rendu, dans le cœur, sans dépendance système. Une capture annotée sur le PC et rouverte sur
le Mac doit s'aplatir à l'identique, texte compris.

**Les polices actuelles ne crènent que par leur table `GPOS`.** Relevé le 2026-11-18 avec
fontTools sur trois candidates — Inter 4.1, Atkinson Hyperlegible Next 2.001, Noto Sans
2.015 — : aucune n'a l'ancienne table `kern`, toutes portent leur crénage dans la fonction
`kern` de `GPOS`. Un dessin qui place les glyphes un à un, sans lire `GPOS`, les espace mal :
sur Inter Bold à 32 pixels, « AVATAR » sort 10,8 pixels trop large, « To Ta Ty LT AV » 12,3.

**La proposition avait déjà penché pour une police embarquée**, sans l'éprouver : sa
[panne 12](../proposition.md#les-pannes-silencieuses-à-tenir-en-respect), constatée sur Satty,
un outil d'annotation en Rust, est une saisie et un dessin poussifs faute de police. Sa sonde
comptait `cosmic-text` parmi les dépendances de l'outil.

## Options pesées

**D'où viennent les glyphes, et qui les dessine.** Mesures du 2026-11-18, sur une sonde
jetable et avec `cargo tree`.

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Une police embarquée ; `harfrust` la façonne, `skrifa` en lit les contours, le moteur du cœur les remplit** | Crénage, composition des accents — `e` suivi de U+0301 donne un seul glyphe `é` —, fonctions OpenType comme les chiffres tabulaires des étapes : `harfrust` est le portage en Rust de HarfBuzz, tenu par ses auteurs. Les glyphes deviennent des chemins que `tiny-skia` remplit comme une ellipse : même lissage que les autres annotations, et un liseré autour du texte s'obtient d'un trait. Un seul lecteur de polices, `read-fonts` 0.47, pour les deux bibliothèques ; tout l'arbre sous licences permissives — MIT, Apache-2.0, Zlib, Unicode-3.0 | La mise en page est à écrire : interligne, retours à la ligne. Aucun alignement sur la grille des pixels (*hinting*) : au-dessous d'une douzaine de pixels, le texte est moins net que celui du système. Ni police de repli, ni écriture de droite à gauche | **retenue** |
| Les polices du système | L'allure de l'application d'à côté — SF Pro, Segoe UI —, aucun octet à embarquer, et toutes les écritures, emoji compris, par le repli du système. C'est ce que font CleanShot X et Snagit | Le même document donne une image sur le Mac, une autre sur le PC, une troisième sous Linux : la largeur d'une bulle, la place d'un retour à la ligne changent d'une machine à l'autre. Le rendu dépend de ce qui est installé, les tests du cœur aussi. Et le cœur devrait interroger le système, ce que l'ADR 0004 lui interdit | écartée : contredit « le même outil partout » |
| Une police embarquée, rendue par `cosmic-text` | Tout est fait : façonnage, retour à la ligne automatique, texte bidirectionnel, repli d'une police sur une autre, édition | Elle est bâtie autour d'une base de polices faite pour trouver celles du système : `fontdb` et `memmap2` restent dans l'arbre même sans ses fonctions par défaut. Ses glyphes passent par un second moteur de dessin, `swash`. La version 0.19 tire 39 paquets, deux versions de `read-fonts` et deux de `skrifa`, et `harfrust` 0.5 quand la version courante est la 0.16 | écartée : pour une police écrite de gauche à droite, on porterait surtout ce qu'il faut neutraliser |
| Une police embarquée, dessinée par `ab_glyph` ou `fontdue` | Petit et simple : chaque caractère donne un masque de couverture | Aucune des deux ne lit `GPOS` : sur Inter, `ab_glyph` rend un crénage nul entre A et V, `fontdue` aucun crénage. Pas de composition des accents. Un second moteur de dessin, au lissage différent de celui des formes | écartée : un texte mal espacé avec chacune des trois polices candidates |

Les polices du système étaient l'option tentante. C'est le choix de tous les outils du
marché : le texte a l'allure du système, et il n'y a rien à embarquer. Elle est écartée
parce que chaque document deviendrait une image qui dépend de la machine où on le rouvre,
l'inverse de ce que le projet promet. `cosmic-text` l'était aussi, pour une raison plus
solide : elle figurait déjà dans la sonde, et elle offre ce qu'il faudra peut-être un jour,
le retour à la ligne automatique et le repli. Ce jour-là, `unicode-linebreak` ou une seconde
police s'ajoutent sans elle. `rustybuzz`, l'autre moteur de façonnage en Rust, est archivé :
ses auteurs renvoient à `harfrust`.

**Quelle police.** Les trois candidates sont sous SIL Open Font License 1.1.

| Police | Couverture relevée | Verdict |
|---|---|---|
| **Inter 4.1, Regular et Bold** | Tout le français, espace fine insécable U+202F comprise ; latin étendu, grec, cyrillique ; flèches, ✓ ✗ ⚠, chiffres cerclés. 401 et 410 Ko | **retenue** |
| Atkinson Hyperlegible Next 2.001 | Dessinée pour que les caractères ne se confondent pas, utile sur un identifiant. Mais ni l'espace fine insécable que la typographie française met devant « ; : ! ? », ni flèche, ni coche, ni grec, ni cyrillique | écartée : il lui manque un caractère du français |
| Noto Sans 2.015 | Tout le français, grec, cyrillique ; ni flèches ni coches | écartée de peu : Inter couvre aussi les signes qu'on met dans une annotation |

L'OFL n'est pas une des licences que l'[ADR 0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md)
refuse : elle permet d'embarquer la police dans un logiciel sous n'importe quelle licence, et
ne s'étend pas à lui. Elle demande que l'avis de copyright et le texte de la licence
accompagnent la police, et qu'une version modifiée ne porte pas un nom réservé — Inter n'en
réserve aucun. L'ADR 0003 l'avait prévu : il demandait une police « sous une licence qui
permet de la redistribuer ».

**Un caractère que la police n'a pas.** Le façonnage le signale par le glyphe `.notdef` :
vérifié sur un emoji, sur de l'arabe et du japonais. Le dessiner — un rectangle à la place du
caractère — rend toujours une image, et le manque se voit en grand, mais pas dans une
vignette : la capture part dans un ticket d'un geste, un rectangle à la place d'un mot. Le
cœur refuse donc le rendu en nommant le caractère, comme il refuse un type d'annotation
inconnu ([ADR 0005](0005-le-document-d-une-capture-annotee.md)), et l'éditeur le dira dès la
saisie.

## Décision

Le cœur écrit le texte avec une police embarquée, Inter 4.1 en Regular et en Bold, et avec
aucune autre : `harfrust` façonne le texte, `skrifa` en lit les contours et `tiny-skia` les
remplit comme toute autre forme. Le cœur ne lit jamais une police du système, et refuse de
rendre un texte dont un caractère manque à sa police.

## Conséquences

- **Ce que ça coûte** : la mise en page du texte est à écrire et à tester ; les retours à la
  ligne sont ceux que l'utilisateur tape, il n'y en a pas d'automatique. Pas d'emoji, pas
  d'arabe, d'hébreu, de chinois ni de japonais : refusés. Moins net que le texte du système
  aux petites tailles. Les deux fichiers de police pèsent 811 Ko.
- **Ce que ça ferme** : la police fait partie du rendu, donc du format. Remplacer un fichier
  de police, même par une version corrigée d'Inter, change l'image de tout document qui
  contient du texte, à sa réouverture : c'est un changement du format du document, pas une
  mise à jour de ressource. Un texte dessiné par la boîte à outils graphique, même pour
  l'aperçu pendant la saisie, reste exclu par l'ADR 0004.
- **Ce qui la remettrait en cause** : un besoin réel d'emoji ou d'une écriture qu'Inter ne
  couvre pas. Il faudrait une seconde police embarquée et un repli décidé par le cœur, et
  pour l'arabe ou l'hébreu le texte bidirectionnel : `cosmic-text` redeviendrait candidate.
  Ou un texte trop flou aux tailles courantes, constaté sur les machines d'Yves.
- **Ce qui la garde** : à écrire avec le code de l'issue #5, et chaque garde vue échouer. Un
  test fige l'empreinte SHA-256 de chaque fichier de police, pour qu'un remplacement ne passe
  pas inaperçu. `scripts/verifier.sh` refuse une police sans le texte de sa licence, ou sous
  une licence non admise. Des tests du cœur refusent un caractère absent et vérifient le
  crénage.

## Suites

- Les fichiers de police entrent dans `coeur/`, avec le texte de l'OFL, et le manifeste de
  `ccraft-coeur` déclare `(MIT OR Apache-2.0) AND OFL-1.1`.
- Tout exécutable distribué joint le texte de l'OFL : à faire avec A-7.
- Les champs du texte, de la bulle et de l'étape numérotée entrent dans
  [le format du document](../format-document.md).
