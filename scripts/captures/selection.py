"""L'annotation à l'écran, capturée sous un vrai Hyprland : l'image qui ouvre le README.

Usage : python3 scripts/captures/selection.py [SORTIE]

capturer.mjs ne sait pas la faire : sans Hyprland, l'application n'a qu'une mire à capturer.
Le banc Linux (scripts/banc-linux/banc.py) loge ici un Hyprland sans écran, à part de la
session ; un Chromium au profil neuf y ouvre `page.html`, une boutique inventée, et une souris
virtuelle fait les gestes d'une personne. Demande ce que demande le banc, et `chromium`.
"""

import shutil
import sys
import time
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[1]
sys.path.insert(0, str(RACINE / "scripts/banc-linux"))
from banc import attendre  # noqa: E402
from verifier import Essai, session_fermee  # noqa: E402

# La page remplit l'écran : ni marge, ni bord, ni arrondi autour d'elle.
SANS_DECOR = """
hl.config({
  general = { gaps_in = 0, gaps_out = 0, border_size = 0 },
  decoration = { rounding = 0, shadow = { enabled = false } },
})
"""
ANGLAIS = {"LANG": "en_US.UTF-8", "LANGUAGE": "en"}


def page(b):
    maison = b.travail / "navigateur"
    b._lancer(["chromium", f"--user-data-dir={maison}", "--ozone-platform=wayland", "--no-first-run",
               "--password-store=basic", "--disable-sync", "--disable-background-networking",
               f"--app=file://{ICI / 'page.html'}"],
              {**b.env, **ANGLAIS, "HOME": str(b.travail)}, "chromium.log")
    f = b.fenetre("Order 48213", 40)
    attendre("la page affichée", lambda: min(b.pixel(1400, 780)) > 200, 20)
    return f


def ecrire(b, texte):
    for c in texte:
        b.touche("espace" if c == " " else c.lower(), *(["maj"] if c.isupper() else []))
        time.sleep(0.03)


def main():
    sortie = Path(sys.argv[1] if len(sys.argv) > 1 else RACINE / "docs/images/annotate-in-place.png")
    travail = RACINE / "target/captures/selection"
    shutil.rmtree(travail, ignore_errors=True)
    with Essai(travail, suite=SANS_DECOR) as b:
        b.env.update(ANGLAIS)
        (b.travail / "configuration.json").unlink(missing_ok=True)
        b.lancer()
        # Sans barre où poser son icône, l'application s'arrêterait avec son accueil : il part
        # sur un autre espace.
        accueil = b.fenetre("Capture-Craft")["address"]
        b.lua(f'hl.dispatch(hl.dsp.window.move({{workspace="5", follow=false, window="address:{accueil}"}}))')
        page(b)
        b.va(720, 700)
        time.sleep(1)
        b.hypr("dismissnotify")  # l'avertissement que Hyprland adresse à qui le lance sans son lanceur
        time.sleep(0.8)
        b.image("page.png")
        b.selection()
        b.glisser((24, 158), (764, 572), pas=24)
        time.sleep(0.8)
        b.image("zone.png")
        # Le courriel et la carte masqués, une bulle, puis la flèche vers le refus.
        b.touche("m")
        b.glisser((234, 350), (400, 378))
        b.glisser((234, 387), (418, 415))
        b.touche("d")
        b.glisser((424, 401), (560, 440))
        ecrire(b, "Check this card")
        b.touche("entree")
        b.touche("f")
        b.glisser((620, 340), (424, 270), pas=24)
        b.va(720, 700)
        time.sleep(1)
        image = b.image("annotee.png")
        sortie.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(image, sortie)
        b.touche("entree")
        attendre("la capture rangée", b.captures)
        session_fermee(b)
    print(sortie)


if __name__ == "__main__":
    main()
