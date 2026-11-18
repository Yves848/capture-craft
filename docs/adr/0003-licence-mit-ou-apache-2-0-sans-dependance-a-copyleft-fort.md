# ADR 0003 — Licence MIT ou Apache-2.0, sans dépendance à copyleft fort

- **Date** : 2026-11-18
- **Statut** : accepté
- **Portée** : tout le dépôt, et toute dépendance qui y entrera

## Contexte

Au brainstorming du 2026-11-18, Yves a décidé que Capture-Craft serait un logiciel libre. La
licence précise devait être choisie **avant la première dépendance**, parce qu'elle décide
de celles qu'on peut prendre, et qu'une dépendance s'ajoute d'une ligne.

Deux faits bornaient le choix.

**L'arbre des dépendances candidates est entièrement permissif.** La sonde de la
[proposition](../proposition.md#comment-on-saura-que-ça-marche) — `eframe`, `tiny-skia`,
`cosmic-text`, `arboard`, `windows-capture`, `windows`, `objc2-screen-capture-kit`,
`objc2-vision`, `global-hotkey`, `tray-icon` — tire 380 paquets pour les trois cibles Linux,
Windows et macOS. Relevé par `cargo tree --format '{p}|{l}'` le 2026-11-18 : aucun n'est
sous GPL, AGPL, LGPL ou MPL sans offrir aussi une licence permissive. Un seul cite une
licence copyleft, en alternative : `self_cell` 1.3.0, `Apache-2.0 OR GPL-2.0-only`.

**Ce qui est sous copyleft, c'est ce qu'on aurait envie de prendre plus tard.** Les deux
bibliothèques de référence pour un GIF de qualité : `gifski` (AGPL-3.0 ou ultérieure) et
`imagequant` (GPL-3.0 ou ultérieure). Et Cap, enregistreur d'écran en Rust sous AGPL-3.0 —
le seul logiciel libre qui ait déjà résolu, sous macOS et Windows, les problèmes de sélection
et de capture que ce projet va rencontrer.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| `MIT OR Apache-2.0` | L'usage de l'écosystème Rust : tout l'arbre candidat est compatible sans examen. N'importe qui peut réutiliser l'outil ou un de ses morceaux. Passer plus tard à une licence copyleft reste possible — les deux licences sont compatibles avec la GPL version 3 | Un tiers peut en tirer un produit fermé sans rien rendre. Ferme `gifski`, `imagequant`, et la reprise de code de Cap | **retenue** |
| AGPL-3.0 | Le code de Cap devient réutilisable tel quel, `gifski` aussi. Toute version redistribuée, ou servie en réseau, reste libre | La plus contraignante pour qui voudrait réutiliser l'outil. Dès qu'une ligne AGPL d'un tiers est entrée, le retour vers une licence permissive est fermé | écartée : achète un raccourci par une porte qui ne se rouvre pas |
| GPL-3.0 | Toute version redistribuée reste libre. Admet `imagequant` | N'admet ni `gifski` ni le code de Cap : le copyleft, sans ce qui le rendait tentant ici. Même fermeture du retour | écartée |

L'option tentante était l'AGPL, et pour une raison précise : le code de Cap. Reprendre sa
fenêtre de sélection par écran et ses chemins de capture aurait épargné la partie du projet
qui ne peut pas être vérifiée sur la machine de développement. Elle a été écartée parce que
les deux directions ne se valent pas : d'une licence permissive on peut aller vers le
copyleft le jour où on le veut, de l'AGPL on ne revient pas. Le choix permissif est le seul
qui ne ferme rien.

## Décision

Capture-Craft est distribué sous la double licence `MIT OR Apache-2.0`. Aucune dépendance
sous GPL, AGPL ou LGPL n'entre dans l'arbre, sauf si elle offre aussi une licence permissive.

## Conséquences

- **Ce que ça coûte** : le GIF, quand il viendra, se fera avec des bibliothèques permissives
  — `gif`, `quantette` —, donc sans la qualité de `gifski`. Le code de Cap se lit pour
  apprendre et ne se copie pas. Et un tiers peut fermer un dérivé de l'outil.
- **Ce que ça ferme** : rien d'irréversible côté licence. En revanche, ajouter une seule
  dépendance copyleft par mégarde rendrait l'outil non distribuable sous sa licence, sans
  qu'aucune compilation ne le signale : seule une garde le tient.
- **Ce qui la remettrait en cause** : que la qualité du GIF devienne une exigence, que la
  reprise du code de Cap se révèle décisive après le prototype, ou qu'un dérivé fermé
  apparaisse et que cela compte. Dans les trois cas, un nouvel ADR, pas une exception.

## Suites

- Les textes des deux licences sont à la racine : `LICENSE-MIT`, `LICENSE-APACHE`.
- Avec le premier code : `license = "MIT OR Apache-2.0"` dans le manifeste, et un contrôle
  des licences de l'arbre dans `scripts/verifier.sh` — c'est la garde nommée plus haut
  (A-5 d'`AMELIORATIONS.md`).
- Une licence MPL-2.0, à copyleft limité au fichier, n'est pas tranchée ici : aucun paquet
  des trois cibles n'en relève aujourd'hui. Elle se décidera le jour où une dépendance la
  porte.
- La police embarquée dans l'outil doit être sous une licence qui permet de la redistribuer
  — les polices par défaut d'egui sont sous OFL-1.1 et Ubuntu Font Licence.
