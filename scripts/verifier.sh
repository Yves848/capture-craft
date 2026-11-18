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
# Liens internes des documents Markdown. Tant que le projet n'est fait que de documents
# qui se citent (analyses, synthèse, proposition, ADR), un lien relatif vers un fichier
# renommé ou jamais écrit est la seule chose qui puisse y casser — et elle casse sans bruit.
# Portée : l'existence du fichier visé. L'ancre (#titre) n'est pas vérifiée, les liens
# externes non plus ; les blocs de code et le code en ligne sont ignorés.
find . -name '*.md' ! -path './.git/*' ! -path './target/*' | while IFS= read -r doc; do
  dossier=$(dirname "$doc")
  awk '/^[[:space:]]*```/ { bloc = !bloc; next } !bloc' "$doc" \
    | sed 's/`[^`]*`//g' \
    | { grep -o '\]([^)]*)' || true; } \
    | sed 's/^](//; s/)$//' \
    | while IFS= read -r cible; do
        case "$cible" in
          ''|'#'*|http://*|https://*|mailto:*) continue ;;
        esac
        chemin=${cible%%#*}
        chemin=${chemin%% *}
        [ -e "$dossier/$chemin" ] || signaler "lien cassé dans ${doc#./} : $cible"
      done
done

# Ajouter ici la compilation et les tests, puis passer ce marqueur à 0.
MARQUEUR_CONTROLES_A_ECRIRE=1
# ---------------------------------------------------------------------------------

if [ -s "$echecs" ]; then
  echo "Contrôle du projet : échec"
  cat "$echecs"
  exit 1
fi

if [ "${MARQUEUR_CONTROLES_A_ECRIRE:-0}" = "1" ]; then
  echo "Contrôle du projet : structure et liens internes conformes, mais aucun contrôle du code n’a encore été écrit."
  echo "Compléter scripts/verifier.sh (compilation, tests) — sans quoi rien ne juge le code."
  exit 0
fi

echo "Contrôle du projet : réussi"
