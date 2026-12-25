#!/bin/sh
# Fait du paquet macOS publié le DMG que lit le lanceur d'ArtCraft (ADR 0081).
# Usage : sh scripts/lanceur/dmg-macos.sh [--essai] ARCHIVE DOSSIER
#
# ARCHIVE : capture-craft-X.Y.Z-macos-arm64.zip, que scripts/paquet-macos.sh a signée, notarisée
# et agrafée. L'application n'est ni reconstruite ni resignée : celle du DMG est celle de GitLab.
# Écrit dans DOSSIER capture-craft-X.Y.Z-macos-arm64.dmg, signé, notarisé et agrafé lui aussi.
#
# Tourne sur un Mac, dans la session graphique qui seule signe Developer ID (ADR 0012). Le
# lanceur refuse une application d'une autre équipe que celle de son catalogue.
#
# `--essai` accepte une application non notarisée, ne signe rien, et nomme le DMG
# …-ESSAI-NON-SIGNE.dmg, un nom que le lanceur ne lit pas.
#
# CAPTURE_CRAFT_NOTARISATION : le profil de `xcrun notarytool`, par défaut
# capture-craft-notarisation.
set -eu

essai=0
if [ "${1:-}" = --essai ]; then
  essai=1
  shift
fi
usage="usage : sh scripts/lanceur/dmg-macos.sh [--essai] ARCHIVE DOSSIER"
archive=$(cd "$(dirname "${1:?$usage}")" && pwd)/$(basename "$1")
mkdir -p "${2:?$usage}"
sortie=$(cd "$2" && pwd)
racine=$(cd "$(dirname "$0")/../.." && pwd)
profil=${CAPTURE_CRAFT_NOTARISATION:-capture-craft-notarisation}

refuser() { echo "DMG : $1" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] || refuser "ne se construit que sur un Mac"
[ -f "$archive" ] || refuser "archive absente : $archive"
nom=$(basename "$archive" .zip)
version=$(printf '%s\n' "$nom" | sed -n 's/^capture-craft-\([0-9][0-9.]*\)-macos-arm64\(-ESSAI-NON-NOTARISEE\)\{0,1\}$/\1/p')
[ -n "$version" ] || refuser "$nom n'est pas le paquet macOS d'une version"

travail=$(mktemp -d)
monte=""
finir() {
  [ -z "$monte" ] || hdiutil detach -quiet "$monte" || true
  rm -rf "$travail"
}
trap finir EXIT

ditto -x -k "$archive" "$travail/lu"
lu=$travail/lu/$nom
[ -d "$lu" ] || lu=$travail/lu/capture-craft-$version-macos-arm64
app=$lu/Capture-Craft.app
[ -d "$app" ] || refuser "l'archive ne porte pas Capture-Craft.app"
codesign --verify --strict "$app" || refuser "la signature de l'application ne tient pas"
if [ "$essai" = 0 ]; then
  xcrun stapler validate -q "$app" || refuser "l'application n'est pas notarisée et agrafée"
  equipe=$(codesign -d --verbose=2 "$app" 2>&1 | sed -n 's/^TeamIdentifier=//p')
  epinglee=$(sed -n 's/^const EQUIPE: &str = "\([A-Z0-9]\{10\}\)";$/\1/p' "$racine/app/src/mise_a_jour/systeme.rs")
  [ -n "$epinglee" ] && [ "$equipe" = "$epinglee" ] \
    || refuser "l'application est de l'équipe ${equipe:-inconnue}, pas de ${epinglee:-illisible}"
fi

# L'application, le raccourci où la déposer, et les licences de ce qu'elle embarque.
mkdir "$travail/disque"
ditto "$app" "$travail/disque/Capture-Craft.app"
ln -s /Applications "$travail/disque/Applications"
mkdir "$travail/disque/Licences"
cp "$lu/LICENSE-MIT" "$lu/LICENSE-APACHE" "$lu/LICENCES-TIERCES.txt" "$travail/disque/Licences/"
fini=capture-craft-$version-macos-arm64
[ "$essai" = 0 ] || fini=$fini-ESSAI-NON-SIGNE
hdiutil create -quiet -volname "Capture-Craft $version" -srcfolder "$travail/disque" \
  -fs HFS+ -format UDZO "$travail/$fini.dmg"

if [ "$essai" = 0 ]; then
  security find-identity -v -p codesigning > "$travail/identites"
  identite=$(sed -n "s/^ *[0-9]*) \([0-9A-F]\{40\}\) \"Developer ID Application: .* ($equipe)\"\$/\1/p" \
    "$travail/identites" | sort -u)
  [ "$(printf '%s' "$identite" | grep -c .)" -eq 1 ] \
    || refuser "il faut exactement une identité « Developer ID Application » de l'équipe $equipe"
  # Une clé qui attend une confirmation à l'écran ferait attendre codesign sans fin.
  perl -e 'alarm 120; exec @ARGV' codesign --force --timestamp --sign "$identite" "$travail/$fini.dmg"
  xcrun notarytool submit "$travail/$fini.dmg" --keychain-profile "$profil" \
    --wait --timeout 1h --output-format plist > "$travail/notarisation.plist" || true
  statut=$(plutil -extract status raw -o - "$travail/notarisation.plist" 2>/dev/null || echo illisible)
  [ "$statut" = Accepted ] || refuser "notarisation « $statut »"
  xcrun stapler staple -q "$travail/$fini.dmg"
  spctl --assess --type open --context context:primary-signature "$travail/$fini.dmg" \
    || refuser "Gatekeeper n'accepte pas le DMG"
fi

# Relu comme le lanceur le lit : monté en lecture seule, l'application au premier niveau.
mkdir "$travail/monte"
hdiutil attach -quiet -nobrowse -readonly -noautoopen -mountpoint "$travail/monte" "$travail/$fini.dmg"
monte=$travail/monte
codesign --verify --strict "$monte/Capture-Craft.app" || refuser "l'application du DMG n'est plus intacte"
hdiutil detach -quiet "$monte"
monte=""

mv -f "$travail/$fini.dmg" "$sortie/$fini.dmg"
echo "DMG $version : $sortie/$fini.dmg"
