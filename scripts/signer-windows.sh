#!/bin/sh
# Signe les exécutables Windows d'une version (ADR 0047) : une signature Authenticode,
# horodatée, au nom de l'éditeur épinglé ici, vérifiée avant de rendre la main.
# Usage : sh scripts/signer-windows.sh (--essai | --publication) FICHIER.exe...
#
# scripts/paquets.sh l'appelle sur la copie qu'il met dans l'archive Windows, avant le zip.
# La version testable reste telle qu'elle a été construite, et SHA256SUMS, que
# publier-version.sh calcule sur les archives, porte donc les exécutables signés : c'est
# eux que les installations vérifient (ADR 0026).
#
# Chaque fichier signé est relu par osslsigncode. Refusée, une signature :
#   - dont le condensé ne correspond plus au fichier ;
#   - sans horodatage — osslsigncode l'accepte, et elle mourrait avec le certificat, chez
#     chacun et sans un mot : à son expiration, ou trois jours après la signature pour un
#     certificat d'Artifact Signing ;
#   - qui ne remonte pas à la racine épinglée : un certificat d'essai du fournisseur, un
#     profil de confiance privée, un certificat expiré ou révoqué ;
#   - d'un autre éditeur que celui qu'on attend, ou doublée d'une seconde signature.
#
# --publication : le certificat d'Yves, chez le fournisseur de signature, par les variables
#   protégées du pipeline (docs/publier-une-version.md#signer-sous-windows) :
#     SIGNATURE_WINDOWS_MAGASIN   le --storetype de jsign : ESIGNER, TRUSTEDSIGNING…
#     SIGNATURE_WINDOWS_ALIAS     le --alias : le certificat chez le fournisseur
#     SIGNATURE_WINDOWS_ACCES     le --storepass : l'accès au service — secret
#     SIGNATURE_WINDOWS_CLE       le --keypass, si le service en demande un — secret
#     SIGNATURE_WINDOWS_ADRESSE   le --keystore, si le service en demande un
#   Les secrets passent à jsign par leur nom (`env:`), ou par leur fichier quand la variable
#   est de type Fichier (`file:`), jamais sur la ligne de commande. La
#   racine attendue est scripts/signature-windows-racine.pem ; tant qu'elle manque, le
#   script signe, montre la chaîne de la signature, et refuse.
# --essai : un certificat jetable, auto-signé, fait ici et jeté avec le reste, qui est sa
#   propre racine. Tout le chemin sauf le service : le pipeline de chaque demande de fusion
#   le rejoue, pour que la signature ne casse pas en silence entre deux versions.
#
# Demande : java, osslsigncode, openssl ; jsign dans JSIGN_JAR (/opt/jsign/jsign.jar par
# défaut). Le réseau : l'horodatage, et en publication le service de signature.
set -eu

# L'éditeur, tel que l'écrit le nom commun (CN) du certificat. Une version publiée signée
# d'un autre nom est refusée.
EDITEUR_PUBLICATION="Yves Godart"
EDITEUR_ESSAI="Capture-Craft essai, ne pas distribuer"
# Deux autorités d'horodatage, la seconde si la première ne répond pas. Leurs chaînes se
# vérifient par le magasin de certificats du système.
HORODATAGE="http://timestamp.digicert.com,http://timestamp.sectigo.com"
# Ce que Windows montre de la signature, dans l'invite du contrôle de compte notamment.
PROGRAMME="Capture-Craft"
ADRESSE_PROGRAMME="https://capture-craft.yg-devworks.com"

usage="usage : sh scripts/signer-windows.sh (--essai | --publication) FICHIER.exe..."
case "${1:-}" in
  --essai) genre=essai ;;
  --publication) genre=publication ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
shift
[ "$#" -gt 0 ] || { echo "$usage" >&2; exit 2; }
depot=$(cd "$(dirname "$0")/.." && pwd)

refuser() { echo "signer sous Windows : $1" >&2; exit 1; }

for outil in java osslsigncode openssl; do
  command -v "$outil" >/dev/null 2>&1 || { echo "signer sous Windows : $outil introuvable" >&2; exit 2; }
done
jsign=${JSIGN_JAR:-/opt/jsign/jsign.jar}
[ -f "$jsign" ] || { echo "signer sous Windows : jsign introuvable ($jsign) — JSIGN_JAR" >&2; exit 2; }
magasin_systeme=""
for f in /etc/ssl/certs/ca-certificates.crt /etc/pki/tls/certs/ca-bundle.crt; do
  [ -f "$f" ] && { magasin_systeme=$f; break; }
done
[ -n "$magasin_systeme" ] || { echo "signer sous Windows : magasin de certificats du système introuvable" >&2; exit 2; }
for fichier in "$@"; do
  [ -f "$fichier" ] || refuser "$fichier : fichier absent"
done

travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT

if [ "$genre" = essai ]; then
  editeur=$EDITEUR_ESSAI
  # Le mot de passe du magasin jetable : jsign le lit par son nom, comme en publication.
  SIGNATURE_ESSAI_MOT_DE_PASSE=$(od -An -tx1 -N16 /dev/urandom | tr -d ' \n')
  export SIGNATURE_ESSAI_MOT_DE_PASSE
  openssl req -x509 -newkey rsa:3072 -nodes -days 1 -subj "/CN=$EDITEUR_ESSAI" \
    -addext "keyUsage=critical,digitalSignature" -addext "extendedKeyUsage=codeSigning" \
    -keyout "$travail/cle.pem" -out "$travail/racine.pem" 2>/dev/null \
    || refuser "le certificat d'essai ne s'est pas fait"
  openssl pkcs12 -export -name essai -inkey "$travail/cle.pem" -in "$travail/racine.pem" \
    -out "$travail/essai.p12" -passout env:SIGNATURE_ESSAI_MOT_DE_PASSE \
    || refuser "le magasin d'essai ne s'est pas fait"
  racine_attendue=$travail/racine.pem
else
  editeur=$EDITEUR_PUBLICATION
  for variable in SIGNATURE_WINDOWS_MAGASIN SIGNATURE_WINDOWS_ALIAS SIGNATURE_WINDOWS_ACCES; do
    eval "[ -n \"\${$variable:-}\" ]" \
      || refuser "$variable n'est pas définie : une version publiée ne part pas sans signature (docs/publier-une-version.md#signer-sous-windows)"
  done
  racine_attendue=$depot/scripts/signature-windows-racine.pem
  [ -f "$racine_attendue" ] || racine_attendue=""
fi

# Un secret, désigné à jsign par son nom : `env:NOM`, ou `file:chemin` quand la variable est
# de type Fichier dans GitLab — pour une valeur que GitLab refuserait de masquer.
secret() {
  valeur=""
  eval "valeur=\${$1}"
  if [ -f "$valeur" ]; then printf 'file:%s' "$valeur"; else printf 'env:%s' "$1"; fi
}

signer() {
  set -- "$1" --replace --alg SHA-256 --name "$PROGRAMME" --url "$ADRESSE_PROGRAMME" \
    --tsmode RFC3161 --tsaurl "$HORODATAGE" --tsretries 3 --tsretrywait 10
  if [ "$genre" = essai ]; then
    set -- "$@" --storetype PKCS12 --keystore "$travail/essai.p12" --alias essai \
      --storepass "$(secret SIGNATURE_ESSAI_MOT_DE_PASSE)"
  else
    set -- "$@" --storetype "$SIGNATURE_WINDOWS_MAGASIN" --alias "$SIGNATURE_WINDOWS_ALIAS" \
      --storepass "$(secret SIGNATURE_WINDOWS_ACCES)"
    [ -z "${SIGNATURE_WINDOWS_CLE:-}" ] || set -- "$@" --keypass "$(secret SIGNATURE_WINDOWS_CLE)"
    [ -z "${SIGNATURE_WINDOWS_ADRESSE:-}" ] || set -- "$@" --keystore "$SIGNATURE_WINDOWS_ADRESSE"
  fi
  cible=$1
  shift
  java -jar "$jsign" "$@" "$cible"
}

# Le rapport d'osslsigncode, dans $rapport. Son code de sortie ne suffit pas : il accepte une
# signature sans horodatage.
verifier() {
  cible=$1
  rapport=$travail/verification.txt
  nom=$(basename "$cible")
  if [ -z "$racine_attendue" ]; then
    osslsigncode verify -in "$cible" -TSA-CAfile "$magasin_systeme" > "$rapport" 2>&1 || true
    cat "$rapport" >&2
    refuser "$nom est signé, mais aucune racine n'est épinglée dans scripts/signature-windows-racine.pem : la chaîne de la signature est ci-dessus. Prendre sa racine chez le fournisseur, comparer son empreinte, et l'épingler par une demande de fusion"
  fi
  if ! osslsigncode verify -in "$cible" -CAfile "$racine_attendue" \
       -TSA-CAfile "$magasin_systeme" > "$rapport" 2>&1; then
    cat "$rapport" >&2
    refuser "$nom : la signature ne se vérifie pas (rapport ci-dessus)"
  fi
  for ligne in "Signature verification: ok" "Timestamp Server Signature verification: ok" \
               "Number of verified signatures: 1" "Succeeded"; do
    grep -qxF "$ligne" "$rapport" || {
      cat "$rapport" >&2
      case "$ligne" in
        Timestamp*) refuser "$nom : la signature n'est pas horodatée, elle mourrait avec le certificat" ;;
        Number*) refuser "$nom : il faut exactement une signature" ;;
        *) refuser "$nom : osslsigncode ne dit pas « $ligne »" ;;
      esac
    }
  done
  signataire=$(awk '/^Signer.s certificate:/ { dedans = 1 } dedans && /Subject:/ { print; exit }' "$rapport" \
    | sed -n 's|.*/CN=\([^/]*\).*|\1|p')
  [ "$signataire" = "$editeur" ] || {
    cat "$rapport" >&2
    refuser "$nom est signé par « ${signataire:-illisible} », l'éditeur attendu est « $editeur »"
  }
}

for fichier in "$@"; do
  signer "$fichier" || refuser "$(basename "$fichier") : jsign n'a pas signé"
  verifier "$fichier"
  echo "Signé ($genre) : $(basename "$fichier"), par « $signataire », horodaté"
done
