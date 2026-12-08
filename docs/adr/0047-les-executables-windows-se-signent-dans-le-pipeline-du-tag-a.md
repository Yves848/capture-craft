# ADR 0047 — Les exécutables Windows se signent dans le pipeline du tag, au nom d'Yves, par un service de signature

- **Date** : 2026-12-01
- **Statut** : proposé, amendé par l'ADR 0052 et l'ADR 0054
- **Portée** : ce que le pipeline d'un tag fait des exécutables Windows avant de les archiver
  — `scripts/signer-windows.sh`, `scripts/paquets.sh`, `.gitlab-ci.yml` — et le certificat
  qui les signe. Complète l'[ADR 0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md),
  qui laissait la signature ouverte pour Windows (A-7). Ne change pas encore la vérification
  de la mise à jour ([ADR 0026](0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)).

## Contexte

Les exécutables Windows publiés ne sont pas signés : `scripts/paquets.sh` archive ceux de la
version testable tels quels, et la release le dit (« les exécutables Windows ne sont pas
signés, et Windows avertit au premier lancement », `scripts/publier-version.sh`). Le
2026-11-24, `capture-craft.exe` de la 0.9.0, extrait d'un zip téléchargé, a été arrêté sur un
poste géré : fenêtre SmartScreen, « Éditeur inconnu », et seul « Ne pas exécuter ». La
stratégie de ce poste retire « Exécuter quand même ». L'outil ne s'y lance pas du tout
(issue #58).

Ce que la décision trouve, relevé le 2026-12-01 :

- **la clé ne peut plus être un fichier** : depuis le 2023-06-01, les règles du CA/Browser
  Forum imposent que la clé d'un certificat de signature de code OV ou IV vive dans un
  matériel certifié, jeton USB ou HSM en ligne ([SSL.com](https://www.ssl.com/code-signing-certificates/code-signing/buy/)).
  Un `.pfx` dans une variable du pipeline n'est plus possible ;
- **Artifact Signing, l'ex-Trusted Signing de Microsoft, est fermé à un particulier en
  Belgique** : les développeurs individuels doivent être aux États-Unis ou au Canada ; les
  organisations peuvent être aux États-Unis, au Canada, dans l'Union européenne ou au
  Royaume-Uni ([démarrage rapide](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart),
  [options de signature](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)).
  Une exigence de trois ans d'historique fiscal pour une organisation est citée sur le forum
  de Microsoft, pas dans sa documentation : non confirmée ;
- **signer n'efface pas l'avertissement** : SmartScreen juge la réputation du fichier et de
  son éditeur. Un certificat EV ne donne plus de réputation d'office ; OV et EV la
  construisent de la même façon, au fil des téléchargements
  ([réputation SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)).
  Un éditeur nouveau peut donc encore être arrêté ;
- **jsign signe depuis Linux** : un outil Java sous Apache-2.0 (7.6, du 2026-10-12), qui
  parle à SSL.com eSigner (`ESIGNER`), à Artifact Signing (`TRUSTEDSIGNING`), à Azure Key
  Vault et à une dizaine d'autres services. Il ne connaît pas SimplySign, le service en ligne
  de Certum ([jsign](https://ebourg.github.io/jsign)) ;
- **`osslsigncode verify` accepte une signature sans horodatage** : code de sortie 0,
  « Timestamp is not available », mesuré sous Debian 13 sur `ccraft.exe`. Sans horodatage,
  une signature meurt avec son certificat. Un certificat d'Artifact Signing ne dure que trois
  jours.

## Options pesées

**Le certificat, et où vit sa clé**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un certificat de validation individuelle (IV) au nom d'Yves, chez SSL.com, la clé dans eSigner, signé par jsign depuis le pipeline** | Ouvert à un particulier en Belgique ; la clé dans le HSM du fournisseur, jamais sur le runner ; une signature sans personne devant l'écran, documentée par jsign (`ESIGNER`) | Un certificat à renouveler (458 jours au plus depuis le 2026-02-27) et un abonnement eSigner compté en signatures ; l'accès au service — compte, mot de passe, secret TOTP — vit dans les variables du pipeline ; la validation d'identité, par Yves | **retenue** |
| Artifact Signing, de Microsoft | La plus tentante : la clé chez Microsoft, des certificats de trois jours sans renouvellement à gérer, un abonnement mensuel modeste, et jsign la sait (`TRUSTEDSIGNING`) | Fermée aux particuliers hors États-Unis et Canada ; au nom d'une organisation, il faut une entité juridique, dont le nom légal devient l'éditeur | écartée pour un particulier ; **elle devient le bon choix** si Yves signe au nom d'une société, sans rien changer d'autre que les variables, la racine et l'éditeur |
| Certum Open Source, la clé dans SimplySign | Le certificat le moins cher, réservé aux personnes physiques qui publient du logiciel libre | SimplySign se déverrouille par un code à usage unique de l'application du téléphone ; jsign ne le connaît pas, et le seul client sans écran est officieux (`ssign`, 0.1) : chaque tag dépendrait d'une API rétro-ingéniée | écartée |
| Un certificat OV ou IV sur un jeton USB branché au P720 | Pas d'abonnement ; la clé dans un objet qu'on tient | Le runner tourne sous Docker : le jeton à faire passer dans le conteneur, son code PIN dans le pipeline ; le P720 seul peut publier, et un jeton perdu arrête les versions | écartée |
| Un certificat EV | — | Plus cher, réservé aux organisations, et sans réputation d'office depuis que Microsoft l'a retirée | écartée |
| SignPath Foundation | Gratuit pour un projet libre | L'éditeur affiché est la fondation, pas Yves ; l'admission du projet et le branchement à un GitLab auto-hébergé ne sont pas vérifiés | écartée |

**Où la signature se fait**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Dans `scripts/paquets.sh`, sur la copie qui part dans l'archive, avant le zip ; le genre, essai ou publication, lu dans la préparation** | `SHA256SUMS`, calculé ensuite sur l'archive, ne peut porter que les exécutables signés ; la version testable reste telle qu'elle a été construite ; le pipeline d'une demande de fusion rejoue tout, signature comprise, avec un certificat jetable | Java et osslsigncode installés à chaque demande de fusion ; l'horodatage y dépend du réseau | **retenue** |
| Signer si les variables sont là, publier sans sinon | Aucune version bloquée tant que le certificat manque | Une variable oubliée publie une version non signée, et rien ne le dit : la panne que cette issue ferme | écartée |
| Un job de signature à part, entre la construction et l'archive | Le secret dans un job plus petit | Les exécutables passent d'un job à l'autre en artefacts : une étape de plus où l'ordre peut se défaire ; le même runner porte le secret de toute façon | écartée |
| Signer aussi chaque version testable | Yves essaierait la signature avant le tag | Du code non relu signé en public au nom d'Yves ; les variables protégées ne sont pas données aux demandes de fusion | écartée |

## Décision

Le pipeline d'un tag signe `capture-craft.exe` et `ccraft.exe` d'une signature Authenticode
horodatée, par jsign, dans `scripts/paquets.sh`, sur la copie qu'il archive, avant le zip et
donc avant `SHA256SUMS`. Le certificat est au nom d'Yves Godart, sa clé reste chez le
service de signature (SSL.com eSigner tant qu'il signe en particulier), et le pipeline
l'atteint par les variables protégées `SIGNATURE_WINDOWS_*`. Chaque signature est relue par
osslsigncode, et refusée sans horodatage, d'un autre éditeur que « Yves Godart », ou si elle
ne remonte pas à la racine épinglée dans `scripts/signature-windows-racine.pem`. Une version
publiée ne part pas sans signature. Le pipeline d'une demande de fusion rejoue le même chemin
avec un certificat jetable.

## Conséquences

- **Ce que ça coûte** : un certificat et un abonnement payés chaque année, et une validation
  d'identité que seul Yves peut faire. Qui pose un tag protégé signe au nom d'Yves, par un
  accès qui vit dans GitLab. L'accès entre au coffre, la variable du pipeline en est la
  copie. Chaque tentative de tag consomme deux signatures. Chaque demande de fusion installe
  Java et osslsigncode, et attend un horodatage.
- **Les versions attendent le certificat** : tant que les variables ou la racine épinglée
  manquent, le job `paquets-linux-windows` d'un tag échoue, avant que rien ne soit publié.
  C'est voulu : la seule autre issue est une version non signée publiée sans le savoir.
- **Signer ne suffit pas tout de suite** : un éditeur nouveau n'a pas de réputation
  SmartScreen. Le premier lancement peut encore avertir, et un poste géré peut encore
  bloquer, jusqu'à ce que Microsoft connaisse l'éditeur. Combien de téléchargements il faut,
  Microsoft ne le dit pas. La signature est la condition, pas la garantie.
- **Le renouvellement** change le certificat, parfois sa racine ou son intermédiaire, et la
  réputation peut repartir de moins loin. L'éditeur, lui, ne change pas tant que le nom est
  le même.
- **Ce que ça ferme** : changer d'éditeur, en passant par une société par exemple, change ce
  que voient les utilisateurs. Dès que la mise à jour vérifiera l'éditeur (Suites), ce nom
  deviendra un contrat avec chaque installation, comme l'équipe Developer ID sous macOS.
- **Ce qui la remettrait en cause** : Artifact Signing ouvert aux particuliers de l'Union
  européenne, ou une société au nom de laquelle signer. Le script resterait, seules les
  variables, la racine et l'éditeur changeraient. Elle serait aussi remise en cause si
  SmartScreen cessait de tenir compte de la signature.

## Suites

- **Par Yves** : le certificat et sa validation, les variables du pipeline, leur dépôt au
  coffre — [Signer sous Windows](../publier-une-version.md#signer-sous-windows).
- **Par une demande de fusion** : la racine du fournisseur dans
  `scripts/signature-windows-racine.pem`, son empreinte comparée à celle que publie le
  fournisseur.
- **À la première version signée** : la signature vue sur le PC, et le lancement sur un poste
  géré. Les textes du site, qui disent « l'application n'est pas signée », changent avec elle.
- **La mise à jour sous Windows** pourra vérifier l'éditeur Authenticode avant de remplacer
  l'application, comme elle vérifie Developer ID sous macOS. Ce sera un nouvel ADR, qui
  revoit l'ADR 0026, une fois une version signée installée chez chacun.
