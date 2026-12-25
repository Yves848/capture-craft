#!/usr/bin/env python3
"""Refait les archives publiées par GitLab au format que lit le lanceur d'ArtCraft (ADR 0081).

Usage : python3 scripts/lanceur/paquets.py [--essai] PAQUETS SORTIE

PAQUETS porte les archives de scripts/paquets.sh, et le DMG de scripts/lanceur/dmg-macos.sh
quand il est fait. Ces archives-là ne changent pas : les installations y cherchent leurs mises
à jour, par leur nom. SORTIE reçoit les paquets du lanceur et leur SHA256SUMS.txt.

Le lanceur écarte sans un mot un nom qu'il ne reconnaît pas. Chaque nom écrit ici est donc relu
avec ses règles, et un système sans paquet est un échec. `--essai` le dit seulement : le
pipeline d'une demande de fusion n'a pas de Mac.
"""
import hashlib
import io
import re
import shutil
import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

APP = "capture-craft"

# --- Ce que lit le lanceur -----------------------------------------------------------------
# D'après storytold/craft-launcher, crates/core/src/platform.rs : `parse_asset_name` et
# `pick_asset`, relus le 2026-12-24.

SUFFIXES = {
    "-portable.zip": "portable",
    ".tar.gz": "tar",
    ".msi": "msi",
    ".dmg": "dmg",
    ".AppImage": "appimage",
}
# Pour chaque système : les formats, par préférence, puis les noms du système, natif d'abord.
SYSTEMES = {
    "windows-x64": (("msi", "portable"), ("windows-x64", "windows-x86")),
    "macos-arm64": (("dmg",), ("macos-aarch64", "macos-arm64", "macos-universal", "macos-x86_64")),
    "linux-x86_64": (("appimage", "tar"), ("linux-x86_64",)),
}


def lire_le_nom(nom):
    """(version, système, format) d'un paquet, ou None : le lanceur ne le verrait pas."""
    for suffixe, genre in SUFFIXES.items():
        if nom.endswith(suffixe):
            base = nom[: -len(suffixe)]
            break
    else:
        return None
    if not base.lower().startswith(APP + "-"):
        return None
    parts = base[len(APP) + 1:].rsplit("-", 2)
    if len(parts) != 3 or not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?", parts[0]):
        return None
    return parts[0], f"{parts[1]}-{parts[2]}", genre


def choisir(noms, systeme):
    """Le paquet que le lanceur installerait sur ce système, ou None."""
    genres, jetons = SYSTEMES[systeme]
    lus = [(nom, lire_le_nom(nom)) for nom in noms]
    for genre in genres:
        for jeton in jetons:
            for nom, lu in lus:
                if lu and lu[1:] == (jeton, genre):
                    return nom
    return None


# --- Les paquets ---------------------------------------------------------------------------


def noms(version):
    return {
        "windows-x64": f"{APP}-{version}-windows-x64-portable.zip",
        "macos-arm64": f"{APP}-{version}-macos-arm64.dmg",
        "linux-x86_64": f"{APP}-{version}-linux-x86_64.tar.gz",
    }


# Où va chaque fichier de l'archive Linux : le lanceur n'installe que `bin` et `share`. L'icône
# va au plus grand dossier que le thème hicolor connaît : ailleurs, aucun bureau ne la trouve.
SOUS_LINUX = {
    "capture-craft": "bin/capture-craft",
    "ccraft": "bin/ccraft",
    "capture-craft.desktop": "share/applications/capture-craft.desktop",
    "capture-craft.png": "share/icons/hicolor/512x512/apps/capture-craft.png",
    "LISEZMOI.txt": "share/doc/capture-craft/LISEZMOI.txt",
    "LICENSE-MIT": "share/doc/capture-craft/LICENSE-MIT",
    "LICENSE-APACHE": "share/doc/capture-craft/LICENSE-APACHE",
    "LICENCES-TIERCES.txt": "share/doc/capture-craft/LICENCES-TIERCES.txt",
}


def refuser(raison):
    raise SystemExit(f"paquets du lanceur : {raison}")


def hors_du_dossier(chemin, dossier):
    """Le chemin dans l'archive, sans le dossier qui la contient toute."""
    p = PurePosixPath(chemin)
    if p.is_absolute() or ".." in p.parts or p.parts[0] != dossier:
        refuser(f"{chemin} est hors du dossier {dossier}")
    return "/".join(p.parts[1:])


def windows(source, cible, dossier):
    with zipfile.ZipFile(source) as lu, zipfile.ZipFile(
        cible, "w", zipfile.ZIP_DEFLATED, compresslevel=9
    ) as ecrit:
        for i in lu.infolist():
            nom = hors_du_dossier(i.filename, dossier)
            if nom and not i.is_dir():
                neuf = zipfile.ZipInfo(nom, i.date_time)
                neuf.external_attr, neuf.compress_type = i.external_attr, zipfile.ZIP_DEFLATED
                ecrit.writestr(neuf, lu.read(i))
        if f"{APP}.exe" not in ecrit.namelist():
            refuser(f"{source.name} ne porte pas {APP}.exe")


def linux(source, cible, dossier):
    with tarfile.open(source) as lu, tarfile.open(cible, "w:gz") as ecrit:
        ranges = set()
        for i in lu:
            nom = hors_du_dossier(i.name, dossier)
            if i.isdir():
                continue
            if not i.isfile():
                refuser(f"{i.name} n'est pas un fichier ordinaire")
            if nom.startswith("skills/"):
                place = f"share/{APP}/{nom}"
            else:
                # Rangé au hasard, un fichier neuf se perdrait sans que rien ne le dise.
                place = SOUS_LINUX.get(nom) or refuser(f"{nom} n'a pas de place prévue sous Linux")
            contenu = lu.extractfile(i).read()
            neuf = tarfile.TarInfo(place)
            neuf.size, neuf.mtime = len(contenu), i.mtime
            neuf.mode = 0o755 if place.startswith("bin/") else 0o644
            ecrit.addfile(neuf, io.BytesIO(contenu))
            ranges.add(place)
        if f"bin/{APP}" not in ranges:
            refuser(f"{source.name} ne porte pas {APP}")


def version_de(source):
    versions = {
        m[1]
        for f in source.iterdir()
        if (m := re.fullmatch(rf"{APP}-(.+)-(?:windows-x86_64\.zip|linux-x86_64\.tar\.gz)", f.name))
    }
    if len(versions) != 1:
        refuser(f"une version attendue dans {source}, {sorted(versions) or 'aucune'} trouvée")
    return versions.pop()


def preparer(source, sortie):
    """Écrit les paquets et leurs empreintes ; rend les noms de ceux qui manquent."""
    source, sortie = Path(source).resolve(), Path(sortie).resolve()
    if source == sortie:
        refuser("la sortie serait le dossier des archives de GitLab, qui ne changent pas")
    version = version_de(source)
    voulus = noms(version)
    sortie.mkdir(parents=True, exist_ok=True)
    for systeme, nom in voulus.items():
        if choisir([nom], systeme) != nom:
            refuser(f"le lanceur ne lirait pas {nom}")
        (sortie / nom).unlink(missing_ok=True)
    absents = []
    for systeme, suffixe, refaire in (
        ("windows-x64", "windows-x86_64.zip", windows),
        ("linux-x86_64", "linux-x86_64.tar.gz", linux),
    ):
        archive = source / f"{APP}-{version}-{suffixe}"
        if archive.is_file():
            refaire(archive, sortie / voulus[systeme], archive.name.removesuffix(".zip").removesuffix(".tar.gz"))
        else:
            absents.append(voulus[systeme])
    dmg = source / voulus["macos-arm64"]
    if dmg.is_file():
        shutil.copyfile(dmg, sortie / dmg.name)
    else:
        absents.append(dmg.name)
    with open(sortie / "SHA256SUMS.txt", "w", encoding="ascii", newline="\n") as f:
        for nom in sorted(voulus.values()):
            if nom not in absents:
                f.write(f"{hashlib.sha256((sortie / nom).read_bytes()).hexdigest()}  {nom}\n")
    return absents


if __name__ == "__main__":
    arguments = sys.argv[1:]
    essai = arguments[:1] == ["--essai"]
    if len(arguments) != 2 + essai:
        sys.exit("usage : python3 scripts/lanceur/paquets.py [--essai] PAQUETS SORTIE")
    manquants = preparer(*arguments[essai:])
    print((Path(arguments[-1]) / "SHA256SUMS.txt").read_text(), end="")
    for nom in manquants:
        print(f"paquets du lanceur : {nom} absent", file=sys.stderr)
    sys.exit(1 if manquants and not essai else 0)
