#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow", "numpy", "scipy"]
# ///
"""Découpe les planches d'icônes de app/icones/planches/ en une image par icône et par thème.

    uv run scripts/icones/decouper.py

Chaque planche est une grille de quatre sur quatre, sur un fond uni. Le script ôte ce fond et
l'ombre légère qu'on y voit, centre chaque icône, et l'écrit en 128 × 128 dans app/icones/clair
ou app/icones/sombre. D'où viennent les planches : app/icones/README.md.
"""

from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

ICONES = Path(__file__).resolve().parents[2] / "app" / "icones"
COTE = 128
PLANCHES = {
    1: "selection fleche ligne rectangle ellipse crayon surligneur texte "
    "bulle masque numero projecteur loupe tampon cadre rogner",
    2: "masquage-assiste annuler retablir ouvrir enregistrer exporter copier copier-et-fermer "
    "supprimer theme tiroir epingle fermer viseur fenetre ecran",
}
# Celles qu'on voit au travers : le fond y est aussi à l'intérieur.
AJOUREES = {"rectangle", "ellipse", "theme"}
# Du papier blanc : sur le gris clair de la planche, il ne se découpe pas. Rien n'y est sombre, si
# bien que la version du thème sombre sert aux deux, cernée pour le clair.
BLANCHES = {"ouvrir", "copier", "copier-et-fermer", "tiroir", "fenetre"}
# Le projecteur clair est tout graphite, sans couleur : sa version sombre, bleue, sert aux deux.
DU_SOMBRE = BLANCHES | {"projecteur"}
# Le contour de ces parties presque blanches, sur un bouton blanc.
ARDOISE = np.array([98, 110, 136.0])


def fond_de(planche: np.ndarray) -> np.ndarray:
    return np.median(np.concatenate([planche[:12].reshape(-1, 3), planche[-12:].reshape(-1, 3)]), axis=0)


def vide(pixels: np.ndarray, fond: np.ndarray, sombre: bool) -> np.ndarray:
    """Où l'on voit le fond de la planche, son ombre comprise."""
    ecart = np.abs(pixels - fond).max(axis=2)
    if sombre:
        return ecart < 14
    gris = pixels.max(axis=2) - pixels.min(axis=2) < 14
    plus_sombre = (pixels <= fond + 3).all(axis=2)
    return (ecart < 7) | (gris & plus_sombre & (ecart < 40))


def decouper(planche: np.ndarray, noms: list[str], sombre: bool, cerner: bool = False):
    pas = planche.shape[0] // 4
    fond = fond_de(planche)
    libre = vide(planche, fond, sombre)
    regions, _ = ndimage.label(libre)
    dehors = regions == regions[0, 0]
    # Chaque tache appartient à la case où est son centre : une icône peut déborder de la sienne.
    taches, nombre = ndimage.label(ndimage.binary_dilation(~dehors, iterations=3))
    centres = ndimage.center_of_mass(taches > 0, taches, range(1, nombre + 1))
    cases = np.zeros(nombre + 1, int)
    tailles = np.bincount(taches.ravel())
    for i, (y, x) in enumerate(centres, 1):
        if tailles[i] > 400:
            cases[i] = int(y // pas) * 4 + int(x // pas) + 1
    cases = cases[taches]

    for rang, nom in enumerate(noms, 1):
        plein = (cases == rang) & ~dehors
        if nom in AJOUREES:
            trous, n = ndimage.label(libre & plein)
            if n:
                tailles_trous = np.bincount(trous.ravel())[1:]
                plein &= trous != 1 + int(tailles_trous.argmax())
        ys, xs = np.where(plein)
        y0, y1, x0, x1 = ys.min() - 4, ys.max() + 5, xs.min() - 4, xs.max() + 5
        plein, couleurs = plein[y0:y1, x0:x1], planche[y0:y1, x0:x1].astype(float)
        # Un pixel de bord a pris un peu du fond : sa couleur vient du plus proche, en dedans.
        coeur = ndimage.binary_erosion(plein, iterations=3)
        _, (iy, ix) = ndimage.distance_transform_edt(~coeur, return_indices=True)
        couleurs = couleurs[iy, ix]
        if cerner and nom in BLANCHES:
            # Le papier est clair et sans couleur, son bord ombré compris ; un reflet sur le jaune du
            # dossier est clair aussi, mais ce qui l'entoure ne l'est pas.
            teinte = couleurs.max(axis=2) - couleurs.min(axis=2)
            papier = (couleurs.min(axis=2) > 130) & (teinte < 30)
            papier = ndimage.binary_opening(papier, iterations=12)
            # La plus grande tache seulement : la croix d'une pastille est blanche aussi.
            feuilles, _ = ndimage.label(papier)
            papier = feuilles == 1 + np.bincount(feuilles.ravel())[1:].argmax() if papier.any() else papier
            # Le filet fait le tour de la feuille, sans cerner ce qui y est écrit.
            papier = ndimage.binary_fill_holes(ndimage.binary_dilation(papier, iterations=5)) & plein
            papier = ndimage.gaussian_filter(papier.astype(float), 3) > 0.5
            profondeur = ndimage.distance_transform_edt(np.pad(papier & plein, 1))[1:-1, 1:-1]
            filet = ((profondeur > 0) & (profondeur < 11)).astype(float)
            filet = ndimage.gaussian_filter(filet, 1.2)
            couleurs += (ARDOISE - couleurs) * filet[..., None]
        bord = ndimage.gaussian_filter(ndimage.binary_erosion(plein).astype(float), 0.9)
        image = np.dstack([couleurs, bord * 255]).round().clip(0, 255).astype("uint8")
        yield nom, poser(Image.fromarray(image, "RGBA"), plein[4:-4, 4:-4].mean())


def poser(image: Image.Image, remplissage: float) -> Image.Image:
    """Centre l'icône. À côté égal, un carré plein paraît plus grand qu'un crayon : il se réduit."""
    cote = round(COTE * np.interp(remplissage, [0.55, 0.9], [0.98, 0.88]))
    echelle = cote / max(image.size)
    taille = [max(1, round(c * echelle)) for c in image.size]
    # Réduite en prémultiplié : sans quoi le vide teinterait le bord.
    image = image.convert("RGBa").resize(taille, Image.LANCZOS).convert("RGBA")
    toile = Image.new("RGBA", (COTE, COTE))
    toile.paste(image, ((COTE - taille[0]) // 2, (COTE - taille[1]) // 2))
    return toile


def lire(theme: str, numero: int) -> np.ndarray:
    chemin = ICONES / "planches" / f"{theme}-{numero}.webp"
    return np.asarray(Image.open(chemin).convert("RGB")).astype(int)


def jeu(theme: str):
    """Chaque nom et son image, pour un thème."""
    for numero, noms in PLANCHES.items():
        noms = noms.split()
        sombre = theme == "sombre"
        images = dict(decouper(lire(theme, numero), noms, sombre))
        if not sombre:
            cernees = dict(decouper(lire("sombre", numero), noms, True, cerner=True))
            images |= {nom: cernees[nom] for nom in DU_SOMBRE & set(noms)}
        yield from images.items()


def main() -> None:
    for theme in ("clair", "sombre"):
        for nom, image in jeu(theme):
            image.save(ICONES / theme / f"{nom}.png", optimize=True)


if __name__ == "__main__":
    main()
