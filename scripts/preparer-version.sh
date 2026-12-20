#!/bin/sh
# Prépare la publication d'une version de Capture-Craft (ADR 0015), avant toute
# construction : ce qui se refuse ici ne doit occuper ni le runner du P720 ni le Mac.
#
# Usage : sh scripts/preparer-version.sh vX.Y.Z DOSSIER
#         sh scripts/preparer-version.sh --essai DOSSIER
#
# Avec un tag, refuse :
#   - un tag qui n'est pas exactement vX.Y.Z ;
#   - une version qui n'est pas celle de Cargo.toml — l'application porte celle-ci ;
#   - un commit qui n'est pas sur `main` : on ne publie que ce qui a été fusionné ;
#   - un CHANGELOG.md sans section `## [X.Y.Z]`, ou une section vide.
# `--essai` fait la même chose à blanc, avec la version de Cargo.toml : c'est ce que le
# pipeline de chaque demande de fusion rejoue, pour que la publication ne casse pas en
# silence entre deux versions. Il lit la section `## [Non publié]` quand elle a du contenu,
# sinon celle de la version de Cargo.toml — la demande de fusion d'une version vide la
# première et nomme la seconde, que son tag lira.
#
# Écrit dans DOSSIER : `version` (X.Y.Z), `marque` (ce que `capture-craft --version` doit
# écrire : `capture-craft X.Y.Z` pour un tag, suivi de ` essai` à blanc — la marque de
# publication, sans laquelle une version ne se met pas à jour, ADR 0026), `notes.md` (la
# section du CHANGELOG, corps de la release), `LICENCES-TIERCES.txt` (les licences des
# composants embarqués, joint à chaque archive) et `signature-windows` (`signee`, ou
# `non-signee` quand distribution/windows-sans-signature nomme cette version — ADR 0052 ;
# il refuse ce fichier s'il en nomme une autre, au tag comme à blanc). Demande : cargo, cargo-about (`cargo install --locked --features cli cargo-about`).
set -eu

usage="usage : sh scripts/preparer-version.sh (vX.Y.Z | --essai) DOSSIER"
mode=${1:?$usage}
sortie=${2:?$usage}
racine=$(cd "$(dirname "$0")/.." && pwd)
cd "$racine"

refuser() { echo "préparer la version : $1" >&2; exit 1; }

for outil in cargo cargo-about git; do
  command -v "$outil" >/dev/null 2>&1 || { echo "préparer la version : $outil introuvable" >&2; exit 2; }
done

# La version de l'espace de travail : la première ligne `version = "…"` de Cargo.toml, celle
# de [workspace.package].
version=$(sed -n '/^\[workspace\.package\]/,/^\[/ s/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
printf '%s\n' "$version" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+' \
  || refuser "version de Cargo.toml illisible : « $version »"

case "$mode" in
  --essai)
    section="Non publié"
    marque="capture-craft $version essai"
    ;;
  v*)
    printf '%s\n' "$mode" | grep -Eqx 'v[0-9]+\.[0-9]+\.[0-9]+' \
      || refuser "tag « $mode » : une version publiée s'écrit vX.Y.Z"
    [ "${mode#v}" = "$version" ] \
      || refuser "tag $mode, mais Cargo.toml dit $version : changer la version dans Cargo.toml, par une demande de fusion, avant de poser le tag"
    # Le commit du tag doit être sur main. Le clone du pipeline est complet (GIT_DEPTH 0) ;
    # main y est relue depuis origin.
    git fetch --quiet origin "+refs/heads/main:refs/remotes/origin/main" \
      || refuser "main illisible sur origin"
    git merge-base --is-ancestor HEAD origin/main \
      || refuser "le commit $(git rev-parse --short HEAD) du tag $mode n'est pas sur main : on ne publie que ce qui est fusionné"
    section=$version
    marque="capture-craft $version"
    ;;
  *)
    echo "$usage" >&2
    exit 2
    ;;
esac

# La signature des exécutables Windows (ADR 0052). Elle est due, sauf si
# distribution/windows-sans-signature nomme cette version : une exception lue dans le dépôt,
# pas dans l'environnement, et qui ne vaut que pour sa version. Restée en place, elle fait
# échouer dès sa demande de fusion la version suivante, qui doit la retirer ou la renouveler.
declaration=distribution/windows-sans-signature
if [ -f "$declaration" ]; then
  declaree=$(grep -v '^[[:space:]]*#' "$declaration" | tr -d '[:space:]')
  [ "$declaree" = "$version" ] \
    || refuser "$declaration déclare « $declaree » sans signature Windows, et la version est $version : la déclaration ne vaut que pour sa version — la retirer pour signer, ou la renouveler par la demande de fusion de la version (ADR 0052)"
  signature_windows=non-signee
  echo "Exécutables Windows : NON signés, comme le déclare $declaration (ADR 0052)"
else
  signature_windows=signee
fi

mkdir -p "$sortie"

# La section du CHANGELOG : de `## [titre]` à la section suivante, sans les lignes vides
# du début et de la fin.
extraire() {
  awk -v titre="## [$1]" '
    index($0, titre) == 1 { dedans = 1; next }
    dedans && /^## \[/ { exit }
    dedans { print }
  ' CHANGELOG.md | sed -e '/./,$!d' | awk '
    /^[[:space:]]*$/ { vides = vides $0 "\n"; next }
    { printf "%s%s\n", vides, $0; vides = "" }
  ' > "$sortie/notes.md"
  grep -q '[^[:space:]]' "$sortie/notes.md"
}
if ! extraire "$section"; then
  [ "$mode" = --essai ] \
    || refuser "CHANGELOG.md n'a pas de section « ## [$section] », ou elle est vide : ses notes sont le corps de la release"
  # À blanc, une section « Non publié » vide n'est pas une faute : la version vient d'être
  # nommée, ou rien n'a changé depuis. On se rabat sur la section de la version.
  section=$version
  extraire "$section" \
    || refuser "CHANGELOG.md n'a de contenu ni sous « ## [Non publié] » ni sous « ## [$version] » : l'une des deux sera le corps de la prochaine release"
fi
echo "Notes de la version : section « ## [$section] » du CHANGELOG"

# Les licences des composants tiers. `--fail` : une licence qui ne se lit pas, ou qui n'est
# pas dans distribution/about.toml, arrête tout plutôt que de manquer à la liste.
cargo fetch --locked --quiet
cargo about generate --workspace --locked --offline --fail -c distribution/about.toml \
  -o "$sortie/LICENCES-TIERCES.txt" distribution/licences-tierces.hbs
# La police Inter est dans le cœur, un paquet du projet que cargo-about ne liste pas
# (ADR 0006) : sa licence suit, avec sa mention.
{
  printf '\n================================================================================\n'
  printf 'SIL Open Font License 1.1 (OFL-1.1) — la police Inter\n'
  printf '================================================================================\n\n'
  printf 'Employée par :\n  - Inter 4.1, Regular et Bold, embarquée dans Capture-Craft — https://rsms.me/inter/\n\n'
  cat coeur/polices/OFL.txt
} >> "$sortie/LICENCES-TIERCES.txt"
# Les icônes au trait sont des images de l'application (ADR 0067) : leurs licences suivent aussi.
icones_de() { # nom, emploi, fichier de licence
  printf '\n================================================================================\n'
  printf 'MIT License (MIT) — %s\n' "$1"
  printf '================================================================================\n\n'
  printf 'Employée par :\n  - %s\n\n' "$2"
  cat "app/icones/trait/$3"
}
{
  icones_de 'les icônes Fluent UI System Icons' \
    'Fluent UI System Icons 1.1.348, redessinées en masques — https://github.com/microsoft/fluentui-system-icons' \
    LICENCE-FLUENT.txt
  icones_de "l'icône du tampon, de Phosphor" \
    'Phosphor 2.1.1, redessinée en masque — https://phosphoricons.com' \
    LICENCE-PHOSPHOR.txt
} >> "$sortie/LICENCES-TIERCES.txt"

printf '%s\n' "$version" > "$sortie/version"
printf '%s\n' "$marque" > "$sortie/marque"
printf '%s\n' "$signature_windows" > "$sortie/signature-windows"
echo "Version $version préparée dans $sortie ($(grep -c . "$sortie/notes.md") lignes de notes)"
