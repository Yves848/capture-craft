# AGENTS.md

Les consignes des agents qui travaillent sur Capture-Craft. Profil Architecture libre — décrite dans la spécification (À définir), d'après : aucune — l'architecture vient de la spécification du projet, pas d'un modèle.

## Commandes

- Tests : `sh scripts/verifier.sh`
- Version testable : `sh scripts/version-testable.sh` — demande `cargo-zigbuild` et `zig`

## Chaque livraison s'essaie

Yves essaie l'outil sur son Mac et sur son PC, pas sur la machine de développement. Chaque
demande de fusion livre donc une **version testable** :

- le job `version-testable` du pipeline la construit à chaque poussée sur une demande de
  fusion, et sur `main` : la ligne de commande pour macOS, Windows et Linux, l'essai, et
  l'empreinte de l'image qu'il doit donner. Ses artefacts ne s'ouvrent qu'aux membres du
  projet ; ne pas les rendre publics (ADR 0007) ;
- `essai/` suit le travail : `essai/capture.json` emploie ce qui vient d'être ajouté, et
  `essai/A-ESSAYER.md` dit ce qui est nouveau et quoi regarder ;
- une demande de fusion n'est prête qu'une fois ce job réussi, et sa description donne le
  lien du job et ce qu'il faut essayer.
