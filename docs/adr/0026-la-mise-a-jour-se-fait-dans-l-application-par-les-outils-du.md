# ADR 0026 — La mise à jour se fait dans l'application, par les outils du système, et prend au relancement

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : comment une installation de Capture-Craft apprend qu'une version est sortie,
  la télécharge, la vérifie et s'y remplace — l'application et `ccraft` posé à côté d'elle —,
  et le champ `mise_a_jour` de la configuration
  ([ADR 0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)). Ce que
  publie le pipeline d'un tag devient un contrat
  ([ADR 0015](0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md)).

## Contexte

L'issue #28 demande une mise à jour automatique, et configurable, de l'application une fois
installée. Aujourd'hui une version ne se prend qu'à la main : télécharger l'archive de la
release, la décompresser, remplacer `Capture-Craft.app` ou `capture-craft.exe`. Personne ne
sait qu'une version est sortie sans aller voir.

Ce que la décision trouve en place, relevé le 2026-11-20 :

- **la release se lit sans compte** :
  `GET /api/v4/projects/yves%2Fcapture-craft/releases/permalink/latest` répond 302 vers
  `/projects/121/releases/v0.3.0`, dont `assets.links` donne l'URL de chaque archive et de
  `SHA256SUMS` dans le registre de paquets, téléchargeables sans jeton
  (`scripts/publier-version.sh`) ;
- **les archives ont une forme fixe** : `capture-craft-X.Y.Z-<système>/` contient
  l'application, `ccraft`, le LISEZMOI et les licences (`scripts/paquets.sh`,
  `scripts/paquet-macos.sh`) ; aucun installeur, l'utilisateur pose l'application où il
  veut ;
- **sous macOS, l'archive prouve son auteur** : l'application de la 0.3.0 porte l'exigence
  désignée Developer ID de l'équipe `P56474C46Z`, Gatekeeper la dit « Notarized Developer
  ID », et téléchargée par `curl` elle ne porte pas d'attribut de quarantaine — vérifié sur
  le Mac. **Sous Windows et Linux, rien ne la prouve** : les exécutables ne sont pas signés
  (A-7), et les exécutables publiés sont ceux de la version testable, construits par le même
  script (`scripts/paquets.sh:6`) ;
- **aucun client HTTP dans l'arbre** : ni `ureq`, ni `reqwest`, ni `rustls` (`cargo tree
  --target all`). Les licences admises sont celles de `distribution/about.toml` ;
- **l'application tourne pendant des jours** dans la barre des menus, l'éditeur parfois
  ouvert sur une capture non enregistrée.

Trois pannes se taisent ici, et ce sont elles qui ont pesé :

- **la version d'essai remplacée** : Yves essaie la version testable d'une demande de
  fusion ; si elle se met à jour vers la dernière release, il juge autre chose que ce qu'il
  croit, sans le savoir ;
- **la mise à jour qui n'arrive jamais** : une installation dans un dossier où
  l'utilisateur n'écrit pas, ou lancée depuis la copie en lecture seule que macOS fait d'une
  application jamais déplacée (*App Translocation*), échoue à chaque essai — si l'échec ne se
  dit pas, l'outil se croit « automatique » et reste en arrière pour toujours ;
- **l'archive substituée** : une mise à jour installe et exécute ce qu'elle reçoit, sans
  personne pour le regarder.

## Options pesées

**Le mécanisme**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **L'application lit la release, télécharge par `curl`, décompresse par `ditto` ou `tar`, vérifie, et se remplace en place** | Les outils sont ceux du système — `/usr/bin/curl`, `ditto`, `codesign`, `spctl` sous macOS ; `curl.exe` et `tar.exe` de `System32` sous Windows 11 ; `curl` et `tar` sous Linux —, avec le magasin de certificats du système, donc derrière une inspection TLS d'entreprise ; aucune dépendance ni licence de plus ; un seul code pour les trois systèmes | Un processus par étape, et des sorties d'outils à interpréter ; sous Linux, `curl` peut manquer ; le mandataire de Windows (WinINet) n'est pas lu, seules les variables `HTTPS_PROXY` le sont | **retenue** |
| Le même mécanisme, mais le téléchargement et la décompression dans le processus (`ureq`, `rustls`, `zip`) | Rien d'extérieur à l'exécutable ; des erreurs typées plutôt que des codes de sortie | Une pile TLS dans un outil qui ne parle à aucun réseau : `ring` compile du C et de l'assembleur, à croiser par zig pour Windows ; ses racines sont soit `webpki-roots`, sous CDLA-Permissive-2.0 que `about.toml` n'admet pas, et figées dans l'exécutable — refusées derrière une inspection TLS —, soit le vérificateur du système, une dépendance de plus par système | écartée : c'était la tentante, et elle paie en dépendances ce que le système fournit déjà |
| Les mécanismes de chaque système : Sparkle sous macOS, WinSparkle sous Windows | L'usage de la plateforme, éprouvé : installation à la fermeture, droits d'administrateur demandés | Deux mécanismes, deux flux de versions (*appcast*) et une clé de signature EdDSA à confier au pipeline ; des frameworks Objective-C et C++ à embarquer, que zig ne construit pas pour Windows ; rien pour Linux — contre « le même outil partout » (spécification § 5.1) | écartée |
| Signaler la version et donner le lien, sans rien installer | Aucune écriture hors de la configuration, aucun risque d'installation cassée | Ce n'est pas ce que demande l'issue ; chaque version reste un geste manuel sur deux machines | écartée, mais gardée comme mode : *manuelle* |

**Ce qui est vérifié avant de remplacer**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **L'empreinte de `SHA256SUMS`, l'origine des liens, et sous macOS l'exigence Developer ID de l'équipe, écrite dans le code, et le verdict de Gatekeeper** | Une archive tronquée ou d'ailleurs est refusée partout ; sous macOS, seule une application signée par l'identité d'Yves et notarisée remplace la sienne, même si le serveur était compromis | Sous Windows et Linux, l'authenticité tient au TLS du serveur seul — la confiance d'un téléchargement manuel, sans personne pour le regarder | **retenue** |
| Signer chaque version d'une clé (minisign), dont la clé publique est dans l'application | L'authenticité sur les trois systèmes | Tenue par le pipeline, la clé vit dans le GitLab qu'elle devait protéger, et ne protège donc de rien de plus ; tenue par Yves hors ligne, le tag ne suffit plus à publier (ADR 0015) | écartée tant que Windows n'est pas signé (A-7) |

## Décision

Une version publiée de Capture-Craft lit la dernière release du projet par l'API de
GitLab, et si elle est plus récente, télécharge l'archive de son système par le `curl` du
système, vérifie son empreinte contre `SHA256SUMS` — et sous macOS la signature Developer ID
de l'équipe `P56474C46Z` et Gatekeeper —, la décompresse à côté de l'installation et y
remplace l'application, et `ccraft` s'il est posé à côté d'elle, par renommage ; la nouvelle
version prend au relancement, que seul l'utilisateur déclenche. Le champ `mise_a_jour` de la
configuration, en version 3, choisit le mode : `automatique` — par défaut, champ absent —
cherche au lancement puis chaque jour et installe ; `proposee` cherche et demande ;
`manuelle` ne contacte aucun serveur de lui-même. Une version d'essai ne se met pas à jour.

## Conséquences

- **Ce que ça coûte** : la forme des releases devient un contrat avec toutes les
  installations — l'API de GitLab, les noms `capture-craft-X.Y.Z-<système>`, le dossier de
  même nom dans l'archive, `SHA256SUMS`, l'identité de signature du Mac. En changer un
  coupe les installations de leurs mises à jour **sans qu'elles puissent le savoir** ; un
  mécanisme cassé ne se répare pas par une mise à jour. Ce qui touche à ces noms se teste
  donc sur la version précédente avant le tag.
- **Une version publiée part seule** : en mode automatique, toutes les installations la
  prennent dans la journée. L'erreur d'une version se corrige toujours par la suivante
  (ADR 0015), mais elle arrive désormais chez chacun sans geste.
- **Le dossier de l'installation doit s'écrire** : un compte standard de macOS, sans droit
  sur `/Applications`, ou une installation sous `Program Files`, ne se mettent pas à jour ;
  l'application le dit, à l'accueil et dans ses réglages, et on installe à la main. Elle ne
  demande pas de droits d'administrateur.
- **Une version d'essai, construite par une demande de fusion, ne se met pas à jour** : seule
  porte la marque de publication — `CAPTURE_CRAFT_PUBLICATION`, posée à la construction d'un
  tag — une version qui la cherche d'elle-même. Pour éprouver le mécanisme, la variable
  `CAPTURE_CRAFT_VERSION_INSTALLEE` fait passer une version d'essai pour une version publiée
  plus ancienne.
- **La configuration passe en version 3** quand un mode autre qu'`automatique` est choisi :
  la 0.3.0 refuse alors le fichier entier, filigrane compris, et le dit — la règle des
  ADR 0017 et 0019.
- **Ce que ça ferme** : un installeur qui poserait l'application dans un dossier protégé
  demanderait un autre chemin d'installation, avec élévation de droits ; ce serait un
  nouvel ADR.
- **Ce qui la remettrait en cause** : un certificat de signature pour Windows (A-7), qui
  permettrait de vérifier l'auteur partout ; une publication ailleurs que sur ce GitLab
  (A-26 garde GitLab pour source) ; un changement d'équipe Apple, qui ferait refuser toutes
  les versions suivantes aux Mac.

## Suites

- Le format de la configuration, version 3 : [docs/format-configuration.md](../format-configuration.md).
- Publier une version : la marque de publication, et ce qu'un tag déclenche désormais chez
  chacun — [docs/publier-une-version.md](../publier-une-version.md).
