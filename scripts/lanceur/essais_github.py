#!/usr/bin/env python3
"""Le miroir GitHub et ses releases, contre des dépôts locaux et un faux GitHub (issue #25).

Usage : python3 scripts/lanceur/essais_github.py

Rien ne sort de la machine : les dépôts sont des dossiers, l'API un serveur local.
"""
import base64
import contextlib
import hashlib
import io
import json
import os
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest import mock
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

sys.path.insert(0, str(Path(__file__).resolve().parent))
import essais  # noqa: E402
import github  # noqa: E402
import paquets  # noqa: E402

V, TAG, JETON = essais.V, f"v{essais.V}", "jeton-d-essai"
IDENTITE = {f"GIT_{qui}_{quoi}": "essai" for qui in ("AUTHOR", "COMMITTER") for quoi in ("NAME", "EMAIL")}


def git(depot, *arguments):
    return subprocess.run(["git", "-C", str(depot), *arguments], env={**os.environ, **IDENTITE},
                          capture_output=True, text=True, check=True).stdout.strip()


def commit(depot, texte):
    git(depot, "commit", "--quiet", "--allow-empty", "-m", texte)
    return git(depot, "rev-parse", "HEAD")


def servir(essai, traitant):
    s = ThreadingHTTPServer(("127.0.0.1", 0), traitant)
    threading.Thread(target=s.serve_forever, args=(0.01,), daemon=True).start()
    essai.addCleanup(s.server_close)
    essai.addCleanup(s.shutdown)
    return s


class DepotHttp(BaseHTTPRequestHandler):
    """Un dépôt public par HTTP, comme sur GitHub : lu par tous, écrit avec le jeton."""

    BON = "Basic " + base64.b64encode(f"x-access-token:{JETON}".encode()).decode()

    def log_message(self, *a):
        pass

    def traiter(self):
        u = urlparse(self.path)
        recu = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        connu = self.headers.get("Authorization") == self.BON
        if "git-receive-pack" in self.path and not connu:
            self.send_response(401)
            self.send_header("WWW-Authenticate", 'Basic realm="GitHub"')
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        env = {**os.environ, "GIT_PROJECT_ROOT": str(self.server.racine), "GIT_HTTP_EXPORT_ALL": "1",
               "PATH_INFO": u.path, "QUERY_STRING": u.query, "REQUEST_METHOD": self.command,
               "CONTENT_TYPE": self.headers.get("Content-Type", ""), "CONTENT_LENGTH": str(len(recu)),
               "HTTP_CONTENT_ENCODING": self.headers.get("Content-Encoding", ""),
               "GIT_PROTOCOL": self.headers.get("Git-Protocol", ""), **({"REMOTE_USER": "essai"} if connu else {})}
        sortie = subprocess.run(["git", "http-backend"], input=recu, env=env, capture_output=True, check=True).stdout
        entetes, _, corps = sortie.partition(b"\r\n\r\n")
        champs = dict(ligne.split(": ", 1) for ligne in entetes.decode().split("\r\n"))
        self.send_response(int(champs.pop("Status", "200").split()[0]))
        for nom, valeur in {**champs, "Content-Length": str(len(corps))}.items():
            self.send_header(nom, valeur)
        self.end_headers()
        self.wfile.write(corps)

    do_GET = do_POST = traiter


class Miroir(unittest.TestCase):
    """`source` est GitLab, `ici` la copie du pipeline, `la_bas` GitHub."""

    def setUp(self):
        d = Path(tempfile.mkdtemp())
        self.source, self.ici, self.la_bas = d / "gitlab", d / "ici", d / "github.git"
        git(d, "init", "--quiet", "--initial-branch=main", str(self.source))
        git(d, "init", "--quiet", "--bare", "--initial-branch=main", str(self.la_bas))
        self.un = commit(self.source, "un")
        git(self.source, "tag", "-a", "v0.1.0", "-m", "publiée")
        git(self.source, "tag", "-a", "v0.1.1", "-m", "jamais publiée")
        self.deux = commit(self.source, "deux")
        git(d, "clone", "--quiet", str(self.source), str(self.ici))
        # Le runner de GitLab règle ainsi sa copie : git n'y demande rien à personne.
        git(self.ici, "config", "credential.interactive", "never")

    def envoyer(self, tete=None, publiees=("v0.1.0",)):
        with contextlib.redirect_stdout(io.StringIO()):
            return github.miroir(self.ici, str(self.la_bas), tete or self.deux, list(publiees), JETON)

    def refs(self):
        lignes = git(self.la_bas, "for-each-ref", "--format=%(refname) %(objectname)").splitlines()
        return dict(ligne.split() for ligne in lignes)

    def test_un_depot_vide_recoit_main_et_les_seules_etiquettes_publiees(self):
        self.envoyer()
        self.assertEqual(self.refs(), {
            "refs/heads/main": self.deux,
            "refs/tags/v0.1.0": git(self.source, "rev-parse", "refs/tags/v0.1.0")})

    def test_rejoue_il_n_envoie_plus_rien(self):
        self.assertEqual(self.envoyer(), ["main", "v0.1.0"])
        self.assertEqual(self.envoyer(), [])

    def test_un_pipeline_en_retard_ne_fait_pas_reculer_main(self):
        self.envoyer()
        self.assertEqual(self.envoyer(self.un), [])
        self.assertEqual(self.refs()["refs/heads/main"], self.deux)

    def test_un_main_plus_recent_que_cette_copie_reste(self):
        trois = commit(self.source, "trois")
        git(self.source, "push", "--quiet", str(self.la_bas), "main")
        self.assertEqual(self.envoyer(publiees=()), [])
        self.assertEqual(self.refs()["refs/heads/main"], trois)

    def test_un_commit_que_gitlab_n_a_pas_n_est_jamais_ecrase(self):
        self.envoyer()
        autre = self.source.parent / "autre"
        git(self.source, "clone", "--quiet", str(self.la_bas), str(autre))
        etranger = commit(autre, "posé sur GitHub")
        git(autre, "push", "--quiet", "origin", "main")
        for tete in (self.deux, commit(self.source, "trois")):
            git(self.ici, "fetch", "--quiet", "origin")
            with self.assertRaises(SystemExit) as e:
                self.envoyer(tete)
            self.assertIn("rien n'est écrasé", str(e.exception))
            self.assertEqual(self.refs()["refs/heads/main"], etranger)

    def test_une_etiquette_qui_differe_est_refusee(self):
        self.envoyer()
        git(self.la_bas, "tag", "-f", "v0.1.0", self.deux)
        with self.assertRaises(SystemExit) as e:
            self.envoyer()
        self.assertIn("v0.1.0", str(e.exception))
        self.assertEqual(self.refs()["refs/tags/v0.1.0"], self.deux)

    def test_ce_qui_bouge_la_bas_pendant_l_envoi_n_est_pas_ecrase(self):
        self.envoyer()
        autre = self.source.parent / "autre"
        git(self.source, "clone", "--quiet", str(self.la_bas), str(autre))
        etranger = commit(autre, "posé entre la lecture et l'envoi")
        git(autre, "push", "--quiet", "origin", "main")
        trois = commit(self.source, "trois")
        git(self.ici, "fetch", "--quiet", "origin")
        with mock.patch.object(github, "refs_de", return_value={github.MAIN: self.deux}):
            with self.assertRaises(SystemExit):
                self.envoyer(trois, publiees=())
        self.assertEqual(self.refs()["refs/heads/main"], etranger)

    def test_par_http_l_envoi_porte_le_jeton_malgre_les_reglages_du_runner(self):
        s = servir(self, DepotHttp)
        s.racine = self.la_bas.parent
        adresse = f"http://x-access-token@127.0.0.1:{s.server_port}/github.git"
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(github.miroir(self.ici, adresse, self.deux, ["v0.1.0"], JETON), ["main", "v0.1.0"])
        self.assertEqual(self.refs()["refs/heads/main"], self.deux)
        with self.assertRaises(SystemExit) as e:
            github.miroir(self.ici, adresse, commit(self.ici, "trois"), [], "un-autre-jeton")
        self.assertNotIn("un-autre-jeton", str(e.exception))
        self.assertEqual(self.refs()["refs/heads/main"], self.deux)

    def test_le_jeton_n_est_ni_dans_l_adresse_ni_dans_une_erreur(self):
        self.assertNotIn(JETON, github.ADRESSE)
        with self.assertRaises(SystemExit) as e:
            github.miroir(self.ici, str(self.la_bas) + "-absent", self.deux, [], JETON)
        self.assertNotIn(JETON, str(e.exception))


# Les jetons que GitHub reconnaît à leur seule forme. Ceux des siens, `ghp_`, portent une somme de
# contrôle : un faux ne le bloque pas.
JETON_ECRIT = "|".join((
    "glpat-[0-9A-Za-z_-]{20}", "github_pat_[0-9A-Za-z_]{22}", "xox[abprs]-[0-9A-Za-z-]{10}",
    "sk_live_[0-9A-Za-z]{16}", "sk-ant-[0-9A-Za-z_-]{20}", "AIza[0-9A-Za-z_-]{35}", "npm_[0-9A-Za-z]{36}"))


class Historique(unittest.TestCase):
    def test_aucun_faux_jeton_n_est_ecrit_d_une_piece(self):
        """GitHub refuse l'envoi dès qu'un commit en porte un, et l'historique ne se réécrit pas."""
        r = subprocess.run(["git", "grep", "-InE", "-e", JETON_ECRIT], capture_output=True, text=True,
                           cwd=Path(__file__).resolve().parents[2])
        self.assertIn(r.returncode, (0, 1), r.stderr)
        lieux = [":".join(ligne.split(":", 2)[:2]) for ligne in r.stdout.splitlines()]
        self.assertEqual(lieux, [], "écrire ce faux jeton en deux morceaux, comme dans masquage_assiste.rs")


class FauxGitHub(BaseHTTPRequestHandler):
    """Ce que l'API de GitHub fait des releases : un brouillon ne se voit qu'avec un compte."""

    def log_message(self, *a):
        pass

    def repondre(self, code, corps=None, entetes=()):
        contenu = corps if isinstance(corps, bytes) else json.dumps(corps).encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(contenu)))
        for nom, valeur in entetes:
            self.send_header(nom, valeur)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(contenu)

    def traiter(self):
        s = self.server
        recu = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        connu = self.headers.get("Authorization") == f"Bearer {JETON}"
        u = urlparse(self.path)
        chemin = u.path.removeprefix(f"/repos/{github.DEPOT}")
        s.appels.append((self.command, chemin, connu))
        if self.command != "GET" and not connu:
            return self.repondre(401, {"message": "Requires authentication"})
        if self.command == "GET" and chemin.startswith("/git/ref/tags/"):
            sha = s.etiquettes.get(chemin.rsplit("/", 1)[1])
            return self.repondre(200, {"object": {"sha": sha}}) if sha else self.repondre(404, {"message": "Not Found"})
        if self.command == "GET" and chemin.startswith("/releases/tags/"):
            for r in s.releases:
                if r["tag_name"] == chemin.rsplit("/", 1)[1] and not r["draft"]:
                    return self.repondre(200, r)
            return self.repondre(404, {"message": "Not Found"})
        if self.command == "GET" and chemin == "/releases":
            return self.repondre(200, [r for r in s.releases if connu or not r["draft"]])
        if self.command == "GET" and u.path == "/gitlab/releases":
            page = int(parse_qs(u.query)["page"][0])
            suite = str(page + 1) if page < len(s.pages) else ""
            return self.repondre(200, [{"tag_name": t} for t in s.pages[page - 1]], [("X-Next-Page", suite)])
        if self.command == "GET" and chemin.startswith("/telecharger/"):
            return self.repondre(200, s.fichiers[chemin.rsplit("/", 1)[1]])
        if self.command == "POST" and chemin == "/releases":
            r = {**json.loads(recu), "id": 7, "assets": []}
            s.releases.append(r)
            return self.repondre(201, r)
        if self.command == "POST" and chemin == "/releases/7/assets":
            nom = parse_qs(u.query)["name"][0]
            s.visibles.append(not s.releases[-1]["draft"])
            if nom == s.refuse:
                return self.repondre(502, {"message": "Bad Gateway"})
            garde = recu[:-1] if nom == s.tronque else recu
            s.fichiers[nom] = garde
            asset = {"name": nom, "size": len(garde), "digest": "sha256:" + hashlib.sha256(garde).hexdigest(),
                     "browser_download_url": f"{s.adresse}/repos/{github.DEPOT}/telecharger/{nom}"}
            s.releases[-1]["assets"].append(asset)
            return self.repondre(201, asset)
        if self.command == "PATCH" and chemin == "/releases/7":
            s.releases[-1].update(json.loads(recu))
            return self.repondre(200, s.releases[-1])
        if self.command == "DELETE" and chemin == "/releases/7":
            s.releases[:] = [r for r in s.releases if r["id"] != 7]
            return self.repondre(204, b"")
        return self.repondre(500, {"message": f"inattendu : {self.command} {self.path}"})

    do_GET = do_POST = do_PATCH = do_DELETE = traiter


class Release(unittest.TestCase):
    OBJET = "a" * 40

    def setUp(self):
        self.s = servir(self, FauxGitHub)
        self.s.adresse = f"http://127.0.0.1:{self.s.server_port}"
        self.s.etiquettes, self.s.releases, self.s.fichiers = {TAG: self.OBJET}, [], {}
        self.s.appels, self.s.visibles, self.s.refuse, self.s.tronque = [], [], None, None
        self.source, self.sortie, self.prep = essais.publies(), Path(tempfile.mkdtemp()), Path(tempfile.mkdtemp())
        (self.source / paquets.noms(V)["macos-arm64"]).write_bytes(b"dmg")
        (self.prep / "version").write_text(f"{V}\n")
        (self.prep / "signature-windows").write_text("non-signee\n")
        (self.prep / "notes.md").write_text(
            "- Modèles ([manuel](docs/studio.md#modèles), #147).\n- [Site](https://exemple.org/#12)\n")

    def publier(self, essai=False):
        with contextlib.redirect_stdout(io.StringIO()):
            github.publier(self.prep, self.source, self.sortie, TAG, self.OBJET, JETON,
                           api=self.s.adresse, envois=self.s.adresse, essai=essai)

    def refusee(self, extrait):
        with self.assertRaises(SystemExit) as e:
            self.publier()
        self.assertIn(extrait, str(e.exception))
        self.assertNotIn(JETON, str(e.exception))

    def test_les_etiquettes_publiees_se_lisent_jusqu_a_la_derniere_page(self):
        self.s.pages = [["v0.3.0", "v0.2.0"], ["v0.1.0"]]
        self.assertEqual(github.etiquettes_publiees(f"{self.s.adresse}/gitlab"), ["v0.3.0", "v0.2.0", "v0.1.0"])

    def test_le_lanceur_trouve_son_paquet_sur_chaque_systeme(self):
        self.publier()
        [r] = self.s.releases
        noms = [a["name"] for a in r["assets"]]
        self.assertFalse(r["draft"])
        self.assertEqual(r["tag_name"], TAG)
        self.assertEqual({s: paquets.choisir(noms, s) for s in essais.SYSTEMES}, paquets.noms(V))
        sommes = self.s.fichiers["SHA256SUMS.txt"].decode().splitlines()
        self.assertEqual({ligne.split("  ")[1]: ligne.split("  ")[0] for ligne in sommes},
                         {n: hashlib.sha256(self.s.fichiers[n]).hexdigest() for n in paquets.noms(V).values()})

    def test_rien_n_est_public_avant_le_dernier_fichier(self):
        self.publier()
        ecrits = [(m, c) for m, c, _ in self.s.appels if m != "GET"]
        self.assertEqual(ecrits, [("POST", "/releases"), *[("POST", "/releases/7/assets")] * 4, ("PATCH", "/releases/7")])
        self.assertEqual(self.s.visibles, [False] * 4)

    def test_la_relecture_se_fait_sans_compte(self):
        self.publier()
        apres = self.s.appels[[m for m, _, _ in self.s.appels].index("PATCH") + 1:]
        self.assertEqual(len([c for _, c, _ in apres if c.startswith("/telecharger/")]), 4)
        self.assertFalse([c for _, c, connu in apres if connu])

    def test_sans_l_etiquette_sur_github_rien_n_est_cree(self):
        self.s.etiquettes.clear()
        self.refusee("n'est pas sur GitHub")
        self.s.etiquettes[TAG] = "b" * 40
        self.refusee("n'est pas celle de GitLab")
        self.assertEqual(self.s.releases, [])

    def test_une_release_publiee_ne_se_remplace_pas(self):
        self.publier()
        avant = json.dumps(self.s.releases)
        self.refusee("existe déjà")
        self.assertEqual(json.dumps(self.s.releases), avant)

    def test_un_brouillon_qui_n_est_pas_a_nous_est_laisse_en_place(self):
        self.s.releases.append({"id": 3, "tag_name": TAG, "draft": True, "assets": []})
        self.refusee("brouillon")
        self.assertEqual([r["id"] for r in self.s.releases], [3])

    def test_un_envoi_qui_echoue_ne_laisse_rien(self):
        nom = paquets.noms(V)["linux-x86_64"]
        self.s.refuse = nom
        self.refusee("502")
        self.assertEqual(self.s.releases, [])
        self.s.refuse, self.s.tronque = None, nom
        self.refusee(nom)
        self.assertEqual(self.s.releases, [])

    def test_sans_dmg_rien_n_est_cree(self):
        (self.source / paquets.noms(V)["macos-arm64"]).unlink()
        self.refusee("macos-arm64.dmg")
        self.assertEqual(self.s.appels, [])

    def test_a_blanc_rien_ne_part_meme_sans_dmg(self):
        (self.source / paquets.noms(V)["macos-arm64"]).unlink()
        self.publier(essai=True)
        self.assertEqual(self.s.appels, [])
        self.assertIn("Modèles", json.loads((self.sortie / "release-github.json").read_text())["body"])

    def test_les_liens_des_notes_menent_quelque_part(self):
        self.publier()
        corps = self.s.releases[0]["body"]
        self.assertIn(f"](https://github.com/{github.DEPOT}/blob/{TAG}/docs/studio.md#modèles)", corps)
        self.assertIn(f"[#147]({github.GITLAB}/-/issues/147)", corps)
        self.assertIn("](https://exemple.org/#12)", corps)
        self.assertIn("ne sont pas signés", corps)


if __name__ == "__main__":
    unittest.main()
