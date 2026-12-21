"""Le banc Linux : un Hyprland sans écran, à part de la session de la machine.

Un sway sans écran (`WLR_BACKENDS=headless`) loge un Hyprland, dans un dossier d'exécution et
sur un bus D-Bus à eux : rien n'atteint la session où l'on travaille, ni ses fenêtres, ni son
presse-papiers, ni ses raccourcis. L'application y tourne comme chez l'utilisateur ; la souris
et le clavier sont virtuels.

Demande : hyprland, sway, xkbcli (libxkbcommon), grim, wl-clipboard, gcc, dbus.
"""

import json
import os
import shutil
import signal
import socket
import subprocess
import time
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
ICI = Path(__file__).resolve().parent
OUTILS = ["Hyprland", "hyprctl", "sway", "xkbcli", "grim", "wl-copy", "wl-paste", "gcc", "dbus-run-session"]

CONFIGURATION = """
hl.monitor({ output = "WAYLAND-1", mode = "preferred", position = "0x0", scale = %(echelle)s })
hl.monitor({ output = "HEADLESS-2", mode = "1280x1024@60", position = "1440x0", scale = 1 })
hl.config({
  misc = { disable_hyprland_logo = true, disable_splash_rendering = true },
  ecosystem = { no_update_news = true, no_donation_nag = true },
  animations = { enabled = true },
  input = { follow_mouse = 1 },
})
-- Ce qu'Omarchy fait des fenêtres et des espaces spéciaux, s'il est installé : assombrir le
-- bureau et les faire descendre du haut. Pas le reste, qui lance des programmes.
package.path = "/usr/share/omarchy/?.lua;" .. package.path
for _, nom in ipairs({ "helpers", "looknfeel", "windows", "qconsole" }) do
  pcall(dofile, "/usr/share/omarchy/default/hypr/" .. nom .. ".lua")
end
hl.config({ input = { follow_mouse = 1 } })
%(suite)s
"""


# Les codes d'evdev, par ce qu'un AZERTY belge grave sur la touche.
TOUCHES = {
    "echap": 1, "entree": 28, "espace": 57, "impr": 99, "gauche": 105, "droite": 106, "haut": 103, "bas": 108,
    **{str((n + 1) % 10): 2 + n for n in range(10)},
    **{c: 16 + n for n, c in enumerate("azertyuiop")},
    **{c: 30 + n for n, c in enumerate("qsdfghjklm")},
    **{c: 44 + n for n, c in enumerate("wxcvbn")},
    **{f"f{n}": 58 + n for n in range(1, 11)},
}
MODIFICATEURS = {"maj": (42, 1), "ctrl": (29, 4), "alt": (56, 8), "super": (125, 64)}


class Delai(Exception):
    pass


def attendre(quoi, condition, delai=10.0):
    """Rend ce que rend `condition` dès que c'est vrai ; échoue en disant `quoi` sinon."""
    fin = time.monotonic() + delai
    while time.monotonic() < fin:
        rendu = condition()
        if rendu:
            return rendu
        time.sleep(0.03)
    raise Delai(f"rien après {delai:g} s : {quoi}")


def dossier_court():
    """Un dossier d'exécution neuf, au nom court : le chemin d'une socket ne dépasse pas 107
    octets, et Hyprland y met déjà 80 caractères à lui."""
    for n in range(1000):
        dossier = Path(f"/run/user/{os.getuid()}/cb{n}")
        try:
            dossier.mkdir(mode=0o700)
            return dossier
        except FileExistsError:
            continue
    raise SystemExit("banc : trop de dossiers d'exécution laissés dans /run/user")


class Banc:
    def __init__(self, travail, suite="", echelle="1.3333334"):
        manquants = [o for o in OUTILS if not shutil.which(o)]
        if manquants:
            raise SystemExit("banc : introuvable : " + ", ".join(manquants))
        self.travail = Path(travail).resolve()
        self.travail.mkdir(parents=True, exist_ok=True)
        self.execution = dossier_court()
        self.processus = []
        self.application = None
        self.souris = None
        try:
            self._demarrer(suite, echelle)
        except BaseException:
            self.arreter()
            raise

    # --- Les processus ------------------------------------------------------------------

    def _lancer(self, commande, env, journal):
        sortie = open(self.travail / journal, "w")
        p = subprocess.Popen(commande, env=env, stdout=sortie, stderr=subprocess.STDOUT,
                             stdin=subprocess.DEVNULL, start_new_session=True, cwd=RACINE)
        self.processus.append(p)
        return p

    def _demarrer(self, suite, echelle):
        x = self.execution
        interposition = self.travail / "version5.so"
        subprocess.run(["gcc", "-shared", "-fPIC", "-o", interposition, ICI / "version5.c",
                        "-lwayland-client"], check=True)
        self.env = {
            "HOME": os.environ["HOME"], "PATH": os.environ["PATH"], "USER": os.environ.get("USER", ""),
            "LANG": "fr_BE.UTF-8", "LANGUAGE": "fr", "XDG_RUNTIME_DIR": str(x),
        }
        conf = self.travail / "sway.conf"
        conf.write_text("output HEADLESS-1 mode 1920x1080\ndefault_border none\n")
        self._lancer(["dbus-run-session", "--", "sh", "-c",
                      f'echo "$DBUS_SESSION_BUS_ADDRESS" > {x}/bus.txt; exec sway -c {conf}'],
                     {**self.env, "WLR_BACKENDS": "headless", "WLR_LIBINPUT_NO_DEVICES": "1"}, "sway.log")
        attendre("sway", lambda: (x / "wayland-1").exists())
        self.env["DBUS_SESSION_BUS_ADDRESS"] = (x / "bus.txt").read_text().strip()
        lua = self.travail / "hyprland.lua"
        lua.write_text(CONFIGURATION % {"suite": suite, "echelle": echelle})
        self._lancer(["Hyprland", "-c", str(lua)],
                     {**self.env, "WAYLAND_DISPLAY": "wayland-1", "LD_PRELOAD": str(interposition),
                      "LIBSEAT_BACKEND": "aucun", "HYPRLAND_NO_SD_VARS": "1", "HYPRLAND_NO_SD_NOTIFY": "1",
                      "HYPRLAND_NO_SD_TARGET": "1", "HYPRLAND_NO_CRASHREPORTER": "1"}, "hyprland.log")
        prise = attendre("Hyprland", lambda: next(x.glob("hypr/*/.socket.sock"), None))
        attendre("wayland-2", lambda: (x / "wayland-2").exists() and (prise.parent / ".socket2.sock").exists())
        self.prise = prise.parent
        self.env["WAYLAND_DISPLAY"] = "wayland-2"
        self.env["HYPRLAND_INSTANCE_SIGNATURE"] = self.prise.name
        self.hypr("output create headless HEADLESS-2")
        attendre("deux écrans", lambda: len(self.json("monitors")) == 2)
        self.hypr("reload")
        attendre("les écrans à leur place", lambda: {m["name"]: m["x"] for m in self.json("monitors")}
                 == {"WAYLAND-1": 0, "HEADLESS-2": 1440})
        outil = Path(os.environ.get("CARGO_TARGET_DIR", RACINE / "target")) / "debug/examples/gestes_de_banc"
        clavier = self.travail / "clavier.xkb"
        clavier.write_bytes(subprocess.run(["xkbcli", "compile-keymap", "--layout", "be"],
                                           check=True, capture_output=True).stdout)
        self.souris = subprocess.Popen([outil, clavier], env=self.env, stdin=subprocess.PIPE,
                                       stdout=subprocess.PIPE, text=True)
        self.va(720, 400)

    def arreter(self):
        for p in [self.application, self.souris]:
            if p and p.poll() is None:
                p.terminate()
        for p in reversed(self.processus):
            try:
                os.killpg(p.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        for p in self.processus:
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid, signal.SIGKILL)
        shutil.rmtree(self.execution, ignore_errors=True)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.arreter()

    def demarrer_l_application(self, binaire, *arguments, **env):
        self.journal = open(self.travail / "application.log", "a")
        self.application = subprocess.Popen(
            [Path(binaire).resolve(), *arguments], cwd=self.travail, stdout=self.journal, stderr=subprocess.STDOUT,
            env={**self.env, "CAPTURE_CRAFT_BIBLIOTHEQUE": str(self.travail / "bibliotheque"),
                 "CAPTURE_CRAFT_CONFIGURATION": str(self.travail / "configuration.json"),
                 "CAPTURE_CRAFT_COPIES": str(self.travail / "copies"), **env})
        return self.application

    def bureau(self):
        """Ouvre le bus du banc aux programmes du bureau : le sélecteur et le gestionnaire de
        fichiers, ceux de la machine, dans un dossier personnel à eux, qui est rendu."""
        maison = self.travail / "maison"
        (maison / ".config").mkdir(parents=True)
        # Le sélecteur que la machine a choisi : celui d'Omarchy n'est pas celui de GTK.
        choix = Path.home() / ".config/xdg-desktop-portal"
        if choix.is_dir():
            shutil.copytree(choix, maison / ".config/xdg-desktop-portal")
        env = {**{n: self.env[n] for n in ("WAYLAND_DISPLAY", "HYPRLAND_INSTANCE_SIGNATURE")},
               "HOME": maison, "XDG_CURRENT_DESKTOP": "Hyprland", "XDG_SESSION_TYPE": "wayland",
               "GSETTINGS_BACKEND": "memory"}
        subprocess.run(["dbus-update-activation-environment", *[f"{n}={v}" for n, v in env.items()]],
                       env=self.env, check=True, timeout=10)
        return maison

    # --- Hyprland -----------------------------------------------------------------------

    def hypr(self, demande):
        with socket.socket(socket.AF_UNIX) as s:
            s.connect(str(self.prise / ".socket.sock"))
            s.sendall(demande.encode())
            recu = b""
            while morceau := s.recv(65536):
                recu += morceau
        return recu.decode(errors="replace")

    def json(self, quoi):
        return json.loads(self.hypr("j/" + quoi))

    def lua(self, code):
        reponse = self.hypr("eval " + code)
        assert reponse.strip() == "ok", f"{code} : {reponse}"

    def fenetres(self, debut=""):
        return [c for c in self.json("clients") if c["title"].startswith(debut)]

    def fenetre(self, debut, delai=10.0):
        return attendre(f"une fenêtre « {debut} »", lambda: next(iter(self.fenetres(debut)), None), delai)

    def montrees(self, debut=""):
        """Celles qui sont sur un espace montré par un écran."""
        vus = set()
        for m in self.json("monitors"):
            vus |= {m["activeWorkspace"]["name"], m["specialWorkspace"]["name"]}
        return [c for c in self.fenetres(debut) if c["workspace"]["name"] in vus or c["pinned"]]

    # --- Les gestes ---------------------------------------------------------------------

    def _geste(self, ligne):
        self.souris.stdin.write(ligne + "\n")
        self.souris.stdin.flush()
        assert self.souris.stdout.readline().strip() == "ok", "la souris du banc s'est arrêtée"

    def pointeur(self):
        x, y = self.hypr("cursorpos").split(",")
        return float(x), float(y)

    def va(self, x, y, pas=1):
        x0, y0 = self.pointeur()
        for i in range(1, pas + 1):
            # Relu à chaque pas : Hyprland arrondit, et retient le pointeur au bord.
            xi, yi = self.pointeur()
            self._geste(f"va {x0 + (x - x0) * i / pas - xi} {y0 + (y - y0) * i / pas - yi}")
            if pas > 1:
                time.sleep(0.02)

    def bouton(self, enfonce, nom="gauche"):
        self._geste(f"{nom} {int(enfonce)}")

    def clic(self, x, y, nom="gauche"):
        self.va(x, y)
        # Une passe entre chaque geste, comme une main : egui lit le survol avant l'appui.
        time.sleep(0.08)
        self.bouton(True, nom)
        time.sleep(0.05)
        self.bouton(False, nom)

    def glisser(self, de, a, pas=12):
        self.va(*de)
        time.sleep(0.08)
        self.bouton(True)
        time.sleep(0.05)
        self.va(*a, pas=pas)
        time.sleep(0.08)
        self.bouton(False)

    def touche(self, touche, *avec):
        """Frappe `touche`, nommée par sa place sur un AZERTY belge, `avec` tenues."""
        masque = 0
        for m in avec:
            code, bit = MODIFICATEURS[m]
            masque |= bit
            self._geste(f"touche {code} 1")
            self._geste(f"modificateurs {masque}")
        self._geste(f"touche {TOUCHES[touche]} 1")
        time.sleep(0.04)
        self._geste(f"touche {TOUCHES[touche]} 0")
        for m in reversed(avec):
            code, bit = MODIFICATEURS[m]
            masque &= ~bit
            self._geste(f"touche {code} 0")
            self._geste(f"modificateurs {masque}")

    def enfoncer(self, touche, oui):
        """Tient `touche`, ou la relâche."""
        self._geste(f"touche {TOUCHES[touche]} {int(oui)}")

    def tenir(self, modificateur, oui):
        code, bit = MODIFICATEURS[modificateur]
        self._geste(f"touche {code} {int(oui)}")
        self._geste(f"modificateurs {bit if oui else 0}")

    # --- Ce qui se lit --------------------------------------------------------------------

    def image(self, nom, ecran="WAYLAND-1"):
        chemin = self.travail / nom
        subprocess.run(["grim", "-o", ecran, chemin], env=self.env, check=True)
        return chemin

    def presse_papiers(self, type_mime=None):
        commande = ["wl-paste", "--no-newline"] + (["-t", type_mime] if type_mime else ["-l"])
        r = subprocess.run(commande, env=self.env, capture_output=True, timeout=10)
        return r.stdout if type_mime else r.stdout.decode().split()
