#!/usr/bin/env python3
"""La carte graphique se perd pendant que l'application tourne : elle l'écrit et se relance
(issue #85, ADR 0080).

    python3 scripts/banc-carte-perdue/verifier.py target/release/capture-craft

Sous Linux, dans un écran virtuel, avec le pilote logiciel de Mesa et des captures inventées. Il
faut `Xvfb`, `xdotool`, `cc`, les en-têtes de Vulkan et le pilote `lvp`. Les deux essais tournent
ensemble, chacun sur son écran, et durent moins d'une minute ; leurs dossiers restent sous `target/banc-carte-perdue`.
"""

import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parent.parent
SORTIE = RACINE / "target/banc-carte-perdue"
PILOTE = Path("/usr/share/vulkan/icd.d/lvp_icd.x86_64.json")


def vulkan():
    for ligne in subprocess.run(["ldconfig", "-p"], capture_output=True, text=True, check=True,
                                env={**os.environ, "PATH": os.environ["PATH"] + ":/sbin:/usr/sbin"}
                                ).stdout.splitlines():
        if "libvulkan.so.1 " in ligne and "x86-64" in ligne:
            return ligne.split("=>")[1].strip()
    sys.exit("libvulkan.so.1 introuvable")


class Essai:
    def __init__(self, nom, binaire, ecran):
        self.dossier = SORTIE / nom
        shutil.rmtree(self.dossier, ignore_errors=True)
        (self.dossier / "outils").mkdir(parents=True)
        self.temoin = self.dossier / "carte-perdue"
        self.binaire = binaire
        # Le message du système, écrit au lieu d'être montré.
        dit = self.dossier / "outils/notify-send"
        dit.write_text(f'#!/bin/sh\nprintf "%s\\n" "$@" > "{self.dossier}/message.txt"\n')
        dit.chmod(0o755)
        garde = {n: v for n, v in os.environ.items() if not n.startswith(("WAYLAND", "CAPTURE_CRAFT"))}
        self.env = {**garde, "DISPLAY": ecran, "HOME": str(self.dossier), "LANG": "fr_BE.UTF-8",
                    "XDG_CONFIG_HOME": str(self.dossier), "XDG_RUNTIME_DIR": str(self.dossier),
                    "PATH": f"{self.dossier}/outils:{garde['PATH']}",
                    "CAPTURE_CRAFT_BIBLIOTHEQUE": str(self.dossier / "bibliotheque"),
                    "CAPTURE_CRAFT_CONFIGURATION": str(self.dossier / "configuration.json"),
                    "LD_LIBRARY_PATH": str(SORTIE), "BANC_VRAI_VULKAN": vulkan(),
                    "BANC_CARTE_PERDUE": str(self.temoin), "VK_ICD_FILENAMES": str(PILOTE),
                    "WGPU_BACKEND": "vulkan"}

    def instances(self):
        """Les nôtres seulement : celles dont le dossier personnel est celui de l'essai."""
        marque = f"HOME={self.dossier}".encode()
        siennes = []
        for p in Path("/proc").glob("[0-9]*"):
            try:
                if (p / "comm").read_text().strip() == "capture-craft" \
                        and marque in (p / "environ").read_bytes().split(b"\0"):
                    siennes.append(int(p.name))
            except OSError:
                pass
        return siennes

    def journal(self):
        fichier = self.dossier / "incidents.log"
        return fichier.read_text() if fichier.exists() else ""

    def attendre(self, quoi, vrai, delai):
        limite = time.time() + delai
        while time.time() < limite:
            if vrai():
                return
            time.sleep(0.2)
        raise AssertionError(f"rien après {delai} s : {quoi}\n{self.journal()}")

    def lancer(self):
        self.premiere = subprocess.Popen([self.binaire, "--factice"], env=self.env,
                                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(3)
        assert self.premiere.poll() is None, "l'application ne démarre pas"

    def perdre(self):
        self.temoin.touch()
        # Un dessin de plus : c'est lui qui découvre la perte. La sélection en demande un.
        subprocess.run(["xdotool", "key", "--clearmodifiers", "Print", "mousemove", "1200", "500",
                        "mousemove", "1250", "560"], env=self.env, check=True, timeout=5)
        self.attendre("l'arrêt de la première instance", lambda: self.premiere.poll() is not None, 15)
        assert self.premiere.returncode == 101, f"arrêt avec le code {self.premiere.returncode}"

    def finir(self):
        for p in self.instances():
            os.kill(p, 15)


def elle_revient(e):
    """La carte revient : une nouvelle instance vit, et la cause est écrite."""
    e.lancer()
    e.perdre()
    e.temoin.unlink()
    e.attendre("une instance relancée", e.instances, 5)
    suivante = e.instances()
    time.sleep(8)
    assert e.instances(), "la relance n'a pas tenu"
    assert "Device is lost" in e.journal(), e.journal()
    assert not (e.dossier / "message.txt").exists(), "elle se dit arrêtée alors qu'elle vit"
    return f"instance {suivante[0]}, {e.journal().count('== ')} incident(s) écrit(s)"


def elle_ne_revient_pas(e):
    """Trois relances, puis un message du système, et plus aucun processus."""
    e.lancer()
    e.perdre()
    e.attendre("le message du système", (e.dossier / "message.txt").exists, 50)
    e.attendre("plus aucune instance", lambda: not e.instances(), 5)
    time.sleep(3)
    assert not e.instances(), "elle se relance encore"
    assert e.journal().count("== ") == 4, e.journal()
    message = (e.dossier / "message.txt").read_text()
    assert "ne se relance plus" in message, message
    return "4 incidents écrits, un message, aucun processus"


def ecran_virtuel():
    lire, ecrire = os.pipe()
    ecran = subprocess.Popen(["Xvfb", "-displayfd", str(ecrire), "-screen", "0", "2600x1200x24",
                              "-nolisten", "tcp"], pass_fds=[ecrire], stderr=subprocess.DEVNULL)
    os.close(ecrire)
    numero = ":" + os.read(lire, 16).decode().strip()
    os.close(lire)
    return ecran, numero


def essayer(verification, binaire):
    ecran, numero = ecran_virtuel()
    e = Essai(verification.__name__, binaire, numero)
    try:
        return verification.__name__, True, verification(e)
    except (AssertionError, subprocess.SubprocessError) as erreur:
        return verification.__name__, False, str(erreur)
    finally:
        e.finir()
        ecran.terminate()
        ecran.wait()


def main():
    binaire = Path(sys.argv[1]).resolve()
    SORTIE.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cc", "-shared", "-fPIC", "-O1", "-Wall", "-o", SORTIE / "libvulkan.so.1",
                    ICI / "carte.c", "-ldl"], check=True)
    with ThreadPoolExecutor(2) as fils:
        resultats = list(fils.map(lambda v: essayer(v, binaire), [elle_revient, elle_ne_revient_pas]))
    for nom, passe, detail in resultats:
        print(f"{nom:24} {'passe' if passe else 'ÉCHOUE'} — {detail}")
    sys.exit(not all(passe for _, passe, _ in resultats))


if __name__ == "__main__":
    main()
