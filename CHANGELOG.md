# Journal des modifications

Format [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions selon
[SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Socle initial du projet, créé par Lineside.
- Analyses de CleanShot X et de Snagit, synthèse comparée et questions du brainstorming
  (`docs/analyse/`), proposition d'un outil commun en Rust (`docs/proposition.md`) — #1.
- Contrôle des liens internes des documents Markdown dans `scripts/verifier.sh` — #1.
- Déclaration de la forge et de la porte de fusion (`.claude/forge.md`,
  `.claude/verifier.toml`) — #1.
- Spécification du produit, issue du brainstorming du 2026-11-18 (`docs/specification.md`) ;
  réponses consignées dans la synthèse — #1.
- Licence `MIT OR Apache-2.0` : ADR 0003, `LICENSE-MIT`, `LICENSE-APACHE` — #1.
- Index du journal des décisions (`docs/adr/README.md`) — #1.
- Prototype jetable (`prototype/`) : sélection sur écrans figés, capture par ScreenCaptureKit
  et Windows Graphics Capture, vignette, glisser-déposer, saisie d'accents, rapport
  d'auto-diagnostic — #2.
- `scripts/verifier.sh` juge le code : tests, contrôle de types pour Windows et macOS,
  licences des dépendances — #2.
- Section « Contribuer » du README : la licence sous laquelle une contribution est reçue — #3.

### Corrigé

- Prototype, avant ses essais : sous Windows, le processus se déclare conscient de la densité
  des écrans avant de capturer, et une capture refusée rend sa raison au lieu d'un faux
  délai ; les avertissements des bibliothèques entrent dans le rapport ; le rapport est
  réécrit à la sortie ; `Échap` annule la sélection depuis n'importe quelle fenêtre — #2.

### Modifié

- Le dépôt est public et s'appelle `yves/capture-craft` sur la forge — il avait été créé
  privé, sous le nom `yves/yves` — #3.
- `.gitignore` écarte `docs/historique/`, le journal brut des demandes, qui n'a pas sa place
  dans un dépôt public — #3.
