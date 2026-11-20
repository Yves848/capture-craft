#!/bin/sh
# Joint à une version publiée ce qui doit l'accompagner (ADR 0015) : le LISEZMOI, la licence
# de Capture-Craft et celles des composants qu'il embarque, et le skill des agents (ADR 0027).
# Un seul script pour les trois archives : une archive qui partirait sans les licences de ses
# composants le ferait sans un mot.
# Usage : sh scripts/joindre-documents.sh PREPARATION DOSSIER
set -eu

usage="usage : sh scripts/joindre-documents.sh PREPARATION DOSSIER"
prep=${1:?$usage}
dossier=${2:?$usage}
racine=$(cd "$(dirname "$0")/.." && pwd)

version=$(cat "$prep/version")
sed "s|{{VERSION}}|$version|g" "$racine/distribution/LISEZMOI.txt" > "$dossier/LISEZMOI.txt"
if grep -q '{{' "$dossier/LISEZMOI.txt"; then
  echo "joindre les documents : un champ du LISEZMOI n'a pas été rempli" >&2
  exit 1
fi
grep -q '^Capture-Craft est distribué sous' "$prep/LICENCES-TIERCES.txt" || {
  echo "joindre les documents : $prep/LICENCES-TIERCES.txt n'est pas la liste des licences tierces" >&2
  exit 1
}
cp "$racine/LICENSE-MIT" "$racine/LICENSE-APACHE" "$prep/LICENCES-TIERCES.txt" "$dossier/"
# Le skill des agents (ADR 0027) : il voyage avec le `ccraft` qu'il fait appeler.
cp -R "$racine/skills" "$dossier/skills"
# Lisibles de tous, quels que soient les droits de la copie de travail d'où ils viennent.
chmod 644 "$dossier/LISEZMOI.txt" "$dossier/LICENSE-MIT" "$dossier/LICENSE-APACHE" \
  "$dossier/LICENCES-TIERCES.txt"
find "$dossier/skills" -type d -exec chmod 755 {} + -o -type f -exec chmod 644 {} +
