# ADR 0052 — Une version peut partir sans signature Windows, si elle le déclare pour elle seule

- **Date** : 2026-12-01
- **Statut** : proposé
- **Portée** : la signature des exécutables Windows au tag — `scripts/preparer-version.sh`,
  `scripts/paquets.sh`, `scripts/joindre-documents.sh`, `scripts/publier-version.sh`,
  `distribution/LISEZMOI.txt` — et le fichier `distribution/windows-sans-signature`. Amende
  l'[ADR 0047](0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md) sur un
  point : « une version publiée ne part pas sans signature ».

## Contexte

L'ADR 0047, du même jour, fait signer `capture-craft.exe` et `ccraft.exe` par le
pipeline du tag, et fait échouer le tag tant que le certificat manque. Le 2026-12-01, la 0.11.0
est prête sur main (`Cargo.toml`, section `## [0.11.0]` du CHANGELOG), et rien de la signature
ne l'est : ni le certificat SSL.com, ni les variables `SIGNATURE_WINDOWS_*`, ni la racine
`scripts/signature-windows-racine.pem`, absente de main. `scripts/signer-windows.sh` refuserait
au premier exécutable (« aucune racine n'est épinglée »), le job `paquets-linux-windows`
échouerait, et rien ne serait publié. Un tag posé ne se redéplace pas : la version suivante
devrait s'appeler 0.11.1.

Yves décide de publier la 0.11.0 maintenant, sans signature Windows, comme les versions
jusqu'à la 0.10.0. Le certificat demande une validation d'identité et un abonnement qui ne se
font pas en une journée.

Ce que l'ADR 0047 avait écarté, et pourquoi, reste vrai : « signer si les variables sont là,
publier sans sinon » fait partir une version non signée, sans que rien ne le dise, le jour où
une variable manque. Et la release comme le `LISEZMOI` affirment aujourd'hui que les
exécutables sont signés (`scripts/publier-version.sh`, `distribution/LISEZMOI.txt`) : publiés
tels quels, ils mentiraient.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un fichier commité, `distribution/windows-sans-signature`, qui nomme la version sans signature ; la préparation refuse qu'il en nomme une autre que celle de `Cargo.toml` ; la release et le `LISEZMOI` disent alors « non signés »** | Une exception lue dans le dépôt, donc passée par une demande de fusion, et pas dans l'environnement ; elle ne vaut que pour sa version : la demande de fusion de la suivante doit la retirer ou la renouveler, sans quoi `preparer-version` échoue dès cette demande ; ce que lit l'utilisateur suit ce qui est fait | Un fichier et une branche de plus dans quatre scripts ; une exception à renouveler à chaque version tant que le certificat manque | **retenue** |
| Signer si les variables sont là, sinon publier sans | La plus simple : rien à déclarer, la signature commence d'elle-même le jour où les variables arrivent | La panne que l'ADR 0047 ferme : une variable perdue, un jour, publie une version non signée sans un mot | écartée |
| Une variable du pipeline, `SIGNATURE_WINDOWS=aucune` | Rien dans le dépôt ; se change dans GitLab | Hors de toute demande de fusion, et sans fin : posée pour la 0.11.0, elle vaudrait encore pour la 0.14.0, quand le certificat serait là | écartée |
| Retirer la signature du pipeline, jusqu'au certificat | Revenir à la 0.10.0, sans rien de neuf | Le chemin de la signature cesse d'être rejoué ; il cassera en silence avant la première version signée, et il faudra le remettre | écartée |
| Attendre le certificat | Aucune exception | La 0.11.0 attend une validation d'identité et un achat, sans date | écartée par Yves |

## Décision

Un tag publie des exécutables Windows non signés si, et seulement si,
`distribution/windows-sans-signature` nomme sa version. `scripts/preparer-version.sh` refuse
ce fichier quand il nomme une autre version que celle de `Cargo.toml`, au tag comme dans le
pipeline de chaque demande de fusion, et écrit `signature-windows` (`signee` ou `non-signee`)
dans la préparation. `scripts/paquets.sh` ne signe pas une version publiée déclarée
`non-signee`, et le dit dans le journal du job. Le `LISEZMOI` et la release disent que les
exécutables ne sont pas signés. Sans ce fichier, l'ADR 0047 s'applique tel quel. Le pipeline
d'une demande de fusion continue de signer d'un certificat jetable.

## Conséquences

- **Ce que ça coûte** : la 0.11.0 part non signée. Windows avertit au premier lancement, et un
  poste géré qui retire « Exécuter quand même » la bloque, comme la 0.9.0 en novembre
  (issue #58). Le problème de l'issue #58 reste entier pour cette version.
- **L'exception ne survit pas à sa version** : la demande de fusion qui passe `Cargo.toml` à la
  version suivante fait échouer `preparer-version` tant que le fichier nomme l'ancienne. Elle
  doit le retirer, et alors le tag signe ou échoue comme le veut l'ADR 0047, ou le renouveler,
  et ce choix se voit dans son diff.
- **Ce que ça ferme** : rien de l'ADR 0047. Le jour où le certificat, les variables et la
  racine sont là, retirer le fichier suffit.
- **Ce qui la remettrait en cause** : une version qui partirait non signée sans que la release
  le dise. Ou le jour où la mise à jour vérifiera l'éditeur Authenticode (ADR 0047, Suites) :
  une version non signée ne pourrait alors plus se publier du tout, et ce fichier devrait
  disparaître.

## Suites

- La signature elle-même, inchangée : le certificat, les variables, la racine
  ([Signer sous Windows](../publier-une-version.md#signer-sous-windows)) ; à la première version
  signée, retirer `distribution/windows-sans-signature`.
