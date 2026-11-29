# Publier une version

Une version de Capture-Craft se publie en posant un tag `vX.Y.Z` sur `main` : le pipeline de
ce tag construit les trois systèmes, crée la release et y met les trois archives,
téléchargeables sans compte. Le pourquoi est dans
l'[ADR 0015](adr/0015-une-version-se-publie-par-un-tag-le-pipeline-construit-les-t.md).

| Job | Où | Ce qu'il fait |
|---|---|---|
| `preparer-version` | runner du P720 | refuse un tag mal formé, différent de la version de `Cargo.toml`, hors de `main`, ou sans section dans `CHANGELOG.md` ; en tire les notes et les licences tierces — `scripts/preparer-version.sh` |
| `paquets-linux-windows` | runner du P720 | la version testable, tests compris, marquée publiée, puis les archives Windows et Linux — `scripts/paquets.sh` |
| `paquet-macos` | runner du Mac | tests, construction marquée publiée, signature Developer ID, notarisation, archive — `scripts/paquet-macos.sh` |
| `publier` | runner du P720 | dépose les archives dans le registre de paquets, crée la release, vérifie qu'on les télécharge sans compte — `scripts/publier-version.sh` |

Le pipeline de chaque demande de fusion rejoue `preparer-version` et la publication à blanc
pour Windows et Linux : une publication qui casserait se voit avant le tag. La partie macOS
ne tourne qu'aux tags.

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
la 0.8.0 la version 5 du document, la 0.10.0 sa version 6 (ADR 0007, ADR 0017, ADR 0025,
ADR 0026, ADR 0028, ADR 0031, ADR 0032, ADR 0034, ADR 0035, ADR 0037, ADR 0039, ADR 0040,
ADR 0042). Les fichiers ne changent pas : chacun s'écrit toujours dans la plus ancienne
version qui le contient. Ce qui change, c'est la règle pour la suite — un ajout au document
ouvre sa version 7, et `VERSION` passe à 7 dans `coeur/src/document.rs` ; un ajout à la configuration ouvre sa version 7, et
`VERSION_CONFIGURATION` passe à 7 dans `coeur/src/configuration.rs`.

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

## Quand ça échoue

- **Avant `publier`**, rien n'est publié : corriger par une demande de fusion. Le tag peut
  être retiré et reposé sur le nouveau commit. Protégé, il ne se supprime pas par
  `git push` : Dépôt › Étiquettes dans GitLab, puis `git tag -d vX.Y.Z` sur le poste.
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
- **Une release publiée est fausse** : elle ne se remplace pas. On publie la version
  suivante.
