# AGENTS.md

Les consignes des agents qui travaillent sur Capture-Craft. Profil Architecture libre — décrite dans la spécification (À définir), d'après : aucune — l'architecture vient de la spécification du projet, pas d'un modèle.

## Commandes

- Tests : `sh scripts/verifier.sh`
- Version testable : `sh scripts/version-testable.sh` — demande `cargo-zigbuild` et `zig`
- Version testable macOS de l'éditeur : `sh scripts/construire-sur-mac.sh HOTE` — sur un Mac, par SSH
- Publier une version : un tag `vX.Y.Z` sur `main` — [docs/publier-une-version.md](docs/publier-une-version.md)
- Captures d'écran de l'application, pour le README, le site et les articles :
  `node scripts/captures/capturer.mjs`, et `python3 scripts/captures/selection.py` sous Hyprland —
  voir [scripts/captures/README.md](scripts/captures/README.md)
- `README.md`, en anglais, est la première page de GitHub ; `README.fr.md` garde la présentation en
  français et le plan du code. Un raccourci, un outil ou une exigence de système qui change se
  corrige dans `README.md` et sur le site
- Site : `node site/construire.mjs`, aperçu `node site/servir.mjs`, contrôles `node --test site/test/`,
  mise en ligne `bash site/deploy/mise-en-ligne.sh` — voir [site/README.md](site/README.md)

## Le skill suit `ccraft`

`skills/capture-craft` dit aux agents comment se servir de `ccraft` ([ADR 0027](docs/adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md)).
Une commande, une option ou un champ du format qui change, ou un réglage par défaut qui ne
vaut plus, le change aussi, dans la même demande de fusion. `cli/tests/skill.rs` refuse un
exemple JSON que `ccraft` ne rend pas et une commande qu'il ne connaît pas ; la méthode, elle,
ne se relit qu'à la main. Le format ne s'y recopie pas : le skill le fait lire par
`ccraft aide document`, qui embarque `docs/format-document.md`.

## Chaque livraison s'essaie

Yves essaie l'outil sur son Mac et sur son PC, pas sur la machine de développement. Chaque
demande de fusion livre donc une **version testable** :

- le job `version-testable` du pipeline la construit à chaque poussée sur une demande de
  fusion, et sur `main` : l'éditeur pour Windows et Linux, la ligne de commande pour les
  trois systèmes, l'essai, et l'empreinte de l'image qu'il doit donner. Ses artefacts ne
  s'ouvrent qu'aux membres du projet ; ne pas les rendre publics (ADR 0007). La règle vise
  ces versions d'essai : les archives d'une version publiée, elles, sont publiques ;
- l'éditeur pour macOS ne se construit que sur un Mac : quand une demande de fusion touche
  l'éditeur, `scripts/construire-sur-mac.sh` le dépose sur le Mac d'Yves, et la description
  de la demande le dit ;
- `essai/` suit le travail : `essai/capture.json` emploie ce qui vient d'être ajouté, et
  `essai/A-ESSAYER.md` dit ce qui est nouveau et quoi regarder. Il reste court : dix gestes, puis
  la nouveauté du moment. Le détail d'une version passée va dans `essai/NOTES-PAR-VERSION.md` ;
- une demande de fusion n'est prête qu'une fois ce job réussi, et sa description donne le
  lien du job et ce qu'il faut essayer.

Le site (`site/`) suit la même règle : une demande de fusion qui le touche dit comment le
voir. `node site/servir.mjs --lan` le rend joignable depuis le Mac et le PC du réseau local,
et la description donne l'adresse et les pages à regarder.

## Publier une version

Une version publiée est publique et ne se remplace pas : son numéro, et le moment de la
poser, se proposent à Yves, ils ne se décident pas (ADR 0015).

- le tag `vX.Y.Z` déclenche tout : le pipeline construit les trois systèmes — macOS sur le
  runner du Mac d'Yves, signé et notarisé — et **crée lui-même la release**. Le verbe
  `publier` de `forge-cycle` ne sert pas ici : il créerait une release sans ses fichiers, que
  le pipeline refuserait ensuite de remplacer ;
- avant le tag, une demande de fusion porte la version dans `Cargo.toml` et renomme
  `## [Non publié]` du `CHANGELOG.md` en `## [X.Y.Z] — date` : cette section est le corps de
  la release ;
- un tag part chez chacun : les installations cherchent la dernière release chaque jour, et
  l'installent (ADR 0026). Seule une version construite pour un tag porte la marque de
  publication qui la fait se mettre à jour ; la forme des releases — noms des archives, leur
  dossier, `SHA256SUMS`, l'équipe Developer ID — est un contrat avec chaque installation
  ([docs/publier-une-version.md](docs/publier-une-version.md#une-version-publiée-part-chez-chacun)) ;
- GitHub n'est qu'une copie, que le pipeline tient : rien ne s'y pousse à la main, un commit que
  GitLab n'a pas arrête le miroir (ADR 0081) ;
- chaque tag fige les versions de format qui étaient ouvertes : la 0.1.0 a figé la version 1
  du document, la 0.2.0 sa version 2, la 0.3.0 la version 2 de la configuration, la 0.4.0 sa
  version 3, la 0.5.0 sa version 4, la 0.6.0 la version 3 du document et la version 5 de la
  configuration, la 0.7.0 la version 4 du document et la version 6 de la configuration, la
  0.8.0 la version 5 du document, la 0.10.0 sa version 6, la 0.11.0 la version 7 du document
  et la version 7 de la configuration, la 0.12.0 la version 8 de la configuration, la 0.13.0 la version 8
  du document et la version 9 de la configuration, la 0.14.0 la version 9 du document et la
  version 10 de la configuration, la 0.16.0 la version 10 du document, la 0.17.0 la version 11
  de la configuration, la 1.0.0 la version 11 du document et la version 12 de la configuration,
  la 1.1.0 la version 3 du guide et la version 2 de la maquette, la 1.2.0 la version 4 du guide
  (ADR 0084, ADR 0083, ADR 0007,
  ADR 0017, ADR 0025, ADR 0026, ADR 0028, ADR 0031, ADR 0032, ADR 0034, ADR 0035, ADR 0037,
  ADR 0039, ADR 0040, ADR 0042, ADR 0045, ADR 0046, ADR 0053, ADR 0055, ADR 0059, ADR 0060). Un ajout à un format, ensuite, ouvre sa version suivante et la déclare dans le
  cœur ;
- le tag signe les exécutables Windows au nom d'Yves, dans `scripts/paquets.sh`, avant le
  zip et donc avant `SHA256SUMS` (ADR 0047). Sans les variables `SIGNATURE_WINDOWS_*` et la
  racine épinglée, il échoue avant de rien publier. La signature ne se rend pas facultative :
  une version non signée partirait sans que rien ne le dise. Seule exception,
  `distribution/windows-sans-signature`, qui nomme la version qui part sans signature, et
  elle seule : `preparer-version` refuse qu'il en nomme une autre, et le LISEZMOI et la
  release disent alors « non signés » (ADR 0052). Capture-Craft ne prend pas de certificat
  payant (ADR 0054) : la demande de fusion de chaque version renouvelle ce fichier pour elle ;
- une dépendance qui apporte une licence absente de `distribution/about.toml` fait échouer
  `preparer-version` dès la demande de fusion : lire la licence avant de l'ajouter ;
- une fois la release en ligne, le site ne le sait pas de lui-même : `version` reçoit le
  numéro dans `site/site.json`, les textes du site changent si la version change ce qu'ils
  décrivent, puis le site est republié ([site/README.md](site/README.md#quand-une-version-sort)).
