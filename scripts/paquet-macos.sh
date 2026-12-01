#!/bin/sh
# Construit, signe, notarise et emballe la version macOS publiée (ADR 0015).
# Usage : sh scripts/paquet-macos.sh [--essai] PREPARATION DOSSIER
#
# Tourne sur le Mac, par le runner GitLab qui y vit dans la session graphique d'Yves : c'est
# là, et pas par SSH, que l'identité Developer ID signe (ADR 0012). Le job `paquet-macos` du
# pipeline le lance à chaque tag de version ; docs/publier-une-version.md dit comment préparer
# le Mac.
#
# PREPARATION : la sortie de scripts/preparer-version.sh. Écrit dans DOSSIER
# capture-craft-X.Y.Z-macos-arm64.zip : Capture-Craft.app, ccraft, le LISEZMOI, les licences.
#
# Refuse, dans cet ordre :
#   - autre chose qu'un Mac à puce Apple — l'archive le dit dans son nom ;
#   - aucune, ou plusieurs identités « Developer ID Application » dans les trousseaux ; une
#     identité d'une autre équipe que celle qu'épinglent les installations, qui refuseraient
#     de se mettre à jour vers cette version (ADR 0026) ;
#   - un profil de notarisation absent ou refusé par Apple — avant de rien construire ;
#   - une suite de tests qui échoue sur le Mac ;
#   - une application qui ne porte pas la marque de publication que la préparation attend ;
#   - une signature sans runtime renforcé, ou dont l'exigence désignée ne repose pas sur
#     l'identifiant de l'application et l'équipe de l'identité ;
#   - une notarisation refusée — son journal est affiché — ; une application que Gatekeeper
#     n'accepte pas ensuite comme « Notarized Developer ID ».
#
# `--essai` s'arrête avant la notarisation, et nomme l'archive …-ESSAI-NON-NOTARISEE.zip, nom
# qu'aucune publication ne prend : pour éprouver la construction et la signature.
#
# CAPTURE_CRAFT_NOTARISATION : le profil de `xcrun notarytool`, par défaut
# capture-craft-notarisation.
set -eu

essai=0
if [ "${1:-}" = --essai ]; then
  essai=1
  shift
fi
usage="usage : sh scripts/paquet-macos.sh [--essai] PREPARATION DOSSIER"
prep=$(cd "${1:?$usage}" && pwd)
mkdir -p "${2:?$usage}"
sortie=$(cd "$2" && pwd)
racine=$(cd "$(dirname "$0")/.." && pwd)
cd "$racine"
cible=${CARGO_TARGET_DIR:-$racine/target}
profil=${CAPTURE_CRAFT_NOTARISATION:-capture-craft-notarisation}
identifiant=com.yg-devworks.capture-craft

refuser() { echo "paquet macOS : $1" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] || refuser "ne se construit que sur un Mac"
[ "$(uname -m)" = arm64 ] || refuser "ce Mac n'est pas à puce Apple ($(uname -m)) : l'archive se dit arm64"
for outil in cargo codesign xcrun ditto security spctl plutil perl; do
  command -v "$outil" >/dev/null 2>&1 || { echo "paquet macOS : $outil introuvable" >&2; exit 2; }
done
version=$(cat "$prep/version")
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT

# L'identité : une seule « Developer ID Application ». Deux, et le choix serait celui de
# codesign, pas le nôtre.
security find-identity -v -p codesigning > "$travail/identites"
empreintes=$(sed -n 's/^ *[0-9]*) \([0-9A-F]\{40\}\) "Developer ID Application: .*"$/\1/p' \
  "$travail/identites" | sort -u)
if [ "$(printf '%s' "$empreintes" | grep -c .)" -ne 1 ]; then
  refuser "il faut exactement une identité « Developer ID Application » valide, il y en a $(printf '%s' "$empreintes" | grep -c . || true)"
fi
equipe=$(sed -n "s/^ *[0-9]*) $empreintes \"Developer ID Application: .* (\([A-Z0-9]\{10\}\))\"$/\1/p" \
  "$travail/identites" | head -n 1)
[ -n "$equipe" ] || refuser "équipe de l'identité Developer ID illisible"
# Les installations ne prennent qu'une version signée de l'équipe qu'elles épinglent : signée
# d'une autre, celle-ci serait publiée, et refusée par chaque Mac.
epinglee=$(sed -n 's/^const EQUIPE: &str = "\([A-Z0-9]\{10\}\)";$/\1/p' app/src/mise_a_jour/systeme.rs)
[ "$equipe" = "$epinglee" ] \
  || refuser "l'identité est de l'équipe $equipe, les installations épinglent l'équipe ${epinglee:-illisible} (app/src/mise_a_jour/systeme.rs) : elles refuseraient cette version"

# Le profil de notarisation, avant de construire : sans lui, rien ne se publie.
if [ "$essai" = 0 ] && ! xcrun notarytool history --keychain-profile "$profil" \
     > /dev/null 2> "$travail/profil.err"; then
  sed 's/^/    /' "$travail/profil.err" | tail -n 5 >&2
  refuser "profil de notarisation « $profil » absent ou refusé — docs/publier-une-version.md"
fi

# Une version dont les tests échouent sur son propre système ne se publie pas.
cargo test --workspace --locked --quiet
# La marque de publication (ADR 0026), d'après la préparation : un tag la pose, une
# préparation à blanc non.
case "$(cat "$prep/marque")" in
  *" essai") ;;
  *) export CAPTURE_CRAFT_PUBLICATION="$version" ;;
esac
cargo build --release --locked --quiet -p ccraft -p ccraft-app
marque=$("$cible/release/capture-craft" --version)
[ "$marque" = "$(cat "$prep/marque")" ] \
  || refuser "capture-craft --version écrit « $marque », la préparation attend « $(cat "$prep/marque") »"

nom=capture-craft-$version-macos-arm64
app="$travail/$nom/Capture-Craft.app"
mkdir "$travail/$nom"
sh scripts/assembler-app-macos.sh "$cible/release/capture-craft" "$app" "$version" "$version" publication
cp "$cible/release/ccraft" "$travail/$nom/"
sh scripts/joindre-documents.sh "$prep" "$travail/$nom"

# Runtime renforcé et horodatage : la notarisation refuse sans eux. Une clé qui demanderait
# une confirmation à l'écran ferait attendre codesign sans fin : 120 s, et l'échec.
signer() {
  perl -e 'alarm 120; exec @ARGV' codesign --force --options runtime --timestamp \
    --sign "$empreintes" --identifier "$2" "$1"
}
signer "$travail/$nom/ccraft" com.yg-devworks.ccraft
signer "$app" "$identifiant"
for objet in "$travail/$nom/ccraft" "$app"; do
  codesign --verify --strict --verbose=2 "$objet"
  codesign -d --verbose=2 "$objet" 2>&1 | grep -Eq 'flags=0x[0-9a-f]+\([^)]*runtime' \
    || refuser "$(basename "$objet") est signé sans runtime renforcé"
done
# L'exigence désignée — ce à quoi macOS rattache l'autorisation d'enregistrer l'écran — doit
# tenir à trois choses, dans l'ordre où codesign les écrit : l'identifiant, une chaîne
# d'Apple, l'équipe de l'identité.
exigence=$(codesign -d -r- "$app" 2>&1 | sed -n 's/^designated => //p')
for condition in "identifier \"$identifiant\"" "anchor apple generic" "certificate leaf[subject.OU] = $equipe"; do
  case "$exigence" in
    *"$condition"*) ;;
    *) refuser "l'exigence désignée ne porte pas « $condition » : ${exigence:-aucune}" ;;
  esac
done
echo "Signée : $exigence"

if [ "$essai" = 1 ]; then
  rm -f "$sortie/$nom-ESSAI-NON-NOTARISEE.zip"
  ditto -c -k --keepParent "$travail/$nom" "$sortie/$nom-ESSAI-NON-NOTARISEE.zip"
  echo "Essai, non notarisé : $sortie/$nom-ESSAI-NON-NOTARISEE.zip"
  exit 0
fi

# La notarisation : l'archive part chez Apple, qui la scanne et rend son verdict.
ditto -c -k --keepParent "$travail/$nom" "$travail/a-notariser.zip"
xcrun notarytool submit "$travail/a-notariser.zip" --keychain-profile "$profil" \
  --wait --timeout 1h --output-format plist > "$travail/notarisation.plist" || true
statut=$(plutil -extract status raw -o - "$travail/notarisation.plist" 2>/dev/null || echo illisible)
soumission=$(plutil -extract id raw -o - "$travail/notarisation.plist" 2>/dev/null || true)
if [ "$statut" != Accepted ]; then
  echo "paquet macOS : notarisation « $statut »${soumission:+, soumission $soumission}" >&2
  if [ -n "$soumission" ]; then
    xcrun notarytool log "$soumission" --keychain-profile "$profil" >&2 || true
  fi
  exit 1
fi
echo "Notarisée : soumission $soumission"

# Le ticket, agrafé à l'application : elle s'ouvre hors ligne. `ccraft`, un exécutable nu,
# ne s'agrafe pas ; Gatekeeper lit son ticket en ligne.
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app" > "$travail/gatekeeper" 2>&1 || true
grep -q 'source=Notarized Developer ID' "$travail/gatekeeper" || {
  cat "$travail/gatekeeper" >&2
  refuser "Gatekeeper n'accepte pas l'application comme notarisée"
}

rm -f "$sortie/$nom.zip"
ditto -c -k --keepParent "$travail/$nom" "$sortie/$nom.zip"
echo "Paquet macOS $version : $sortie/$nom.zip"
