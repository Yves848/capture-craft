#!/bin/sh
# Construit une version testable de Capture-Craft (AGENTS.md) : l'éditeur pour Windows et
# Linux, la ligne de commande pour macOS — Apple Silicon et Intel —, Windows et Linux, le
# skill des agents, l'essai d'`essai/`, et ce qu'il doit donner. Usage :
# sh scripts/version-testable.sh [dossier] — par défaut `version-testable/`.
#
# Tout se construit sur la machine Linux, par croisement : `cargo zigbuild` lie les
# exécutables de macOS et de Windows avec zig, sans le SDK d'Apple ni les outils de
# Microsoft. rustc avertit qu'il ne trouve pas le SDK de macOS (`xcrun`) : c'est attendu,
# zig fournit lui-même les symboles de `libSystem`, la seule bibliothèque que lie `ccraft`.
# L'éditeur, lui, lie les frameworks d'Apple : sa version macOS se construit sur un Mac,
# par scripts/construire-sur-mac.sh (A-12 d'AMELIORATIONS.md).
#
# Demande : cargo, cargo-zigbuild, zig, objdump, et les cibles Rust aarch64-apple-darwin,
# x86_64-apple-darwin, x86_64-pc-windows-gnu.
set -eu

racine=$(cd "$(dirname "$0")/.." && pwd)
cd "$racine"
sortie=${1:-version-testable}
cible=${CARGO_TARGET_DIR:-$racine/target}

for outil in cargo cargo-zigbuild zig objdump; do
  command -v "$outil" >/dev/null 2>&1 || { echo "version testable : $outil introuvable" >&2; exit 2; }
done

# Une version dont les tests échouent n'est pas à essayer.
cargo test --workspace --locked --quiet

# Construite pour un tag, la version est celle qu'on publie : elle porte la marque de
# publication, et se mettra à jour d'elle-même (ADR 0026). Sans tag, elle ne la porte pas :
# la version d'une demande de fusion, qu'Yves essaie, ne doit pas se remplacer par la
# dernière publiée. scripts/paquets.sh vérifie l'une et l'autre contre la préparation.
if [ -n "${CI_COMMIT_TAG:-}" ]; then
  export CAPTURE_CRAFT_PUBLICATION="${CI_COMMIT_TAG#v}"
fi

cargo build --release --locked --quiet -p ccraft -p ccraft-app --target x86_64-unknown-linux-gnu
cargo zigbuild --release --locked --quiet -p ccraft --target universal2-apple-darwin
cargo zigbuild --release --locked --quiet -p ccraft -p ccraft-app --target x86_64-pc-windows-gnu

rm -rf "$sortie"
mkdir -p "$sortie/macos" "$sortie/windows" "$sortie/linux" "$sortie/essai" "$sortie/attendu"
cp "$cible/universal2-apple-darwin/release/ccraft" "$sortie/macos/ccraft"
cp "$cible/x86_64-pc-windows-gnu/release/ccraft.exe" "$sortie/windows/ccraft.exe"
cp "$cible/x86_64-pc-windows-gnu/release/capture-craft.exe" "$sortie/windows/capture-craft.exe"
cp "$cible/x86_64-unknown-linux-gnu/release/ccraft" "$sortie/linux/ccraft"
cp "$cible/x86_64-unknown-linux-gnu/release/capture-craft" "$sortie/linux/capture-craft"
cp essai/capture.png essai/capture.json essai/illustration.json essai/maquette.json essai/configuration.json essai/studio.json essai/studio-en.png essai/studio-fr.png essai/filtres-bibliotheque.json essai/classement.json essai/regles.json essai/inspection.gitlab-ci.yml essai/comparaison.gitlab-ci.yml "$sortie/essai/"
cp essai/instant.json essai/exemples.json essai/relecture.json essai/retour.json essai/extraction.json essai/extraits.json essai/modele-extrait.json "$sortie/essai/"
cp essai/NOTES-PAR-VERSION.md "$sortie/essai/"
cp -R essai/commandes "$sortie/essai/"
cp -R essai/recette "$sortie/essai/"
cp -R essai/diffusion "$sortie/essai/"
cp -R skills "$sortie/skills"

# L'icône de l'éditeur Windows est une ressource que build.rs fait lier : un éditeur de
# liens qui l'ignorerait rendrait un exécutable sans icône, sans un mot. Le groupe
# d'icônes (RT_GROUP_ICON, type 14) doit être au premier niveau de ses ressources.
if ! objdump -p "$sortie/windows/capture-craft.exe" | grep -Eq '^[0-9a-f]{3}   Entry: ID: 0x00000e,'; then
  echo "version testable : capture-craft.exe n'a pas d'icône (aucune ressource RT_GROUP_ICON)" >&2
  exit 1
fi

# Ce que l'essai donne ici : l'image, et son empreinte, à laquelle comparer celle des autres
# machines.
resultat=$("$sortie/linux/ccraft" rendre "$sortie/essai/capture.json" --sortie "$sortie/attendu/aplatie.png")
empreinte=$(printf '%s\n' "$resultat" | sed -n 's/^ *"sha256": "\([0-9a-f]\{64\}\)",*$/\1/p')
if [ "$(printf '%s\n' "$empreinte" | grep -c .)" -ne 1 ]; then
  echo "version testable : empreinte de l'image aplatie introuvable dans :" >&2
  printf '%s\n' "$resultat" >&2
  exit 1
fi
# Le même essai, filigrane de essai/configuration.json posé (issue #21) : texte, liseré,
# logo, mosaïque inclinée.
resultat=$("$sortie/linux/ccraft" rendre "$sortie/essai/capture.json" \
  --filigrane "$sortie/essai/configuration.json" --sortie "$sortie/attendu/filigranee.png")
empreinte_filigrane=$(printf '%s\n' "$resultat" | sed -n 's/^ *"sha256": "\([0-9a-f]\{64\}\)",*$/\1/p')
if [ "$(printf '%s\n' "$empreinte_filigrane" | grep -c .)" -ne 1 ]; then
  echo "version testable : empreinte de l'image filigranée introuvable dans :" >&2
  printf '%s\n' "$resultat" >&2
  exit 1
fi

if [ -n "${CI_COMMIT_SHORT_SHA:-}" ]; then
  version="commit $CI_COMMIT_SHORT_SHA, branche ${CI_COMMIT_REF_NAME:-?}"
else
  version="commit $(git rev-parse --short HEAD), branche $(git rev-parse --abbrev-ref HEAD)"
  # Une version construite avec des modifications non commitées ne correspond à aucun commit :
  # elle le dit.
  [ -z "$(git status --porcelain)" ] || version="$version, avec des modifications non commitées"
fi
sed -e "s|{{VERSION}}|$version|" -e "s|{{DATE}}|$(date -u '+%Y-%m-%d %H:%M UTC')|" \
    -e "s|{{EMPREINTE}}|$empreinte|" -e "s|{{EMPREINTE_FILIGRANE}}|$empreinte_filigrane|" \
    essai/A-ESSAYER.md > "$sortie/A-ESSAYER.md"
if grep -q '{{' "$sortie/A-ESSAYER.md"; then
  echo "version testable : un champ de A-ESSAYER.md n'a pas été rempli" >&2
  exit 1
fi

(cd "$sortie" && sha256sum macos/ccraft windows/ccraft.exe windows/capture-craft.exe \
  linux/ccraft linux/capture-craft > SHA256SUMS)
echo "Version testable : $sortie ($version)"
echo "Empreinte attendue de l'essai : $empreinte"
echo "Empreinte attendue de l'essai filigrané : $empreinte_filigrane"
