#!/bin/sh
# Assemble le paquet `Capture-Craft.app` autour de l'exécutable de l'éditeur, sans le signer.
# Usage : sh scripts/assembler-app-macos.sh EXECUTABLE APP VERSION CONSTRUCTION GENRE
#
# Un seul assemblage pour les deux versions macOS : celle d'essai, que
# scripts/construire-sur-mac.sh dépose sur le Mac (ADR 0012), et celle qu'on publie,
# scripts/paquet-macos.sh (ADR 0015). Deux copies de l'Info.plist finiraient par différer, et
# l'identifiant de l'application est ce à quoi macOS rattache l'autorisation d'enregistrer
# l'écran.
#
# VERSION : CFBundleShortVersionString, celle de Cargo.toml. CONSTRUCTION : CFBundleVersion,
# le commit pour un essai, la version pour une publication.
#
# GENRE : `publication` ou `essai`. Les deux ne sont pas signées de la même identité, et macOS
# ne garde qu'une autorisation par identifiant : sous le même, autoriser l'une la retirerait à
# l'autre. L'essai a donc le sien, et son nom dans les Réglages (ADR 0044). La publication
# garde celui que vérifie la mise à jour des installations (app/src/mise_a_jour/systeme.rs).
set -eu

usage="usage : sh scripts/assembler-app-macos.sh EXECUTABLE APP VERSION CONSTRUCTION GENRE"
executable=${1:?$usage}
app=${2:?$usage}
version=${3:?$usage}
construction=${4:?$usage}
case "${5:?$usage}" in
  publication) identifiant=com.yg-devworks.capture-craft; nom=Capture-Craft ;;
  essai) identifiant=com.yg-devworks.capture-craft.essai; nom="Capture-Craft essai" ;;
  *) echo "assembler l'app : genre inconnu : $5 — publication ou essai" >&2; exit 2 ;;
esac
racine=$(cd "$(dirname "$0")/.." && pwd)

# Les deux valeurs entrent telles quelles dans du XML.
for valeur in "$version" "$construction"; do
  case "$valeur" in
    *[!0-9A-Za-z.+-]*) echo "assembler l'app : valeur refusée dans l'Info.plist : $valeur" >&2; exit 2 ;;
  esac
done
if [ -e "$app" ]; then
  echo "assembler l'app : $app existe déjà" >&2
  exit 1
fi

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$executable" "$app/Contents/MacOS/capture-craft"
# L'icône, tirée du code et versionnée (app/src/icone_application.rs).
cp "$racine/app/icone/capture-craft.icns" "$app/Contents/Resources/"
# Les langues : celles des catalogues de app/src/textes, l'anglais en repli. AppKit traduit
# ses propres textes — le menu des champs, celui de la barre d'outils — d'après elles, avec
# les règles de app/src/langue.rs : la langue du système si l'application la parle, sinon
# l'anglais (ADR 0025). Elles font aussi paraître l'application dans Réglages Système ›
# Général › Langue et région › Applications.
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$nom</string>
  <key>CFBundleDisplayName</key><string>$nom</string>
  <key>CFBundleIdentifier</key><string>$identifiant</string>
  <key>CFBundleExecutable</key><string>capture-craft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>capture-craft</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array><string>fr</string><string>en</string></array>

  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$construction</string>
  <key>NSHumanReadableCopyright</key><string>© 2026 yg-devworks</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
