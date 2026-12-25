# Publier une version

Une version de Capture-Craft se publie en posant un tag `vX.Y.Z` sur `main` : le pipeline de
ce tag construit les trois systèmes, crée la release et y met les trois archives,
téléchargeables sans compte. Le pourquoi est dans
l'[ADR 0015](adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md).

| Job | Où | Ce qu'il fait |
|---|---|---|
| `preparer-version` | runner du P720 | refuse un tag mal formé, différent de la version de `Cargo.toml`, hors de `main`, ou sans section dans `CHANGELOG.md` ; en tire les notes et les licences tierces — `scripts/preparer-version.sh` |
| `paquets-linux-windows` | runner du P720 | la version testable, tests compris, marquée publiée, puis les archives Windows et Linux, les exécutables Windows signés au nom d'Yves, sauf déclaration (ADR 0052) — `scripts/paquets.sh`, `scripts/signer-windows.sh` |
| `paquet-macos` | runner du Mac | tests, construction marquée publiée, signature Developer ID, notarisation, archive — `scripts/paquet-macos.sh` |
| `publier` | runner du P720 | dépose les archives dans le registre de paquets, crée la release, vérifie qu'on les télécharge sans compte — `scripts/publier-version.sh` |
| `dmg-macos` | runner du Mac | met l'application notarisée dans un DMG signé et notarisé, pour GitHub seul — `scripts/lanceur/dmg-macos.sh` |
| `miroir-github` | runner du P720 | après `publier`, envoie `main` et l'étiquette à GitHub ; tourne aussi à chaque fusion — `scripts/lanceur/github.py` |
| `publier-github` | runner du P720 | refait les paquets du lanceur d'ArtCraft et crée la release GitHub — `scripts/lanceur/github.py` |

Le pipeline de chaque demande de fusion rejoue `preparer-version` et la publication à blanc
pour Windows et Linux, la signature comprise, d'un certificat jetable : une publication qui
casserait se voit avant le tag. La partie macOS ne tourne qu'aux tags, comme la signature au
nom d'Yves.

## Préparer le Mac, une fois

Le runner du Mac vit dans ta session : c'est là, et pas par SSH, que ton identité Developer
ID signe. Le Mac est prêt depuis le 2026-11-19 : `gitlab-runner` installé par Homebrew,
enregistré et démarré, profil de notarisation créé. Ce qui suit sert à le refaire, ou à
préparer un autre Mac. Tout se fait dans le Terminal du Mac, ta session ouverte.

1. **Le runner, dans GitLab.** Projet › Paramètres › CI/CD › Runners › *Nouveau runner de
   projet* :
   - étiquettes : `macos` ; décocher *Exécuter les jobs sans étiquette* ;
   - cocher *Protégé* — il ne prend alors que les tags protégés, `v*` ;
   - description : « MacBook d'Yves — versions macOS ».

   GitLab montre une fois le jeton du runner (`glrt-…`) : il va au coffre.
2. **L'enregistrer, sur le Mac** :

   ```sh
   gitlab-runner register --url https://gitlab.yg-devworks.com --executor shell
   ```

   Il demande le jeton, puis un nom : `macbook-pro`. La configuration est écrite dans
   `~/.gitlab-runner/config.toml`, qui contient le jeton.
3. **Le démarrer**, toujours depuis le Terminal du Mac — lancé par SSH, le service ne verrait
   pas le trousseau de ta session :

   ```sh
   brew services start gitlab-runner
   ```

   Il redémarre à chaque ouverture de session. Dans GitLab, le runner passe *en ligne*.
4. **Le profil de notarisation.** Crée d'abord un mot de passe pour app sur
   <https://account.apple.com>, *Connexion et sécurité* › *Mots de passe pour app*, puis :

   ```sh
   xcrun notarytool store-credentials capture-craft-notarisation \
     --apple-id TON_APPLE_ID --team-id ÉQUIPE
   ```

   `ÉQUIPE` est l'identifiant entre parenthèses de ton identité « Developer ID Application »
   (`security find-identity -v -p codesigning`). Le mot de passe pour app va au coffre ; le
   profil, dans ton trousseau de session.

Le Mac ne travaille qu'aux tags. Un tag posé quand il dort attend ; au-delà d'un jour, GitLab
abandonne le job, qui se relance depuis le pipeline.

## Signer sous Windows

Le job `paquets-linux-windows` d'un tag signe `capture-craft.exe` et `ccraft.exe` au nom
d'Yves Godart avant de les archiver, donc avant `SHA256SUMS`
([ADR 0047](adr/0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md)).
Chaque signature est horodatée puis relue : `scripts/signer-windows.sh` refuse une signature
sans horodatage, d'un autre éditeur, ou qui ne remonte pas à la racine épinglée. **Tant que
ce qui suit n'est pas fait, un tag échoue à ce job**, et rien n'est publié.

**Sauf déclaration** ([ADR 0052](adr/0052-une-version-peut-partir-sans-signature-windows-si-elle-le-de.md)) :
si `distribution/windows-sans-signature` nomme la version du tag, le job ne signe pas, et le
dit dans son journal ; le `LISEZMOI.txt` et la release disent que les exécutables ne sont pas
signés. Le fichier ne vaut que pour sa version : `preparer-version` refuse qu'il en nomme une
autre que celle de `Cargo.toml`, dès la demande de fusion qui change la version. Celle-ci le
retire, pour signer, ou le renouvelle. **Capture-Craft ne prend pas de certificat payant**
([ADR 0054](adr/0054-sans-certificat-payant-chaque-version-declare-ses-executable.md)) : la
demande de fusion de chaque version le renouvelle, et les étapes qui suivent ne servent que si
cette décision tombe. Le pipeline des demandes de fusion signe toujours d'un certificat
jetable.

1. **Le certificat**, une fois, puis à chaque renouvellement. Un certificat de signature de
   code à validation individuelle (*IV Code Signing*) chez SSL.com, émis dans **eSigner**,
   leur service de signature en ligne, et pas sur une clé USB. La validation demande une
   pièce d'identité ; le nom validé doit s'écrire `Yves Godart`, celui qu'attend
   `scripts/signer-windows.sh`. Il faut ensuite l'abonnement eSigner, compté en signatures
   (deux par tag), et la signature automatisée : à l'enrôlement, eSigner donne un secret
   TOTP. C'est ce secret que demande le pipeline, pas un code à six chiffres.
2. **Le coffre, dans la même opération** : le compte SSL.com, son mot de passe et le secret
   TOTP entrent au coffre. Les variables du pipeline n'en sont que la copie.
3. **Les variables du pipeline** : Projet › Paramètres › CI/CD › Variables. Chacune est
   *protégée*, pour que seuls les tags `v*` la reçoivent, et a l'expansion des références
   décochée, pour qu'un `$` du mot de passe reste un `$` :

   | Variable | Valeur | Visibilité |
   |---|---|---|
   | `SIGNATURE_WINDOWS_MAGASIN` | `ESIGNER` | visible |
   | `SIGNATURE_WINDOWS_ALIAS` | l'identifiant du certificat dans eSigner (*credential ID*, de la forme `8b072e22-…`) | visible |
   | `SIGNATURE_WINDOWS_ACCES` | `compte\|mot de passe`, le compte SSL.com | masquée et cachée |
   | `SIGNATURE_WINDOWS_CLE` | le secret TOTP d'eSigner | masquée et cachée |

   Pas de `SIGNATURE_WINDOWS_ADRESSE` : avec `https://cs-try.ssl.com`, ce serait le bac à
   sable de SSL.com, dont la racine épinglée refuse les signatures. Si GitLab refuse de
   masquer une valeur, la déclarer de type *Fichier* : le script la passe alors à jsign par
   son fichier, sans jamais l'écrire.
4. **La racine, par une demande de fusion** : la racine de la chaîne du certificat, en PEM,
   dans `scripts/signature-windows-racine.pem`. Elle se prend sur la page des certificats
   racines de SSL.com, et son empreinte se compare à celle qu'y publie SSL.com :

   ```sh
   openssl x509 -noout -fingerprint -sha256 -in scripts/signature-windows-racine.pem
   ```

   Tant qu'elle manque, le tag signe, montre la chaîne de la signature dans le journal du
   job, et échoue. C'est aussi une façon de savoir quelle racine épingler.
5. **À la première version signée**, sur le z4 ou le xps : l'archive téléchargée depuis la
   release, décompressée, puis dans PowerShell :

   ```powershell
   Get-AuthenticodeSignature "$env:USERPROFILE\Downloads\capture-craft-X.Y.Z-windows-x86_64\capture-craft.exe" |
     Format-List Status, StatusMessage, SignerCertificate, TimeStamperCertificate
   ```

   `Status` doit dire `Valid`, le certificat `CN=Yves Godart`, et l'horodatage être là. Puis
   le premier lancement : signer ne donne pas de réputation SmartScreen d'office. Un poste
   géré qui empêche le contournement peut encore refuser un éditeur nouveau.

**Au renouvellement**, le nouveau certificat peut venir d'une autre intermédiaire, ou d'une
autre racine : si le tag refuse la chaîne, la nouvelle racine s'épingle par une demande de
fusion. Le nom de l'éditeur, lui, ne change pas.

**Signer au nom d'une société** ouvrirait Artifact Signing, le service de Microsoft, fermé aux
particuliers hors des États-Unis et du Canada. Le script ne change pas, seulement ce qu'on lui
donne :

- `SIGNATURE_WINDOWS_MAGASIN=TRUSTEDSIGNING` ;
- `SIGNATURE_WINDOWS_ADRESSE`, le point d'accès de la région (`weu.codesigning.azure.net`) ;
- `SIGNATURE_WINDOWS_ALIAS`, `compte/profil` ;
- `SIGNATURE_WINDOWS_ACCES`, `locataire|application|secret`, ceux d'une application Entra
  qui a le rôle de signataire du profil ;
- la racine de Microsoft, épinglée ;
- dans `scripts/signer-windows.sh`, l'éditeur : le nom légal de la société.

## Publier

1. **Par une demande de fusion**, comme le reste :
   - la version dans `Cargo.toml`, `[workspace.package]` — `cargo build` met `Cargo.lock` à
     jour ;
   - dans `CHANGELOG.md`, `## [Non publié]` devient `## [X.Y.Z] — AAAA-MM-JJ`, et une section
     `## [Non publié]` vide prend sa place au-dessus. Cette section est le corps de la
     release : elle se relit comme telle. Le pipeline de la demande la prépare à blanc,
     comme le fera le tag.
2. **Le tag**, sur `main` une fois la demande fusionnée :

   ```sh
   git switch main && git pull --ff-only
   git tag -a vX.Y.Z -m "Capture-Craft X.Y.Z"
   git push origin vX.Y.Z
   ```

   Ou le verbe `taguer` de `forge-cycle`. **Pas son verbe `publier`** : c'est le pipeline qui
   crée la release, et il refuse d'en remplacer une.
3. **Le pipeline du tag** : la page *Releases* du projet porte la version quand il a fini.
4. **Le site**, une fois la release en ligne : il ne la voit pas de lui-même, et proposerait
   encore la précédente. Par une demande de fusion :
   - `version` reçoit le numéro publié dans `site/site.json`, sans le `v`. Les boutons de
     téléchargement mènent aux archives de ce tag, et les textes qui citent la version la
     suivent ;
   - si la version change ce que le site décrit (un système de plus, la signature sous
     Windows, la capture sous Linux), ses textes changent dans la même demande, en français
     et en anglais, dans `site/langues/`. Le numéro seul ne les corrige pas. Ainsi, la
     première version qui porte la pixelisation (issue #20, ADR 0022) dément « le masque
     détruit l'information » et « ne contient plus ce qui a été masqué » : ces phrases ne
     valent plus que pour la mosaïque et l'aplat.

   Puis `bash site/deploy/mise-en-ligne.sh`, qui essaie chaque lien vers la release avant de
   publier ([site/README.md](../site/README.md#quand-une-version-sort)).

**Chaque tag fige les versions de format qui étaient ouvertes** : la 0.1.0 a figé la version 1
du document, la 0.2.0 sa version 2, la 0.3.0 la version 2 de la configuration, la 0.4.0 sa
version 3, la 0.5.0 sa version 4, la 0.6.0 la version 3 du document et la version 5 de la
configuration, la 0.7.0 la version 4 du document et la version 6 de la configuration,
la 0.8.0 la version 5 du document, la 0.10.0 sa version 6, la 0.11.0 la version 7 du
document et la version 7 de la configuration, la 0.12.0 la version 8 de la configuration,
la 0.13.0 la version 8 du document et la version 9 de la configuration, la 0.14.0 la version 9
du document et la version 10 de la configuration, la 0.16.0 la version 10 du document,
la 0.17.0 la version 11 de la configuration
(ADR 0007, ADR 0017, ADR 0025, ADR 0026, ADR 0028, ADR 0031, ADR 0032, ADR 0034, ADR 0035,
ADR 0037, ADR 0039, ADR 0040, ADR 0042, ADR 0045, ADR 0046, ADR 0053, ADR 0055, ADR 0059, ADR 0060). Les fichiers ne
changent pas : chacun s'écrit toujours dans la plus ancienne version qui le contient. Ce qui
change, c'est la règle pour la suite — un ajout au document ouvre sa version 11, et `VERSION`
passe à 11 dans `coeur/src/document.rs` ; un ajout à la configuration ouvre sa version 12, et
`VERSION_CONFIGURATION` passe à 12 dans `coeur/src/configuration.rs`.

## Une version publiée part chez chacun

Depuis la 0.4.0, chaque installation cherche la dernière release au
lancement puis chaque jour, et en mode automatique l'installe
([ADR 0026](adr/0026-la-mise-a-jour-se-fait-dans-l-application-par-les-outils-du.md)). Un tag
ne rend donc plus seulement une version téléchargeable : dans la journée, elle remplace la
précédente sur chaque machine. L'erreur d'une version se corrige toujours par la suivante,
mais elle arrive chez chacun sans geste.

- **La marque de publication.** Seule une version construite pour un tag se met à jour :
  `scripts/version-testable.sh` pose `CAPTURE_CRAFT_PUBLICATION` quand le pipeline a un tag,
  `scripts/paquet-macos.sh` d'après la préparation. `capture-craft --version` écrit alors
  `capture-craft X.Y.Z`, et `capture-craft X.Y.Z essai` sans elle. `paquets.sh` et
  `paquet-macos.sh` refusent une application dont la marque n'est pas celle qu'attend la
  préparation : publiée sans marque, une version ne se mettrait plus jamais à jour, et rien
  ne le dirait ; essayée avec, elle se remplacerait par la dernière publiée.
- **La forme des releases est un contrat** avec les installations : l'API de GitLab, les
  noms `capture-craft-X.Y.Z-<système>.<ext>`, le dossier du même nom dans l'archive,
  l'application et `ccraft` dedans, `SHA256SUMS`, et sous macOS l'équipe Developer ID,
  épinglée dans `app/src/mise_a_jour/systeme.rs` — `paquet-macos.sh` refuse une identité
  d'une autre équipe. En changer un coupe les installations de leurs mises à jour, sans
  qu'elles puissent le savoir : ce qui y touche s'essaie d'abord depuis la version
  précédente.
- **L'essayer** : `CAPTURE_CRAFT_VERSION_INSTALLEE=0.2.0` fait passer une version d'essai
  pour une version publiée plus ancienne, qui va chercher la dernière release ;
  `CAPTURE_CRAFT_MISES_A_JOUR` lui donne une autre adresse de release que l'API du projet —
  un serveur local, par exemple, qui sert la release, l'archive et `SHA256SUMS`.

## Le miroir GitHub et le lanceur d'ArtCraft

GitLab reste la source. <https://github.com/Yves848/capture-craft> en reçoit une copie
([ADR 0081](adr/0081-le-lanceur-d-artcraft-recoit-ses-paquets-refaits-de-gitlab.md)) :

- **`main`**, à chaque fusion, et **les étiquettes dont la release est publiée ici**. Une étiquette
  dont le pipeline a échoué peut encore être retirée et reposée : elle ne part qu'après `publier`.
- **Une release par version**, aux noms que lit le lanceur : `…-macos-arm64.dmg`,
  `…-windows-x64-portable.zip`, `…-linux-x86_64.tar.gz` et `SHA256SUMS.txt`. Ces paquets se refont des
  archives de la version, sans rien recompiler. La release reste en brouillon jusqu'au dernier fichier.

Le miroir n'envoie jamais de force : un commit posé directement sur GitHub l'arrête, et le job le dit.
Un échec de ce côté ne retient pas la release de GitLab, donc pas les mises à jour.

**Le jeton** est la variable `GITHUB_JETON_PUBLICATION` du projet, protégée et masquée : seuls `main` et
les étiquettes `v*` la reçoivent. Il vaut pour ce seul dépôt, avec le droit *Contents* en lecture et
écriture. À son échéance, Yves en crée un autre, le dépose au coffre et remplace la valeur de la
variable.

**Refaire les paquets à la main**, `PAQUETS` étant le dossier des trois archives de la version : sur le
Mac, dans la session qui signe, le DMG ; sur n'importe quel poste ensuite, les deux autres et
`SHA256SUMS.txt`.

```sh
sh scripts/lanceur/dmg-macos.sh PAQUETS/capture-craft-X.Y.Z-macos-arm64.zip PAQUETS
python3 scripts/lanceur/paquets.py PAQUETS POUR-GITHUB
```

La seconde commande échoue s'il manque un paquet. Avant la demande au catalogue, relire les règles du
lanceur : `scripts/lanceur/paquets.py` en porte une copie.

## Quand ça échoue

- **Avant `publier`**, rien n'est publié : corriger par une demande de fusion. Le tag peut
  être retiré et reposé sur le nouveau commit. Protégé, il ne se supprime pas par
  `git push` : Dépôt › Étiquettes dans GitLab, puis `git tag -d vX.Y.Z` sur le poste.
- **`paquets-linux-windows` refuse de signer** — le message du script dit ce qui manque :
  - une variable `SIGNATURE_WINDOWS_…` « n'est pas définie » : elle n'existe pas, ou le tag
    n'est pas protégé, et ne reçoit donc pas les variables protégées ;
  - « jsign n'a pas signé » : la réponse du service est au-dessus. Accès refusé : le compte,
    le mot de passe ou le secret TOTP. Abonnement épuisé ou échu : chez SSL.com ;
  - « aucune racine n'est épinglée », ou « la signature ne se vérifie pas » : la racine,
    étape 4 de [Signer sous Windows](#signer-sous-windows), ou un certificat échu ou
    révoqué. Le rapport d'osslsigncode est dans le journal ;
  - « signé par … » : le certificat n'est pas celui d'Yves Godart, ou SSL.com a écrit le nom
    autrement ;
  - « pas horodatée » : les deux autorités d'horodatage n'ont pas répondu. Relancer le job.
- **`paquet-macos` attend** : le Mac dort, ou le runner n'est pas démarré
  (`brew services info gitlab-runner`).
- **`paquet-macos` refuse le profil de notarisation** : l'étape 4 ci-dessus, ou un mot de
  passe pour app révoqué. Une erreur 401 d'Apple : l'Apple ID ou le mot de passe est faux.
  Une 403 « A required agreement is missing or has expired » : un contrat de l'Apple
  Developer Program mis à jour attend d'être accepté, sur
  <https://developer.apple.com/account> — rencontré à la création du profil.
- **La notarisation est refusée** : le journal d'Apple est dans la sortie du job.
- **`publier` échoue après la création de la release** — les archives ne se téléchargent pas
  sans compte : la visibilité du registre de paquets du projet (Paramètres › Général ›
  Visibilité). La release reste ; elle ne se recrée pas.
- **`miroir-github` échoue** : la release de GitLab n'en dépend pas. « HTTP 401 », « Authentication
  failed » ou « denied » : le jeton est échu, ou n'a plus le droit *Contents*. « que GitLab n'a pas » :
  quelqu'un a poussé sur GitHub ; reprendre ce commit dans GitLab par une demande de fusion, ou le
  retirer de GitHub, puis relancer le job. « Push cannot contain
  secrets » : GitHub a reconnu la forme d'un jeton dans un commit. Si c'est un vrai, le révoquer d'abord.
  S'il ne sert qu'à un essai, Yves ouvre l'adresse que donne le journal, connecté au compte du miroir,
  l'autorise, et le job se relance dans les trois heures. `essais_github.py` refuse les faux jetons
  écrits d'une pièce, pour que cela n'arrive plus après une fusion.
- **`publier-github` échoue** : son brouillon est retiré, le job se relance. S'il dit qu'un brouillon
  existe déjà, le supprimer sur GitHub d'abord. **`dmg-macos`** se relance de même.
- **Une release publiée est fausse** : elle ne se remplace pas. On publie la version
  suivante.
