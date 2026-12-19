# ADR 0035 — Un préréglage est un raccourci, un mode et des actions, qui remplacent celles de chaque capture

- **Date** : 2026-11-21
- **Statut** : proposé, complété par ADR 0043, amendé par ADR 0053 (la capture pour le presse-papiers), amendé par ADR 0060 (l'action `sur_l_ecran`)
- **Portée** : les préréglages de capture (issue #34) — les champs `apres_capture` et
  `prereglages` de la configuration, en version 6, et le raccourci d'un préréglage
  (`coeur/src/prereglage.rs`, `coeur/src/configuration.rs`) ; l'enregistrement des raccourcis
  et ce qu'on en dit (`app/src/raccourci.rs`) ; ce qui suit une capture
  (`app/src/chaine.rs`) ; leur formulaire (`app/src/reglages.rs`).

## Contexte

La spécification (§ 4.1) prévoit des préréglages de capture nommés — mode, traitement,
destination —, chacun avec son raccourci. CleanShot X en a une forme figée
([analyse](../analyse/cleanshot-x-application.md#les-actions-dapres-capture-et-les-raccourcis-composés)) :
des **actions d'après capture** cochées une fois — vignette, copie, enregistrement, éditeur,
épingle —, et **six raccourcis composés** qui enchaînent la zone et une action en passant outre.

Chez Capture-Craft, toute capture entre dans la bibliothèque (§ 3) : *enregistrer* n'est pas
une action, c'est ce qui arrive toujours. L'épingle n'existe pas encore (issue #36). Les
destinations — un document Markdown, une issue — viennent ensuite (§ 4.2).

Le raccourci, lui, a des règles (§ 6) : la position de la touche, jamais la rangée des
chiffres sans ⇧, jamais un symbole décalé, jamais Ctrl+Alt sous Windows — c'est AltGr sur un
clavier français —, et pour un raccourci global, des lettres à la même place en AZERTY et en
QWERTY. Et un raccourci qui ne s'enregistre pas se dit (exigence 5).

Deux faits du code décident de la forme du raccourci :

- `global-hotkey` enregistre une touche **par sa place** sous macOS (le code de touche de
  Carbon) et **par son étiquette** sous Windows et Linux (le code virtuel, la keysym) : sur un
  clavier AZERTY, « A » vise la touche Q du Mac et la touche A du PC. Les deux ne s'accordent
  que sur les touches qui ont la même étiquette en AZERTY et en QWERTY ;
- une touche déjà enregistrée comme raccourci global n'arrive plus à aucune fenêtre : le
  système la donne au raccourci.

## Options pesées

**Ce que fait un préréglage, face à ce qui suit chaque capture**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Les actions du préréglage remplacent celles de chaque capture** | « Zone puis copier » ne montre pas de vignette si l'on n'en veut pas : c'est le geste de CleanShot X, qui passe outre ; ce que fait un raccourci se lit en entier sur son préréglage | Une action voulue partout se coche dans chaque préréglage | **retenue** |
| Les actions du préréglage s'ajoutent à celles de chaque capture | Un préréglage court à écrire | Impossible de faire « copier sans vignette » tant que chaque capture montre la vignette ; ce que fait un raccourci dépend d'un autre réglage | écartée |
| Six raccourcis composés figés, comme CleanShot X | Rien à nommer | Ni mode ni combinaison d'actions ; la spécification demande des préréglages nommés | écartée |

**Comment se choisit le raccourci**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Dans deux listes : les modificateurs, puis la touche, parmi celles que les règles admettent** | Un raccourci hors des règles ne se choisit pas ; rien à suspendre ; le même vocabulaire que le fichier | Moins direct qu'appuyer sur les touches | **retenue** |
| En appuyant sur les touches, dans un champ qui écoute | Le geste habituel | Un raccourci déjà pris par un préréglage déclenche sa capture au lieu de s'inscrire, sauf à suspendre tous les raccourcis le temps de l'écoute — et à ne jamais oublier de les rendre ; egui confond les chiffres du pavé et ceux de la rangée ; sur AZERTY, ⌥ et une lettre rend un caractère composé, et la touche lue n'est plus celle qu'on a frappée | écartée |

**Un raccourci pour tous les systèmes, ou un par système**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un seul, en noms portables : `commande` (⌘, Ctrl), `option` (⌥, Alt), `maj` (⇧, Maj)** | Le même fichier sur le Mac et le PC (exigence 1) | ⌃ du Mac n'a pas d'équivalent sans Ctrl+Alt sous Windows : il n'entre pas | **retenue** |
| Un raccourci par système dans chaque préréglage | ⌃ possible sur le Mac | Deux réglages à tenir pour un geste, dont un qu'on ne voit jamais | écartée |

## Décision

**Ce qui suit une capture.** Trois actions : montrer la **vignette**, **copier**, ouvrir dans
l'éditeur (**annoter**). La bibliothèque prend toujours la capture. Aucune action cochée, la
capture est rangée sans rien montrer. Le champ `apres_capture` de la configuration dit ce qui
suit chaque capture — celle du raccourci principal, du menu et de l'accueil — ; absent, la
vignette seule, comme avant.

**Un préréglage** a un nom, un raccourci facultatif, un mode — la zone ou la fenêtre, celui où
s'ouvre la sélection, qui garde ses lettres pour passer de l'un à l'autre — et ses actions, qui
**remplacent** celles de chaque capture. Vingt au plus, dans le champ `prereglages`.

**Le raccourci d'un préréglage** s'écrit `commande+maj+C` : ⇧, avec ⌘ ou ⌥ — jamais les deux,
qui feraient Ctrl+Alt sous Windows ; ⇧ seul taperait une majuscule, ⌘ seul prendrait les
commandes des applications, ⌘C et ⌘V compris. La touche est une lettre à la même place en
AZERTY et en QWERTY — toutes sauf A, M, Q, W et Z —, un chiffre de la rangée du haut — ⇧ est là
—, ou une touche de fonction, de F1 à F12. `commande+maj+4` est réservé : c'est ⇧⌘4, le
raccourci de la capture sous macOS. Deux préréglages n'ont pas le même raccourci. Le cœur
refuse le reste, comme tout ce que le format ne connaît pas : l'application et `ccraft` lisent
le même fichier de la même façon.

**Ce qui se dit.** Chaque raccourci s'enregistre au lancement et à chaque changement des
réglages. Un refus se dit à l'accueil — le préréglage, sa touche, la raison — et sous le
préréglage, dans les réglages. Sous macOS, l'enregistrement réussit même quand le système garde
la touche : on lit ses raccourcis, comme pour ⇧⌘4, et une entrée active sur la même touche fait
dire « pris par le système » — ⇧⌘3 et ⇧⌘5 le sont tant que les réglages du système ne les ont
pas changés. Les réglages n'appliquent pas des préréglages que le cœur refuserait à la
lecture — deux au même raccourci, un nom vidé le temps de le retaper — : le fichier écrit se
relit toujours.

**Sans vignette**, ce que la capture avait à dire — un écran non capturé, une copie refusée, un
filigrane qu'on ne sait pas lire — se dit à l'accueil : il n'est jamais perdu faute de carte.
Sous macOS, une capture qui ne montre aucune fenêtre rend la main à l'application qui l'avait :
« zone puis copier », puis ⌘V, colle là où l'on était.

La configuration passe en **version 6**, écrite seulement quand ce qui suit chaque capture
change ou qu'un préréglage existe.

## Conséquences

- **Ce que ça coûte** :
  - Le vocabulaire des touches et la règle des modificateurs font partie du format : élargir —
    le pavé numérique, ⌃ sur le Mac — demandera une version.
  - Un préréglage n'a pas encore d'entrée dans le menu de l'icône : un raccourci refusé laisse
    son préréglage sans geste, jusqu'à ce qu'on en choisisse un autre.
  - Le *traitement* de la spécification — un cadre propre au préréglage — et les destinations
    du § 4.2 n'y sont pas ; *épingler* deviendra une action quand l'épingle existera
    (issue #36), et une version du format. Le raccourci principal reste fixe.
  - Sous macOS, seuls les raccourcis du système présents dans ses réglages, et ⇧⌘3 et ⇧⌘5 par
    défaut, sont reconnus : un autre raccourci d'usine que le système n'a jamais écrit passe
    pour libre.
- **Ce qui reste incertain** : rien n'a été vu sur le Mac ni sur le PC — l'enregistrement des
  raccourcis, la lecture des réglages de macOS, la main rendue à l'application d'avant.
- **Ce qui la remettrait en cause** : une disposition de clavier autre qu'AZERTY ou QWERTY à
  servir — QWERTZ échange Y et Z — ; il faudrait lire l'étiquette des touches sur le clavier
  actif, et la règle des lettres deviendrait celle des étiquettes.
