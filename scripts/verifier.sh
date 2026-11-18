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
find . -name '*.md' ! -path './.git/*' ! -path './target/*' ! -path './prototype/target/*' | while IFS= read -r doc; do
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

# Le code : pour l'instant le seul prototype jetable de l'issue #2. Trois contrôles.
#
# 1. Ses tests, sur la machine où tourne ce script.
# 2. Le contrôle de types pour Windows et pour macOS. C'est ce qui tient lieu de
#    compilation pour les deux systèmes où le prototype doit tourner et où ce script ne
#    tourne pas. Une cible Rust absente de la machine n'est pas un échec, mais elle est
#    nommée en fin de contrôle : un contrôle sauté ne doit pas passer pour un contrôle réussi.
# 3. Les licences de l'arbre de dépendances, pour les trois systèmes — la garde de
#    l'ADR 0003. Une licence copyleft n'est admise que dans une alternative simple qui
#    offre aussi une licence permissive.
cibles_sautees=""
if [ -f prototype/Cargo.toml ]; then
  if ! command -v cargo >/dev/null 2>&1; then
    signaler "cargo introuvable : le code de prototype/ n’est pas contrôlé"
  else
    journal=$(mktemp)
    trap 'rm -f "$echecs" "$journal"' EXIT

    en_echec() {
      signaler "$1"
      sed 's/^/    /' "$journal" | tail -n 25 >> "$echecs"
    }

    (cd prototype && cargo test --locked --quiet) > "$journal" 2>&1 \
      || en_echec "prototype : tests en échec"

    installees=$(rustup target list --installed 2>/dev/null || true)
    for cible in x86_64-pc-windows-msvc aarch64-apple-darwin; do
      if printf '%s\n' "$installees" | grep -qx "$cible"; then
        (cd prototype && cargo check --locked --quiet --target "$cible") > "$journal" 2>&1 \
          || en_echec "prototype : contrôle de types en échec pour $cible"
      else
        cibles_sautees="$cibles_sautees $cible"
      fi
    done

    for cible in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-apple-darwin; do
      if (cd prototype && cargo tree --locked --target "$cible" --prefix none --format '{p}|{l}') \
           > "$journal" 2>&1; then
        sed 's/ (\*)$//' "$journal" | sort -u | awk -F'|' '
          $1 ~ /^ccraft-proto / { next }
          $2 == "" { print "licence non déclarée : " $1; next }
          $2 ~ /GPL/ {
            alternative_simple = ($2 ~ / OR / || $2 ~ /\//) && $2 !~ / AND / && $2 !~ /[()]/
            permissive = $2 ~ /MIT|Apache-2\.0|BSD|Zlib|ISC|Unlicense|BSL-1\.0/
            if (!(alternative_simple && permissive)) print "licence copyleft sans alternative permissive : " $1 " — " $2
          }' | while IFS= read -r ligne; do
            signaler "prototype, cible $cible : $ligne"
          done
      else
        en_echec "prototype : arbre des dépendances illisible pour $cible"
      fi
    done
  fi
fi

# Le code est désormais jugé par les contrôles ci-dessus : le marqueur est à 0.
MARQUEUR_CONTROLES_A_ECRIRE=0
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
if [ -n "$cibles_sautees" ]; then
  echo "Non contrôlé ici, la cible Rust n’étant pas installée :$cibles_sautees"
  echo "Pour l’installer : rustup target add$cibles_sautees"
fi
