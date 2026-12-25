"""Vérifie sur le banc chaque fonction de la capture sous Linux (issue #82, ADR 0057).

Usage : python3 scripts/banc-linux/verifier.py [BINAIRE] [FONCTION…]

BINAIRE : `target/release/capture-craft` par défaut — la version de débogage peint trop
lentement pour suivre une souris. FONCTION : le début du nom d'une ou de plusieurs vérifications ;
toutes par défaut. Chacune a son Hyprland et son application à elle : l'échec de l'une ne dit
rien des autres. Les images et les journaux restent dans `target/banc/verifier/`.

Demande d'abord : `cargo build --release -p ccraft-app` et
`cargo build -p ccraft-app --example gestes_de_banc`. Et, en plus de ce que demande `banc.py` :
quickshell, python3 avec GTK 4, tesseract avec l'anglais.
"""

import json
import os
import shutil
import subprocess
import sys
import time
import traceback
from concurrent.futures import ThreadPoolExecutor
from contextlib import suppress
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from banc import ICI, RACINE, Banc, Delai, attendre  # noqa: E402

SORTIE = RACINE / "target/banc/verifier"
VERIFICATIONS = []
BINAIRE = RACINE / "target/release/capture-craft"


def verifie(f):
    VERIFICATIONS.append(f)
    return f


def taille(chemin):
    octets = Path(chemin).read_bytes()
    assert octets[:8] == b"\x89PNG\r\n\x1a\n", f"{chemin} n'est pas un PNG"
    return int.from_bytes(octets[16:20], "big"), int.from_bytes(octets[20:24], "big")


def reglages(b, version, **champs):
    """Écrit la configuration du banc : celle de l'essai du dépôt, et ces champs."""
    configuration = json.loads((RACINE / "essai/configuration.json").read_text())
    configuration["version"] = version
    (b.travail / "configuration.json").write_text(json.dumps({**configuration, **champs}))


BLANC = (255, 255, 255)
# Le fond des menus et des cartes : `apparence::PANNEAU`, tel que l'écran le rend.
FOND_DU_MENU = bytes((30, 36, 56))
CTRL, MAJ = 4, 1


def touches(b):
    """Les raccourcis pris à Hyprland : la touche et ses modificateurs, triés."""
    return sorted((r["keycode"], r["modmask"]) for r in b.raccourcis())


def reglages_du_bureau(b):
    """Ce que la sélection change le temps de s'ouvrir, tel que le bureau s'en sert : l'animation
    que chacune suit, héritée ou écrite, et le voile. Hyprland 0.57 dit en plus si une valeur a
    été écrite ; une fois écrite, rien ne la « désécrit » avant la relecture de sa configuration."""
    toutes = {a["name"]: a for groupe in b.json("animations") for a in groupe if "enabled" in a}

    def suivie(nom, *parents):
        a = toutes[nom]
        if not a["overridden"] and parents:
            return suivie(*parents)
        return a["enabled"], a["speed"], a["bezier"], a["style"]

    return (suivie("specialWorkspaceIn", "specialWorkspace", "workspaces", "global"),
            suivie("specialWorkspaceOut", "specialWorkspace", "workspaces", "global"),
            b.json("getoption decoration:dim_special")["float"])


def vignette_d_abord(b, **champs):
    """La capture se range au relâché, et sa vignette paraît : ce que suppose toute vérification
    qui ne porte pas sur l'annotation à l'écran, le défaut.

    Le filigrane est le seul champ qu'une configuration ne peut pas taire. Sans lui, elle est
    illisible en entier : l'application le dit à l'accueil et prend ses défauts, dont
    l'annotation à l'écran (issue #242)."""
    dessin = json.loads((RACINE / "essai/configuration.json").read_text())["filigrane"]["dessin"]
    sans_filigrane = {"a_la_copie": False, "a_l_enregistrement": False, "dessin": dessin}
    (b.travail / "configuration.json").write_text(json.dumps(
        {"format": "capture-craft/configuration", "version": 6, "filigrane": sans_filigrane,
         "apres_capture": ["vignette"], **champs}))


class Essai(Banc):
    """Un banc, l'application lancée, et ce que les vérifications ont en commun."""

    # Ce que l'application peut rendre à la fin d'une vérification.
    fins = (None, 0)

    def lancer(self, **env):
        self.demarrer_l_application(BINAIRE, **env)
        attendre("l'accueil", lambda: self.montrees("Capture-Craft"), 20)
        attendre("le raccourci", lambda: self.raccourcis())

    def raccourcis(self):
        return [b for b in self.json("binds") if b["description"] == "Capture-Craft"]

    def captures(self):
        # Rangées par mois ; les originaux sont à part, dans `.originaux`.
        return sorted((self.travail / "bibliotheque").glob("[0-9]*/*.png"), key=lambda p: p.stat().st_mtime)

    def provenance(self):
        documents = list((self.travail / "bibliotheque").rglob("*.json"))
        return [json.loads(d.read_text()).get("provenance") or {} for d in documents]

    def selection(self, touche="impr", *avec):
        self.touche(touche, *avec)
        fenetres = attendre("la sélection sur les deux écrans",
                            lambda: len(f := self.montrees("capture-craft-selection-")) == 2 and f)
        # Le clavier est à l'écran du pointeur : `Échap` et les lettres y vont.
        attendre("le clavier à la sélection",
                 lambda: self.json("activewindow").get("title", "").startswith("capture-craft-selection-"))
        time.sleep(0.4)
        return fenetres

    def capturer(self, de=(200, 200), a=(600, 450)):
        avant = len(self.captures())
        connues = {c["title"] for c in self.fenetres("capture-craft-vignette-")}
        self.selection()
        self.glisser(de, a)
        try:
            attendre("la capture rangée", lambda: len(self.captures()) == avant + 1)
        except Delai as e:
            if self.montrees("capture-craft-selection-"):
                raise Delai(f"{e} ; la zone s'annote à l'écran, la configuration du banc "
                            "n'est pas appliquée") from None
            raise
        # Les cartes d'avant se rouvrent avec la nouvelle, et parfois avant elle.
        attendre("la nouvelle vignette", lambda: {
            c["title"] for c in self.fenetres("capture-craft-vignette-")} - connues)
        return self.carte()

    def actif(self):
        return self.json("activewindow").get("title", "")

    def speciaux(self):
        return [m["specialWorkspace"]["name"] for m in self.json("monitors")]

    def pixel(self, x, y):
        """La couleur du bureau en ce point."""
        r = subprocess.run(["grim", "-t", "ppm", "-g", f"{x},{y} 1x1", "-"], env=self.env,
                           capture_output=True, check=True)
        return tuple(r.stdout[-3:])

    def carte(self):
        """La vignette la plus récente, arrêtée à sa place."""
        carte = self.fenetre("capture-craft-vignette-")

        def arretee():
            nonlocal carte
            cartes = self.fenetres("capture-craft-vignette-")
            avant, carte = carte, max(cartes, key=lambda c: int(c["title"].rsplit("-", 1)[1]))
            time.sleep(0.15)
            return avant["at"] == carte["at"] and avant["title"] == carte["title"]

        attendre("la vignette à sa place", arretee)
        return carte

    def ecran(self):
        """Les pixels de WAYLAND-1 : largeur, octets RVB."""
        r = subprocess.run(["grim", "-o", "WAYLAND-1", "-t", "ppm", "-"], env=self.env,
                           capture_output=True, check=True).stdout
        _, l, h, _ = r[:40].split(maxsplit=4)[:4]
        return int(l), r[-int(l) * int(h) * 3:]

    def ouvrir_le_menu(self, x, y):
        """Ouvre le menu du clic droit sur un bureau blanc, et rend son cadre, en points."""
        self.clic(x, y, nom="droit")
        self.fenetre("capture-craft-menu-")
        time.sleep(0.8)
        assert self.pixel(100, 100) == (255, 255, 255), "le menu voile l'écran"
        largeur, pixels = self.ecran()
        fond = FOND_DU_MENU
        siens = [i // 3 for i in range(0, len(pixels), 3) if pixels[i:i + 3] == fond]
        assert siens, "aucun menu à l'écran"
        colonnes, rangs = [i % largeur for i in siens], [i // largeur for i in siens]
        echelle = largeur / 1440
        return [min(colonnes) / echelle, min(rangs) / echelle, max(colonnes) / echelle, max(rangs) / echelle]

    def choisir(self, cadre, hauteur):
        """Clique la ligne du menu à cette part de sa hauteur."""
        x0, y0, x1, y1 = cadre
        self.clic((x0 + x1) / 2, y0 + (y1 - y0) * hauteur)

    def choisir_dans_l_icone(self, debut):
        y = next(y for y, t in self.menu_de_l_icone() if t.startswith(debut))
        self.clic(100, y)

    def fermer(self, fenetre):
        self.lua(f'hl.dispatch(hl.dsp.window.close({{window="address:{fenetre["address"]}"}}))')

    def milieu(self, fenetre, dx=0.5, dy=0.5):
        (x, y), (l, h) = fenetre["at"], fenetre["size"]
        return x + l * dx, y + h * dy

    def voisine(self, fichier=RACINE / "essai/capture.png"):
        journal = open(self.travail / "voisine.log", "w")
        self.processus.append(subprocess.Popen(
            [sys.executable, ICI / "voisine.py", fichier], env={**self.env, "GDK_BACKEND": "wayland"},
            stdout=journal, stderr=subprocess.STDOUT, start_new_session=True))
        voisine = self.fenetre("Voisine", 20)
        # Elle s'ouvre en fondu : ses couleurs ne servent de repère qu'une fois pleines.
        x, y = voisine["at"]
        attendre("la voisine à ses couleurs", lambda: self.pixel(x + 40, y + 60) == BLANC)
        return voisine

    def deposes(self):
        texte = (self.travail / "voisine.log").read_text()
        return [l.removeprefix("DEPOSE ") for l in texte.splitlines() if l.startswith("DEPOSE ")]

    def barre(self):
        self._lancer(["quickshell", "-p", str(ICI / "barre.qml")], self.env, "barre.log")
        attendre("la barre", lambda: any(m["reserved"][1] == 30 for m in self.json("monitors")), 20)

    def menu_de_l_icone(self):
        """Ouvre le menu de l'icône, et rend ses lignes : (hauteur, texte)."""
        self.clic(15, 15)
        journal = self.travail / "barre.log"
        attendre("le menu de l'icône", lambda: "LIGNE" in journal.read_text())
        time.sleep(0.4)
        lignes = {}
        for ligne in journal.read_text().splitlines():
            if "LIGNE " in ligne:
                _, _, reste = ligne.partition("LIGNE ")
                index, _y, separateur, _enfants, texte = (reste.split(" ", 4) + [""])[:5]
                lignes[int(index)] = (separateur == "true", texte)
        y, rendues = 30, []
        for _, (separateur, texte) in sorted(lignes.items()):
            haut = 6 if separateur else 24
            rendues.append((y + haut / 2, texte))
            y += haut
        return rendues


# --- Les vérifications -------------------------------------------------------------------------------


@verifie
def lancement(b):
    b.lancer()
    accueil = b.montrees("Capture-Craft")[0]
    assert accueil["floating"] and accueil["size"][0] == 520, accueil
    # La capture, et Montrer en direct.
    assert touches(b) == [(74, CTRL | MAJ), (107, 0)], b.raccourcis()
    b.image("accueil.png")


@verifie
def zone(b):
    b.lancer()
    carte = b.capturer((200, 200), (600, 450))
    l, h = taille(b.captures()[0])
    # 400 × 250 points, à 1,333 : les pixels de l'écran, pas ses points.
    assert abs(l - 533) <= 2 and abs(h - 333) <= 2, (l, h)
    assert carte["pinned"] and carte["floating"]
    x, y = b.milieu(carte)
    assert x < 360 and y > 600 or x > 1080 and y > 600, carte["at"]
    b.image("vignette.png")


@verifie
def bureau_rendu(b):
    """Après la sélection : ni assombri, ni privé de clavier, et le pointeur où il était."""
    b.voisine()
    b.lancer()
    time.sleep(0.5)
    clair = b.pixel(100, 100)
    avant = reglages_du_bureau(b)
    for n in range(3):
        carte = b.capturer()
        assert b.pixel(100, 100) == clair == (255, 255, 255), (n, clair, b.pixel(100, 100))
        assert b.speciaux() == ["", ""], b.speciaux()
        assert b.actif() == carte["title"], f"le clavier est à « {b.actif()} »"
        assert b.pointeur() == (600, 450), b.pointeur()
    b.touche("echap")
    attendre("une carte fermée au clavier", lambda: len(b.fenetres("capture-craft-vignette-")) == 2)
    for capture in b.captures():
        image = subprocess.run(["magick", capture, "-format", "%[fx:maxima]", "info:"],
                               capture_output=True, text=True, check=True).stdout
        assert float(image) == 1, f"{capture.name} est assombrie : {image}"
    assert reglages_du_bureau(b) == avant, (avant, reglages_du_bureau(b))


def devant_un_bloc_notes(b):
    v = b.voisine()
    b.barre()
    b.lancer()
    b.fermer(b.montrees("Capture-Craft")[0])
    b.lua(f'hl.dispatch(hl.dsp.window.move({{workspace="special:scratchpad", follow=false, '
          f'window="address:{v["address"]}"}}))')
    b.lua('hl.dispatch(hl.dsp.workspace.toggle_special("scratchpad"))')
    attendre("le bloc-notes", lambda: b.speciaux() == ["special:scratchpad", ""])
    time.sleep(0.6)


@verifie
def espace_special_rendu(b):
    """Le bloc-notes qu'on avait ouvert revient, et il est dans la capture."""
    devant_un_bloc_notes(b)
    b.selection()
    b.touche("echap")
    attendre("le bloc-notes revenu", lambda: b.speciaux() == ["special:scratchpad", ""])
    b.selection()
    b.glisser((200, 200), (600, 450))
    attendre("la capture rangée", b.captures)
    assert b.speciaux() == ["special:scratchpad", ""], b.speciaux()


def annoter(b, de=(200, 200), a=(600, 450), rang=0):
    """Trace une zone, et rend la fenêtre où elle s'annote : celle de son écran, seule restée."""
    b.selection()
    b.glisser(de, a)
    fenetre = f"capture-craft-selection-{rang}"
    attendre("les autres écrans rendus", lambda: [
        f["title"] for f in b.montrees("capture-craft-selection-")] == [fenetre])
    attendre("le clavier à la session", lambda: b.actif() == fenetre)
    time.sleep(0.5)
    assert not b.captures(), "la zone s'est rangée avant qu'on l'annote"
    return fenetre


def sur_l_ecran(b):
    """Le défaut : sans configuration, la zone s'annote sur l'écran figé (issue #83, ADR 0060)."""
    (b.travail / "configuration.json").unlink()
    b.lancer()


def session_fermee(b):
    attendre("la session fermée", lambda: not b.fenetres("capture-craft-selection-"))


def document(b):
    (d,) = (b.travail / "bibliotheque").rglob("*.json")
    return json.loads(d.read_text())


@verifie
def annoter_puis_copier(b):
    """La zone s'annote où elle est, se retaille, et Entrée la copie et la range : elle seule."""
    b.voisine()
    sur_l_ecran(b)
    clair = b.pixel(100, 100)
    annoter(b)
    # La sélection assombrit un peu tout l'écran, l'annotation bien plus, et hors de la zone
    # seulement : la première image de la session se reconnaît à cela.
    attendre("le reste de l'écran voilé", lambda: max(b.pixel(100, 700)) < 150)
    b.image("session.png")
    avant = b.pixel(400, 300)
    b.touche("r")
    b.glisser((260, 260), (420, 360))
    # La poignée du coin est 7 points hors de la zone.
    b.glisser((607, 457), (707, 507))
    b.va(400, 300)
    time.sleep(0.3)
    b.image("annotee.png")
    b._geste("touche 57 1")
    time.sleep(0.4)
    b.image("sans-controles.png")
    b._geste("touche 57 0")
    b.touche("entree")
    attendre("la capture rangée", b.captures)
    session_fermee(b)
    (l, h), origine = taille(b.captures()[0]), document(b)["origine"]
    assert abs(l - 667) <= 3 and abs(h - 400) <= 3, (l, h)
    assert (origine["largeur"], origine["hauteur"]) == (l, h), "l'original porte plus que la zone"
    assert [a["type"] for a in document(b)["annotations"]] == ["rectangle"], document(b)
    attendre("l'image copiée", lambda: "image/png" in b.presse_papiers())
    attendre("le bureau rendu", lambda: b.pixel(100, 100) == clair)
    assert b.speciaux() == ["", ""], b.speciaux()
    assert not b.fenetres("capture-craft-vignette-"), "la vignette paraît aussi"
    apres = b.pixel(400, 300)
    assert avant == apres, f"la zone a changé de place ou de couleur : {avant}, puis {apres}"


def pave_coupe(b):
    """Le pavé tactile se coupe-t-il pendant la frappe ? La souris du banc, virtuelle, n'en
    dépend pas : c'est le réglage qui se lit."""
    return b.json("getoption input:touchpad:disable_while_typing")["bool"]


@verifie
def espace_deplace_la_zone(b):
    """Espace tenue, un glisser déplace la zone, pendant le tracé puis posée par `L`. Le pavé
    tactile n'est pas coupé pendant ce temps, et l'est de nouveau après (issue #241)."""
    def ou():
        """Sous la zone d'origine seulement, puis sous la zone déplacée seulement : l'écran y
        est-il à découvert ? Ailleurs, il est voilé."""
        return b.pixel(230, 230) == clair, b.pixel(680, 270) == clair

    def ranger(n):
        attendre("le clavier à la session", lambda: b.actif() == "capture-craft-selection-0")
        time.sleep(0.5)
        b.touche("entree")
        attendre("la capture rangée", lambda: len(b.captures()) == n)
        session_fermee(b)
        attendre("le pavé tactile rendu", lambda: pave_coupe(b))

    assert pave_coupe(b), "le défaut de Hyprland a changé"
    b.voisine()
    sur_l_ecran(b)
    clair = b.pixel(230, 230)
    annoter(b)
    ranger(1)

    b.selection()
    coupe = pave_coupe(b)
    b.va(200, 200)
    time.sleep(0.08)
    b.bouton(True)
    b.va(600, 450, pas=12)
    # Une passe après le dernier mouvement : Espace ne compte que pour les suivants.
    time.sleep(0.2)
    b.enfoncer("espace", True)
    time.sleep(0.1)
    b.va(700, 500, pas=12)
    time.sleep(0.1)
    b.image("trace-deplace.png")
    tracee = ou()
    b.bouton(False)
    b.enfoncer("espace", False)
    ranger(2)

    b.selection()
    b.touche("l")
    time.sleep(0.2)
    b.enfoncer("espace", True)
    b.glisser((500, 400), (400, 350))
    b.enfoncer("espace", False)
    time.sleep(0.2)
    b.image("posee-deplacee.png")
    posee = ou()
    # La première Entrée prend la zone, la seconde finit l'annotation.
    b.touche("entree")
    ranger(3)

    assert tracee == (False, True), f"le tracé n'a pas suivi : {tracee}"
    assert posee == (True, False), f"la zone posée n'a pas suivi : {posee}"
    # Au pixel près : ce que l'arrondi de la densité laisse.
    for l, h in map(taille, b.captures()):
        assert abs(l - 534) <= 2 and abs(h - 334) <= 2, (l, h)
    assert not coupe, "le pavé tactile est coupé pendant la sélection"


@verifie
def espace_deplace_la_zone_annotee(b):
    """Pendant l'annotation, le défaut, Espace tenue déplace la zone aussi (issue #241)."""
    b.voisine()
    sur_l_ecran(b)
    annoter(b)
    coupe = pave_coupe(b)
    b.va(720, 700)
    time.sleep(0.2)
    # Près du bord gauche de la zone : voilé une fois qu'elle est partie.
    dedans = b.pixel(230, 300)
    b.enfoncer("espace", True)
    b.glisser((400, 300), (500, 350))
    b.enfoncer("espace", False)
    b.va(720, 700)
    time.sleep(0.4)
    b.image("deplacee.png")
    assert b.pixel(230, 300) != dedans, "la zone n'a pas bougé"
    b.touche("entree")
    attendre("la capture rangée", b.captures)
    session_fermee(b)
    l, h = taille(b.captures()[0])
    assert abs(l - 533) <= 2 and abs(h - 333) <= 2, (l, h)
    attendre("le pavé tactile rendu", lambda: pave_coupe(b))
    assert not coupe, "le pavé tactile est coupé pendant l'annotation"


@verifie
def annoter_puis_epingler(b):
    """L'épingle se pose exactement où était la zone."""
    b.voisine()
    sur_l_ecran(b)
    annoter(b)
    b.touche("p", "ctrl")
    e = b.fenetre("capture-craft-epingle-")
    session_fermee(b)
    time.sleep(0.5)
    e = b.fenetre("capture-craft-epingle-")
    b.image("epingle.png")
    assert all(abs(x - y) <= 1 for x, y in zip(e["at"] + e["size"], (200, 200, 400, 250))), e
    assert e["pinned"], e


@verifie
def annoter_sur_le_deuxieme_ecran(b):
    sur_l_ecran(b)
    b.va(2000, 500)
    annoter(b, (1700, 300), (2000, 500), rang=1)
    b.image("session.png", "HEADLESS-2")
    b.touche("entree")
    attendre("la capture rangée", b.captures)
    l, h = taille(b.captures()[0])
    assert abs(l - 300) <= 2 and abs(h - 200) <= 2, (l, h)


@verifie
def renoncer_a_annoter(b):
    """Échap rend le bureau tel quel ; avec une annotation, il demande d'abord."""
    (b.travail / "configuration.json").unlink()
    devant_un_bloc_notes(b)
    annoter(b)
    b.touche("echap")
    session_fermee(b)
    attendre("le bloc-notes revenu", lambda: b.speciaux() == ["special:scratchpad", ""])
    fenetre = annoter(b)
    b.touche("f")
    b.glisser((260, 260), (420, 360))
    time.sleep(0.3)
    b.touche("echap")
    time.sleep(0.5)
    b.image("question.png")
    assert b.actif() == fenetre, "la session s'est fermée sur une annotation"
    assert not b.captures()


@verifie
def raccourci_pendant_l_annotation(b):
    """Le raccourci pressé pendant qu'on annote ne perd rien, et n'ouvre pas d'autre sélection."""
    sur_l_ecran(b)
    fenetre = annoter(b)
    b.touche("impr")
    time.sleep(0.8)
    assert [f["title"] for f in b.fenetres("capture-craft-selection-")] == [fenetre]
    b.touche("entree")
    attendre("la capture rangée", b.captures)
    session_fermee(b)
    # Et la suivante s'ouvre.
    b.selection()


@verifie
def sans_pointeur(b):
    """Le pointeur, que Hyprland dessine ici dans l'image, n'est pas dans la capture."""
    b.lancer()
    b.va(1800, 400)
    b.selection()
    b.touche("f")
    b.clic(1800, 400)
    attendre("la capture rangée", b.captures)
    r = subprocess.run(["magick", b.captures()[0], "-crop", "40x40+350+390", "-format", "%k", "info:"],
                       capture_output=True, text=True, check=True).stdout
    assert r == "1", f"{r} couleurs là où est le pointeur"
    assert not b.json("getoption cursor:invisible").get("int"), "le pointeur est resté caché"


@verifie
def zone_sur_le_deuxieme_ecran(b):
    b.lancer()
    b.va(2000, 500)
    b.selection()
    assert b.json("activewindow")["title"] == "capture-craft-selection-1"
    b.image("selection.png", "HEADLESS-2")
    b.glisser((1700, 300), (2000, 500))
    attendre("la capture rangée", b.captures)
    l, h = taille(b.captures()[0])
    assert abs(l - 300) <= 2 and abs(h - 200) <= 2, (l, h)
    assert b.carte()["monitor"] == 1


@verifie
def fenetre(b):
    b.lancer()
    v = b.voisine()
    b.selection()
    b.touche("w")
    b.va(*b.milieu(v))
    time.sleep(0.3)
    b.image("selection.png")
    b.clic(*b.milieu(v))
    attendre("la capture rangée", b.captures)
    assert "Voisine du banc" in json.dumps(b.provenance(), ensure_ascii=False), b.provenance()


@verifie
def ecran_entier(b):
    b.lancer()
    b.va(400, 400)
    b.selection()
    b.touche("f")
    b.clic(400, 400)
    attendre("la capture rangée", b.captures)
    assert taille(b.captures()[0]) == (1920, 1080)


@verifie
def devant_une_fenetre_en_plein_ecran(b):
    b.lancer()
    v = b.voisine()
    b.lua(f'hl.dispatch(hl.dsp.focus({{window="address:{v["address"]}"}}))')
    b.lua("hl.dispatch(hl.dsp.window.fullscreen())")
    attendre("le plein écran", lambda: b.fenetre("Voisine")["fullscreen"] == 2)
    b.capturer()
    assert b.fenetre("Voisine")["fullscreen"] == 2, "la capture a sorti la fenêtre du plein écran"


@verifie
def echap(b):
    b.lancer()
    b.selection()
    b.touche("echap")
    attendre("la sélection fermée", lambda: not b.fenetres("capture-craft-selection-"))
    attendre("l'accueil revenu", lambda: b.montrees("Capture-Craft"))
    assert not b.captures()


@verifie
def rouvrir_aussitot(b):
    """Le raccourci pressé dès la sélection fermée en ouvre une autre, à chaque fois. Devant un
    bloc-notes : l'espace rendu se voit plus tôt, et l'appui tombe dans la passe qui suit."""
    devant_un_bloc_notes(b)
    for _ in range(12):
        b.selection()
        b.touche("echap")
        attendre("le bloc-notes revenu", lambda: b.speciaux() == ["special:scratchpad", ""])


@verifie
def derniere_zone(b):
    b.lancer()
    b.capturer()
    b.selection()
    b.touche("l")
    time.sleep(0.2)
    b.touche("entree")
    attendre("la même zone", lambda: len(b.captures()) == 2)
    assert taille(b.captures()[0]) == taille(b.captures()[1])


@verifie
def zone_etiree(b):
    """La zone reprise par `L` s'étire par une poignée, et reste posée."""
    b.lancer()
    b.capturer()
    b.selection()
    b.touche("l")
    time.sleep(0.2)
    # La poignée du coin est 7 points hors de la zone.
    b.glisser((607, 457), (707, 507))
    time.sleep(0.3)
    b.image("etiree.png")
    assert len(b.captures()) == 1, "étirer a pris la zone"
    b.touche("entree")
    attendre("la zone étirée", lambda: len(b.captures()) == 2)
    (l, h), (l2, h2) = map(taille, b.captures())
    assert abs(l2 - l - 133) <= 3 and abs(h2 - h - 67) <= 3, (l, h, l2, h2)


@verifie
def couleur(b):
    b.lancer()
    b.selection()
    b.va(300, 300)
    time.sleep(0.2)
    b.touche("c")
    attendre("la couleur copiée", lambda: b.presse_papiers("text/plain").startswith(b"#"))


@verifie
def texte(b):
    b.lancer()
    v = b.voisine()
    b.selection()
    b.touche("t")
    (x, y), (l, h) = v["at"], v["size"]
    b.glisser((x + 4, y + 40), (x + l / 2 - 4, y + h - 4))
    lu = attendre("le texte copié", lambda: b.presse_papiers("text/plain"), 30).decode()
    b.carte()
    b.image("lecture.png")
    for mot in ("Bonjour", "Facture 2026-118", "alice@example.test"):
        assert mot in lu, lu


@verifie
def presse_papiers_seulement(b):
    b.lancer()
    b.voisine()
    b.selection()
    b.va(200, 200)
    b.tenir("ctrl", True)
    b.glisser((200, 200), (600, 450))
    b.tenir("ctrl", False)
    attendre("l'image copiée", lambda: "image/png" in b.presse_papiers())
    carte = b.carte()
    b.image("volante.png")
    assert not b.captures(), "la capture est entrée dans la bibliothèque"
    assert b.json("activewindow").get("title") != carte["title"], "la carte a pris le clavier"


@verifie
def copie(b):
    b.lancer()
    carte = b.capturer()
    b.va(*b.milieu(carte))
    attendre("le clavier à la vignette", lambda: b.json("activewindow").get("title") == carte["title"])
    b.touche("c", "ctrl")
    formats = attendre("la copie", lambda: "image/png" in (f := b.presse_papiers()) and f)
    assert "text/uri-list" in formats, formats
    image = b.presse_papiers("image/png")
    (b.travail / "copie.png").write_bytes(image)
    assert taille(b.travail / "copie.png") == taille(b.captures()[0])
    adresse = b.presse_papiers("text/uri-list").decode().strip()
    assert adresse.startswith("file:///") and " " not in adresse, adresse
    from urllib.parse import unquote
    assert Path(unquote(adresse.removeprefix("file://"))).read_bytes() == image


@verifie
def glisser_vers_une_application(b):
    vignette_d_abord(b, vignette={"fermer_apres_glisser": True})
    b.lancer()
    v = b.voisine()
    b.lua(f'hl.dispatch(hl.dsp.window.float({{window="address:{v["address"]}"}}))')
    b.lua(f'hl.dispatch(hl.dsp.window.move({{x=300, y=80, window="address:{v["address"]}"}}))')
    carte = b.capturer()
    v = b.fenetre("Voisine")
    b.va(*b.milieu(carte, 0.5, 0.3))
    time.sleep(0.2)
    b.bouton(True)
    b.va(*b.milieu(v, 0.75), pas=25)
    time.sleep(0.2)
    b.image("glisser.png")
    b.bouton(False)
    recu = attendre("le dépôt chez la voisine", b.deposes)
    assert recu == [str(b.captures()[0])], recu
    attendre("la vignette fermée par le dépôt", lambda: not b.fenetres("capture-craft-vignette-"))


@verifie
def glisser_vers_l_editeur(b):
    b.lancer()
    accueil = b.montrees("Capture-Craft")[0]
    # Le bouton *Éditeur* : compté du haut, un message fait grandir la fenêtre par le bas.
    b.clic(accueil["at"][0] + 380, accueil["at"][1] + 205)
    editeur = attendre("l'éditeur", lambda: next(
        (f for f in b.montrees() if f["class"] == "capture-craft" and f["size"][0] > 700), None))
    attendre("l'accueil effacé", lambda: not b.montrees("Capture-Craft"))
    v = b.voisine()
    time.sleep(1)
    (x, y), (l, h) = v["at"], v["size"]
    editeur = next(f for f in b.fenetres() if f["address"] == editeur["address"])
    b.va(x + l * 0.25, y + h * 0.5)
    b.bouton(True)
    b.va(*b.milieu(editeur), pas=25)
    time.sleep(0.3)
    b.image("survol.png")
    b.bouton(False)
    attendre("l'image ouverte", lambda: "capture.png" in next(
        f for f in b.fenetres() if f["address"] == editeur["address"])["title"])
    time.sleep(0.5)
    b.image("editeur.png")
    b.fermer(editeur)
    attendre("l'accueil revenu", lambda: b.montrees("Capture-Craft"))


@verifie
def pile(b):
    b.lancer()
    premiere = b.capturer()
    b.capturer((250, 250), (500, 400))
    cartes = {c["title"]: c["at"] for c in b.montrees("capture-craft-vignette-")}
    assert len(cartes) == 2 and len({tuple(p) for p in cartes.values()}) == 2, cartes
    assert cartes[premiere["title"]][1] < premiere["at"][1], "la première n'a pas laissé sa place"
    b.image("pile.png")
    b.va(*b.milieu(b.carte()))
    time.sleep(0.3)
    b.touche("echap")
    attendre("une carte fermée", lambda: len(b.fenetres("capture-craft-vignette-")) == 1)


@verifie
def menu_de_la_vignette(b):
    b.voisine()
    b.lancer()
    milieu = b.milieu(b.capturer())
    b.ouvrir_le_menu(*milieu)
    b.image("menu.png")
    b.clic(720, 200)
    attendre("le menu fermé par un clic à côté", lambda: not b.fenetres("capture-craft-menu-"))
    assert b.fenetres("capture-craft-vignette-")
    b.choisir(b.ouvrir_le_menu(*milieu), 0.71)
    b.fenetre("capture-craft-epingle-")


def epingler(b):
    carte = b.capturer()
    (x, y), (l, _) = carte["at"], carte["size"]
    b.va(*b.milieu(carte))
    time.sleep(0.5)
    b.clic(x + l - 19, y + 19)
    return b.fenetre("capture-craft-epingle-")


@verifie
def epingle(b):
    b.lancer()
    e = epingler(b)
    time.sleep(0.5)
    e = b.fenetre("capture-craft-epingle-")
    assert e["pinned"] and e["floating"], e
    assert abs(e["size"][0] - 400) <= 2 and abs(e["size"][1] - 250) <= 2, e["size"]
    b.image("epingle.png")
    lire = lambda quoi: b.hypr(f"getprop address:{e['address']} {quoi}").strip()
    relue = lambda: b.fenetre("capture-craft-epingle-")
    milieu = b.milieu(e)
    b.va(*milieu)
    time.sleep(0.3)
    b.touche("droite", "maj")
    attendre("dix points à droite", lambda: relue()["at"][0] == e["at"][0] + 10)
    b.tenir("alt", True)
    for _ in range(3):
        b._geste("molette 1")
        time.sleep(0.1)
    b.tenir("alt", False)
    attendre("une opacité réduite", lambda: "0." in lire("opacity"))
    b._geste("molette 1")
    attendre("une autre taille", lambda: relue()["size"] != e["size"])
    avant = relue()["at"]
    b.glisser(milieu, (milieu[0] + 120, milieu[1] + 60))
    attendre("l'épingle déplacée", lambda: relue()["at"][0] > avant[0] + 60)
    # Changer sa taille ne la ramène pas où elle s'est ouverte.
    time.sleep(0.5)
    glissee = relue()
    b.va(*b.milieu(glissee))
    time.sleep(0.3)
    b._geste("molette 1")
    attendre("une taille de plus", lambda: relue()["size"] != glissee["size"])
    time.sleep(0.5)
    # Un point d'écart : Hyprland la recentre à chaque taille, et arrondit.
    places = [f["at"] for f in (glissee, relue())]
    assert all(abs(a - b) <= 1 for a, b in zip(*places)), places
    # Cachée le temps d'une capture, puis revenue où elle était.
    place = relue()["at"]
    b.selection()
    assert not b.montrees("capture-craft-epingle-"), "l'épingle est dans la capture"
    b.touche("echap")
    attendre("l'épingle revenue", lambda: b.montrees("capture-craft-epingle-"))
    assert relue()["at"] == place and relue()["pinned"], (relue(), place)
    # Le pointeur y est déjà : il doit en sortir pour que le clavier y revienne.
    b.va(100, 100)
    b.va(*b.milieu(relue()))
    time.sleep(0.3)
    b.touche("echap")
    attendre("l'épingle fermée", lambda: not b.fenetres("capture-craft-epingle-"))


@verifie
def menu_de_l_epingle(b):
    """Ouvre un sous-menu, puis verrouille : les clics traversent l'épingle."""
    b.voisine()
    b.barre()
    b.lancer()
    b.fermer(b.montrees("Capture-Craft")[0])
    e = epingler(b)
    time.sleep(0.5)
    milieu = b.milieu(b.fenetre("capture-craft-epingle-"))
    cadre = b.ouvrir_le_menu(*milieu)
    x0, y0, x1, y1 = cadre
    b.va((x0 + x1) / 2, y0 + (y1 - y0) * 0.25)
    time.sleep(0.6)
    l, pixels = b.ecran()
    a_droite = [i for i in range(0, len(pixels), 3)
                if pixels[i:i + 3] == FOND_DU_MENU and (i // 3) % l > (x1 + 20) * l / 1440]
    b.image("menu.png")
    assert a_droite, "le sous-menu ne s'est pas ouvert"
    b.choisir(cadre, 0.75)
    attendre("le menu fermé", lambda: not b.fenetres("capture-craft-menu-"))
    time.sleep(0.5)
    b.va(100, 400)
    b.clic(*milieu)
    attendre("le clic à la fenêtre de dessous", lambda: "Voisine" in b.actif())
    assert b.fenetres("capture-craft-epingle-")
    b.choisir_dans_l_icone("Déverrouiller les épingles")
    time.sleep(0.5)
    b.va(100, 400)
    b.clic(*milieu)
    attendre("le clic à l'épingle", lambda: b.actif().startswith("capture-craft-epingle-"))


@verifie
def prereglage(b):
    """Un préréglage : sa touche, et ce qu'il fait à la place de la vignette."""
    reglages(b, 6, prereglages=[{"nom": "Copier", "raccourci": "option+maj+F9", "actions": ["copier"]}])
    b.lancer()
    assert [t for t, _ in touches(b)] == [74, 75, 107], b.raccourcis()
    b.selection("f9", "alt", "maj")
    b.glisser((200, 200), (600, 450))
    attendre("l'image copiée", lambda: "image/png" in b.presse_papiers())
    attendre("la capture rangée", b.captures)


@verifie
def presse_papiers_epingle(b):
    b.barre()
    subprocess.run(["wl-copy", "-t", "image/png"], stdin=open(RACINE / "essai/capture.png", "rb"),
                   env=b.env, check=True, timeout=10)
    b.lancer()
    time.sleep(1)
    b.choisir_dans_l_icone("Épingler le presse-papiers")
    b.fenetre("capture-craft-epingle-")


@verifie
def texte_en_arriere_plan(b):
    """Le texte d'une capture se lit tout seul, pour la recherche et le masquage assisté."""
    b.voisine()
    b.lancer()
    b.selection()
    b.touche("f")
    b.clic(400, 400)
    attendre("la capture rangée", b.captures)
    textes = lambda: [t.read_text() for t in (b.travail / "bibliotheque").rglob("*.txt")]
    assert "alice@example.test" in attendre("le texte lu", textes, 40)[0]


def lire_a_l_ecran(b, largeur, hauteur, x, y):
    """Le texte que Tesseract lit dans ce rectangle de l'écran, en pixels."""
    image = b.image("lue.png")
    subprocess.run(["magick", image, "-crop", f"{largeur}x{hauteur}+{x}+{y}", "+repage", "-scale", "200%",
                    image], check=True)
    return subprocess.run(["tesseract", image, "-", "-l", "eng", "--psm", "6"], capture_output=True, text=True,
                          env={**os.environ, "OMP_THREAD_LIMIT": "1"}).stdout


def ouvrir_un_fichier_a_lire(b):
    """Lance l'application sur une image, comme le gestionnaire de fichiers ; rend l'éditeur."""
    v = b.voisine()
    time.sleep(0.5)
    image = b.image("a-masquer.png")
    b.fermer(v)
    b.demarrer_l_application(BINAIRE, str(image))
    return attendre("l'éditeur", lambda: next(iter(b.montrees("a-masquer.png")), None), 20)


@verifie
def ouvrir_un_fichier(b):
    """L'accueil ne reste pas, vide, par-dessus l'éditeur ; il revient quand on le ferme."""
    editeur = ouvrir_un_fichier_a_lire(b)
    time.sleep(1.5)
    b.image("editeur.png")
    assert not b.montrees("Capture-Craft"), "l'accueil est resté devant l'éditeur"
    b.fermer(editeur)
    attendre("l'accueil revenu", lambda: b.montrees("Capture-Craft"))


@verifie
def masquage_assiste(b):
    """Ce que la lecture propose se coche, et se masque."""
    ouvrir_un_fichier_a_lire(b)
    time.sleep(1)
    b.va(800, 700)
    b.touche("m")
    time.sleep(0.5)
    # Le masquage assisté, au bout des réglages de l'outil ; puis, dans son panneau, la première
    # famille et *Masquer*.
    b.clic(951, 147)
    attendre("une proposition", lambda: "propos" in lire_a_l_ecran(b, 400, 800, 1492, 160), 30)
    toile = (420, 130, 520, 570)
    avant = lire_a_l_ecran(b, *toile)
    assert "alice" in avant and "Capture-Craft" in avant, avant
    b.clic(1140, 211)
    time.sleep(0.3)
    b.clic(1187, 367)
    attendre("le courriel masqué", lambda: "alice" not in (lu := lire_a_l_ecran(b, *toile)) and "Capture-Craft" in lu)
    b.image("masque.png")


@verifie
def enregistrer_sous(b):
    debut = time.time()
    maison = b.bureau()
    b.voisine()
    b.lancer()
    b.va(*b.milieu(b.capturer()))
    time.sleep(0.4)
    b.touche("s", "ctrl")
    b.fenetre("Enregistrer l'image", 20)
    time.sleep(1)
    b.image("selecteur.png")
    b.touche("entree")
    # Le sélecteur d'Omarchy s'ouvre au dossier personnel, celui de GTK au dossier courant de
    # l'application.
    ecrite = attendre("l'image écrite", lambda: next(
        (p for d in (maison, b.travail, Path.cwd()) for p in d.glob("2*.png")
         if p.stat().st_mtime >= debut), None))
    attendre("le sélecteur fermé", lambda: not b.fenetres("Enregistrer l'image"))
    assert taille(ecrite) == taille(b.captures()[0])
    if ecrite.parent == Path.cwd():
        ecrite.unlink()


@verifie
def montrer_dans_le_dossier(b):
    b.bureau()
    v = b.voisine()
    b.barre()
    b.lancer()
    b.fermer(b.capturer())
    b.fermer(v)
    b.choisir_dans_l_icone("Ouvrir la bibliothèque")
    attendre("la bibliothèque", lambda: b.montrees("Bibliothèque"))
    time.sleep(1.5)
    b.clic(396, 253, nom="droit")
    time.sleep(0.6)
    b.clic(468, 348)
    b.fenetre(b.captures()[0].parent.name, 20)
    time.sleep(1)
    b.image("dossier.png")


@verifie
def icone(b):
    b.barre()
    b.lancer()
    time.sleep(1)
    b.image("barre.png")
    lignes = b.menu_de_l_icone()
    b.image("menu.png")
    textes = [t for _, t in lignes]
    assert any("Impr. écran" in t for t in textes), textes
    y = next(y for y, t in lignes if "cran entier" in t or "l'écran" in t.lower() and "Impr" not in t)
    b.clic(100, y)
    attendre("la capture de l'écran entier", b.captures)
    assert taille(b.captures()[0]) == (1920, 1080)


@verifie
def tache_de_fond(b):
    b.barre()
    b.lancer()
    accueil = b.montrees("Capture-Craft")[0]
    b.fermer(accueil)
    attendre("l'accueil caché", lambda: not b.montrees("Capture-Craft"))
    assert b.application.poll() is None
    carte = b.capturer()
    assert carte["at"][1] >= 30
    b.touche("echap")
    attendre("la vignette fermée", lambda: not b.fenetres("capture-craft-vignette-"))
    assert not b.montrees("Capture-Craft"), "l'accueil est revenu de lui-même"


@verifie
def touche_tenue_par_omarchy(b):
    configuration = b.travail / "hyprland.lua"
    avant = configuration.read_text()
    configuration.write_text(
        avant + '\nhl.bind("PRINT", hl.dsp.exec_cmd("true"), { description = "Screenshot" })\n')
    b.hypr("reload")
    b.demarrer_l_application(BINAIRE)
    attendre("l'accueil", lambda: b.montrees("Capture-Craft"), 20)
    time.sleep(1)
    b.image("refusee.png")
    hauteur = b.montrees("Capture-Craft")[0]["size"][1]
    assert hauteur > 388, f"l'accueil n'a pas grandi pour son message : {hauteur}"
    assert 107 not in dict(touches(b)), b.raccourcis()
    # Le conseil suivi : la touche est prise sans relancer l'application.
    configuration.write_text(configuration.read_text() + '\nhl.unbind("PRINT")\n')
    b.hypr("reload")
    attendre("la touche prise", lambda: 107 in dict(touches(b)))
    b.capturer()


@verifie
def configuration_relue(b):
    b.lancer()
    b.hypr("reload")
    attendre("le raccourci reposé", b.raccourcis)
    b.capturer()
    b.lua("hl.dispatch(hl.dsp.event('rien'))")
    assert b.carte()["pinned"]


@verifie
def fin(b):
    b.lancer()
    accueil = b.montrees("Capture-Craft")[0]
    b.fermer(accueil)
    attendre("l'application arrêtée", lambda: b.application.poll() is not None)
    assert b.application.returncode == 0, b.application.returncode
    assert not b.raccourcis(), "le raccourci reste pris après la fin"


@verifie
def fin_de_session(b):
    """Le bureau s'en va : ce n'est pas une panne, et il n'y a plus où se relancer."""
    b.fins = (0, 101)
    reglages_du_systeme = b.travail / "reglages"
    b.lancer(XDG_CONFIG_HOME=str(reglages_du_systeme))
    b.processus[1].kill()
    attendre("l'application arrêtée", lambda: b.application.poll() is not None)
    time.sleep(3)
    a_nous = f"XDG_RUNTIME_DIR={b.execution}".encode()
    restent = []
    for p in Path("/proc").glob("[0-9]*"):
        try:
            if (p / "exe").resolve() == BINAIRE.resolve() and a_nous in (p / "environ").read_bytes():
                restent.append(p.name)
        except OSError:
            continue
    assert not restent, f"relancée sans bureau : {restent}"
    incidents = list(reglages_du_systeme.rglob("incidents.log"))
    assert not incidents, incidents[0].read_text()


def essayer(verification):
    """Mène une vérification, et rend vrai si elle échoue."""
    dossier = SORTIE / verification.__name__
    shutil.rmtree(dossier, ignore_errors=True)
    debut, echec = time.monotonic(), None
    try:
        with Essai(dossier) as b:
            vignette_d_abord(b)
            try:
                verification(b)
                assert b.application.poll() in b.fins, f"arrêtée : {b.application.returncode}"
            except Exception:
                for ecran in ("WAYLAND-1", "HEADLESS-2"):
                    with suppress(Exception):
                        b.image(f"echec-{ecran}.png", ecran)
                raise
    except Exception as e:
        echec = (str(e) or type(e).__name__).replace("\n", " ")[:400]
        (dossier / "echec.txt").write_text(traceback.format_exc())
    etat = f"ÉCHOUE — {echec}" if echec else "passe"
    print(f"{verification.__name__:38} {time.monotonic() - debut:5.1f} s  {etat}", flush=True)
    return bool(echec)


def main():
    global BINAIRE
    arguments = sys.argv[1:]
    if arguments and "/" in arguments[0]:
        BINAIRE = Path(arguments.pop(0)).resolve()
    choisies = [v for v in VERIFICATIONS
                if not arguments or any(v.__name__.startswith(a) for a in arguments)]
    # Une à la fois : sur une machine chargée, l'application ne suit plus la souris du banc.
    with ThreadPoolExecutor(int(os.environ.get("BANC_A_LA_FOIS", "1"))) as fils:
        echecs = sum(fils.map(essayer, choisies))
    print(f"{len(choisies) - echecs} sur {len(choisies)} passent")
    sys.exit(bool(echecs))


if __name__ == "__main__":
    main()
