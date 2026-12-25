#!/usr/bin/env python3
"""Le miroir GitHub, et ses releases que lit le lanceur d'ArtCraft (issue #25, ADR 0081).

Usage : python3 scripts/lanceur/github.py miroir
        python3 scripts/lanceur/github.py publier [--essai] PREPARATION PAQUETS SORTIE

`miroir` envoie à GitHub le commit du pipeline sur main, et les étiquettes dont la release est
publiée sur GitLab : une étiquette dont le pipeline a échoué peut encore y être reposée. Il
n'envoie jamais de force. Un commit ou une étiquette que GitLab n'a pas l'arrête.

`publier` refait les paquets du lanceur dans SORTIE, puis crée la release GitHub de l'étiquette.
Elle reste en brouillon jusqu'au dernier fichier : le lanceur n'en voit jamais une incomplète.
`--essai` n'envoie rien, et écrit la requête dans SORTIE/release-github.json.

Demande GITHUB_JETON_PUBLICATION, variable protégée et masquée du projet, et les variables du
pipeline. Le jeton ne va ni dans une adresse, ni dans les arguments d'un programme.
"""
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paquets  # noqa: E402

DEPOT = "Yves848/capture-craft"
ADRESSE = f"https://x-access-token@github.com/{DEPOT}.git"
API, ENVOIS = "https://api.github.com", "https://uploads.github.com"
GITLAB = "https://gitlab.yg-devworks.com/yves/capture-craft"
VARIABLE = "GITHUB_JETON_PUBLICATION"
MAIN = "refs/heads/main"


def refuser(raison):
    raise SystemExit(f"GitHub : {raison}")


# --- Le miroir -----------------------------------------------------------------------------


def git(depot, *arguments, jeton=None, codes=(0,)):
    """La sortie de git, ou son code quand `codes` en admet plusieurs."""
    env = {**os.environ, "LC_ALL": "C", "GIT_TERMINAL_PROMPT": "0"}
    with tempfile.TemporaryDirectory() as d:
        if jeton is not None:
            # git demande le mot de passe à ce programme, qui le lit dans l'environnement.
            demande = Path(d) / "demande"
            demande.write_text(f"#!/bin/sh\nprintf '%s\\n' \"${VARIABLE}\"\n")
            demande.chmod(0o700)
            env.update({"GIT_ASKPASS": str(demande), VARIABLE: jeton})
            # Le runner règle credential.interactive=never, qui interdirait de le demander.
            arguments = ("-c", "credential.helper=", "-c", "credential.interactive=true", *arguments)
        fini = subprocess.run(["git", "-C", str(depot), *arguments], env=env, capture_output=True, text=True)
    if fini.returncode not in codes:
        verbe = next(a for a in arguments if a in ("fetch", "push", "ls-remote", "rev-parse", "merge-base"))
        refuser(f"git {verbe} a échoué : {fini.stderr.strip()}")
    return fini.stdout.strip() if codes == (0,) else fini.returncode


def ancetre(depot, ancien, recent):
    """Vrai si `recent` contient `ancien`. Un commit inconnu ici (128) n'est l'ancêtre de rien."""
    return git(depot, "merge-base", "--is-ancestor", ancien, recent, codes=(0, 1, 128)) == 0


def refs_de(depot, adresse, jeton):
    lignes = git(depot, "ls-remote", adresse, jeton=jeton).splitlines()
    return {nom: sha for sha, nom in (ligne.split("\t") for ligne in lignes)}


def miroir(depot, adresse, tete, etiquettes, jeton, source="origin"):
    """Envoie main à `tete` et les étiquettes absentes ; rend les noms envoyés."""
    la_bas = refs_de(depot, adresse, jeton)
    envois, noms = [], []
    actuel = la_bas.get(MAIN)
    if actuel is None:
        envois, noms = [f"{tete}:{MAIN}"], ["main"]
    elif actuel != tete:
        # Un pipeline plus récent a pu passer avant : c'est GitLab qui dit si ce commit est de lui.
        git(depot, "fetch", "--quiet", "--no-tags", source, MAIN)
        if not ancetre(depot, actuel, git(depot, "rev-parse", "FETCH_HEAD")):
            refuser(f"main y porte {actuel[:12]}, que GitLab n'a pas : rien n'est écrasé")
        if ancetre(depot, actuel, tete):
            envois, noms = [f"{tete}:{MAIN}"], ["main"]
    for etiquette in etiquettes:
        ref = f"refs/tags/{etiquette}"
        ici = git(depot, "rev-parse", "--verify", ref)
        if ref not in la_bas:
            envois.append(f"{ref}:{ref}")
            noms.append(etiquette)
        elif la_bas[ref] != ici:
            refuser(f"l'étiquette {etiquette} n'y est pas celle de GitLab : rien n'est écrasé")
    if envois:
        # Tout ou rien, et sans force : git refuse ce qui a bougé là-bas depuis la lecture.
        git(depot, "push", "--quiet", "--atomic", adresse, *envois, jeton=jeton)
        apres = refs_de(depot, adresse, jeton)
        for envoi in envois:
            sha, ref = envoi.split(":")
            attendu = tete if ref == MAIN else git(depot, "rev-parse", sha)
            if apres.get(ref) != attendu:
                refuser(f"{ref} n'y vaut pas ce qui vient d'être envoyé")
    print("Miroir GitHub : " + (", ".join(noms) + " envoyés" if noms else "déjà à jour"))
    return noms


def etiquettes_publiees(api_projet):
    """Les étiquettes dont la release est publiée sur GitLab, lues sans compte."""
    noms, page = [], "1"
    while page:
        with urllib.request.urlopen(f"{api_projet}/releases?per_page=100&page={page}", timeout=60) as r:
            noms += [release["tag_name"] for release in json.load(r)]
            page = r.headers.get("X-Next-Page")
    return noms


# --- La release ----------------------------------------------------------------------------


def appeler(methode, adresse, jeton=None, corps=None, genre="application/json", admis=()):
    """(code, contenu) d'une requête ; un code d'erreur hors de `admis` arrête tout."""
    requete = urllib.request.Request(adresse, data=corps, method=methode)
    requete.add_header("Accept", "application/vnd.github+json")
    requete.add_header("X-GitHub-Api-Version", "2022-11-28")
    if corps is not None:
        requete.add_header("Content-Type", genre)
    if jeton:
        # Jamais transmis à l'adresse d'une redirection.
        requete.add_unredirected_header("Authorization", f"Bearer {jeton}")
    try:
        with urllib.request.urlopen(requete, timeout=600) as r:
            return r.status, r.read()
    except urllib.error.HTTPError as e:
        with e:
            contenu = e.read()
        if e.code in admis:
            return e.code, contenu
        try:
            message = json.loads(contenu).get("message", "")
        except (ValueError, AttributeError):
            message = ""
        refuser(f"{methode} {urllib.parse.urlparse(adresse).path} : HTTP {e.code} {message}".rstrip())
    except urllib.error.URLError as e:
        refuser(f"{methode} {urllib.parse.urlparse(adresse).path} : {e.reason}")


def texte(prep, version, tag):
    """Les notes du CHANGELOG, leurs liens menés au dépôt et aux tickets : GitHub n'a ni l'un ni l'autre."""
    notes = (prep / "notes.md").read_text(encoding="utf-8").strip()
    notes = re.sub(r"\]\((?![a-z]+:|#)/?", f"](https://github.com/{DEPOT}/blob/{tag}/", notes)
    notes = re.sub(r"(?<![\w/&\]])(?<!\]\()#(\d+)\b", rf"[#\1]({GITLAB}/-/issues/\1)", notes)
    signature = (prep / "signature-windows").read_text(encoding="utf-8").strip()
    if signature not in ("signee", "non-signee"):
        refuser(f"signature-windows « {signature} », attendu signee ou non-signee")
    windows = "sont signés au nom d'Yves Godart" if signature == "signee" else "ne sont pas signés"
    return (
        f"{notes}\n\n### Installer\n\n"
        "L'application pour macOS est signée et notarisée par Apple. Les exécutables Windows "
        f"{windows}.\n\n"
        f"Le projet vit sur [GitLab]({GITLAB}) : ses tickets, et la "
        f"[même version]({GITLAB}/-/releases/{tag}) sous les noms que cherchent les mises à jour.\n"
    )


def publier(prep, source, sortie, tag, objet, jeton, api=API, envois=ENVOIS, essai=False):
    """Crée la release de `tag`, dont `objet` est l'identifiant de l'étiquette sur GitLab."""
    prep, sortie = Path(prep), Path(sortie)
    version = (prep / "version").read_text().strip()
    if tag != f"v{version}":
        refuser(f"le pipeline est celui de « {tag} », la version préparée est {version}")
    absents = paquets.preparer(source, sortie)
    demande = {"tag_name": tag, "name": f"Capture-Craft {version}", "body": texte(prep, version, tag),
               "draft": True, "prerelease": False}
    if essai:
        (sortie / "release-github.json").write_text(json.dumps(demande, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"Essai : la requête de la release GitHub {tag} est écrite ; rien n'a été envoyé")
        return
    if absents:
        refuser(f"paquet absent : {', '.join(absents)}")
    fichiers = [*paquets.noms(version).values(), "SHA256SUMS.txt"]
    depot = f"{api}/repos/{DEPOT}"

    # Sans l'étiquette, GitHub la poserait lui-même au bout de main, sans rien dire.
    code, contenu = appeler("GET", f"{depot}/git/ref/tags/{tag}", jeton, admis=(404,))
    if code == 404:
        refuser(f"l'étiquette {tag} n'est pas sur GitHub : le miroir passe d'abord")
    if json.loads(contenu)["object"]["sha"] != objet:
        refuser(f"l'étiquette {tag} n'est pas celle de GitLab")
    if appeler("GET", f"{depot}/releases/tags/{tag}", jeton, admis=(404,))[0] != 404:
        refuser(f"la release {tag} existe déjà : elle ne se remplace pas")
    if any(r["tag_name"] == tag for r in json.loads(appeler("GET", f"{depot}/releases?per_page=100", jeton)[1])):
        refuser(f"un brouillon de {tag} existe déjà : le supprimer sur GitHub, puis relancer ce job")

    cree = json.loads(appeler("POST", f"{depot}/releases", jeton, json.dumps(demande).encode())[1])["id"]
    try:
        for nom in fichiers:
            donnees = (sortie / nom).read_bytes()
            recu = json.loads(appeler(
                "POST", f"{envois}/repos/{DEPOT}/releases/{cree}/assets?name={urllib.parse.quote(nom)}",
                jeton, donnees, "application/octet-stream")[1])
            empreinte = "sha256:" + hashlib.sha256(donnees).hexdigest()
            if recu["size"] != len(donnees) or (recu.get("digest") or empreinte) != empreinte:
                refuser(f"{nom} n'est pas arrivé entier")
            print(f"Déposé : {nom}")
        appeler("PATCH", f"{depot}/releases/{cree}", jeton, json.dumps({"draft": False}).encode())
    except BaseException:
        # Notre brouillon, que personne n'a vu : le laisser bloquerait la reprise du job.
        try:
            appeler("DELETE", f"{depot}/releases/{cree}", jeton, admis=(404,))
        except SystemExit as e:
            print(f"{e} — le brouillon de {tag} reste à supprimer sur GitHub", file=sys.stderr)
        raise

    # Relue sans compte, comme le lanceur. GitHub met parfois quelques secondes à la montrer.
    for attente in (0, 2, 5, 10, None):
        code, contenu = appeler("GET", f"{depot}/releases/tags/{tag}", admis=(404,) if attente is not None else ())
        if code != 404:
            break
        time.sleep(attente)
    vus = {a["name"]: a["browser_download_url"] for a in json.loads(contenu)["assets"]}
    if set(vus) != set(fichiers):
        refuser(f"la release publiée porte {sorted(vus)}")
    for nom in fichiers:
        if appeler("GET", vus[nom])[1] != (sortie / nom).read_bytes():
            refuser(f"{nom} ne se télécharge pas tel qu'envoyé")
    print(f"Release publiée : https://github.com/{DEPOT}/releases/tag/{tag}")


# --- Dans le pipeline ----------------------------------------------------------------------


def variable(nom):
    valeur = os.environ.get(nom)
    if not valeur:
        refuser(f"{nom} n'est pas définie : ce script tourne dans le pipeline de main ou d'une étiquette v*")
    return valeur


if __name__ == "__main__":
    arguments = sys.argv[1:]
    if arguments == ["miroir"]:
        projet = f"{variable('CI_API_V4_URL')}/projects/{variable('CI_PROJECT_ID')}"
        miroir(".", ADRESSE, variable("CI_COMMIT_SHA"), etiquettes_publiees(projet), variable(VARIABLE))
    elif arguments[:2] == ["publier", "--essai"] and len(arguments) == 5:
        la_version = (Path(arguments[2]) / "version").read_text().strip()
        publier(*arguments[2:], f"v{la_version}", None, None, essai=True)
    elif arguments[:1] == ["publier"] and len(arguments) == 4:
        le_tag = variable("CI_COMMIT_TAG")
        publier(*arguments[1:], le_tag, git(".", "rev-parse", "--verify", f"refs/tags/{le_tag}"), variable(VARIABLE))
    else:
        sys.exit(__doc__.split("\n\n")[1])
