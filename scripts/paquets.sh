#!/bin/sh
# Emballe les versions Windows et Linux d'une publication (ADR 0015).
# Usage : sh scripts/paquets.sh VERSION_TESTABLE PREPARATION DOSSIER
#
# VERSION_TESTABLE : la sortie de scripts/version-testable.sh. Les exécutables publiés sont
# ceux-là — construits après les tests, l'icône de l'éditeur Windows vérifiée — : la
# publication ne recompile rien. Elle signe ceux de Windows, sur la copie qu'elle archive
# (scripts/signer-windows.sh, ADR 0047) : la version testable reste intacte.
# PREPARATION : la sortie de scripts/preparer-version.sh (version, licences tierces).
#
# Écrit dans DOSSIER capture-craft-X.Y.Z-windows-x86_64.zip et
# capture-craft-X.Y.Z-linux-x86_64.tar.gz : un dossier du même nom, les exécutables, le
# LISEZMOI, les licences ; pour Linux, le fichier .desktop et l'icône aussi. La version macOS
# se fait sur un Mac : scripts/paquet-macos.sh.
# Demande : python3, et ce que demande scripts/signer-windows.sh.
set -eu

usage="usage : sh scripts/paquets.sh VERSION_TESTABLE PREPARATION DOSSIER"
vt=$(cd "${1:?$usage}" && pwd)
prep=$(cd "${2:?$usage}" && pwd)
mkdir -p "${3:?$usage}"
sortie=$(cd "$3" && pwd)
racine=$(cd "$(dirname "$0")/.." && pwd)
cd "$racine"

command -v python3 >/dev/null 2>&1 || { echo "paquets : python3 introuvable" >&2; exit 2; }
version=$(cat "$prep/version")

# La marque de publication (ADR 0026) : publiée sans elle, une version ne se mettrait jamais à
# jour, et rien ne le dirait ; essayée avec elle, elle se remplacerait par la dernière
# publiée. L'exécutable de Linux, qui se lance ici, en répond pour celui de Windows : le
# même script les construit sous la même variable.
marque=$("$vt/linux/capture-craft" --version)
[ "$marque" = "$(cat "$prep/marque")" ] || {
  echo "paquets : capture-craft --version écrit « $marque », la préparation attend « $(cat "$prep/marque") »" >&2
  exit 1
}
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT

windows=capture-craft-$version-windows-x86_64
mkdir "$travail/$windows"
cp "$vt/windows/capture-craft.exe" "$vt/windows/ccraft.exe" "$travail/$windows/"
# La signature, avant le zip, donc avant SHA256SUMS, que publier-version.sh calcule sur
# l'archive (ADR 0047). Le genre vient de la préparation, comme la marque, et pas de
# l'environnement : une version publiée ne part pas non signée parce qu'une variable du
# pipeline manquait. Celle d'une demande de fusion est signée d'un certificat jetable.
case "$(cat "$prep/marque")" in
  *" essai") signature=--essai ;;
  *) signature=--publication ;;
esac
# Une version publiée ne part sans signature que si la préparation l'a lu dans
# distribution/windows-sans-signature, pour cette version (ADR 0052) ; le LISEZMOI et la
# release le disent alors. Tout autre état signe. À blanc, la signature d'essai est toujours
# rejouée : son chemin ne doit pas casser en silence avant la première version signée.
signature_windows=$(cat "$prep/signature-windows" 2>/dev/null || true)
if [ "$signature" = --publication ] && [ "$signature_windows" = non-signee ]; then
  echo "paquets : exécutables Windows de la $version NON signés, comme le déclare distribution/windows-sans-signature (ADR 0052)" >&2
else
  sh scripts/signer-windows.sh "$signature" \
    "$travail/$windows/capture-craft.exe" "$travail/$windows/ccraft.exe"
fi
sh scripts/joindre-documents.sh "$prep" "$travail/$windows"
# Un zip, que l'Explorateur ouvre sans rien installer. L'image du pipeline n'a pas `zip`.
rm -f "$sortie/$windows.zip"
(cd "$travail" && python3 - "$sortie/$windows.zip" "$windows" <<'PY'
import os, sys, zipfile
archive, dossier = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for base, dossiers, fichiers in os.walk(dossier):
        dossiers.sort()
        z.write(base)
        for nom in sorted(fichiers):
            z.write(os.path.join(base, nom))
PY
)

linux=capture-craft-$version-linux-x86_64
mkdir "$travail/$linux"
cp "$vt/linux/capture-craft" "$vt/linux/ccraft" "$travail/$linux/"
chmod 755 "$travail/$linux/capture-craft" "$travail/$linux/ccraft"
# De quoi l'ajouter au lanceur du bureau (ADR 0057) : le LISEZMOI dit où les copier.
cp distribution/capture-craft.desktop app/icone/capture-craft.png "$travail/$linux/"
chmod 644 "$travail/$linux/capture-craft.desktop" "$travail/$linux/capture-craft.png"
sh scripts/joindre-documents.sh "$prep" "$travail/$linux"
tar -C "$travail" --owner=0 --group=0 --numeric-owner -czf "$sortie/$linux.tar.gz" "$linux"

echo "Paquets $version : $sortie/$windows.zip, $sortie/$linux.tar.gz"
