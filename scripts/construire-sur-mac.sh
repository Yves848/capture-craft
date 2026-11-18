#!/bin/sh
# Construit la version testable macOS de Capture-Craft sur un Mac, par SSH, et l'y dépose
# (A-12 d'AMELIORATIONS.md) : l'éditeur lie les frameworks d'Apple, qui ne s'emploient que
# sur un Mac — scripts/version-testable.sh ne peut pas le construire.
#
# Usage : sh scripts/construire-sur-mac.sh HOTE
#
# HOTE : un nom que `ssh` connaît, sans mot de passe à taper. Le Mac doit avoir Rust
# (`cargo`, dans le PATH de son shell de connexion) et les outils de ligne de commande
# d'Xcode. La construction se fait dans ~/Library/Caches/capture-craft/construction, gardé
# d'une fois sur l'autre : seules les sources y sont remplacées, les dépendances déjà
# compilées restent. La version est déposée dans ~/Downloads/capture-craft-<commit>/ : non
# téléchargée, elle ne porte pas l'attribut de quarantaine, et s'ouvre d'un double-clic.
#
# Seul ce qui est commité part, par `git archive` : le script refuse un arbre modifié plutôt
# que de livrer une version qui ne correspond à aucun commit.
set -eu

hote=${1:?usage : sh scripts/construire-sur-mac.sh HOTE}
racine=$(cd "$(dirname "$0")/.." && pwd)
cd "$racine"
cible=${CARGO_TARGET_DIR:-$racine/target}

if [ -n "$(git status --porcelain)" ]; then
  echo "construire sur le Mac : des modifications ne sont pas commitées — elles ne partiraient pas" >&2
  exit 2
fi
commit=$(git rev-parse --short HEAD)
branche=$(git rev-parse --abbrev-ref HEAD)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)

# L'essai rendu ici, sur la machine de développement : la référence que le Mac doit égaler.
cargo build --release --locked --quiet -p ccraft
local=$(mktemp -d)
trap 'rm -rf "$local"' EXIT
mkdir -p "$local/attendu"
resultat=$("$cible/release/ccraft" rendre essai/capture.json --sortie "$local/attendu/aplatie.png")
empreinte=$(printf '%s\n' "$resultat" | sed -n 's/^ *"sha256": "\([0-9a-f]\{64\}\)",*$/\1/p')
if [ "$(printf '%s\n' "$empreinte" | grep -c .)" -ne 1 ]; then
  echo "construire sur le Mac : empreinte de l'essai introuvable dans :" >&2
  printf '%s\n' "$resultat" >&2
  exit 1
fi
sed -e "s|{{VERSION}}|commit $commit, branche $branche|" \
    -e "s|{{DATE}}|$(date -u '+%Y-%m-%d %H:%M UTC')|" \
    -e "s|{{EMPREINTE}}|$empreinte|" essai/A-ESSAYER.md > "$local/A-ESSAYER.md"

# Les sources, sur le Mac, à la place des précédentes ; `target/` reste.
git archive --format=tar HEAD | ssh "$hote" '
  set -e
  d=~/Library/Caches/capture-craft/construction
  mkdir -p "$d"
  cd "$d"
  find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} +
  tar -xf -'

# La construction, dans le shell de connexion du Mac : c'est lui qui connaît `cargo`.
ssh "$hote" 'exec "$SHELL" -lc "cd ~/Library/Caches/capture-craft/construction && cargo build --release --locked --quiet -p ccraft -p ccraft-app"'

# L'assemblage : l'application, la ligne de commande, l'essai, la référence, la notice.
tar -C "$local" -cf - A-ESSAYER.md attendu | ssh "$hote" "
  set -e
  c=~/Library/Caches/capture-craft/construction
  dest=~/Downloads/capture-craft-$commit
  # Ne remplacer qu'un dépôt de ce script : il porte sa notice.
  if [ -e \"\$dest\" ] && [ ! -f \"\$dest/A-ESSAYER.md\" ]; then
    echo \"\$dest existe et n'est pas une version testable : rien n'est remplacé\" >&2
    exit 1
  fi
  rm -rf \"\$dest\"
  mkdir -p \"\$dest/Capture-Craft.app/Contents/MacOS\" \"\$dest/macos\" \"\$dest/essai\"
  tar -xf - -C \"\$dest\"
  cp \"\$c/target/release/capture-craft\" \"\$dest/Capture-Craft.app/Contents/MacOS/\"
  cp \"\$c/target/release/ccraft\" \"\$dest/macos/\"
  cp \"\$c/essai/capture.png\" \"\$c/essai/capture.json\" \"\$dest/essai/\"
  cat > \"\$dest/Capture-Craft.app/Contents/Info.plist\" <<PLIST
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<plist version=\"1.0\">
<dict>
  <key>CFBundleName</key><string>Capture-Craft</string>
  <key>CFBundleDisplayName</key><string>Capture-Craft</string>
  <key>CFBundleIdentifier</key><string>app.capture-craft.editeur</string>
  <key>CFBundleExecutable</key><string>capture-craft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$commit</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
  codesign --force --sign - \"\$dest/Capture-Craft.app\"
  cd \"\$dest\"
  shasum -a 256 macos/ccraft Capture-Craft.app/Contents/MacOS/capture-craft > SHA256SUMS
  echo \"\$dest\"
"
echo "Version testable déposée sur $hote (commit $commit)"
echo "Empreinte attendue de l'essai : $empreinte"
