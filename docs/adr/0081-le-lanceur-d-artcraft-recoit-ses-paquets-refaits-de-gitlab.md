# ADR 0081 — Le lanceur d'ArtCraft reçoit ses propres paquets, refaits de ceux de GitLab

- **Date** : 2026-12-24
- **Statut** : proposé
- **Portée** : les noms et la disposition des paquets d'une version publiée (issues #25 et #13).
  Complète l'[ADR 0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md).

## Contexte

Le lanceur d'ArtCraft n'installe une application que depuis une *release* GitHub, et n'y lit que
des noms de la forme `<app>-<version>-<os>-<arch>[-portable].<ext>`. Relu le 2026-12-24 dans
`storytold/craft-launcher` (`crates/core/src/platform.rs`, `crates/native/src/install.rs`,
`portable.rs`) :

| | Publié par GitLab | Lu par le lanceur |
|---|---|---|
| macOS | `…-macos-arm64.zip` | un `.dmg` seulement |
| Windows | `…-windows-x86_64.zip`, un dossier dedans | `…-windows-x64-portable.zip` ; `x86_64` n'est pas lu |
| Linux | `…-linux-x86_64.tar.gz`, un dossier dedans | le même nom, rangé en `bin/` et `share/` |
| Empreintes | `SHA256SUMS` | `SHA256SUMS.txt` |

Un nom qu'il ne reconnaît pas est écarté sans un mot : il ne trouve simplement pas de paquet pour
ce système.

L'issue #25 souhaitait « une seule série de paquets pour les deux forges, de préférence ». Or les
noms de GitLab sont un contrat : chaque version installée cherche la suivante sous le nom exact
`capture-craft-X.Y.Z-windows-x86_64.zip`, et refuse le reste (`app/src/mise_a_jour.rs`). Le site
les cite aussi.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Une seconde série, refaite des archives publiées | Rien ne change pour les installations. Les exécutables sont les mêmes, à l'octet près | Deux noms pour une même version, et un script à tenir | **retenue** |
| Une seule série, aux noms du lanceur | Une version, un nom ; le souhait de #25 | Toutes les versions installées, jusqu'à la 1.0.2, cesseraient de trouver leurs mises à jour, sans autre message que « aucun paquet ». Le DMG et `bin/` demanderaient aussi de réécrire l'installation | écartée : elle coupe les utilisateurs actuels de ce qui les ferait passer aux nouveaux noms |
| Les deux séries dans la release GitLab | Une seule publication | Six archives sur la page d'une version, dont trois que personne n'y cherche | écartée |

## Décision

Les archives de GitLab gardent leur nom et leur disposition. `scripts/lanceur/paquets.py` en refait
celles du lanceur, sans rien recompiler ni resigner, et `scripts/lanceur/dmg-macos.sh` met
l'application déjà notarisée dans un DMG signé et notarisé à son tour.

`scripts/lanceur/essais.py` relit les noms avec les règles du lanceur, et `scripts/verifier.sh` le
lance. Le pipeline de chaque demande de fusion refait les paquets de Windows et de Linux.

## Conséquences

- **Ce que ça coûte** : les règles du lanceur sont recopiées dans `paquets.py`. S'il les change,
  rien ici ne le dira : elles se relisent avant la demande au catalogue.
- **La publication sur GitHub** est branchée depuis le 2026-12-25, avec le dépôt et le jeton qu'Yves a
  créés (`scripts/lanceur/github.py`). GitLab reste la source : `main` et les étiquettes publiées y
  partent sans jamais forcer, et la release de GitLab n'attend ni le DMG ni GitHub. Une version peut
  donc manquer un moment sur GitHub ; le pipeline le montre, les installations n'en savent rien.
- **Ce qui la remettrait en cause** : un lanceur qui lirait d'autres noms, ou des installations qui
  sauraient chercher les deux.
