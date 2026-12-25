#!/bin/sh
# Contrôle du projet. Ce fichier est le juge : gproj et les agents ne regardent que lui.
#
# Le profil « libre » ne connaît pas l'architecture du projet — c'est tout son objet. Il
# vérifie donc ce qui est vrai de n'importe quel projet, et laisse la place où ajouter les
# contrôles réels : compilation, tests, analyse. Tant que rien n'y est ajouté, ce script
# le dit à chaque exécution plutôt que de laisser croire que le projet est vérifié.
set -eu

echecs=$(mktemp)
trap 'rm -f "$echecs"' EXIT

signaler() { printf '%s\n' "$1" >> "$echecs"; }

for fichier in README.md AGENTS.md docs/specification.md; do
  [ -f "$fichier" ] || signaler "fichier obligatoire absent : $fichier"
done
[ -s docs/specification.md ] || signaler "docs/specification.md est vide"

# --- Contrôles propres au projet -------------------------------------------------
# Liens internes des documents Markdown. Tant que le projet n'est fait que de documents
# qui se citent (analyses, synthèse, proposition, ADR), un lien relatif vers un fichier
# renommé ou jamais écrit est la seule chose qui puisse y casser — et elle casse sans bruit.
# Portée : l'existence du fichier visé. L'ancre (#titre) n'est pas vérifiée, les liens
# externes non plus ; les blocs de code et le code en ligne sont ignorés.
# Le journal privé ignoré par Git contient les demandes brutes (liens GitLab
# et chemins relatifs à la racine). Il ne fait pas partie de la documentation.
find . \( -path ./.git -o -path ./target -o -path ./docs/historique \) -prune -o \
  -type f -name '*.md' -print | while IFS= read -r doc; do
  dossier=$(dirname "$doc")
  awk '/^[[:space:]]*```/ { bloc = !bloc; next } !bloc' "$doc" \
    | sed 's/`[^`]*`//g' \
    | { grep -o '\]([^)]*)' || true; } \
    | sed 's/^](//; s/)$//' \
    | while IFS= read -r cible; do
        case "$cible" in
          ''|'#'*|http://*|https://*|mailto:*) continue ;;
        esac
        chemin=${cible%%#*}
        chemin=${chemin%% *}
        [ -e "$dossier/$chemin" ] || signaler "lien cassé dans ${doc#./} : $cible"
      done
done

# Les polices embarquées — ADR 0006. Une police n'est pas une dépendance Rust : `cargo tree`
# ne la voit pas, le contrôle des licences plus bas non plus. Chaque fichier de police du
# dépôt doit donc être listé dans un `licences.txt` posé à côté de lui — nom du fichier,
# licence, fichier qui en porte le texte —, sous une licence admise, avec ce texte présent.
# Sont admises les licences qui laissent embarquer la police dans un logiciel sous MIT ou
# Apache-2.0 sans s'étendre à lui (ADR 0003).
polices_admises=" OFL-1.1 MIT Apache-2.0 "
find . \( -path ./.git -o -path ./target \) -prune -o -type f \
     \( -iname '*.ttf' -o -iname '*.otf' -o -iname '*.ttc' -o -iname '*.woff' -o -iname '*.woff2' \) \
     -print | while IFS= read -r police; do
  dossier=$(dirname "$police")
  manifeste="$dossier/licences.txt"
  if [ ! -f "$manifeste" ]; then
    signaler "police sans licences.txt à côté d’elle : ${police#./}"
    continue
  fi
  ligne=$(awk -v nom="$(basename "$police")" '$1 == nom { print; exit }' "$manifeste")
  if [ -z "$ligne" ]; then
    signaler "police absente de ${manifeste#./} : ${police#./}"
    continue
  fi
  licence=$(printf '%s\n' "$ligne" | awk '{ print $2 }')
  texte=$(printf '%s\n' "$ligne" | awk '{ print $3 }')
  case "$polices_admises" in
    *" $licence "*) ;;
    *) signaler "police sous une licence non admise : ${police#./} — ${licence:-aucune}"; continue ;;
  esac
  if [ -z "$texte" ] || [ ! -f "$dossier/$texte" ]; then
    signaler "texte de la licence introuvable pour ${police#./} : ${texte:-non nommé}"
  elif [ "$licence" = OFL-1.1 ] && ! grep -q 'SIL OPEN FONT LICENSE Version 1.1' "$dossier/$texte"; then
    signaler "${dossier#./}/$texte n’est pas le texte de l’OFL 1.1, que déclare ${police#./}"
  fi
done

# Le code : l'espace de travail de l'outil, à la racine (Cargo.toml). Trois contrôles.
#
# 1. Les tests, sur la machine où tourne ce script.
# 2. Le contrôle de types pour Windows et pour macOS, tests compris. C'est ce qui tient lieu
#    de compilation pour les deux systèmes où l'outil doit tourner et où ce script ne
#    tourne pas. Une cible Rust absente de la machine n'est pas un échec, mais elle est
#    nommée en fin de contrôle : un contrôle sauté ne doit pas passer pour un contrôle réussi.
# 3. Les licences de l'arbre de dépendances, pour les trois systèmes, dépendances de test
#    comprises — la garde de l'ADR 0003. Une licence copyleft n'est admise que dans une
#    alternative simple qui offre aussi une licence permissive. Seuls les paquets du projet
#    sont exemptés, par leur nom : une dépendance locale venue d'ailleurs est contrôlée.
cibles_sautees=""
installees=$(rustup target list --installed 2>/dev/null || true)
journal=$(mktemp)
diagnostics=$(mktemp)
trap 'rm -f "$echecs" "$journal" "$diagnostics"' EXIT

en_echec() {
  signaler "$1"
  sed 's/^/    /' "$journal" | tail -n 25 >> "$echecs"
}

controler_rust() {
  dossier=$1
  nom=$2

  (cd "$dossier" && cargo test --workspace --locked --quiet --no-fail-fast) > "$journal" 2>&1 \
    || en_echec "$nom : tests en échec"

  for cible in x86_64-pc-windows-msvc aarch64-apple-darwin; do
    if printf '%s\n' "$installees" | grep -qx "$cible"; then
      (cd "$dossier" && cargo check --workspace --all-targets --locked --quiet --target "$cible") \
        > "$journal" 2>&1 || en_echec "$nom : contrôle de types en échec pour $cible"
    else
      case " $cibles_sautees " in *" $cible "*) ;; *) cibles_sautees="$cibles_sautees $cible" ;; esac
    fi
  done

  for cible in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-apple-darwin; do
    if (cd "$dossier" && cargo tree --workspace --locked --target "$cible" --prefix none \
          --format '{p}|{l}') > "$journal" 2> "$diagnostics"; then
      # Seule la sortie standard contient des paquets. Une attente du verrou
      # Cargo pendant une autre construction arrive sur la sortie d'erreur.
      sed 's/ (\*)$//' "$journal" | sort -u | awk -F'|' '
        $1 ~ /^(ccraft|ccraft-coeur|ccraft-app) v/ { next }
        $1 == "" { next }
        $2 == "" { print "licence non déclarée : " $1; next }
        $2 ~ /GPL/ {
          alternative_simple = ($2 ~ / OR / || $2 ~ /\//) && $2 !~ / AND / && $2 !~ /[()]/
          permissive = $2 ~ /MIT|Apache-2\.0|BSD|Zlib|ISC|Unlicense|BSL-1\.0/
          if (!(alternative_simple && permissive)) print "licence copyleft sans alternative permissive : " $1 " — " $2
        }' | while IFS= read -r ligne; do
          signaler "$nom, cible $cible : $ligne"
        done
    else
      cat "$diagnostics" >> "$journal"
      en_echec "$nom : arbre des dépendances illisible pour $cible"
    fi
  done
}

# Le cœur ne dépend d'aucun système — ADR 0004. Ce qui vit dans le cœur est vérifiable sur
# la machine de développement ; une dépendance système qui y entre déplace du code de
# l'autre côté de cette frontière sans qu'aucun test ne le voie. On cherche, dans son arbre
# pour toutes les cibles, les liaisons aux systèmes et aux boîtes à outils graphiques.
# `libc` n'en est pas : la bibliothèque standard repose déjà dessus, et `sha2` la tire pour
# détecter les instructions du processeur. Ce qui est refusé, c'est l'accès à une API du
# système — fenêtres, presse-papiers, capture —, dont les paquets `-sys` sont la trace.
controler_coeur() {
  if cargo tree -p ccraft-coeur --locked --target all -e normal,build --prefix none \
       --format '{p}' > "$journal" 2> "$diagnostics"; then
    # Comme pour les licences : seule la sortie standard contient des paquets.
    sed 's/ (\*)$//' "$journal" | sort -u | grep -E \
      '^([a-z0-9_-]+-sys|windows|windows-[a-z0-9_-]+|objc2|objc2-[a-z0-9_-]+|core-foundation|core-graphics|x11|x11rb|wayland-[a-z0-9_-]+|winit|egui|eframe|wgpu|glow) v' \
      | while IFS= read -r paquet; do
          signaler "le cœur dépend d’un système : $paquet — ADR 0004"
        done
  else
    cat "$diagnostics" >> "$journal"
    en_echec "cœur : arbre des dépendances illisible"
  fi
}

if ! command -v cargo >/dev/null 2>&1; then
  signaler "cargo introuvable : le code n’est pas contrôlé"
else
  if [ -f Cargo.toml ]; then
    controler_rust . "outil"
    controler_coeur
  else
    signaler "Cargo.toml absent à la racine : le code de l’outil n’est pas contrôlé"
  fi
fi

# Le site (site/, ADR 0015) : ses tests construisent toutes les pages et vérifient ce qui y
# casserait en silence, comme les clés de traduction, les liens, la CSP ou un lien vers un
# exécutable non publié. Ils ne demandent que node. Sans lui, le site n'est pas contrôlé, et
# c'est dit en fin de contrôle, comme une cible Rust absente.
site_saute=""
if [ -d site/test ]; then
  if command -v node >/dev/null 2>&1; then
    node --test site/test/ > "$journal" 2>&1 || en_echec "site : tests en échec"
    # La page d'où l'article LinkedIn se colle : elle doit suivre article.md.
    node --test docs/article-linkedin/ > "$journal" 2>&1 || en_echec "article LinkedIn : tests en échec"
  else
    site_saute="le site (node introuvable)"
  fi
fi

# Les paquets du lanceur d'ArtCraft (ADR 0081) : un nom qu'il ne lit pas est écarté sans un mot.
# Et le miroir GitHub qui les publie, contre des dépôts locaux et un faux GitHub.
lanceur_saute=""
if [ -f scripts/lanceur/essais.py ]; then
  if command -v python3 >/dev/null 2>&1; then
    python3 -B scripts/lanceur/essais.py > "$journal" 2>&1 \
      || en_echec "paquets du lanceur : tests en échec"
    python3 -B scripts/lanceur/essais_github.py > "$journal" 2>&1 \
      || en_echec "miroir GitHub : tests en échec"
  else
    lanceur_saute="les paquets du lanceur (python3 introuvable)"
  fi
fi

# Le code est désormais jugé par les contrôles ci-dessus : le marqueur est à 0.
MARQUEUR_CONTROLES_A_ECRIRE=0
# ---------------------------------------------------------------------------------

# Dit en échec comme en réussite : un contrôle sauté ne doit pas se perdre derrière un autre.
site_non_controle() {
  if [ -n "$site_saute" ]; then
    echo "Non contrôlé ici : $site_saute. Installer node pour lancer node --test site/test/."
  fi
  if [ -n "$lanceur_saute" ]; then
    echo "Non contrôlé ici : $lanceur_saute."
  fi
}

if [ -s "$echecs" ]; then
  echo "Contrôle du projet : échec"
  cat "$echecs"
  site_non_controle
  exit 1
fi

if [ "${MARQUEUR_CONTROLES_A_ECRIRE:-0}" = "1" ]; then
  echo "Contrôle du projet : structure et liens internes conformes, mais aucun contrôle du code n’a encore été écrit."
  echo "Compléter scripts/verifier.sh (compilation, tests) — sans quoi rien ne juge le code."
  exit 0
fi

echo "Contrôle du projet : réussi"
if [ -n "$cibles_sautees" ]; then
  echo "Non contrôlé ici, la cible Rust n’étant pas installée :$cibles_sautees"
  echo "Pour l’installer : rustup target add$cibles_sautees"
fi
site_non_controle
