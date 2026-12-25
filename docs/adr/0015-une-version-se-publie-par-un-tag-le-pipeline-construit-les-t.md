# ADR 0015 — Une version se publie par un tag : le pipeline construit les trois systèmes et crée la release

- **Date** : 2026-11-19
- **Statut** : accepté, complété par ADR 0047 (la signature sous Windows) et ADR 0081 (le lanceur d'ArtCraft)
- **Portée** : la publication d'une version de Capture-Craft — ce qui la déclenche, où se
  construit chaque système, comment chacun est signé, où vivent les fichiers, qui crée la
  release. Pas les versions testables des demandes de fusion, qui restent réservées aux
  membres du projet (ADR 0007).

## Contexte

L'issue #11 demande qu'un tag de version déclenche le pipeline et propose en téléchargement
les trois versions : macOS, Windows, Linux. Jusqu'ici, aucun exécutable n'a été distribué :
le pipeline construit une version testable à chaque demande de fusion, ses artefacts
réservés aux membres (`.gitlab-ci.yml`), et la signature des exécutables, A-7
d'`AMELIORATIONS.md`, attend « le premier exécutable distribué ».

Ce qui borne la décision, constaté le 2026-11-19 :

- l'éditeur lie les frameworks d'Apple et ne se construit que sur un Mac (A-12) ;
  `scripts/construire-sur-mac.sh` le fait par SSH, à la demande ;
- le seul runner du projet est celui du P720 (podman, Linux) ;
- l'identité « Developer ID Application » d'Yves **signe** depuis un travail launchd de sa
  session graphique — runtime renforcé, horodatage d'Apple, aucune fenêtre de confirmation —,
  alors qu'elle ne signe pas par SSH (ADR 0012). C'est le contexte d'un runner lancé par
  `brew services` ;
- une application téléchargée est mise en quarantaine : sans notarisation, Gatekeeper refuse
  de l'ouvrir, et il faut passer par les Réglages pour l'autoriser ;
- les exécutables embarquent environ 430 composants tiers — MIT, Apache-2.0, BSD, Unicode,
  MPL-2.0, et des polices sous OFL et licence Ubuntu (`cargo about`). Ces licences demandent
  que leur texte accompagne les exécutables distribués.

## Options pesées

La question disputée est celle du Mac ; les autres choix en découlent ou ont été tranchés
par Yves, et figurent dans la décision.

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un runner GitLab sur le Mac, lancé dans la session d'Yves, qui ne prend que les tags protégés** | Le tag suffit : les trois systèmes se construisent sans geste de plus. Developer ID signe, la notarisation suit. Le Mac n'est occupé qu'à chaque version, pas à chaque poussée — l'objection d'A-12 | Un service sur le Mac personnel d'Yves, qui exécute le code du dépôt sous son compte et avec son identité de signature. La release attend que le Mac soit allumé | **retenue** |
| Construire macOS depuis le P720, par SSH, et l'ajouter à la release ensuite | Le mécanisme existe déjà (`construire-sur-mac.sh`), aucun service de plus sur le Mac | Developer ID ne signe pas par SSH, sauf à déverrouiller le trousseau de session avec le mot de passe d'Yves dans un script (ADR 0012). Et c'est un geste à part : une release publiée sans lui est incomplète, sans que rien ne le signale | écartée |
| Croiser l'application macOS depuis Linux, comme la ligne de commande | Un seul runner | Impossible : zig ne lie pas les frameworks d'Apple, et la licence du SDK ne s'emploie que sur un Mac (A-12) | non viable |

Pour la release elle-même, l'option tentante était le verbe `publier` de `forge-cycle`, qui
publie la release d'un tag depuis le poste. Elle a été écartée parce qu'elle fait deux
acteurs pour un objet : la release existerait avant ses fichiers, ou sans eux si le pipeline
échoue, et `publier` ne met jamais à jour une release existante. Pour les fichiers, les
artefacts de job ont été écartés : ils expirent, et un lien vers eux casse en silence.

## Décision

Une version se publie en posant sur `main` un tag protégé `vX.Y.Z` égal à la version de
`Cargo.toml` : le pipeline de ce tag construit Windows et Linux sur le runner du P720, et
macOS sur un runner du Mac d'Yves qui ne prend que les tags protégés, signé Developer ID et
notarisé ; il dépose les trois archives, avec les licences de leurs composants, dans le
registre de paquets générique du projet, téléchargeables sans compte, et crée lui-même la
release, dont les notes sont la section de cette version dans `CHANGELOG.md`. Les
exécutables Windows ne sont pas signés.

## Conséquences

- **Ce que ça coûte** : quiconque peut poser un tag `v*` fait signer du code au nom d'Yves,
  sur sa machine. Les tags `v*` sont donc protégés, réservés aux mainteneurs — Yves seul —,
  et le runner du Mac ne prend que les références protégées. La release attend le Mac : un
  job en attente plus d'un jour est abandonné par GitLab, et se relance. La notarisation
  demande un profil `notarytool`, un secret d'Yves.
- **Le premier tag fige la version 1 du format** (ADR 0007) : à partir de lui, tout nouveau
  type d'annotation fait passer le format à la version suivante.
- **macOS : Mac à puce Apple seulement.** Le Rust du Mac, celui de Homebrew, ne construit que
  pour lui-même. Un Mac Intel n'a pas de version.
- **Windows avertit** au premier lancement (SmartScreen) : A-7 reste ouverte pour Windows.
- **Deux autorisations d'enregistrer l'écran** sur le Mac d'Yves : la version publiée et la
  version d'essai n'ont pas la même exigence désignée (ADR 0012). Chacune garde la sienne
  d'une version à l'autre.
- **Une licence nouvelle bloque la publication** jusqu'à ce qu'elle soit lue et ajoutée à
  `distribution/about.toml` — dès la demande de fusion, qui prépare la publication à blanc.
- **Ce que ça ferme** : une release publiée ne se remplace pas, et une archive publique a pu
  être téléchargée : une erreur se corrige par la version suivante.
- **Ce qui la remettrait en cause** : un deuxième mainteneur, qui pourrait poser un tag — la
  confiance faite au runner du Mac est celle faite à Yves ; un Mac qui ne serait plus celui
  d'Yves ; un certificat de signature pour Windows.

## Suites

- [Publier une version](../publier-une-version.md) : préparer le Mac une fois, puis chaque
  version.
- A-7 tranchée pour macOS, ouverte pour Windows ; A-12 réglée pour les versions publiées.
