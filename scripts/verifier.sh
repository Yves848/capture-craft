#!/bin/sh
# Contrôle du projet. Ce fichier est le juge : gproj et les agents ne regardent que lui.
#
# Le profil « libre » ne connaît pas l'architecture du projet — c'est tout son objet. Il
# vérifie donc ce qui est vrai de n'importe quel projet, et laisse la place où ajouter les
# contrôles réels : compilation, tests, analyse. Tant que rien n'y est ajouté, ce script
# le dit à chaque exécution plutôt que de laisser croire que le projet est vérifié.
set -eu

echecs=$(mktemp)
trap 'rm -f "$echecs"' EXIT

signaler() { printf '%s\n' "$1" >> "$echecs"; }

for fichier in README.md AGENTS.md docs/specification.md; do
  [ -f "$fichier" ] || signaler "fichier obligatoire absent : $fichier"
done
[ -s docs/specification.md ] || signaler "docs/specification.md est vide"

# --- Contrôles propres au projet -------------------------------------------------
# Ajouter ici la compilation et les tests, puis passer ce marqueur à 0.
MARQUEUR_CONTROLES_A_ECRIRE=1
# ---------------------------------------------------------------------------------

if [ -s "$echecs" ]; then
  echo "Contrôle du projet : échec"
  cat "$echecs"
  exit 1
fi

if [ "${MARQUEUR_CONTROLES_A_ECRIRE:-0}" = "1" ]; then
  echo "Contrôle du projet : structure conforme, mais aucun contrôle propre au projet n’a encore été écrit."
  echo "Compléter scripts/verifier.sh — sans quoi rien ne juge le code."
  exit 0
fi

echo "Contrôle du projet : réussi"
