#!/usr/bin/env bash
# Met le site de Capture-Craft en ligne : https://capture-craft.yg-devworks.com/, servi par le
# Caddy du homelab, comme le site de Lineside (ADR 0016).
#
#   cp site/deploy/deploy.env.example site/deploy/deploy.env    # puis y écrire SITE_HOST
#   bash site/deploy/mise-en-ligne.sh                           # NODE=… pour un autre node
#
# Repris du script de Lineside, qui en a payé les leçons :
#   — une release datée et un lien « current » : ce qui est en ligne reste servi pendant la
#     copie, et revenir en arrière est un lien à refaire, pas une publication à relancer ;
#   — une empreinte du contenu dans l'URL du CSS, du JS et de l'image de partage, que les
#     messageries gardent des semaines sous la même adresse ; posée sur la copie publiée, jamais
#     dans le dépôt ;
#   — le refus de partir quand le domaine ne résout pas, ou quand site/ n'est pas commité ;
#   — le bloc Caddy entre deux lignes repères, réécrit à chaque publication : écrit seulement
#     s'il manque, un en-tête changé plus tard ne partirait jamais, sans erreur ;
#   — le Caddyfile sauvegardé, et restauré si Caddy le refuse.
# Et les règles du proxy (/etc/caddy/POLITIQUE-SAUVEGARDES.md, YGD-57) :
#   — la sauvegarde passe par caddy-backup, dans /var/backups/caddy ; jamais de copie dans
#     /etc/caddy, que le groupe caddy lit, avec les empreintes basicauth des voisins ;
#   — aucun extrait de configuration dans /tmp : le travail se fait dans /dev/shm, dans un
#     dossier 0700 effacé au shred ;
#   — la nouvelle configuration est validée sur sa copie, avant d'écrire celle en service.
# La politique de sécurité est celle de site/servir.mjs, mot pour mot : une page qui l'enfreint
# casse dès l'aperçu local. site/test/ vérifie que les deux disent la même chose.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
SITE_SRC="$(cd -- "$SCRIPT_DIR/.." && pwd)"
DEPOT="$(cd -- "$SITE_SRC/.." && pwd)"
ENV_FILE="$SCRIPT_DIR/deploy.env"
NODE="${NODE:-node}"

if [ ! -f "$ENV_FILE" ]; then
  cat >&2 <<'AVIS'
site/deploy/deploy.env manque : rien n'est publié. Le créer depuis son modèle, puis y écrire
SITE_HOST, la cible SSH de l'hôte Caddy :

  cp site/deploy/deploy.env.example site/deploy/deploy.env
AVIS
  exit 1
fi
# shellcheck source=/dev/null
. "$ENV_FILE"
HOTE="${SITE_HOST:?SITE_HOST est vide dans site/deploy/deploy.env}"
DOMAINE="${SITE_DOMAIN:-capture-craft.yg-devworks.com}"
RACINE="/var/www/capture-craft"
GARDER=5
# Sans agent qui la tienne, ssh ne propose que ses clés par défaut, que le proxy du homelab
# refuse : SITE_SSH_KEY nomme celle qu'il accepte, et elle seule est présentée.
CLE="${SITE_SSH_KEY:-}"
if [ -n "$CLE" ] && { [ ! -f "$CLE" ] || [ ! -r "$CLE" ]; }; then
  echo "SITE_SSH_KEY ne nomme pas un fichier lisible ($CLE) : rien n'est publié." >&2
  exit 1
fi

# Le domaine doit exister avant qu'on publie. Sans enregistrement DNS, tout se passe bien
# jusqu'au bout, puis le certificat ne s'obtient pas et la vérification échoue sur un message
# qui parle de HTTPS et non du nom manquant. yg-devworks.com n'a pas de joker.
resout() {
  command -v dig >/dev/null 2>&1 && [ -n "$(dig +short "$1" 2>/dev/null)" ] && return 0
  command -v host >/dev/null 2>&1 && host "$1" >/dev/null 2>&1 && return 0
  return 1
}
if ! resout "$DOMAINE"; then
  echo "$DOMAINE ne résout pas : rien n'est publié. Poser son enregistrement DNS d'abord." >&2
  exit 1
fi

# Ce qui part en ligne doit être un commit : un fichier non commité de site/ partirait sans
# trace, et la version en ligne ne se retrouverait plus dans l'historique.
if [ -n "$(git -C "$DEPOT" status --porcelain -- site)" ]; then
  git -C "$DEPOT" status --short -- site >&2
  echo "site/ a des modifications non commitées : rien n'est publié." >&2
  exit 1
fi

RELEASE="$(date -u +%Y%m%d%H%M%S)"
WORK_DIR="$(mktemp -d)"
# Les sockets Unix tiennent en 104 octets sur macOS, et TMPDIR y vit sous un long
# /var/folders : les sockets de multiplexage restent sous /tmp.
CONTROL_DIR="$(mktemp -d /tmp/site-ssh.XXXXXX)"
chmod 700 "$CONTROL_DIR"
trap 'rm -rf "$WORK_DIR" "$CONTROL_DIR"' EXIT
ARCHIVE="$WORK_DIR/site.tar.gz"
SSH_OPTIONS=(
  -o StrictHostKeyChecking=accept-new
  -o ControlMaster=auto
  -o ControlPersist=60
  -o "ControlPath=$CONTROL_DIR/%C"
)
[ -z "$CLE" ] || SSH_OPTIONS+=(-i "$CLE" -o IdentitiesOnly=yes)

echo "Contrôles avant publication…"
"$NODE" --test "$SITE_SRC/test/" >"$WORK_DIR/controles.txt" 2>&1 || {
  cat "$WORK_DIR/controles.txt" >&2
  echo "Un contrôle du site échoue : rien n'est publié." >&2
  exit 1
}

# --- La copie publiée, et ses empreintes ------------------------------------------------
empreinte() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -c1-8; else shasum -a 256 "$1" | cut -c1-8; fi
}

PUBLIE="$WORK_DIR/site"
"$NODE" --input-type=module -e '
  const [racine, sortie] = process.argv.slice(1);
  const { ecrire } = await import(racine + "/construire.mjs");
  ecrire(sortie, racine);
' "$SITE_SRC" "$PUBLIE"

for rel in site.css site.js mode.js guide.js images/partage-fr.jpg images/partage-en.jpg; do
  v="$(empreinte "$PUBLIE/actifs/$rel")"
  motif="$(printf '%s' "actifs/$rel" | sed 's/[.]/[.]/g')"
  echo "Empreinte : $rel?v=$v"
  # Pas de `sed -i` : il exige un argument sur BSD et le refuse sur GNU.
  find "$PUBLIE" -name '*.html' -type f | while IFS= read -r page; do
    sed -e "s|$motif\"|actifs/$rel?v=$v\"|g" "$page" >"$page.tmp"
    mv "$page.tmp" "$page"
  done
done
# Une page qui ne citerait plus sa feuille ni son script partirait sans style.
for page in index.html fr/index.html en/index.html 404.html; do
  grep -q 'site\.css?v=' "$PUBLIE/$page" || {
    echo "L'empreinte ne s'est pas posée dans $page : rien n'est publié." >&2
    exit 1
  }
done
grep -q 'site\.js?v=' "$PUBLIE/fr/index.html" || {
  echo "L'empreinte du script ne s'est pas posée dans fr/index.html : rien n'est publié." >&2
  exit 1
}

# --- La version proposée se télécharge -------------------------------------------------
# Les contrôles disent que les liens visent la version de site.json, sous les noms que la
# publication donne aux archives ; seul le réseau dit que cette release existe. Une version
# portée dans site.json avant la fin du pipeline de son tag publierait des boutons morts.
liens_release="$(grep -rhoE 'href="https://[^"]*/-/releases/[^"]*"' "$PUBLIE" | sed -e 's/^href="//' -e 's/"$//' | sort -u)"
[ -n "$liens_release" ] || {
  echo "Aucun lien vers une release dans le site : rien n'est publié." >&2
  exit 1
}
while IFS= read -r lien; do
  # Un seul octet : le lien est essayé sans télécharger l'archive.
  curl --fail --silent --show-error --location --range 0-0 --output /dev/null "$lien" || {
    echo "$lien ne répond pas : rien n'est publié." >&2
    exit 1
  }
done <<<"$liens_release"
echo "Liens de la release : $(printf '%s\n' "$liens_release" | wc -l | tr -d ' ') essayés."

tar -czf "$ARCHIVE" -C "$PUBLIE" .

echo "Publication sur ${HOTE}…"
scp "${SSH_OPTIONS[@]}" "$ARCHIVE" "${HOTE}:/root/capture-craft-site.tar.gz"

ssh "${SSH_OPTIONS[@]}" "${HOTE}" bash -s -- "$RELEASE" "$RACINE" "$DOMAINE" "$GARDER" <<'DISTANT'
set -euo pipefail
release="$1"; racine="$2"; domaine="$3"; garder="$4"
cible="$racine/releases/$release"
# Le dossier de travail : mktemp -d le crée en 0700, et tout y est effacé au shred en sortant.
travail="$(mktemp -d /dev/shm/capture-craft.XXXXXX)"
nettoyer() {
  find "$travail" -type f -exec shred -u {} + 2>/dev/null || true
  rm -rf "$travail" /root/capture-craft-site.tar.gz
}
trap nettoyer EXIT

install -d -m 0755 "$cible"
tar -xzf /root/capture-craft-site.tar.gz -C "$cible"
find "$cible" -type d -exec chmod 0755 {} +
find "$cible" -type f -exec chmod 0644 {} +

# La bascule est un renommage : personne ne voit un site à moitié copié, ni un lien absent.
ln -sfn "$cible" "$racine/current.neuf"
mv -Tf "$racine/current.neuf" "$racine/current"

# Quelques releases suffisent : de quoi revenir en arrière sans laisser le disque enfler.
ls -1dt "$racine"/releases/* | tail -n +"$((garder + 1))" | xargs -r rm -rf

caddyfile=/etc/caddy/Caddyfile
neuf="$travail/Caddyfile"

# --- La réécriture du bloc, rejouée telle quelle par site/test/ ---
# Elle lit le Caddyfile en service et écrit sa copie de travail, $neuf : elle ne touche jamais
# au fichier en service, qui n'est réécrit qu'une fois la copie validée.
debut="# >>> $domaine — écrit par site/deploy/mise-en-ligne.sh de Capture-Craft"
fin="# <<< $domaine"
if [ "$(grep -cxF -- "$debut" "$caddyfile" || true)" -gt 1 ]; then
  echo "Le bloc de $domaine paraît plusieurs fois dans $caddyfile : rien n'est modifié." >&2
  exit 1
fi
# L'ancien bloc part avec les lignes vides qui le précèdent : sans quoi chaque publication
# laisserait une ligne vide de plus dans un Caddyfile que d'autres sites partagent.
awk -v d="$debut" -v f="$fin" '
  $0 == d { skip = 1; vides = 0 }
  !skip { if ($0 == "") vides++; else { for (; vides > 0; vides--) print ""; print } }
  $0 == f { skip = 0 }
  END { for (; vides > 0; vides--) print ""; if (skip) exit 1 }' "$caddyfile" >"$neuf" || {
  # Sans son repère de fin, tout ce qui suit le début serait pris pour le bloc et effacé :
  # les sites voisins disparaîtraient d'un Caddyfile que Caddy jugerait encore valide.
  rm -f "$neuf"
  echo "Le repère de fin du bloc de $domaine manque dans $caddyfile : rien n'est modifié." >&2
  exit 1
}
cat >>"$neuf" <<BLOC

$debut
$domaine {
	# Visites comptées et pages annoncées aux moteurs (dépôt referencement). Fichier absent : Caddy avertit, sans plus.
	import /etc/caddy/partages/referencement-*.caddy
	root * $racine/current
	file_server
	encode zstd gzip
	header {
		Content-Security-Policy "default-src 'self'; img-src 'self' data:; base-uri 'self'; form-action 'none'; frame-ancestors 'none'"
		X-Content-Type-Options "nosniff"
		Referrer-Policy "strict-origin-when-cross-origin"
		Cache-Control "no-cache"
	}
	handle_errors {
		rewrite * /404.html
		file_server
	}
}
$fin
BLOC
# --- Fin de la réécriture ---

# La copie d'abord : refusée, le Caddyfile en service n'a pas bougé, les voisins continuent.
if ! caddy validate --config "$neuf" --adapter caddyfile >"$travail/validation.txt" 2>&1; then
  cat "$travail/validation.txt" >&2
  echo "Configuration Caddy invalide : le Caddyfile en service n'est pas modifié." >&2
  exit 1
fi
# La sauvegarde, par l'outil du proxy. Il refuse (code 1) tant qu'une copie traîne dans
# /etc/caddy : on s'arrête alors, sans rien modifier, plutôt que de passer outre.
if ! sortie="$(caddy-backup capture-craft 2>&1)"; then
  printf '%s\n' "$sortie" >&2
  echo "caddy-backup refuse : le Caddyfile en service n'est pas modifié." >&2
  exit 1
fi
sauvegarde="$(printf '%s\n' "$sortie" | sed -n 's/^copie: //p')"
if [ ! -f "$sauvegarde" ]; then
  printf '%s\n' "$sortie" >&2
  echo "caddy-backup n'a pas dit où est sa copie : le Caddyfile en service n'est pas modifié." >&2
  exit 1
fi
# Réécrit en place : le Caddyfile garde son propriétaire et son mode (0640 root:caddy), qu'un
# `mv` remplacerait par ceux de la copie de travail.
cat "$neuf" >"$caddyfile"
if ! systemctl reload caddy; then
  cat "$sauvegarde" >"$caddyfile"
  systemctl reload caddy || true
  echo "Rechargement de Caddy en échec : Caddyfile restauré depuis $sauvegarde" >&2
  exit 1
fi
DISTANT

echo "Vérification de https://${DOMAINE}/…"
# Le certificat s'obtient et le proxy recharge : on réessaie plutôt que de conclure trop tôt.
curl --fail --silent --show-error --location --retry 12 --retry-delay 5 --retry-all-errors \
  --dump-header "$WORK_DIR/entetes.txt" --output /dev/null "https://${DOMAINE}/fr/"
grep -qi '^content-security-policy:' "$WORK_DIR/entetes.txt" || {
  echo "https://${DOMAINE}/ répond sans sa CSP : le bloc Caddy n'est pas celui de ce script." >&2
  exit 1
}

echo "Le site de Capture-Craft est en ligne : https://${DOMAINE}/ (release ${RELEASE})"
