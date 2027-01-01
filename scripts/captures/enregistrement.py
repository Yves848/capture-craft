"""Un enregistrement fait avec l'application, pour le site : le film, et l'écran avant et pendant.

Usage : python3 scripts/captures/enregistrement.py [SORTIE] [BINAIRE]

Le banc Linux (scripts/banc-linux/banc.py) loge un Hyprland à part de la session ; un Chromium au
profil neuf y joue `enregistrement.html`, une réservation inventée. Dans chaque langue, l'application
filme une période de la page, pour que le film boucle. SORTIE reçoit, tels quels, le MP4 de
l'application, et deux images de l'écran : la région posée, puis l'enregistrement en cours.
"""

import shutil
import subprocess
import sys
import time
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[1]
sys.path.insert(0, str(RACINE / "scripts/banc-linux"))
import verifier  # noqa: E402
from banc import attendre  # noqa: E402

SANS_DECOR = """
hl.config({
  general = { gaps_in = 0, gaps_out = 0, border_size = 0 },
  decoration = { rounding = 0, shadow = { enabled = false } },
})
"""
LOCALES = {"fr": {"LANG": "fr_BE.UTF-8", "LANGUAGE": "fr"}, "en": {"LANG": "en_US.UTF-8", "LANGUAGE": "en"}}
# Du bas à droite vers le haut à gauche : la barre des modes couvre le haut de l'écran.
REGION = ((1120, 524), (320, 60))
PERIODE = 8.0


def ecran(b, nom):
    """L'écran vu du sway qui loge Hyprland : lui seul voit le contour et le panneau, que
    l'application tient hors de toute capture."""
    chemin = b.travail / nom
    subprocess.run(["grim", "-o", "HEADLESS-1", chemin], check=True, env={**b.env, "WAYLAND_DISPLAY": "wayland-1"})
    return chemin


def filmer(langue, sortie):
    travail = RACINE / f"target/captures/enregistrement-{langue}"
    shutil.rmtree(travail, ignore_errors=True)
    with verifier.Essai(travail, suite=SANS_DECOR) as b:
        b.env.update(LOCALES[langue])
        b.lancer()
        # Sans barre où poser son icône, l'application s'arrêterait avec son accueil : il part
        # sur un autre espace.
        accueil = b.fenetre("Capture-Craft")["address"]
        b.lua(f'hl.dispatch(hl.dsp.window.move({{workspace="5", follow=false, window="address:{accueil}"}}))')
        b._lancer(["chromium", f"--user-data-dir={b.travail / 'navigateur'}", "--ozone-platform=wayland",
                   "--no-first-run", "--password-store=basic", "--disable-sync", "--disable-background-networking",
                   f"--app=file://{ICI / 'enregistrement.html'}?langue={langue}"],
                  {**b.env, "HOME": str(b.travail)}, "chromium.log")
        b.fenetre("Trajet", 40)
        attendre("la page affichée", lambda: min(b.pixel(1400, 780)) > 200, 20)
        b.va(720, 760)
        time.sleep(1)
        b.hypr("dismissnotify")
        time.sleep(0.8)
        b.selection()
        b.touche("v")
        time.sleep(1)  # au premier passage, la barre se dessine encore
        # Au premier passage l'application dessine en retard : chaque temps du geste attend le sien,
        # sinon la région se ferme là où la souris est allée ensuite.
        b.va(*REGION[0])
        time.sleep(0.5)
        b.bouton(True)
        time.sleep(0.3)
        b.va(*REGION[1], pas=24)
        time.sleep(1)
        b.bouton(False)
        time.sleep(1)
        b.va(720, 760)
        time.sleep(1)
        shutil.copyfile(ecran(b, "avant.png"), sortie / f"avant-{langue}.png")
        b.touche("entree")
        debut = time.monotonic()
        verifier.session_fermee(b)
        time.sleep(4)
        shutil.copyfile(ecran(b, "pendant.png"), sortie / f"pendant-{langue}.png")
        time.sleep(max(0, PERIODE + 0.5 - (time.monotonic() - debut)))
        b.touche("impr")  # le raccourci de capture arrête et garde
        film = attendre("le film rangé", lambda: next((b.travail / "bibliotheque").glob("[0-9]*/*.mp4"), None), 20)
        time.sleep(1)
        # Un tracé parti trop tard donne une région plus petite, et un film de rien.
        largeur = int.from_bytes(film.read_bytes().split(b"avc1", 2)[-1][24:26], "big")
        assert largeur > 1000, f"région mal tracée : {largeur} pixels de large"
        shutil.copyfile(film, sortie / f"enregistrement-{langue}.mp4")


def main():
    sortie = Path(sys.argv[1] if len(sys.argv) > 1 else RACINE / "target/captures/site").resolve()
    if len(sys.argv) > 2:
        verifier.BINAIRE = Path(sys.argv[2])
    sortie.mkdir(parents=True, exist_ok=True)
    for langue in LOCALES:
        filmer(langue, sortie)
        print(sortie / f"enregistrement-{langue}.mp4")


if __name__ == "__main__":
    main()
