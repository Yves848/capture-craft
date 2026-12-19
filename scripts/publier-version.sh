#!/bin/sh
# Publie une version de Capture-Craft (ADR 0015) : dépose ses trois archives et leurs
# empreintes dans le registre de paquets générique du projet, puis crée la release du tag,
# avec les notes du CHANGELOG et un lien par système.
# Usage : sh scripts/publier-version.sh [--essai] PREPARATION PAQUETS
#
# Lancé par le job `publier` du pipeline d'un tag, après les trois constructions. Demande
# les variables du pipeline : CI_COMMIT_TAG, CI_JOB_TOKEN, CI_API_V4_URL, CI_PROJECT_ID,
# CI_PROJECT_URL. Le jeton du job suffit : aucun secret à confier au projet.
#
# Refuse : un tag qui n'est pas celui de la version préparée ; une archive absente ; une
# release déjà publiée pour ce tag — une release publiée ne se remplace pas, on publie la
# version suivante. Après coup, échoue si les archives ne se téléchargent pas sans compte :
# la release existe alors, mais personne d'autre que les membres ne peut s'en servir.
#
# `--essai` n'envoie rien : il vérifie ce qui est là et écrit dans PAQUETS/release.json la
# requête qui créerait la release. Le pipeline de chaque demande de fusion le rejoue.
set -eu

essai=0
if [ "${1:-}" = --essai ]; then
  essai=1
  shift
fi
usage="usage : sh scripts/publier-version.sh [--essai] PREPARATION PAQUETS"
prep=$(cd "${1:?$usage}" && pwd)
paquets=$(cd "${2:?$usage}" && pwd)

refuser() { echo "publier : $1" >&2; exit 1; }

for outil in curl python3 sha256sum; do
  command -v "$outil" >/dev/null 2>&1 || { echo "publier : $outil introuvable" >&2; exit 2; }
done
version=$(cat "$prep/version")
tag=v$version

# Le nom de chaque archive, et ce que le lien en dit. Le chemin du lien ne porte pas la
# version : /-/releases/permalink/latest/downloads/<chemin> mène toujours à la dernière.
archives="capture-craft-$version-macos-arm64.zip|capture-craft-macos-arm64.zip|macOS 14 ou plus récent, Mac à puce Apple
capture-craft-$version-windows-x86_64.zip|capture-craft-windows-x86_64.zip|Windows 11, processeur Intel ou AMD
capture-craft-$version-linux-x86_64.tar.gz|capture-craft-linux-x86_64.tar.gz|Linux x86_64, la capture demande Hyprland"
fichiers=$(printf '%s\n' "$archives" | cut -d'|' -f1)

if [ "$essai" = 1 ]; then
  api=${CI_API_V4_URL:-https://gitlab.yg-devworks.com/api/v4}/projects/${CI_PROJECT_ID:-yves%2Fcapture-craft}
  presents=""
  for f in $fichiers; do
    if [ -f "$paquets/$f" ]; then presents="$presents $f"; else echo "essai : $f absente"; fi
  done
else
  [ "${CI_COMMIT_TAG:-}" = "$tag" ] \
    || refuser "le pipeline est celui de « ${CI_COMMIT_TAG:-aucun tag} », la version préparée est $tag"
  for variable in CI_JOB_TOKEN CI_API_V4_URL CI_PROJECT_ID CI_PROJECT_URL; do
    eval "[ -n \"\${$variable:-}\" ]" || refuser "$variable n'est pas définie : ce script tourne dans le pipeline d'un tag"
  done
  api=$CI_API_V4_URL/projects/$CI_PROJECT_ID
  for f in $fichiers; do
    [ -f "$paquets/$f" ] || refuser "archive absente : $f"
  done
  presents=$fichiers

  # Avant de rien déposer : une release publiée ne se remplace pas.
  code=$(curl -sS -o /dev/null -w '%{http_code}' --header "JOB-TOKEN: $CI_JOB_TOKEN" "$api/releases/$tag")
  case "$code" in
    404) ;;
    200) refuser "la release $tag existe déjà : elle ne se remplace pas, publie la version suivante" ;;
    *) refuser "état de la release $tag illisible (HTTP $code)" ;;
  esac
fi
registre=$api/packages/generic/capture-craft/$version

if [ -n "$presents" ]; then
  # shellcheck disable=SC2086 # la liste des archives, des noms sans espace
  (cd "$paquets" && sha256sum $presents > SHA256SUMS)
else
  : > "$paquets/SHA256SUMS"
fi

if [ "$essai" = 0 ]; then
  for f in $fichiers SHA256SUMS; do
    curl --fail-with-body -sS --header "JOB-TOKEN: $CI_JOB_TOKEN" \
      --upload-file "$paquets/$f" "$registre/$f" > /dev/null
    echo "Déposé : $registre/$f"
  done
fi

# La requête de la release, écrite par python3 : les notes passent telles quelles en JSON.
# Le programme est entre apostrophes pour le shell : une apostrophe de son texte s'y écrit
# \x27, sinon le shell coupe le programme et `publier` échoue.
printf '%s\n' "$archives" | python3 -c '
import json, sys
version, tag, registre, notes, sommes, sortie, signature_windows = sys.argv[1:8]
liens = []
for ligne in sys.stdin.read().splitlines():
    fichier, chemin, systeme = ligne.split("|")
    liens.append({
        "name": f"{systeme} — {fichier}",
        "url": f"{registre}/{fichier}",
        "direct_asset_path": f"/{chemin}",
        "link_type": "package",
    })
liens.append({
    "name": "Empreintes SHA-256 — SHA256SUMS",
    "url": f"{registre}/SHA256SUMS",
    "direct_asset_path": "/SHA256SUMS",
    "link_type": "other",
})
corps = open(notes, encoding="utf-8").read().strip()
empreintes = open(sommes, encoding="utf-8").read().strip()
# Ce que la release dit des exécutables Windows suit ce que paquets.sh en a fait (ADR 0052).
if signature_windows == "signee":
    windows = (
        "les exécutables Windows sont signés au nom d\x27Yves Godart. Tant que Microsoft "
        "connaît peu cet éditeur, Windows peut encore avertir au premier lancement."
    )
elif signature_windows == "non-signee":
    windows = (
        "les exécutables Windows de cette version ne sont pas signés : Windows avertit au "
        "premier lancement, et le `LISEZMOI.txt` dit comment passer outre."
    )
else:
    sys.exit(f"publier : signature-windows « {signature_windows} », attendu signee ou non-signee")
corps += (
    "\n\n### Installer\n\n"
    "Chaque archive porte un `LISEZMOI.txt` : comment lancer Capture-Craft sur son système, "
    "et les deux réglages à faire une fois. Capture-Craft pour macOS est signé et notarisé "
    "par Apple ; " + windows + "\n\n"
    "### Empreintes SHA-256\n\n```\n" + empreintes + "\n```\n"
)
json.dump({
    "tag_name": tag,
    "name": f"Capture-Craft {version}",
    "description": corps,
    "assets": {"links": liens},
}, open(sortie, "w", encoding="utf-8"), ensure_ascii=False, indent=2)
' "$version" "$tag" "$registre" "$prep/notes.md" "$paquets/SHA256SUMS" "$paquets/release.json" \
  "$(cat "$prep/signature-windows" 2>/dev/null || true)"

if [ "$essai" = 1 ]; then
  echo "Essai : la requête de la release $tag est dans $paquets/release.json ; rien n'a été envoyé"
  exit 0
fi

curl --fail-with-body -sS --header "JOB-TOKEN: $CI_JOB_TOKEN" \
  --header "Content-Type: application/json" --data-binary "@$paquets/release.json" \
  "$api/releases" > /dev/null
echo "Release publiée : $CI_PROJECT_URL/-/releases/$tag"

# Ce que voit quelqu'un sans compte : la décision est que la version est publique (ADR 0015).
for f in $fichiers; do
  code=$(curl -sS -o /dev/null -w '%{http_code}' --range 0-0 "$registre/$f")
  case "$code" in
    200|206) ;;
    *) refuser "$f ne se télécharge pas sans compte (HTTP $code) : la release existe, mais seuls les membres du projet peuvent s'en servir" ;;
  esac
done
echo "Les trois archives se téléchargent sans compte."
