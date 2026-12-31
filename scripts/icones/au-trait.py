# /// script
# requires-python = ">=3.11"
# dependencies = ["resvg-py==0.5.0", "pillow>=11"]
# ///
"""Refait les icônes au trait de l'application, `app/icones/trait/` (issue #89, ADR 0067).

    uv run scripts/icones/au-trait.py

Elles viennent de deux jeux publiés, pris à une version et à une empreinte données : Fluent UI
System Icons (Microsoft, MIT), dessiné taille par taille sur la grille des pixels, et Phosphor
(MIT) pour le tampon, que Fluent n'a pas. Chaque icône devient un masque : un gris par pixel, la
part d'encre qui le couvre, huit fois plus fin que sa taille. L'application le réduit à la taille
exacte où elle le montre, et lui donne sa couleur. Le trait est plein ; l'intérieur, de la variante
pleine de l'icône, n'a qu'un cinquième de l'encre.

Le site montre les mêmes icônes, en SVG : leur dessin de 20 points va dans `site/icones.json`, que
lit sa construction, et les deux licences dans `site/actifs/icones/`, qu'il publie.
"""

import base64
import hashlib
import io
import json
import re
import shutil
import tarfile
import urllib.request
from pathlib import Path

import resvg_py
from PIL import Image, ImageChops

RACINE = Path(__file__).resolve().parents[2]
SORTIE = RACINE / "app" / "icones" / "trait"
SITE = RACINE / "site"
TAILLE_DU_SITE = 20
JEUX = RACINE / "target" / "jeux"
TAILLES = (16, 20, 24)
FINESSE = 8
APLAT = 0.2

FLUENT = (
    "https://registry.npmjs.org/@fluentui/svg-icons/-/svg-icons-1.1.348.tgz",
    "NbIPFqGAf8FhYumpsuuUw5/vEaFmZZ9mY9WcWw5/c/uOlzpHYObDhoHVibHBZ2ciF2fGOpnU5Sgp2soRLL5kTQ==",
)
PHOSPHOR = (
    "https://registry.npmjs.org/@phosphor-icons/core/-/core-2.1.1.tgz",
    "v4ARvrip4qBCImOE5rmPUylOEK4iiED9ZyKjcvzuezqMaiRASCHKcRIuvvxL/twvLpkfnEODCOJp5dM4eZilxQ==",
)

# Le nom du fichier, celui de l'icône dans Fluent.
ICONES = {
    "selection": "cursor",
    "fleche": "arrow_up_right",
    "ligne": "line",
    "rectangle": "rectangle_landscape",
    "ellipse": "circle",
    "crayon": "edit",
    "surligneur": "highlight",
    "texte": "text_t",
    "bulle": "comment",
    "masque": "grid_dots",
    "numero": "number_circle_1",
    "projecteur": "flashlight",
    "loupe": "zoom_in",
    "cadre": "image_border",
    "rogner": "crop",
    "masquage-assiste": "scan_text",
    "annuler": "arrow_undo",
    "retablir": "arrow_redo",
    "ouvrir": "folder_open",
    "enregistrer": "save",
    "exporter": "share_ios",
    "copier": "copy",
    "copier-et-fermer": "copy_arrow_right",
    "supprimer": "delete",
    "theme": "color",
    "tiroir": "panel_left",
    "epingle": "pin",
    "fermer": "dismiss",
    "viseur": "screenshot",
    "fenetre": "window",
    "ecran": "desktop",
    "image": "image",
    "images": "image_multiple",
    "dossier": "folder",
    "archive": "archive",
    "regles": "ruler",
    "grille": "grid",
    "aimant": "target",
    "coche": "checkmark",
    "alerte": "warning",
    "chercher": "search",
    "reglages": "options",
    "gif": "gif",
    "video": "video",
    "son": "speaker_2",
    "son-coupe": "speaker_mute",
    "enregistrer-l-ecran": "record",
    "arreter": "stop",
    "lire": "play",
    "moins": "subtract",
    "plus": "add",
    "aligner-0": "align_left",
    "aligner-1": "align_center_horizontal",
    "aligner-2": "align_right",
    "aligner-3": "align_top",
    "aligner-4": "align_center_vertical",
    "aligner-5": "align_bottom",
    "repartir-0": "align_space_evenly_horizontal",
    "repartir-1": "align_space_evenly_vertical",
    "texte-a-gauche": "text_align_left",
    "texte-au-centre": "text_align_center",
    "texte-a-droite": "text_align_right",
}


def jeu(adresse: str, empreinte: str) -> dict[str, str]:
    """Les SVG d'un jeu, par chemin. L'archive n'est ni dépliée ni exécutée : elle se lit."""
    garde = JEUX / Path(adresse).name
    if not garde.exists():
        garde.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(adresse) as reponse:
            garde.write_bytes(reponse.read())
    lue = base64.b64encode(hashlib.sha512(garde.read_bytes()).digest()).decode()
    if lue != empreinte:
        raise SystemExit(f"{garde} : empreinte sha512-{lue}, {empreinte} attendue")
    with tarfile.open(garde) as archive:
        return {
            m.name.removeprefix("package/"): archive.extractfile(m).read().decode()
            for m in archive
            if m.isfile() and m.name.endswith(".svg")
        }


def corps(svg: str) -> str:
    dedans = re.sub(r"^.*?<svg[^>]*>|</svg>\s*$", "", svg, flags=re.S)
    return re.sub(r'\sfill="(?!none)[^"]*"', "", dedans)


def masque(dedans: str, grille: float, taille: int) -> tuple[Image.Image, tuple[float, float]]:
    """Le masque de `dedans`, et de combien de points son trait a été décalé."""
    cote = taille * FINESSE
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {grille} {grille}" '
        f'width="{cote}" height="{cote}" fill="#fff">{dedans}</svg>'
    )
    image = Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_string=svg))))
    return caler(image.convert("RGBA").getchannel("A"))


def caler(encre: Image.Image) -> tuple[Image.Image, tuple[float, float]]:
    """Décale l'icône d'un demi-pixel si son trait, centré entre deux rangées, y gagne à 1×.

    Fluent centre un trait d'un pixel sur le milieu d'une grille paire : il se partagerait entre
    deux rangées, et pâlirait. La netteté se mesure à la somme des carrés, une fois réduit : une
    même encre en fait d'autant plus qu'elle tient en moins de pixels."""

    def nettete(image: Image.Image) -> int:
        return sum(n * v * v for v, n in enumerate(image.reduce(FINESSE).histogram()))

    pas = FINESSE // 2
    decales = [
        (ImageChops.offset(encre, x, y), (x / FINESSE, y / FINESSE))
        for x, y in ((pas, 0), (0, pas), (pas, pas))
    ]
    meilleur = max(decales, key=lambda d: nettete(d[0]))
    return meilleur if nettete(meilleur[0]) > 1.08 * nettete(encre) else (encre, (0.0, 0.0))


def pour_le_site(dedans: str, grille: float, decalage: tuple[float, float]) -> str:
    """Le même dessin pour une page : dans un carré de 20 unités, décalé comme son masque."""
    gestes = []
    if any(decalage):
        gestes.append("translate({:g} {:g})".format(*decalage))
    if grille != TAILLE_DU_SITE:
        gestes.append(f"scale({TAILLE_DU_SITE / grille:g})")
    return f'<g transform="{" ".join(gestes)}">{dedans}</g>' if gestes else dedans


def main() -> None:
    fluent, phosphor = jeu(*FLUENT), jeu(*PHOSPHOR)
    SORTIE.mkdir(parents=True, exist_ok=True)
    for ancienne in SORTIE.glob("*.png"):
        ancienne.unlink()
    du_site = {}

    def ecrire(nom: str, dedans: str, grille: float, taille: int) -> None:
        image, decalage = masque(dedans, grille, taille)
        image.save(SORTIE / f"{nom}-{taille}.png", optimize=True)
        if taille == TAILLE_DU_SITE:
            du_site[nom] = pour_le_site(dedans, grille, decalage)

    for nom, origine in ICONES.items():
        for taille in TAILLES:
            # Deux icônes n'ont pas de variante de 16 : la suivante, réduite.
            grille = next(t for t in (taille, 20) if f"icons/{origine}_{t}_regular.svg" in fluent)
            plein, trait = (
                corps(fluent[f"icons/{origine}_{grille}_{v}.svg"]) for v in ("filled", "regular")
            )
            dedans = f'<g opacity="{APLAT}">{plein}</g>{trait}'
            ecrire(nom, dedans, grille, taille)
    for taille in TAILLES:
        dedans = corps(phosphor["assets/duotone/stamp-duotone.svg"])
        ecrire("tampon", dedans, 256, taille)

    texte = json.dumps(dict(sorted(du_site.items())), ensure_ascii=False, indent=1)
    (SITE / "icones.json").write_text(texte + "\n", encoding="utf-8")
    licences = SITE / "actifs" / "icones"
    licences.mkdir(parents=True, exist_ok=True)
    for licence in SORTIE.glob("LICENCE-*.txt"):
        shutil.copyfile(licence, licences / licence.name)


if __name__ == "__main__":
    main()
