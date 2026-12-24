#!/usr/bin/env python3
"""Les noms et la disposition des paquets, lus comme le lanceur d'ArtCraft les lit (issue #25).

Usage : python3 scripts/lanceur/essais.py

Ce que le lanceur ne reconnaît pas, il l'écarte sans un mot : seul un essai le montre.
"""
import io
import os
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paquets  # noqa: E402

V = "1.2.3"
SYSTEMES = ["windows-x64", "macos-arm64", "linux-x86_64"]


def publies(version=V):
    """Les archives que publie GitLab, avec ce que `scripts/paquets.sh` y range."""
    d = Path(tempfile.mkdtemp())
    commun = ["LISEZMOI.txt", "LICENSE-MIT", "LICENSE-APACHE", "LICENCES-TIERCES.txt",
              "skills/capture-craft/SKILL.md"]
    nom = f"capture-craft-{version}-windows-x86_64"
    with zipfile.ZipFile(d / f"{nom}.zip", "w") as z:
        z.mkdir(nom)
        for f in ["capture-craft.exe", "ccraft.exe", *commun]:
            z.writestr(f"{nom}/{f}", f"windows {f}")
    nom = f"capture-craft-{version}-linux-x86_64"
    with tarfile.open(d / f"{nom}.tar.gz", "w:gz") as t:
        for f in ["capture-craft", "ccraft", "capture-craft.desktop", "capture-craft.png", *commun]:
            contenu = f"linux {f}".encode()
            i = tarfile.TarInfo(f"{nom}/{f}")
            i.size, i.mode = len(contenu), 0o755 if f in ("capture-craft", "ccraft") else 0o644
            t.addfile(i, io.BytesIO(contenu))
    (d / f"capture-craft-{version}-macos-arm64.zip").write_bytes(b"zip")
    return d


class Noms(unittest.TestCase):
    def test_les_noms_de_gitlab_ne_se_lisent_pas_sous_windows_ni_sous_macos(self):
        noms = [f"capture-craft-{V}-{fin}" for fin in
                ("windows-x86_64.zip", "macos-arm64.zip", "linux-x86_64.tar.gz")]
        self.assertIsNone(paquets.choisir(noms, "windows-x64"))
        self.assertIsNone(paquets.choisir(noms, "macos-arm64"))
        self.assertEqual(paquets.choisir(noms, "linux-x86_64"), noms[2])

    def test_x86_64_ne_vaut_pas_x64_sous_windows(self):
        nom = f"capture-craft-{V}-windows-x86_64-portable.zip"
        self.assertEqual(paquets.lire_le_nom(nom), (V, "windows-x86_64", "portable"))
        self.assertIsNone(paquets.choisir([nom], "windows-x64"))

    def test_un_nom_qui_ne_suit_pas_la_forme_est_ecarte(self):
        for nom in ["SHA256SUMS.txt", f"capture-craft-v{V}-linux-x86_64.tar.gz",
                    f"capturecraft-{V}-linux-x86_64.tar.gz", "capture-craft-linux-x86_64.tar.gz",
                    f"capture-craft-{V}-windows-x64.zip"]:
            self.assertIsNone(paquets.lire_le_nom(nom), nom)

    def test_chaque_systeme_trouve_son_paquet(self):
        noms = [*paquets.noms(V).values(), "SHA256SUMS.txt"]
        self.assertEqual([paquets.choisir(noms, s) for s in SYSTEMES], noms[:3])


class Paquets(unittest.TestCase):
    def setUp(self):
        self.source, self.sortie = publies(), Path(tempfile.mkdtemp())

    def preparer(self, dmg=True):
        if dmg:
            (self.source / paquets.noms(V)["macos-arm64"]).write_bytes(b"dmg")
        return paquets.preparer(self.source, self.sortie)

    def test_windows_porte_l_executable_au_premier_niveau(self):
        self.preparer()
        with zipfile.ZipFile(self.sortie / f"capture-craft-{V}-windows-x64-portable.zip") as z:
            self.assertIn("capture-craft.exe", z.namelist())
            self.assertIn("LICENCES-TIERCES.txt", z.namelist())
            self.assertEqual(z.read("ccraft.exe"), b"windows ccraft.exe")
            self.assertFalse([n for n in z.namelist() if n.startswith("capture-craft-")])

    def test_linux_se_range_en_bin_et_share(self):
        self.preparer()
        with tarfile.open(self.sortie / f"capture-craft-{V}-linux-x86_64.tar.gz") as t:
            noms = set(t.getnames())
            self.assertEqual({n.split("/")[0] for n in noms}, {"bin", "share"})
            self.assertEqual(t.getmember("bin/capture-craft").mode, 0o755)
            self.assertLessEqual({
                "bin/ccraft", "share/applications/capture-craft.desktop",
                "share/icons/hicolor/512x512/apps/capture-craft.png",
                "share/doc/capture-craft/LICENCES-TIERCES.txt",
                "share/capture-craft/skills/capture-craft/SKILL.md"}, noms)

    def test_les_empreintes_couvrent_chaque_paquet(self):
        import hashlib
        absents = self.preparer()
        lignes = (self.sortie / "SHA256SUMS.txt").read_text().splitlines()
        self.assertEqual((absents, len(lignes)), ([], 3))
        for ligne in lignes:
            empreinte, nom = ligne.split("  ")
            self.assertEqual(hashlib.sha256((self.sortie / nom).read_bytes()).hexdigest(), empreinte)

    def test_un_paquet_absent_se_dit(self):
        self.assertEqual(self.preparer(dmg=False), [f"capture-craft-{V}-macos-arm64.dmg"])

    def test_les_paquets_de_gitlab_restent_tels_quels(self):
        avant = {f: f.read_bytes() for f in self.source.iterdir()}
        self.preparer(dmg=False)
        self.assertEqual({f: f.read_bytes() for f in self.source.iterdir()}, avant)
        with self.assertRaises(SystemExit):
            paquets.preparer(self.source, self.source)

    def test_un_fichier_de_l_archive_que_personne_n_a_place_est_refuse(self):
        archive = self.source / f"capture-craft-{V}-linux-x86_64.tar.gz"
        nom = f"capture-craft-{V}-linux-x86_64"
        with tarfile.open(archive, "w:gz") as t:
            for f in ("capture-craft", "neuf.bin"):
                t.addfile(tarfile.TarInfo(f"{nom}/{f}"), io.BytesIO())
        with self.assertRaises(SystemExit) as e:
            self.preparer()
        self.assertIn("neuf.bin", str(e.exception))


if __name__ == "__main__":
    os.umask(0o022)
    unittest.main()
