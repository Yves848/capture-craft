"""Vérifie que l'icône suit la barre du bureau, quand elle arrive, part ou manque (issue #240).

Usage : python3 scripts/banc-linux/icone.py [BINAIRE]

BINAIRE : `target/debug/capture-craft` par défaut. Chaque essai a son bus D-Bus, son écran virtuel
et son dossier personnel : rien n'atteint la session où l'on travaille. Une barre factice tient
`org.kde.StatusNotifierWatcher`. Pas d'Hyprland : l'icône n'en dépend pas, et ce banc tourne donc
sur une machine qui n'en a pas.

Demande : Xvfb, xdotool, dbus-daemon, python3 avec dbus et gi.
"""

import ctypes
import os
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
OUTILS = ["Xvfb", "xdotool", "dbus-daemon"]
VEILLEUR = "org.kde.StatusNotifierWatcher"


def barre():
    """La barre factice, dans son processus : elle écrit chaque icône qui s'inscrit."""
    import dbus
    import dbus.mainloop.glib
    import dbus.service
    from gi.repository import GLib

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()

    class Veilleur(dbus.service.Object):
        @dbus.service.method(VEILLEUR, in_signature="s", sender_keyword="de")
        def RegisterStatusNotifierItem(self, nom, de=None):
            print(f"inscrite {nom}", flush=True)

        @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
        def Get(self, interface, propriete):
            return {"IsStatusNotifierHostRegistered": True, "ProtocolVersion": 0}[propriete]

    # L'objet avant le nom : une application qui voit le nom peut appeler aussitôt.
    veilleur = Veilleur(bus, "/StatusNotifierWatcher")
    nom = dbus.service.BusName(VEILLEUR, bus)
    print("prête", flush=True)
    GLib.MainLoop().run()
    del veilleur, nom


def demander_la_fermeture(ecran, fenetre):
    """Le clic sur la case de fermeture. `xdotool windowquit` passe par un gestionnaire de fenêtres :
    il n'y en a pas ici, et il ne ferait rien, sans le dire."""
    x = ctypes.CDLL("libX11.so.6")
    x.XOpenDisplay.restype = ctypes.c_void_p
    x.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
    x.XInternAtom.restype = ctypes.c_ulong
    x.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_long, ctypes.c_void_p]
    x.XCloseDisplay.argtypes = [ctypes.c_void_p]

    class Message(ctypes.Structure):
        _fields_ = [("type", ctypes.c_int), ("serie", ctypes.c_ulong), ("envoye", ctypes.c_int),
                    ("ecran", ctypes.c_void_p), ("fenetre", ctypes.c_ulong), ("nature", ctypes.c_ulong),
                    ("format", ctypes.c_int), ("donnees", ctypes.c_long * 5), ("reste", ctypes.c_long * 12)]

    lien = x.XOpenDisplay(ecran.encode())
    assert lien, f"écran {ecran} injoignable"
    protocoles, supprimer = (x.XInternAtom(lien, nom, 0) for nom in (b"WM_PROTOCOLS", b"WM_DELETE_WINDOW"))
    message = Message(type=33, fenetre=fenetre, nature=protocoles, format=32)
    message.donnees[0] = supprimer
    assert x.XSendEvent(lien, fenetre, 0, 0, ctypes.byref(message))
    x.XCloseDisplay(lien)


def attendre(quoi, condition, delai=15.0):
    fin = time.monotonic() + delai
    while time.monotonic() < fin:
        if (rendu := condition()) not in (None, False, ""):
            return rendu
        time.sleep(0.05)
    raise AssertionError(f"{quoi} : rien après {delai:g} s")


class Banc:
    def __init__(self, binaire):
        self.binaire = binaire
        self.maison = Path(tempfile.mkdtemp(prefix="icone-", dir=RACINE / "target"))
        self.processus = []

    def __enter__(self):
        execution = self.maison / "execution"
        execution.mkdir(mode=0o700)
        (self.maison / ".config").mkdir()
        (self.maison / ".config/user-dirs.dirs").write_text('XDG_PICTURES_DIR="$HOME/Images"\n')
        self.env = {
            "PATH": os.environ["PATH"], "HOME": str(self.maison), "LANG": "fr_BE.UTF-8",
            "XDG_CONFIG_HOME": str(self.maison / ".config"), "XDG_RUNTIME_DIR": str(execution),
            "CAPTURE_CRAFT_MISES_A_JOUR": "http://127.0.0.1:9/",
        }
        lire, ecrire = os.pipe()
        self.lancer(["Xvfb", "-displayfd", str(ecrire), "-screen", "0", "1280x900x24", "-nolisten", "tcp"],
                    pass_fds=[ecrire])
        os.close(ecrire)
        with os.fdopen(lire) as tube:
            self.env["DISPLAY"] = f":{tube.readline().strip()}"
        bus = self.lancer(["dbus-daemon", "--session", "--nofork", "--print-address=1"], stdout=subprocess.PIPE)
        self.env["DBUS_SESSION_BUS_ADDRESS"] = bus.stdout.readline().strip()
        return self

    def __exit__(self, *_):
        for p in reversed(self.processus):
            if p.poll() is None:
                p.kill()
            p.wait()
        shutil.rmtree(self.maison)

    def lancer(self, commande, **options):
        options = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL, "text": True, **options}
        p = subprocess.Popen(commande, env=self.env, **options)
        self.processus.append(p)
        return p

    def ouvrir_la_barre(self):
        journal = self.maison / f"barre-{len(self.processus)}"
        with journal.open("w") as sortie:
            p = self.lancer([sys.executable, __file__, "--barre"], stdout=sortie)
        attendre("la barre factice", lambda: "prête" in journal.read_text())
        return p, journal

    def ouvrir_l_application(self):
        self.application = self.lancer([str(self.binaire)])
        self.accueil = attendre("l'accueil", self.fenetre)
        # Il se peint : la chaîne tourne, et l'icône a été posée ou refusée.
        time.sleep(1.5)

    def fenetre(self):
        r = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "^Capture-Craft$"],
                           env=self.env, capture_output=True, text=True)
        return r.stdout.split()[0] if r.stdout.split() else None

    def fermer_l_accueil(self):
        demander_la_fermeture(self.env["DISPLAY"], int(self.accueil))

    def quitte(self, delai=5.0):
        try:
            self.application.wait(delai)
            return True
        except subprocess.TimeoutExpired:
            return False


def inscrite(journal):
    return "inscrite" in journal.read_text()


def barre_deja_la(banc):
    """La barre d'abord : l'icône s'y inscrit, et l'accueil fermé laisse l'application en route."""
    _, journal = banc.ouvrir_la_barre()
    banc.ouvrir_l_application()
    attendre("l'icône dans la barre", lambda: inscrite(journal))
    banc.fermer_l_accueil()
    assert not banc.quitte(3), "l'accueil fermé a quitté l'application, qui a pourtant son icône"


def barre_en_retard(banc):
    """L'application d'abord, comme à l'ouverture de session : l'icône attend la barre."""
    banc.ouvrir_l_application()
    _, journal = banc.ouvrir_la_barre()
    attendre("l'icône dans la barre arrivée après l'application", lambda: inscrite(journal), 5)
    time.sleep(0.5)
    banc.fermer_l_accueil()
    assert not banc.quitte(3), "l'icône est là, mais l'application se croit encore sans icône : elle quitte"


def barre_relancee(banc):
    """La barre redémarre : l'icône s'y réinscrit, sans que l'accueil surgisse."""
    premiere, _ = banc.ouvrir_la_barre()
    banc.ouvrir_l_application()
    banc.fermer_l_accueil()
    attendre("l'accueil effacé", lambda: banc.fenetre() is None)
    premiere.kill()
    premiere.wait()
    time.sleep(1)
    _, journal = banc.ouvrir_la_barre()
    attendre("l'icône dans la barre relancée", lambda: inscrite(journal), 5)
    time.sleep(0.5)
    assert banc.fenetre() is None, "l'accueil a surgi pendant que la barre redémarrait"
    assert not banc.quitte(0.1), "l'application a quitté avec la barre"


def sans_barre(banc):
    """Aucune barre, jamais : rien ne se cache, et fermer l'accueil quitte."""
    banc.ouvrir_l_application()
    banc.fermer_l_accueil()
    assert banc.quitte(), "sans icône, l'accueil fermé laisse une application sans porte d'entrée"


def main():
    binaire = Path(sys.argv[1] if len(sys.argv) > 1 else RACINE / "target/debug/capture-craft").resolve()
    absents = [o for o in OUTILS if shutil.which(o) is None]
    if absents or not binaire.exists():
        sys.exit(f"il manque : {', '.join(absents) or binaire}")

    def jouer(essai):
        try:
            with Banc(binaire) as banc:
                essai(banc)
            return None
        except Exception as e:  # noqa: BLE001 — chaque essai rend son échec, les autres continuent
            return f"{type(e).__name__} : {e}"

    essais = [barre_deja_la, barre_en_retard, barre_relancee, sans_barre]
    with ThreadPoolExecutor(len(essais)) as fils:
        verdicts = list(fils.map(jouer, essais))
    for essai, echec in zip(essais, verdicts):
        print(f"{'ÉCHEC' if echec else 'ok   '} {essai.__name__}" + (f"\n      {echec}" if echec else ""))
    sys.exit(any(verdicts))


if __name__ == "__main__":
    barre() if sys.argv[1:] == ["--barre"] else main()
