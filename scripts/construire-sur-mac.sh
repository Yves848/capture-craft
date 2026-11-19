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
#
# L'application est signée d'une identité stable, « Capture-Craft essai », que le script
# crée au premier passage dans un trousseau à part, sous
# ~/Library/Application Support/capture-craft/signature/ (ADR 0012) : l'autorisation
# d'enregistrer l'écran survit ainsi d'une version à l'autre. Supprimer ce dossier recrée
# l'identité, et fait redonner l'autorisation une fois.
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
# La signature, faite sur le Mac (ADR 0012). Écrite ici, et envoyée avec la notice : elle
# n'a ainsi rien à échapper dans une commande SSH entre guillemets.
cat > "$local/signer.sh" <<'SIGNER'
#!/bin/sh
# Signe l'application d'une identité stable, et refuse une signature qui ne reposerait pas
# sur elle — ADR 0012. Usage : sh signer.sh CHEMIN/Capture-Craft.app
set -eu
app=$1
identifiant=com.yg-devworks.capture-craft
nom="Capture-Craft essai"
dossier="$HOME/Library/Application Support/capture-craft/signature"
trousseau="$dossier/signature.keychain-db"

if [ ! -f "$trousseau" ]; then
  echo "Première signature sur ce Mac : création de l'identité « $nom »"
  mkdir -p "$dossier"
  chmod 700 "$dossier"
  umask 077
  # L'openssl d'Apple : celui d'Homebrew, OpenSSL 3, chiffre le PKCS#12 d'une façon que
  # `security import` ne lit pas.
  /usr/bin/openssl rand -hex 24 > "$dossier/mot-de-passe"
  mdp=$(cat "$dossier/mot-de-passe")
  t=$(mktemp -d)
  trap 'rm -rf "$t"' EXIT
  cat > "$t/cert.cnf" <<CNF
[req]
distinguished_name=dn
x509_extensions=ext
prompt=no
[dn]
CN=$nom
[ext]
basicConstraints=critical,CA:false
keyUsage=critical,digitalSignature
extendedKeyUsage=critical,codeSigning
CNF
  /usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -config "$t/cert.cnf" \
    -keyout "$t/cle.pem" -out "$t/cert.pem" 2>/dev/null
  /usr/bin/openssl pkcs12 -export -inkey "$t/cle.pem" -in "$t/cert.pem" -name "$nom" \
    -out "$t/identite.p12" -passout "pass:$mdp"
  # create-keychain ajoute le trousseau à ceux que le système consulte : la liste est remise
  # telle qu'elle était, et seul ce script s'en sert, en le nommant.
  security list-keychains -d user | sed 's/^ *"//; s/" *$//' > "$t/liste"
  security create-keychain -p "$mdp" "$trousseau"
  tr '\n' '\0' < "$t/liste" | xargs -0 security list-keychains -d user -s
  security set-keychain-settings "$trousseau"
  security unlock-keychain -p "$mdp" "$trousseau"
  security import "$t/identite.p12" -k "$trousseau" -P "$mdp" -T /usr/bin/codesign >/dev/null
  security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$mdp" "$trousseau" >/dev/null
fi

security unlock-keychain -p "$(cat "$dossier/mot-de-passe")" "$trousseau"
# Une clé qui demanderait une confirmation à l'écran ferait attendre codesign sans fin, par SSH.
perl -e 'alarm 60; exec @ARGV' codesign --force --keychain "$trousseau" --sign "$nom" \
  --identifier "$identifiant" "$app"
exigence=$(codesign -d -r- "$app" 2>&1 | sed -n 's/^designated => //p')
case "$exigence" in
  *"identifier \"$identifiant\""*"certificate leaf = H\""*)
    echo "Signée : $exigence" ;;
  *)
    echo "signature refusée : l'exigence désignée ne repose pas sur l'identité stable — macOS" >&2
    echo "oublierait l'autorisation d'enregistrer l'écran à chaque version (ADR 0012) :" >&2
    echo "  ${exigence:-aucune}" >&2
    exit 1 ;;
esac
SIGNER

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
tar -C "$local" -cf - A-ESSAYER.md attendu signer.sh | ssh "$hote" "
  set -e
  c=~/Library/Caches/capture-craft/construction
  dest=~/Downloads/capture-craft-$commit
  # Ne remplacer qu'un dépôt de ce script : il porte sa notice.
  if [ -e \"\$dest\" ] && [ ! -f \"\$dest/A-ESSAYER.md\" ]; then
    echo \"\$dest existe et n'est pas une version testable : rien n'est remplacé\" >&2
    exit 1
  fi
  rm -rf \"\$dest\"
  mkdir -p \"\$dest/Capture-Craft.app/Contents/MacOS\" \"\$dest/Capture-Craft.app/Contents/Resources\" \\
    \"\$dest/macos\" \"\$dest/essai\"
  tar -xf - -C \"\$dest\"
  cp \"\$c/target/release/capture-craft\" \"\$dest/Capture-Craft.app/Contents/MacOS/\"
  # L'icône, tirée du code et versionnée (app/src/icone_application.rs).
  cp \"\$c/app/icone/capture-craft.icns\" \"\$dest/Capture-Craft.app/Contents/Resources/\"
  cp \"\$c/target/release/ccraft\" \"\$dest/macos/\"
  cp \"\$c/essai/capture.png\" \"\$c/essai/capture.json\" \"\$dest/essai/\"
  cat > \"\$dest/Capture-Craft.app/Contents/Info.plist\" <<PLIST
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<plist version=\"1.0\">
<dict>
  <key>CFBundleName</key><string>Capture-Craft</string>
  <key>CFBundleDisplayName</key><string>Capture-Craft</string>
  <key>CFBundleIdentifier</key><string>com.yg-devworks.capture-craft</string>
  <key>CFBundleExecutable</key><string>capture-craft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>capture-craft</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$commit</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
  sh \"\$dest/signer.sh\" \"\$dest/Capture-Craft.app\"
  rm \"\$dest/signer.sh\"
  cd \"\$dest\"
  shasum -a 256 macos/ccraft Capture-Craft.app/Contents/MacOS/capture-craft > SHA256SUMS
  echo \"\$dest\"
"
echo "Version testable déposée sur $hote (commit $commit)"
echo "Empreinte attendue de l'essai : $empreinte"
