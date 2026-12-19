"""L'application voisine du banc : une fenêtre GTK qui montre un texte, reçoit des fichiers
glissés et en donne un à glisser.

Usage : voisine.py FICHIER_A_DONNER. Écrit `DEPOSE <chemin>` pour chaque fichier reçu.
La moitié gauche donne le fichier ; la moitié droite reçoit.
"""

import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, Gio, GLib, Gtk  # noqa: E402

TEXTE = "Bonjour Capture-Craft\nFacture 2026-118\nalice@example.test"


def ouvrir(application):
    fenetre = Gtk.ApplicationWindow(application=application, title="Voisine du banc")
    fenetre.set_default_size(700, 320)
    rangee = Gtk.Box(homogeneous=True)

    donne = Gtk.Label()
    donne.set_markup(f'<span size="20000" foreground="black">{TEXTE}</span>')
    source = Gtk.DragSource(actions=Gdk.DragAction.COPY)
    liste = Gdk.FileList.new_from_array([Gio.File.new_for_path(sys.argv[1])])
    source.connect("prepare", lambda *_: Gdk.ContentProvider.new_for_value(liste))
    donne.add_controller(source)
    rangee.append(donne)

    recoit = Gtk.Label(label="Dépose ici")
    cible = Gtk.DropTarget.new(Gdk.FileList, Gdk.DragAction.COPY)

    def depose(_cible, valeur, x, y):
        for fichier in valeur.get_files():
            print("DEPOSE", fichier.get_path(), flush=True)
        return True

    cible.connect("drop", depose)
    recoit.add_controller(cible)
    rangee.append(recoit)

    style = Gtk.CssProvider()
    style.load_from_string("window { background: white; } label { color: black; }")
    Gtk.StyleContext.add_provider_for_display(fenetre.get_display(), style, 800)
    fenetre.set_child(rangee)
    fenetre.present()


application = Gtk.Application(application_id="test.banc.Voisine", flags=Gio.ApplicationFlags.NON_UNIQUE)
application.connect("activate", ouvrir)
GLib.set_prgname("test.banc.Voisine")
application.run([])
