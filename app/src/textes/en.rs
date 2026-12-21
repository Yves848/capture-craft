//! English — British spelling, and the words of the English site (`site/langues/en.json`):
//! region, thumbnail, library, drawer, watermark, frame, bin.

use super::*;
use crate::langue::Langue;

pub static TEXTES: Textes = Textes {
    comparaison: Comparaison {
        reperes: "Difference markers",
        essais: "Visual tests",
        version: "Reference and history",
        nom_essai: "Test name",
        definir: "Save reference and this result",
        adopter: "Adopt After as reference…",
        confirmation: "The previous reference will remain available. Confirm after reviewing both images.",
        confirmer: "Confirm new reference",
        rejouer: "Run with a file…",
        restaurer: "Restore this reference",
        prive: "References and history are unavailable for a confidential capture.",
        introuvable: "Missing or altered test files. Check the reference files.",
        enregistre: "Test saved with both flattened images.",
        rejouer_zone: "Capture the test area again",

        comparer: "Compare",
        autre: "Compare with a file…",
        coller: "Compare with clipboard",
        reprendre: "Compare with new selection",
        depot: "How do you want to use this image?",
        assembler: "Combine",
        ouvrir: "Open",
        avant: "Before",
        apres: "After",
        inverser: "Swap",
        vues: ["Side by side", "Wipe", "Overlay"],
        regles: ["Standard", "Strict", "Ignored"],
        calages: ["No alignment", "Automatic", "Manual"],
        seuil: "Threshold",
        ajouter: "Draw region",
        retirer: "Remove region",
        precedent: "Previous",
        suivant: "Next",
        legende: "Ignored areas remain visible. Review masks on each capture separately.",
        incompatible: "Different dimensions. Check the crop or try auto alignment.",
        attente: "Comparing images…",
        verdicts: [
            "Identical",
            "Accepted with differences",
            "Regression",
            "Unable to compare",
        ],
        erreurs: [
            "Incompatible dimensions",
            "Threshold out of range",
            "Empty or out of bounds region",
            "Strict and ignored regions overlap",
            "No comparable pixels",
            "Uncertain alignment",
            "Strict regions require native pixels at the same scale",
            "Too many distinct regions",
            "Image too large",
        ],
        exporter: "Export PNG report…",
        exporte: "Report exported",
        original: "Unprotected original. Choose the annotated document.",
        impossible: "The check was interrupted. Restart the comparison.",
        choisir: "Draw on the reference. Press Escape to cancel.",
        remise: "Images rescaled to match",
        position: "Wipe position",
        opacite: "Opacity",
        invalide: "Settings changed. Reopen the comparison.",
        bilan: |n, d, p, taux| format!("{n} regions   ·   {d} / {p} pixels   ·   {taux:.4}%"),
        deplacement: |x, y, p| format!("Offset ({x}, {y})   ·   {p} unmatched pixels"),
        densite: |n| format!("{n:.0} dpi"),
        dimensions: |l, h| format!("{l} × {h} px"),
    },
    partage: PartageImage {
        confidentiel: "Confidential",
        memoire: "In memory only. Once closed, only an exported PNG can be reopened, without editable annotations.",
        existant: "The previously saved file stays on disk. The Confidential profile does not delete it.",
        limites: "Image only. The system, clipboard history or receiving app may keep a copy. Export the PNG if you need a file.",
        verification_requise: "This profile requires a check. Open the capture in the editor to review it before sharing.",
        sans_archive: "In memory · No archive",
        impossible: "Cannot start protected annotation. No capture was saved.",
        fermeture: "Discard the in-memory capture?",
        ignorer: "Discard",

        titre: "Share preview",
        retour: "Back to editing",
        copie: "Clipboard",
        png: "PNG file",
        aucun: "No watermark",
        ajuster: "Fit",
        perso: "Custom width",
        ticket: "Ticket",
        message: "Chat",
        document: "Document",
        reperes: "Show mask outlines",
        limite: "Outlines are not exported. Automatic checks can miss sensitive data.",
        attente: "Checking the image locally…",
        interrompu: "The check was interrupted. Return to editing to try again.",
        controle: "Check before sharing",
        sur_demande: "On demand",
        alerte: "On alert",
        toujours: "Always",
        regles: "Select to block sharing. Otherwise, the preview shows a warning.",
        risques: [
            "Visible sensitive data",
            "Pixelation",
            "Different watermark",
            "Clipped annotation",
            "Text recognition unavailable",
        ],
        conseils: [
            "Check the red outlines. Mask any sensitive data.",
            "Replace pixelation with a solid fill or a mosaic.",
            "Set the same watermark for both destinations in settings.",
            "Expand the crop or move the clipped annotation.",
            "Text unchecked. Check the recognition engine and its language.",
        ],
        bloque: "Sharing blocked",
        continuer: "Confirm despite warnings",
        ok: "No alerts detected",
        corriger: "Mask red areas and check again",
        ranger_copier: "Copy and save",
        revoir: "The document or settings changed. Check the updated preview.",
        infos: |l, h, n, m| {
            format!(
                "PNG   {l} × {h} px   ·   {n} bytes   ·   {m} mask{}",
                if m != 1 { "s" } else { "" }
            )
        },
        largeur: |l, p| format!("Displayed   {l} px   ·   {p:.0}%"),
    },
    profils: Profils {
        titre: "Annotation profiles",
        complet: "Full",
        autres: "All tools",
        personnaliser: "Customize profiles…",
        nom: "Profile name",
        nouveau: "New profile",
        dupliquer: "Duplicate",
        reinitialiser: "Reset",
        avant: "Earlier",
        apres: "Later",
        retirer: "Remove",
        ajouter: "Add",
        visible: "Toolbar tools",
        masque: "Other tools",
        aide: "Drag tools to reorder them. Their shortcuts remain available.",
        invalide: "Choose a unique name of 1–40 characters.",
        prereglage: "Annotation profile",
        dernier: "Last used",
        basculer: "Move toolbar to the other side",
        proprietes: "Properties",
        commandes: "More actions",
        indisponible: "Profiles changed in another window. Reopen customization.",
        echec: |raison| format!("Could not save profiles — {raison}"),
    },
    commun: Commun {
        copier: "Copy",
        copier_et_fermer: "Copy & Close",
        copier_l_image: "Copy the annotated image, to paste elsewhere",
        annoter: "Annotate",
        fermer: "Close",
        annuler: "Cancel",
        enregistrer: "Save",
        ne_pas_enregistrer: "Don't Save",
        ouvrir_la_bibliotheque: "Open Library",
        ouvrir_l_editeur: "Open Editor",
        capturer_une_zone: "Capture a Region",
        touche_echap: "Esc",
        touche_suppr: "Delete",
        touche_entree: "Enter",
        image_png: "PNG image",
        separateur: "; ",
        un_de_moins: "One less",
        un_de_plus: "One more",
        effacer_la_recherche: "Clear search",
        aucun: "None",
        mois: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        date_courte: |jour, mois, heure, minute| {
            let mois = TEXTES.bibliotheque.mois_courts[usize::from(mois.clamp(1, 12)) - 1];
            format!("{jour} {mois} · {heure:02}:{minute:02}")
        },
        mois_et_annee: |mois, annee| format!("{} {annee}", TEXTES.commun.mois[mois - 1]),
        deux_points: |a, b| format!("{a}: {b}"),
        impossible_de_copier: |e| format!("Couldn't copy — {e}"),
        glisser_impossible: |e| format!("Couldn't drag — {e}"),
        nombre_d_annotations: |n| match n {
            0 => "no annotations".to_owned(),
            1 => "1 annotation".to_owned(),
            n => format!("{n} annotations"),
        },
        avec_le_filigrane: "with the watermark",
        sans_filigrane: |raison| format!("without a watermark: {raison}"),
        decimal: |v| format!("{v:.1}"),
        lire_un_decimal: |texte| texte.trim().parse().ok(),
        pourcent: |v| format!("{v}%"),
        suffixe_pourcent: "%",
    },
    couleurs: Couleurs {
        rouge: "Red",
        orange: "Orange",
        jaune: "Yellow",
        vert: "Green",
        bleu: "Blue",
        noir: "Black",
        blanc: "White",
        gris: "Grey",
        creme: "Cream",
        bois: "Wood",
    },
    outils: Outils {
        selection: "Select",
        fleche: "Arrow",
        ligne: "Line",
        rectangle: "Rectangle",
        ellipse: "Ellipse",
        crayon: "Pencil",
        surligneur: "Highlighter",
        texte: "Text",
        bulle: "Bubble",
        masque: "Mask",
        numero: "Number",
        projecteur: "Spotlight",
        loupe: "Magnifier",
        tampon: "Stamp",
        cadre: "Frame",
        rogner: "Crop",
        opacites: [
            "Full opacity",
            "Three-quarter opacity",
            "Half opacity",
            "Quarter opacity",
        ],
        traits: ["Thin stroke", "Medium stroke", "Thick stroke"],
        tailles_d_etape: ["Small step", "Medium step", "Large step"],
        tailles_de_texte: ["Small text", "Medium text", "Large text"],
        fleche_courbe: "Curved arrow — drag its middle to bend it",
        double_pointe: "Double-headed",
        styles_de_fleche: ["Classic", "Standard", "Fancy", "Curved", "Double"],
        styles_de_texte: [
            "Outlined text",
            "Plain text",
            "Boxed text",
            "Callout — a click sets its tail; drag the tail to what it points at",
        ],
        voiles: ["Light dimming", "Medium dimming", "Dense dimming"],
        grossissements: ["Magnify twice", "Magnify three times", "Magnify four times"],
        formes_du_projecteur: [
            "Rectangular spotlight — dims the image around it, to lead the eye",
            "Elliptical spotlight — dims the image around it, to lead the eye",
        ],
        formes_de_la_loupe: [
            "Rectangular magnifier — drag the lens where it hides nothing",
            "Round magnifier — drag the lens where it hides nothing",
        ],
        grains: ["Fine grain", "Medium grain", "Coarse grain"],
        etape_ronde: "Round step",
        etape_carree: "Square step",
        mosaique: "Mosaic — keeps nothing of what it covers",
        aplat: "Black fill — keeps nothing of what it covers",
        pixelisation: "Pixelation — keeps the colours of the region; short text can be \
                       reconstructed: for a secret, use the mosaic or the fill",
        masque_rectangulaire: "Rectangular mask",
        masque_en_ellipse: "Elliptical mask",
        choisir_dans_un_rectangle: "Select within a rectangle — what it fully encloses",
        choisir_dans_une_ellipse: "Select within an ellipse — what it fully encloses",
        lasso: "Lasso — one click per point; double-click, Enter or click the first point to \
                close it; ⌫ removes the last one",
        main_levee: "Freehand — the outline closes when you let go",
        cotes_dechires: [
            "Torn top edge",
            "Torn right edge",
            "Torn bottom edge",
            "Torn left edge",
        ],
        coins_arrondis: "Rounded corners",
        fond_blanc: "White background — otherwise transparent, to sit on any page",
        en_creux: "Sunken — otherwise raised",
        aide_du_numero: "The number of the selected step",
        suivant: "Next",
        aide_du_suivant: "The number of the next step — the following ones carry on from it",
        formes_de_bulle: [
            "Rounded bubble",
            "Rectangular bubble",
            "Oval bubble",
            "Cloud bubble: a thought",
            "Burst bubble: a shout",
        ],
        queues: [
            "Pointed tail",
            "Curved tail",
            "Thought tail: little circles",
            "Line tail",
        ],
        bord_de_bulle: "Outline in the text ink",
        ombre_portee: "Drop shadow",
        alignements: ["Lines to the left", "Centred lines", "Lines to the right"],
        liens: [
            "No link: the lens alone",
            "Solid link: the detail framed, joined to the lens",
            "Dotted link",
            "Beam: the detail lights up the lens",
            "Bubble: the lens points at the detail",
            "Lightning: a zigzag from the detail to the lens",
        ],
    },
    mise_en_page: MiseEnPage {
        aligner: [
            "Align left edges",
            "Align centres",
            "Align right edges",
            "Align tops",
            "Align middles",
            "Align bottoms",
        ],
        repartir: ["Distribute horizontally", "Distribute vertically"],
        references: [
            "Relative to the selection",
            "Relative to the image",
            "Relative to the guides",
        ],
        ecart: "Gap",
        aide_de_l_ecart: "The gap between distributed annotations, in pixels; at zero, equal gaps",
        regles: "Rulers",
        grille: "Grid",
        aimant: "Snap",
        pas: "Step",
        aide_du_pas: "The grid step, in image pixels",
        aide_des_regles: "Drag a ruler onto the image to place a guide; drag it back to the ruler to remove it",
    },
    menus: Menus {
        outil: "Tool",
        couleur: "Color",
        style: "Style",
        disposition: "Arrange",
        zone: "Area",
        texte: "Text",
        forme: "Shape",
        queue: "Tail",
        bord_et_ombre: "Border and shadow",
        ombre: "Shadow",
        alignement: "Alignment",
        lien: "Link",
        effet: "Effect",
        epaisseur: "Thickness",
        taille: "Size",
        grain: "Grain",
        voile: "Dimming",
        grossissement: "Magnification",
        opacite: "Opacity",
        degrades: "Gradients",
        couleurs: "Colors",
        options: "Options",
        bords_dechires: "Torn edges",
        aligner: "Align",
        repartir: "Distribute",
        par_rapport_a: "Relative to",
    },
    cadres: Cadres {
        sans_cadre: "No frame: the capture as annotated",
        filet: "Rule: a line around it, so that a light capture stands out from a white page",
        ombre: "Shadow: the capture floats above the page",
        dechire: "Torn: ripped edges, for an excerpt of a larger screen",
        relief: "Bevel: a bevelled frame, raised or sunken",
        passe_partout: "Mat: a wide coloured margin, with the capture laid on it",
        fond: "Backdrop: the capture on a gradient, rounded corners and a soft shadow — for a \
               showcase page",
        tailles_du_filet: ["Thin rule", "Medium rule", "Thick rule"],
        tailles_de_l_ombre: ["Light shadow", "Medium shadow", "Strong shadow"],
        tailles_de_la_dechirure: ["Shallow tear", "Medium tear", "Deep tear"],
        tailles_du_relief: ["Narrow frame", "Medium frame", "Wide frame"],
        tailles_du_passe_partout: ["Narrow mat", "Medium mat", "Wide mat"],
        tailles_du_fond: ["Narrow backdrop", "Medium backdrop", "Wide backdrop"],
        degrades: ["Dawn", "Lagoon", "Peach", "Mint", "Mist", "Slate"],
    },
    editeur: Editeur {
        nom: "Editor",
        ouvrir_une_capture: "Open a Capture",
        capture_ou_document: "Capture or document",
        enregistrer_la_capture: "Save the Capture",
        exporter_l_image_annotee: "Export the Annotated Image",
        masquer_la_bibliotheque: "Hide the library",
        afficher_la_bibliotheque: "Show the library",
        ouvrir_une_capture_menu: "Open a capture…",
        enregistrer_le_document: "Save the document, still editable, next to its image",
        annuler: "Undo",
        retablir: "Redo",
        exporter_en_png: "Export the annotated image as PNG…",
        supprimer_les_annotations: "Delete the selected annotations",
        supprimer_l_annotation: "Delete the annotation",
        ouvert: |nom| format!("Opened: {nom}"),
        volante_ouverte: "Clipboard-only capture: nothing is saved. Save puts it in the library; \
                          on closing, the annotated image is copied",
        reprises: |n| match n {
            1 => "1 annotation restored".to_owned(),
            n => format!("{n} annotations restored"),
        },
        impossible_d_ouvrir: |e| format!("Couldn't open — {e}"),
        texte_en_cours_ne_s_ecrit_pas: |raison| {
            format!("The text being typed can't be written: {raison}")
        },
        impossible_d_enregistrer: |e| format!("Couldn't save — {e}"),
        enregistre_dans_la_bibliotheque: "Saved in the library",
        enregistre_a_cote: |nom| format!("Saved: {nom}, next to its image"),
        rendu_echoue: |e| format!("Rendering failed — {e}"),
        exporte: "Exported",
        impossible_d_exporter: |e| format!("Couldn't export — {e}"),
        autres_sorties: "Save, or copy and close",
        copier_et_fermer_detail: "Copy the annotated image and close the editor without saving the document",
        image_annotee_copiee: "Annotated image copied",
        colle_la: ": paste it wherever you like",
        texte_abandonne: |raison| format!("Text discarded: {raison}"),
        rien_a_annuler: "Nothing to undo",
        rien_a_retablir: "Nothing to redo",
        image_collee_illisible: |e| format!("Pasted image unreadable — {e}"),
        presse_papiers_sans_image: "The clipboard holds text, not an image",
        enregistrer_avant_de_fermer: "Save before closing?",
        enregistrer_avant_d_ouvrir: "Save before opening the other capture?",
        annotations_non_enregistrees: |nom| {
            format!(
                "The annotations on “{nom}” haven't been saved. If you don't save, they'll be \
                 lost."
            )
        },
        taille_d_affichage: "Display size of the image: at 100%, one pixel of the image takes \
                             one pixel of the screen",
        aide_du_zoom: |command| {
            format!("{command}+scroll or pinch: zoom\nScroll, or hold Space and drag: pan")
        },
        ajuster: "Fit",
        zoom_avant: "Zoom in",
        zoom_arriere: "Zoom out",
        non_enregistre: "Not saved",
        encadree: |l, h| format!("framed: {l} × {h} px"),
        depose_ta_capture: "Drop your capture",
        ouvre_une_capture: "Open a capture",
        glisse_un_fichier: "Drag a PNG file or a document here, or paste an image.",
        ouvrir_une_image: "Open an Image…",
        ou_coller: "or paste",
        ce_texte_ne_s_ecrit_pas: |raison| format!("This text can't be written: {raison}"),
        depose_pour_ouvrir: "Drop to open this capture",
        ton_texte: "Your text",
        aide_de_la_saisie: "Enter: confirm · Shift+Enter: new line · Esc: cancel",
        image_trop_grande: |l, h, max| {
            format!(
                "Image of {l} × {h} pixels: larger than this screen can display ({max} pixels \
                 per side at most)"
            )
        },
        bibliotheque_ne_s_ouvre_pas: "The library won't open",
        depose_pour_accoler: |cote| match cote {
            Cote::Haut => "Drop to attach it at the top",
            Cote::Droite => "Drop to attach it on the right",
            Cote::Bas => "Drop to attach it at the bottom",
            Cote::Gauche => "Drop to attach it on the left",
        },
        pres_d_un_bord_pour_accoler: "Near an edge, to attach it there",
        accolee: |nom, cote| {
            let ou = match cote {
                Cote::Haut => "at the top",
                Cote::Droite => "on the right",
                Cote::Bas => "at the bottom",
                Cote::Gauche => "on the left",
            };
            format!("“{nom}” attached {ou}")
        },
        cadre_de_la_piece_ecarte: " — its frame isn't kept",
        densite_de_la_piece: " — at another density, it keeps its pixels",
        voile_de_la_piece: " — its spotlight takes the capture's dimming",
        garder_toute_l_image: "Keep the whole image",
        finir_de_recadrer: "See the cropped capture",
        annotations_fixees: " — annotations on a cropped capture are now part of the image",
        annuler_la_retire: " — Undo removes it",
        impossible_d_accoler: |nom, e| format!("Couldn't attach “{nom}” — {e}"),
    },
    selection: Selection {
        zone: "Region",
        fenetre: "Window",
        ecran: "Screen",
        texte: "Text",
        consigne_zone: |ctrl| {
            format!(
                "Draw a region · ⇧: a square · Space while drawing: move it · {ctrl}: clipboard \
                 only · L: the last one · Esc to cancel"
            )
        },
        consigne_fenetre: |ctrl| format!("Click a window · {ctrl}: clipboard only · Esc to cancel"),
        consigne_ecran: |ctrl| {
            format!("Click a screen, or press Enter · {ctrl}: clipboard only · Esc to cancel")
        },
        consigne_texte: "Draw around the text · hold ⇧ on release: one line · Esc to cancel",
        presse_papiers_seulement: "Clipboard only",
        copier_la_couleur: "C: copy",
        consigne_taille: |ctrl| {
            format!("Click to capture this size · {ctrl}: clipboard only · Esc to cancel")
        },
        consigne_posee: "Handles: resize · Space and drag: move · Arrows: 1 px, ⇧ 10 · Enter or click: capture · Esc to cancel",
        sans_derniere: "No region to reuse yet · Esc to cancel",
        libre: "Free",
        largeur: "width",
        hauteur: "height",
        imposer: "Set",
        taille_rognee: |l, h| format!("the screen is smaller than {l} × {h}"),
    },
    sur_l_ecran: SurLEcran {
        copier: "Copy the annotated image, file it in the library, and close",
        enregistrer: "File in the library, and close",
        epingler: "File in the library, and pin the image where it is",
        fermer: "Close without keeping anything",
        consigne: "Enter: copy · Esc: close · Space: move the region, see underneath",
        aplaties: "The edge cuts an annotation: they will all be merged into the image",
    },
    accueil: Accueil {
        sous_titre: "Capture, annotate, keep, find.",
        capturer_detail: "Freeze the screens, then draw the area",
        editeur_detail: "Annotate an image, or paste one",
        pret: "Ready to capture",
        dernieres_captures: "Latest captures",
        reessayer: "Try Again",
        bibliotheque_introuvable: |e| format!("Library not found: {e}"),
        configuration_illisible: |e| {
            format!("Configuration unreadable, no watermark is applied: {e}")
        },
        filigrane_pose: |copie, enregistrement| {
            let ou = match (copie, enregistrement) {
                (true, true) => "on copy and on save",
                (true, false) => "on copy",
                _ => "on save",
            };
            format!("Watermark applied {ou}")
        },
        icone_indisponible: |e| {
            format!("Icon unavailable ({e}): closing this window quits Capture-Craft.")
        },
        reste_dans_la_barre_des_menus: "Stays in the menu bar with this window closed",
        reste_dans_la_zone_de_notification: "Stays in the notification area with this window closed",
        fermer_quitte: "Closing this window quits Capture-Craft.",
        capture_par: |capteur| format!("Capture: {capteur}"),
        densite_refusee: |e| format!("per-monitor scaling refused by the system: {e}"),
        aucun_ecran_capture: |e| format!("No screen could be captured — {e}"),
        images_unies: |capteur, detail| {
            format!(
                "The system only returned blank images ({capteur}): it is probably refusing the \
                 capture without saying so. No image was kept. {detail}"
            )
        },
        non_capture: |e| format!("not captured — {e}"),
        ecran_inconnu: "unknown screen",
        selection_introuvable: |nom| {
            format!("{nom}: the selection window couldn't be found to place it above the menu bar")
        },
        selection_sous_la_barre: |nom, detail| {
            format!("{nom}: the selection window couldn't go above the menu bar ({detail})")
        },
        rangee: "Filed",
        rangee_seulement: "Capture filed in the library.",
        couleur_copiee: |couleur| format!("Color copied: {couleur}"),
        capture_non_rangee: |e| format!("The capture couldn't be filed — {e}"),
        capture_non_copiee: |e| format!("The capture couldn't be copied — {e}"),
        vignette_ne_relit_pas: |e| format!("The thumbnail couldn't reload the image — {e}"),
        bibliotheque_ne_s_ouvre_pas: |e| format!("The library won't open — {e}"),
    },
    vignette: Vignette {
        glisse_l_image: "Drag the image into another app",
        copiee: "Copied",
        tout_fermer: "Close all",
        enregistrer_sous: "Save As…",
        enregistrer_l_image: "Save the Image",
        enregistree: "Saved",
        impossible_d_enregistrer: |e| format!("Couldn't save — {e}"),
        fermee: |quoi| format!("Closed thumbnail: {quoi}"),
        texte_lu: "text read",
        rouvrir: "Reopen",
        ne_se_rouvre_pas: |e| format!("The thumbnail can't be reopened — {e}"),
        enregistrer: "Save",
        ranger_dans_la_bibliotheque: "Save to Library",
        pas_enregistree: "not saved",
        copiee_seulement: "Copied, not saved",
        rangee: "Saved",
    },
    lecture: Lecture {
        en_cours: "Reading text…",
        texte_lu: "The text read in the region",
        sur_une_ligne: "One line",
        ligne_a_ligne: "Line by line",
        texte_copie: |lignes, sauts| match (lignes, sauts) {
            (_, false) => "Text copied on one line".into(),
            (1, true) => "Text copied · 1 line".into(),
            (n, true) => format!("Text copied · {n} lines"),
        },
        codes_copies: |n| match n {
            1 => "QR code copied".into(),
            n => format!("{n} QR codes copied"),
        },
        legende_texte: |n| match n {
            1 => "1 line".into(),
            n => format!("{n} lines"),
        },
        legende_codes: |n| match n {
            1 => "QR code".into(),
            n => format!("{n} QR codes"),
        },
        aucun_texte: "No text recognized in the region.",
        tesseract_introuvable: "No text recognition: Tesseract, which reads text on Linux, wasn't \
                                found. Install the “tesseract” package. QR codes can still be read.",
        nom_de_langue: |code| match code {
            "fr" => "French".into(),
            "en" => "English".into(),
            "de" => "German".into(),
            "es" => "Spanish".into(),
            "it" => "Italian".into(),
            "pt" => "Portuguese".into(),
            "nl" => "Dutch".into(),
            autre => format!("“{autre}”"),
        },
        langue_absente_macos: |langue, lues| {
            format!(
                "macOS doesn't recognize text in {}, the language chosen in Settings. It reads: \
                 {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        langue_absente_windows: |langue, lues| {
            format!(
                "Windows doesn't have text recognition for {}, the language chosen in Settings: \
                 it comes with the language, in Settings › Time & language › Language & region. \
                 It reads: {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        langue_absente_linux: |langue, lues, donnees| {
            format!(
                "Tesseract doesn't have the data for {}, the language chosen in Settings: install \
                 the “tesseract-data-{donnees}” package. It reads: {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        aucune_langue_de_tesseract: "Tesseract has no language data: install the package for yours, \
                                     “tesseract-data-eng” for English.",
        aucune_langue_du_profil: |lues| {
            format!(
                "Windows recognizes text in none of your languages: add one in Settings › Time \
                 & language › Language & region, or choose one it reads in Settings: {lues}."
            )
        },
        aucune: "none",
        moteur_en_echec: |e| format!("Text recognition failed: {e}"),
        fil_refuse: |e| format!("Reading couldn't start: {e}"),
        interrompue: "Reading stopped without a result.",
    },
    epingle: Epingle {
        epingler: "Pin",
        epingler_un_fichier: "Pin a File…",
        epingler_le_presse_papiers: "Pin the Clipboard",
        masquer_les_epingles: "Hide Pinned Images",
        montrer_les_epingles: "Show Pinned Images",
        deverrouiller_les_epingles: "Unlock Pinned Images",
        image_ou_document: "PNG image or document",
        taille: "Size",
        opacite: "Opacity",
        taille_reelle: |pourcent| format!("{pourcent} — actual size"),
        coins_arrondis: "Rounded Corners",
        bordure: "Border",
        ombre: "Shadow",
        verrouiller: "Lock — clicks pass through",
        opacite_de: |pourcent| format!("Opacity {pourcent}"),
        glisse_pour_deplacer: "Pinned image: drag it to move it, scroll to resize it, Option or Alt and scroll to change its opacity",
        sur_l_ecran: |nombre, verrouillees, masquees| {
            let mut ligne = if nombre == 1 {
                "One pinned image".to_owned()
            } else {
                format!("{nombre} pinned images")
            };
            if verrouillees > 0 {
                ligne += &if verrouillees == nombre {
                    ", locked".to_owned()
                } else {
                    format!(", {verrouillees} locked")
                };
            }
            if masquees {
                ligne += " — hidden";
            }
            ligne
        },
        deverrouiller: "Unlock",
        montrer: "Show",
        ne_s_epingle_pas: |e| format!("The image can't be pinned — {e}"),
        presse_papiers_vide: "the clipboard holds neither an image nor a file",
        ni_png_ni_document: |nom| {
            format!("{nom} is neither a PNG image nor a Capture-Craft document")
        },
    },
    bibliotheque: Bibliotheque {
        nom: "Library",
        ne_se_relit_pas: |e| format!("The library can't be reloaded — {e}"),
        lecture_arretee: "Reading the library stopped without returning anything",
        lecture_du_texte_refusee: |e| format!("Reading the text of captures won't start — {e}"),
        texte_ne_se_lit_pas: |e| format!("The text in the images can't be read — {e}"),
        texte_a_lire: |n| match n {
            1 => "The text of one capture hasn't been read yet: the search can't find it there \
                  yet."
                .to_owned(),
            n => format!(
                "The text of {n} captures hasn't been read yet: the search can't find it there \
                 yet."
            ),
        },
        texte_a_lire_court: |n| format!(", text of {n} to read"),
        dossier_ne_s_ouvre_pas: |e| format!("The folder won't open — {e}"),
        capture_ne_se_lit_pas: |e| format!("The capture can't be read — {e}"),
        dans_la_corbeille: |nom| format!("“{nom}” is in the bin"),
        corbeille_interrompue: |e| {
            format!(
                "Moving to the bin was interrupted — {e}. The capture is still in the library: \
                 try again to throw away what's left of it."
            )
        },
        images_restaurees: |n| match n {
            1 => "Visible image restored".to_owned(),
            n => format!("{n} visible images restored"),
        },
        restauration_incomplete: |e| format!("Restoring incomplete — {e}"),
        originaux_a_la_corbeille: "The originals without a visible image are in the bin",
        corbeille_incomplete: |e| format!("Moving to the bin incomplete — {e}"),
        invite_de_recherche: "Search: app, window, date, text",
        mettre_a_la_corbeille: "Move to Bin",
        annoter_dans_l_editeur: "Annotate in the editor",
        ouvrir_dans_l_editeur: "Open in Editor",
        ouvrir_la_fenetre: "Open the library window — the bin is there",
        chercher: "Search",
        tout_choisir: "Select all",
        lecture: "Reading…",
        sans_document_detail: "no document: its annotations can no longer be edited",
        nombre_de_captures: |n| match n {
            0 => "No captures".to_owned(),
            1 => "1 capture".to_owned(),
            n => format!("{n} captures"),
        },
        affichees: |n| format!(", {n} shown"),
        lecture_de_la_bibliotheque: "Reading the library…",
        aucune_capture: "No captures yet",
        aucune_capture_detail: |touche| {
            format!("{touche} freezes the screens; what you capture lands here, by month.")
        },
        rien_ne_repond: |recherche| format!("Nothing matches “{recherche}”"),
        portee_de_la_recherche: "The search looks at the app, the window title, the project, the \
                                 date and the text in the images.",
        afficher_dans_le_finder: "Show in Finder",
        afficher_dans_l_explorateur: "Show in Explorer",
        ouvrir_son_dossier: "Open Its Folder",
        orphelines_du_tiroir: |n| match n {
            1 => "One original remains without its visible image, unmasked, in the hidden \
                  folder."
                .to_owned(),
            n => format!(
                "{n} originals remain without their visible image, unmasked, in the hidden \
                 folder."
            ),
        },
        orphelines: |n| match n {
            1 => "A capture no longer has a visible image — deleted, or its project renamed, \
                  outside Capture-Craft? Its original, with what its masks hid, remains in the \
                  hidden folder .originaux."
                .to_owned(),
            n => format!(
                "{n} captures no longer have a visible image — deleted, or their project \
                 renamed, outside Capture-Craft? Their originals, with what their masks hid, \
                 remain in the hidden folder .originaux."
            ),
        },
        ne_se_lit_pas: |e| format!("Can't be read: {e}"),
        restaurer_les_images: "Restore the Images",
        jeter_les_originaux: "Move the Originals to the Bin",
        mois_courts: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        apercu_illisible: |e| format!("\nPreview unreadable — {e}"),
        document_illisible: "unreadable document",
        sans_document: "no document",
        dossier_images_inconnu: "the system doesn't say where the user's Pictures folder is",
        aucun_nom_libre: "ten thousand captures under the same name: no free name",
        ni_document_ni_original: "neither document nor original image",
        nom_de_projet_refuse: |nom| {
            format!(
                "“{nom}” can't name a project: it must not be a month (YYYY-MM), nor a name \
                 Windows reserves, and needs at least one letter or digit"
            )
        },
        ne_se_deplace_pas: |nom| format!("“{nom}” can't be moved: its name isn't a capture's"),
        nom_deja_pris: |chemin| {
            format!("Nothing moved: {chemin} already exists, and nothing is replaced")
        },
        deplacement_annule: |e| format!("Nothing moved — {e}"),
        projets: "Projects",
        toutes_les_captures: "All Captures",
        sans_projet: "No Project",
        nouveau_projet: "New Project",
        nom_du_projet: "Project name",
        nouvelles_captures: |projet| match projet {
            Some(projet) => format!("New captures: {projet}"),
            None => "New captures: no project".to_owned(),
        },
        ranger_ici: "Save New Captures Here",
        vont_ici: "New captures go here",
        nouvelles_vont: |projet| match projet {
            Some(projet) => format!("New captures go to “{projet}”"),
            None => "New captures go to no project".to_owned(),
        },
        deplacer_vers: "Move To",
        deplacee: |nom, projet| match projet {
            Some(projet) => format!("“{nom}” is in “{projet}”"),
            None => format!("“{nom}” has no project"),
        },
        ouverte_dans_l_editeur: "This capture is open in the editor: close it before moving it, \
                                 or saving it would rewrite its image in the old place, without \
                                 its original",
        projet_vide: |projet| match projet {
            Some(projet) => format!("No captures in “{projet}”"),
            None => "No captures without a project".to_owned(),
        },
        projet_vide_detail: "Save new captures there, at the bottom left, or move a capture \
                             there with a right click.",
        deplacement_interrompu: |e, restes| {
            format!("Move interrupted — {e}. These files did not go back to their place: {restes}")
        },
        captures_choisies: |n| format!("{n} captures selected"),
    },
    reglages: Reglages {
        nom_macos: "Settings",
        nom_ailleurs: "Settings",
        ancienne_gardee: |nom| format!("The old, unreadable configuration is kept as “{nom}”"),
        choisir_le_logo: "Choose the Watermark Logo",
        logo_trop_lourd: |kio, max| format!("{kio} KiB: a logo is {max} at most"),
        pas_un_logo: |nom, e| format!("{nom} can't be used as a logo — {e}"),
        langue: "Language",
        langue_du_systeme: "System",
        nom_dans_la_phrase: |langue| match langue {
            Langue::Francais => "French",
            Langue::Anglais => "English",
        },
        suit_le_systeme: |langue| {
            format!("Capture-Craft speaks the system's language: {langue} for now.")
        },
        par_defaut: |langue| {
            format!("The system asks for no language that Capture-Craft speaks: it uses {langue}.")
        },
        langue_inconnue: |code, langue| {
            format!(
                "The configuration asks for the language “{code}”, which this version doesn't \
                 speak: Capture-Craft follows the system, in {langue}."
            )
        },
        au_prochain_lancement: "The language changes the next time Capture-Craft starts.",
        captures: "Captures",
        reduire_a_1x: "Downscale high-density captures to 1×",
        reduire_a_1x_detail: "The image that leaves Capture-Craft — copy, drag and drop, library, \
                              export — takes its on-screen size: half the pixels on each side on \
                              a Retina display. The original keeps all its pixels.",
        sans_reduction_detail: "The image that leaves Capture-Craft keeps all its pixels and \
                                states its density: apps that read it show it at its on-screen \
                                size; a web page, at double.",
        fenetres_detourees: "Cut out captured windows",
        fenetres_detourees_detail: "A captured window keeps its rounded corners, on a \
                                    transparent background, with its shadow. It is a frame: the \
                                    editor changes or removes it.",
        fenetres_brutes_detail: "A captured window comes out as the screen showed it, desktop \
                                 corners included.",
        texte_reconnu: "Recognized text",
        langue_automatique: "Automatic",
        langue_du_texte_macos: "Automatic: macOS detects the language of each text.",
        langue_du_texte_windows: "Automatic: Windows reads the text in the first of your \
                                  languages it has text recognition for — it doesn't detect it.",
        langue_du_texte_linux: "Automatic: Tesseract reads the text in those of your languages it \
                                has data for, and in English — it doesn't detect it.",
        langue_du_texte_choisie: "A language the system can't read is reported when reading, \
                                  and nothing is copied.",

        cadre_de_chaque_capture: "Frame on every capture",
        styles_du_cadre: ["None", "Rule", "Shadow", "Torn", "Bevel", "Mat"],
        cadre_de_chaque_capture_detail: "Laid in each capture's document: the editor changes or \
                                         removes it, the original keeps none of it. On a cut-out \
                                         window, it takes the window's rounded corners and, if it \
                                         has none of its own, its shadow.",
        vignette: "Thumbnail",
        cotes_de_la_vignette: ["Left", "Right"],
        cote_de_la_vignette_detail: "The bottom corner of the screen where the thumbnail appears \
                                     after a capture.",
        fermer_apres_glisser: "Close the thumbnail after drag and drop",
        fermer_apres_glisser_detail: "Once the capture is dropped somewhere. An abandoned drag \
                                      leaves it open.",
        delai_du_presse_papiers: "Clipboard only",
        delai: "Delay",
        suffixe_secondes: " s",
        delai_du_presse_papiers_detail: |ctrl| {
            format!(
                "Hold {ctrl} while taking the capture: it goes to the clipboard, nothing is \
                 saved. Its thumbnail offers to annotate or save it, then closes by itself after \
                 this delay; hovering it pauses the delay."
            )
        },
        filigrane: "Watermark",
        filigrane_pose_sur: "Applied to the image that leaves Capture-Craft.",
        refus: |refus| {
            format!("This setting doesn't apply — {refus}. The previous watermark stays in effect.")
        },
        pas_enregistre: |echec| {
            format!("Applied, but not saved — {echec}. It will be lost on quitting.")
        },
        rien_n_est_applique: |illisible| {
            format!("Nothing is applied: {illisible}. The first change sets it aside.")
        },
        enregistrement: "Applied; saving…",
        enregistres_dans: |fichier| format!("Saved in {fichier}"),
        nulle_part: |e| format!("Nowhere to save them: {e}"),
        ou_le_poser: "Where to apply it",
        a_la_copie: "On copy",
        a_la_copie_detail: "The image copied from the thumbnail, the library and the editor.",
        a_l_enregistrement: "On save",
        a_l_enregistrement_detail: "The library image, and the exported image. An image already \
                                    filed takes it when you save, copy or drag it.",
        pose_nulle_part: "The watermark isn't applied anywhere.",
        ni_texte_ni_logo: "The watermark has neither text nor logo: nothing is applied.",
        ce_qu_il_dit: "What it says",
        invite_du_texte: "© 2026 Your name — one or more lines",
        graisse: "Weight",
        normale: "Regular",
        grasse: "Bold",
        couleur: "Colour",
        couleur_du_fichier: |c| format!("Colour from the file: {c}"),
        lisere: "Outline",
        lisere_du_fichier: |c| format!("Outline from the file: {c}"),
        logo: "Logo",
        retirer: "Remove",
        changer: "Change…",
        choisir_une_image: "Choose a PNG Image…",
        logo_detail: "Left of the text, at its height. It is copied into the configuration: the \
                      original file can then move or disappear.",
        son_allure: "Its look",
        opacite: "Opacity",
        hauteur: "Height",
        selon_l_image: "By image",
        en_pixels: "In pixels",
        hauteur_detail: "By image, as a % of its shorter side: it keeps its place from a small \
                         capture to a whole screen, Retina or not. Too large for the image, it \
                         is shrunk until it fits.",
        angle: "Angle",
        droit: "Level",
        sa_place: "Its place",
        un_seul: "Single",
        en_mosaique: "Tiled",
        coin: "Corner",
        marge: "Margin",
        marge_detail: "The margin is a % of the image's shorter side.",
        ecart: "Gap",
        ecart_detail: "Repeated in a staggered pattern over the whole image, tilted by the \
                       chosen angle. The gap is a % of the image's shorter side.",
        encadree_detail: "On a framed capture, it sits on the capture, under the frame: sizes \
                          and position are measured on the capture, and the margin, shadow or \
                          tear stay clean.",
        apercu: |l, h, copie, enregistrement| {
            let ou = match (copie, enregistrement) {
                (true, true) => "applied on copy and on save",
                (true, false) => "applied on copy only",
                (false, true) => "applied on save only",
                (false, false) => "applied nowhere for now",
            };
            format!("Preview on a made-up {l} × {h} pixel capture — {ou}")
        },
        ancres: [
            "top left",
            "top",
            "top right",
            "left",
            "centre",
            "right",
            "bottom left",
            "bottom",
            "bottom right",
        ],
        apres_la_capture: "After capture",
        apres_la_capture_detail: "What follows a capture, which is filed in the library either \
                                  way.",
        chaque_capture: |touche| format!("Every capture — {touche}"),
        chaque_capture_detail: "A capture made with this shortcut, from the menu or from the \
                                welcome window. A preset does what it says instead.",
        ranger_dans_la_bibliotheque: "File in the library",
        annoter_sur_l_ecran: "Annotate on the screen",
        montrer_la_vignette: "Show the thumbnail",
        copier_l_image: "Copy the image",
        ouvrir_dans_l_editeur: "Open in the editor",
        rien_que_ranger: "Nothing else: the capture is filed in the library without showing \
                          anything.",
        prereglages: "Presets",
        prereglages_detail: "A shortcut that does “region, then action” in one go. Its actions \
                             replace those of every capture; the selection switches modes as \
                             usual.",
        regle_des_raccourcis: |commande, option| {
            format!(
                "{commande} or {option}, with a letter in the same place on AZERTY and QWERTY \
                 — all but A, M, Q, W and Z —, a digit from the top row, or F1 to F12."
            )
        },
        ajouter_un_prereglage: "Add a preset",
        nouveau_prereglage: |n| format!("Preset {n}"),
        nom_du_prereglage: "Name",
        raccourci: "Shortcut",
        aucune_touche: "None",
        mode: "Mode",
        sans_raccourci: "Without a shortcut, this preset can't be triggered.",
        raccourci_en_attente: "Registering the shortcut…",
        raccourci_reserve: |touche| {
            format!("{touche} is the capture shortcut on macOS: a preset can't take it.")
        },
        meme_raccourci: |autre| format!("It's already the shortcut of “{autre}”."),
        trop_de_prereglages: |n| format!("{n} presets at most."),
    },
    raccourci: Raccourci {
        impr_ecran: "Print Screen",
        reglage_macos: "System Settings › Keyboard › Keyboard Shortcuts… › Screenshots: untick \
                        “Save picture of selected area as a file”",
        reglage_windows: "Settings › Accessibility › Keyboard: turn off “Use the Print screen \
                          key to open screen capture”, then Try Again",
        pret: |touche| format!("{touche} captures a region of the screen."),
        pris_par_le_systeme: |touche, reglage| {
            format!(
                "{touche} is still taken by the system: its own screenshot runs, not \
                 Capture-Craft's. To free it: {reglage}."
            )
        },
        refuse_avec_conseil: |touche, raison, conseil| {
            format!("{touche} couldn't be registered ({raison}). {conseil}.")
        },
        refuse: |touche, raison| format!("{touche} couldn't be registered ({raison})."),
        incertain: |touche, raison| format!("{touche} is registered, but {raison}."),
        reglage_macos_illisible: |e| {
            format!(
                "the macOS screenshot setting can't be read ({e}): if the system's screenshot \
                 runs instead, {}",
                TEXTES.raccourci.reglage_macos
            )
        },
        autre_application: "Another app may already hold it — Greenshot, ShareX, OneDrive: \
                            close it, then Try Again",
        outil_capture: |reglage| {
            format!("Windows may also open the Snipping Tool; if it does: {reglage}")
        },
        wayland: "Outside Hyprland, global shortcuts go through X11, which Wayland doesn't serve",
        hyprland_la_donne: |par| match par {
            "" => "Hyprland already uses it for something else".into(),
            par => format!("Hyprland already uses it for “{par}”"),
        },
        reglage_hyprland: "To give it to Capture-Craft: add the line hl.unbind(\"PRINT\") to \
                           ~/.config/hypr/bindings.lua",
        reglage_pas_un_dictionnaire: "AppleSymbolicHotKeys isn't a dictionary",
        entree_pas_un_dictionnaire: "entry 30 isn't a dictionary",
        code: |code| format!("code {code}"),
        ctrl_maj: "Ctrl+Shift",
        alt_maj: "Alt+Shift",
        deja_pris: "already taken by another application",
        autre_raccourci: "Pick another one in Settings, or quit the application holding it, then \
                          Try Again",
        reglage_macos_clavier: "System Settings › Keyboard › Keyboard Shortcuts…",
        prereglage_dans_la_liste: |touche, nom| format!("{touche} “{nom}”"),
        prereglages_prets: |liste| format!("Presets: {liste}."),
        prereglage_pret: |nom, touche| format!("{touche} runs “{nom}”."),
        prereglage_pris: |nom, touche, reglage| {
            format!(
                "“{nom}”: {touche} is kept by the system and never reaches Capture-Craft. To \
                 free it: {reglage}; or pick another one."
            )
        },
        prereglage_refuse: |nom, touche, raison, conseil| {
            format!("“{nom}”: {touche} could not be registered ({raison}). {conseil}.")
        },
        prereglage_incertain: |nom, touche, raison| {
            format!("“{nom}”: {touche} is registered, but {raison}.")
        },
    },
    menu: Menu {
        quitter: "Quit Capture-Craft",
        sans_zone_de_notification: "the desktop bar has no notification area",
        capturer_une_fenetre: "Capture a Window",
        capturer_l_ecran: "Capture Entire Screen",
        capturer_du_texte: "Capture Text",
        copier_une_capture_recente: "Copy a Recent Capture",
        aucune_capture: "No Captures Yet",
        capture_recente: |quand, application| format!("{quand} — {application}"),
        prereglage_disparu: "This preset no longer exists: nothing was captured.",
        rouvrir_la_vignette: "Reopen Last Closed Thumbnail",
        projet_en_cours: |projet| match projet {
            Some(projet) => format!("Project: {projet}"),
            None => "Project: None".to_owned(),
        },
        sans_projet: "No Project",
        nouveau_projet: "New Project…",
    },
    capture: Capture {
        factice: "simulated capture",
        factice_accordee: "simulated capture: two made-up screens",
        factice_refusee: "simulated capture refused",
        ecran_factice_a: "Simulated A — scale 1",
        ecran_factice_b: "Simulated B — scale 2",
        mire: "Test Card",
        mire_de_l_ecran: "Test card of screen A",
        bureau_factice: "Simulated Desktop",
        ecran: |nom| format!("screen {nom}"),
        aucune_image_en: |secondes| format!("no image received in {secondes} seconds"),
        session_interrompue: "the capture session stopped without returning an image or a \
                              reason",
        session_echouee: |e| format!("the capture session failed: {e}"),
        session_terminee: "the capture session ended without returning an image",
        fil_en_panique: "the capture thread stopped on a panic",
        zone_vide: "empty region",
        zone_hors_de_l_image: |zone, l, h| format!("region {zone} outside the {l}×{h} image"),
        image_vide: "empty image",
        pas_de_ligne: |pas, utile| format!("row stride {pas} below the useful width {utile}"),
        tampon_trop_court: |recus, requis| format!("buffer of {recus} bytes, {requis} expected"),
        demi_flottants: |recus, l, h, attendus| {
            format!("{recus} bytes received for {l}×{h} half-float pixels, {attendus} expected")
        },
        blanc_sdr_invalide: |blanc| format!("invalid SDR white level: {blanc}"),
        erreur_sans_description: "error without a description",
        erreur_et_code: |description, code| format!("{description} (code {code})"),
        ecran_autorise: "screen recording allowed",
        ecran_non_autorise: "macOS doesn't allow Capture-Craft to record the screen. Grant it in \
                             System Settings › Privacy & Security › Screen & System Audio \
                             Recording, then quit and restart Capture-Craft.",
        aucun_ecran: "the system lists no screen",
        liste_refusee: |e| format!("screen list refused: {e}"),
        liste_sans_reponse: "screen list: no answer from the system in 10 seconds",
        format_d_image: |f| format!("unexpected image format: {f}"),
        alpha_inattendu: |f| format!("unexpected alpha position: {f}"),
        sens_inattendu: |f| format!("unexpected byte order: {f}"),
        sans_fournisseur: "image without a data provider",
        sans_donnees: "image without data",
        ecran_de_taille_nulle: "the system reports a zero-size screen",
        aucune_image_du_systeme: "no image received from the system in 10 seconds",
        format_detail: |l, h, bits, pas, alpha, sens| {
            format!(
                "{l}×{h}, {bits} bits per pixel, {pas} bytes per row, alpha {alpha}, order {sens}"
            )
        },
        lecture_de_l_image: |e| format!("reading the image: {e}"),
        windows_sans_autorisation: "Windows asks for no permission to capture the screen",
        enumeration: |e| format!("listing the screens: {e}"),
        etat_hdr_inconnu: |e| {
            format!(
                "unknown HDR state of the screen ({e}): captured as an ordinary screen; if the \
                 colours look washed out, that's why"
            )
        },
        bordure_jaune: |e| {
            format!(
                "Windows refuses to capture without the yellow border ({e}): it showed for a moment"
            )
        },
        ecran_hdr: |nits| format!("HDR screen: brought down to the SDR white of {nits:.0} nits"),
        taille_de_la_configuration: |e| format!("size of the display configuration: {e}"),
        configuration_d_affichage: |e| format!("display configuration: {e}"),
        couleur_avancee_illisible: |code| format!("advanced colour state unreadable (code {code})"),
        blanc_sdr_illisible: |code| format!("SDR white level unreadable (code {code})"),
        absent_de_la_configuration: |p| format!("{p} missing from the display configuration"),
        linux_autorise: "Hyprland doesn't ask for permission to capture the screen",
        linux_sans_hyprland: "On Linux, Capture-Craft captures the screen under Hyprland, \
                              Omarchy's desktop, and this session isn't one: nothing was captured.",
        grim_introuvable: "“grim”, the tool that captures the screen under Wayland, wasn't found: \
                           install the “grim” package",
        grim_en_echec: |e| format!("grim didn't capture the screen: {e}"),
        image_de_grim_illisible: "the image grim returned is unreadable",
    },
    systeme: Systeme {
        hors_du_fil_principal: "called off the main thread",
        macos_sans_ecran: "macOS lists no screen",
        niveau_au_lieu_de: |niveau, voulu| format!("level {niveau} instead of {voulu}"),
        posee_au_lieu_de: |obtenu, voulu| format!("placed at {obtenu} instead of {voulu}"),
        glisser_sans_wayland: "drag and drop into another app needs a Wayland session",
        glisser_sans_bouton: "the mouse button is no longer held",
        sans_hyprland: "this session isn't run by Hyprland",
        hyprland_muet: |e| format!("Hyprland didn't answer as expected: {e}"),
        presse_papiers_refuse: "the clipboard refused the image",
        dossier_des_copies_inconnu: "the system doesn't say where to write the copy's file",
        fichier_de_la_copie: |e| format!("the copy's file can't be written — {e}"),
        fenetre_introuvable: |titre| format!("window “{titre}” not found"),
        fenetre_sans_contenu: |titre| format!("window “{titre}” has no content"),
        fenetre_introuvable_car: |titre, e| format!("window “{titre}” not found: {e}"),
    },
    fichiers: Fichiers {
        image_illisible: |e| format!("the image this document annotates is unreadable — {e}"),
        nom_illisible: |chemin| format!("{chemin}: unreadable file name"),
        aucun_emplacement: "no location chosen for this document",
        image_perdue: "the original image in memory isn't the document's: nothing is written",
    },
    configuration: Configuration {
        filigrane_ne_se_pose_pas: |e| format!("the watermark can't be applied — {e}"),
        dossier_inconnu: "the system doesn't say where to keep the user's configuration",
        illisible: |raison| format!("the configuration is unreadable — {raison}"),
        pas_mise_de_cote: |fichier, e| {
            format!("{fichier} is unreadable and couldn't be set aside — {e}; it isn't replaced")
        },
        projet_pas_change: |raison| {
            format!(
                "The current project didn't change — {raison}. A change made in the settings \
                 replaces it; until then, nothing overwrites it"
            )
        },
    },
    tampons: Tampons {
        titre: "Stamps",
        icones: "Icons",
        encreurs: "Rubber stamps",
        textes_des_encreurs: [
            "APPROVED",
            "REJECTED",
            "CONFIDENTIAL",
            "DRAFT",
            "URGENT",
            "TO CHECK",
            "FIXED",
            "NEW",
        ],
        les_miens: "My stamps",
        aucun_des_miens: "Cut out part of a capture, or import a PNG image: it joins your \
                          stamps.",
        detourer: "Cut out from the capture",
        aide_du_detourage: "Drag over the part of the capture to cut out: its edge should only \
                            touch the background. Esc to give up.",
        importer: "Import an image…",
        image_png: "PNG image",
        choisir_une_image: "A stamp image",
        mettre_a_la_corbeille: "Move to Bin",
        choisir_un_tampon: "First pick a stamp, in the drawer on the right",
        titre_du_detourage: "Cut out",
        tolerance: "Tolerance",
        aide_de_la_tolerance: "Higher, it takes colors further from the background for \
                               background",
        partout: "Also remove enclosed background",
        aide_de_partout: "Background surrounded by the subject goes too: the inside of an “o”, \
                          of a ring",
        ajouter: "Add to my stamps",
        rien_ne_se_detache: "Nothing stands out from the background. Lower the tolerance, or \
                             drag a zone whose edge only touches the background.",
        ajoute: "The stamp joined your stamps",
        impossible_d_importer: |e| format!("This image can't be a stamp — {e}"),
        impossible_d_enregistrer: |e| format!("The stamp couldn't be saved — {e}"),
        impossible_de_lire: |e| format!("Your stamps can't be read — {e}"),
        impossible_de_jeter: |e| format!("The stamp stays — {e}"),
    },
    masquage_assiste: MasquageAssiste {
        bouton: "Assisted redaction: read the image and suggest areas to mask",
        titre: "Assisted redaction",
        lecture_en_cours: "Reading the image…",
        genres: [
            "Email addresses",
            "IP addresses",
            "Tokens and passwords",
            "Numbers",
        ],
        genre_et_nombre: |genre, n| format!("{genre} ({n})"),
        proposees: |n| match n {
            0 => "No area suggested".into(),
            1 => "1 area suggested".into(),
            n => format!("{n} areas suggested"),
        },
        deja_masquees: |n| match n {
            1 => "1 already under a mask".into(),
            n => format!("{n} already under a mask"),
        },
        ne_voit_pas_tout: "Reading doesn't catch everything: a secret it didn't read isn't \
                           suggested. Check the image before you share it.",
        masquer_par: "Mask with",
        mosaique: "Mosaic",
        aplat: "Black fill",
        masquer: |n| match n {
            0 => "Mask".into(),
            1 => "Mask 1 area".into(),
            n => format!("Mask {n} areas"),
        },
        poses: |n| match n {
            1 => "1 mask added — Undo removes it. Reading doesn't catch everything: check the \
                  image."
                .into(),
            n => format!(
                "{n} masks added — Undo removes them. Reading doesn't catch everything: check \
                 the image."
            ),
        },
        fil_arrete: "Reading stopped without returning anything.",
    },
    mise_a_jour: MiseAJour {
        titre: "Updates",
        detail: "New versions come from the project's releases, on gitlab.yg-devworks.com.",
        modes: ["Automatic", "Ask first", "Manual"],
        modes_detail: [
            "Capture-Craft looks for a new version at launch, then every day, and installs it. \
             It takes effect when you relaunch.",
            "Capture-Craft looks for a new version at launch, then every day, and asks you \
             before installing it.",
            "Capture-Craft contacts no server on its own: check from here whenever you like.",
        ],
        version_installee: |v| format!("Installed version: {v}"),
        version_d_essai: |v| {
            format!(
                "Version {v}, a test build: it doesn't update itself. Only published versions do."
            )
        },
        version_simulee: |v, reelle| format!("Version {reelle}, posing as published version {v}."),
        sans_version_publiee: |v| {
            format!("Version {v}: no version is published for this system, so it doesn't update.")
        },
        configuration_illisible: "The configuration is unreadable: Capture-Craft doesn't know \
                                  which mode you chose, and doesn't check on its own.",
        pas_encore: "Not checked yet.",
        recherche: "Looking for a new version…",
        a_jour: |quand| format!("Up to date — last checked {quand}."),
        disponible: |v| format!("Version {v} is available."),
        telechargement: |v| format!("Downloading and installing version {v}…"),
        installee: |v| {
            format!("Version {v} is installed: it takes effect when Capture-Craft relaunches.")
        },
        echec: |raison, quand| format!("Update failed, {quand}: {}", fin_de_phrase(raison)),
        quand: |aujourd_hui, date, heure| {
            if aujourd_hui {
                format!("at {heure}")
            } else {
                format!("on {date} at {heure}")
            }
        },
        rechercher: "Check now",
        installer: "Install",
        relancer: "Relaunch",
        accueil_disponible: |v| format!("Capture-Craft version {v} is available."),
        accueil_installee: |v| {
            format!("Version {v} is installed: relaunch Capture-Craft to use it.")
        },
        accueil_echec: |raison| format!("The update failed: {}", fin_de_phrase(raison)),
        menu_installer: |v| format!("Install Version {v}…"),
        menu_relancer: |v| format!("Relaunch to Update to {v}"),
        outil_introuvable: |outil| format!("{outil} not found: updating needs it"),
        outil_en_echec: |outil, detail| format!("{outil} failed — {detail}"),
        release_illisible: |e| format!("the release read from the server is unreadable — {e}"),
        release_a_venir: "the latest release isn't published yet",
        numero_illisible: |tag| format!("“{tag}” isn't a version number"),
        archive_absente: |nom| format!("the release doesn't offer {nom}"),
        lien_etranger: |lien| format!("link refused, outside the release server: {lien}"),
        empreinte_absente: |nom| format!("{nom} has no checksum in SHA256SUMS"),
        empreinte_fausse: |nom| {
            format!(
                "{nom} doesn't match its checksum: damaged or substituted download, nothing installed"
            )
        },
        archive_incomplete: |chemin| format!("the archive doesn't contain {chemin}"),
        signature_refusee: |detail| {
            format!(
                "the new version isn't signed by Capture-Craft's author, nothing installed — \
                 {detail}"
            )
        },
        gatekeeper_refuse: |detail| {
            format!("macOS refuses to open the new version, nothing installed — {detail}")
        },
        version_inattendue: |lue, attendue| {
            format!("the archive contains version {lue}, the release announces {attendue}")
        },
        systeme_trop_ancien: |v, minimum, systeme| {
            format!("version {v} needs macOS {minimum} or later, this Mac has {systeme}")
        },
        translocation: "macOS runs Capture-Craft from a read-only copy, because it was never \
                        moved after downloading: drag it into the Applications folder, then \
                        relaunch it",
        hors_paquet: "Capture-Craft isn't running from an .app bundle: nothing to replace",
        emplacement_inconnu: |e| {
            format!("the system doesn't say where Capture-Craft runs from — {e}")
        },
        dossier_ferme: |dossier, e| {
            format!(
                "Capture-Craft can't write in {dossier} — {e}. Install the new version by hand, \
                 or keep Capture-Craft in a folder you can write to"
            )
        },
        pas_remplacee: |chemin, e| {
            format!("{chemin} couldn't be replaced — {e}; the installed version stays")
        },
        pas_relancee: |e| format!("the new version didn't start — {e}"),
    },
    themes: Themes {
        theme: "Theme",
        themes: "Themes",
        enregistrer_dans: |nom| format!("Save to “{nom}”"),
        nouveau_theme: "New Theme…",
        titre_du_nouveau_theme: "New Theme",
        explication_du_nouveau_theme: "The style of each tool, as it is now, under a name. \
            The editor will open on it.",
        nom: "Name",
        nom_propose: |n| format!("Theme {n}"),
        creer: "Create",
        nom_vide: "A theme needs a name.",
        nom_pris: |nom| format!("“{nom}” is already the name of a theme."),
        nom_trop_long: |n| format!("A theme name fits in {n} characters."),
        trop_de_themes: |n| {
            format!("{n} themes at most: remove one in Settings to create another.")
        },
        configuration_illisible: |illisible| {
            crate::textes::fin_de_phrase(&format!("Themes can't be saved: {illisible}"))
        },
        enregistre: |nom| format!("Theme “{nom}” saved."),
        pas_enregistre: |raison| format!("The theme wasn't saved: {raison}"),
        groupe: "Themes",
        detail: "A theme is the style of each tool: its color, size, variants and shadow. \
            Themes are saved in the editor, from its Theme menu.",
        aucun: "No saved theme: the editor opens on Capture-Craft, the built-in theme.",
        en_cours: "Current theme",
        ouvrir_sur: "The editor opens on",
    },
    actualisation: Actualisation {
        actualiser: "Refresh screenshot…",
        ouvrir_image: "Choose an image…",
        coller_image: "From clipboard",
        conserver_objets: "Create revision",
        precedente_position: "Original position",
        cible: "Target",
        objet: "Object",
        replacer: "Click After to set the target.",
        choix: "Possible matches",
        examiner_placement: "Position checked",
        ocr_indisponible: "Text recognition unavailable. Using visual matches only.",
        chercher: "Searching for targets locally…",
        aucune_cible: "No reliable match. Check the position.",
        renomme: "The label may have changed.",
        coupure: "Clipped object or object outside the crop.",
        chevauche: "Possible overlap with another object.",
        original_seul: "Original objects cannot be recovered from a flattened image.",
        taille_change: "Dimensions changed. Check the crop and every object.",
        prive: "The confidential screenshot stays in memory. Guides cannot store it.",
        correction: "Correct this occurrence",
        consigne: "Instruction",
        echelle: "Annotation scale",
        lot: "Refresh sequence",
        suspendre: "Pause",
        reprendre: "Resume sequence",
        passer: "Skip step",
        arreter: "Stop sequence",
        masque: "Review mask",
        lentille: "Lens",
        retour: "Undo move",
        vue: "New capture",
        choix_zone: "Select a different area",
        pas_de_lecture: "Check the screenshot before any export.",
    },
    lecture_guide: LectureGuide {
        langues: "Language editions",
        redaction: "Writing language",
        interface: "Language of the app shown",
        instruction: "Instruction",
        sous_titre: "Image caption",
        alternative_traduction: "Screen reader description",
        autre_image: "Different layout · use another step",
        neutre: "Check any remaining labels, amounts and dates. Choose a different image if the layout changes.",
        choisir_langue: "Preview and export language",
        originale: "Original text",
        manque_traduction: "Select a complete, reviewed edition to export this guide.",
        relu: "Translation approved",
        confirmer_traduction: "Approve text and image",
        enlever: "Remove translation",
        sensible: "Potential sensitive data. Remove it before saving.",
        revoir: "Translation missing or awaiting review",
        brouillon: "Save a revision before translating this step.",
        traduire: "Add this language",

        titre: "Results and paths",
        resultat: "Expected result",
        depannage: "Troubleshooting",
        facultative: "Optional step",
        reponse: "Observed response",
        erreur: "Observed error",
        attente: "Pending",
        inconnue: "Unverified",
        choix: "Add choice",
        libelle: "Reader’s answer",
        vers: "Go to",
        fin: "End this path",
        aucune: "No image",
        image: "Result image",
        alternative: "Image of this answer",
        comparer: "Compare before and after",
        conserver: "Keep strict and ignored regions",
        retirer: "Remove regions",
        zone: "Invalid region or multiple strict regions.",
        masques: "Review both images’ masks before comparing.",
        lecture: "Look for a message in the result",
        pret: "File ready",
        refus: "Access denied",
        charge: "Loading",
        aucun: "No reliable answer. Describe what you see.",
        controle: "Confirm the suggestion. A click alone does not establish a result.",
        manque: "This choice points to a missing step.",
        impasse: "This path has no exit.",
        inaccessible: "No path reaches this step.",
        perime: "The linked image has changed or is missing. Choose the reference again.",
        doublon: "Give each choice a unique label.",
        lire: "Follow guide",
        apercu: "Preview path",
        pause: "Pause",
        reprendre: "Resume",
        recommencer: "Restart",
        retour: "Back",
        suivante: "Confirm and continue",
        passer: "Skip step",
        inconnu: "Other answer, unverified",
        manuelle: "Manual confirmation",
        visuelle: "Visual check",
        ignoree: "Step skipped",
        reduire: "Collapse panel",
        agrandir: "Expand panel",
        devant: "Always on top",
        parcourues: "Steps visited",
        version: "A different version was used. Progress will not be transferred.",
        memoire: "Progress held in memory only",
        verifier: "Check a window…",
        confirmer: "Check once",
        portee: "The entire selected window will be captured once. Comparison stays in memory.",
        impossible: "Unable to check. Enter your answer manually.",
        different: "Unknown result. Enter your answer manually.",
        correspond: "The image matches the expected result.",
        autre: "Recognized response",
        quitter: "Exit guide",
        rectifier: "Correct my answer",
    },
    defilement: Defilement {
        unite: "MiB",

        titre: "Scrolling",
        aide: "Draw the scrolling area inside one window.",
        manuel: "Manual",
        auto: "Automatic",
        parcours: "Scroll the selected window. The capture shortcut pauses recording.",
        pilotage: "Targeted scrolling is unavailable. Scroll manually.",
        depart: "Start",
        pause: "Pause",
        reprendre: "Resume",
        terminer: "Open in editor",
        abandon: "Discard",
        annuler: "Undo last capture",
        reessayer: "Retry join",
        portion: "Keep verified part",
        stable: "Unchanged view",
        retour: "Previously captured area",
        ajout: "Area added",
        manque: "No overlap. Scroll back and capture an intermediate view.",
        doute: "Several joins possible. Find a distinctive feature.",
        change: "Content changed. Inspect both views before continuing.",
        trou: "Missing area. Revisit the empty part of the map.",
        budget: "Memory limit reached. Finish the verified part or reduce the area.",
        taille: "Incompatible dimensions or density. Select the area again.",
        cible: "Select an area in one visible window and allow capture of that window.",
        attente: "Waiting for a stable view",
        fin: "Possible end or stationary content. Check the last view.",
        limite: "Time limit reached. Resume manually if needed.",
        bandes: "Fixed bands in pixels",
        gauche: "Column",
        haut: "Header",
        bas: "Footer",
        garder: "Keep fixed bands once",
        estimer: "Estimate boundaries",
        horizontal: "Horizontal",
        vertical: "Vertical",
        carte: "Capture map",
        fiable: "Last reliable view",
        conflit: "View to check",
        memoire: "Tile memory",
        pages: "Split and paginate…",
        paginer: "Pages and images",
        png: "Full PNG",
        pieces: "Numbered images",
        pdf: "Paginated PDF",
        largeur: "Width",
        hauteur: "Height",
        coupures: "Adjust page breaks",
        espaces: "Find empty space",
        page: "Page",
        repeter: "Bands to repeat in pixels",
        exporter: "Export to a new folder…",
        existe: "Directory exists or could not be written.",
        ecrit: "Export complete",
        fermer: "Close",
        interrompre: "Cancel",
        suivi: "Recognized text",
        recherche: "Search recognized regions",
        partiel: "Partial reading",
        lire: "Read regions",
        vide: "No text recognized",
        arreter: "Stop reading",
        complet: "Reading complete",
        bloc: "A break still cuts through content. Check the next page.",
    },
    mesures: Mesures {
        windows: "Windows",
        linux: "Linux",
        regle: "New rule",
        non_conserve: "The current dimension stays temporary until you keep it.",

        titre: "Measure",
        aide: "Draw an area to inspect. Guides are temporary.",
        cotes: "Dimensions",
        couleurs: "Colors",
        contraste: "Contrast",
        composants: "Components",
        regles: "Rules",
        annuler: "Cancel",
        appliquer: "Return to editor",
        zone: "Dimensions",
        angle: "Angle",
        libre: "Distance",
        largeur: "Width",
        hauteur: "Height",
        accroche: "Snap to edges",
        aide_cote: "Drag from A to B. Move a point with arrow keys. Alt suspends snapping. For an angle, also move C.",
        copier: "Copy",
        garder: "Keep dimension",
        modifier: "Replace",
        nouvelle: "New dimension",
        libelle: "Label",
        supprimer: "Remove",
        ambigu: "Multiple possible guides. Adjust the point manually.",
        inconnu: "Unknown scale. Measurements stay in pixels.",
        etalonnage: "Calibrate",
        logique: "Logical units",
        densite: "Capture scale",
        systeme: "Source system",
        indetermine: "Unknown",
        partiel: "Incomplete or masked area",
        prive: "Confidential · In-memory checks. Rule saving and palette export disabled.",
        pipette: "Click to sample one pixel or drag an area for the average and palette.",
        espace: "sRGB · 8-bit channels. Average of visible pixels, including alpha. A composite cannot reveal source opacity.",
        palette: "Saved colors",
        palette_locale: "Local colors",
        fond: "Background",
        encre: "Foreground",
        permuter: "Swap",
        ajouter: "Add to palette",
        fusion: "Merge with previous",
        collision: "Choose unique names. Use Latin letters, digits, dashes and underscores. Start with a letter.",
        css: "Copy CSS",
        json: "Copy JSON",
        degrade: "Estimated gradient",
        complexe: "Complex background. Estimate is unreliable.",
        direction: "Direction",
        estimation: "Screenshot estimate. Check smoothing and each background before drawing conclusions.",
        style: "Supplied style",
        categorie: "Confirm category",
        courant: "Normal text",
        grand: "Large text",
        objet: "Graphical object",
        succes: "Pass",
        echec: "Fail",
        na: "Not applicable",
        correction: "Suggested AA color",
        simulation: "Vision simulation",
        original: "Protected original",
        protanopie: "Protanopia",
        deuteranopie: "Deuteranopia",
        tritanopie: "Tritanopia",
        symbole: "Review aid. Add a symbol or text if color alone conveys state.",
        opaque: "The calculation requires two opaque colors.",
        observer: "Measure this area",
        typo: "Estimated typography",
        taille: "Apparent size",
        graisse: "Weight",
        normale: "Regular",
        grasse: "Bold",
        base: "Baseline",
        interligne: "Line spacing",
        rayon: "Apparent radius",
        famille: "Similar family",
        mono: "Possibly monospaced",
        proportionnel: "Possibly proportional",
        incertain: "Geometric estimate. Source font is unknown.",
        groupe: "Group with matching role and state",
        repere: "Group reference",
        hypothese: "Common value to confirm",
        exclure: "Exclude",
        alignement_x: "Horizontal alignment",
        alignement_y: "Vertical alignment",
        projet: "Private project",
        ouvrir: "Open rules",
        sauver: "Save a copy",
        relire: "Check this capture",
        creer: "Approve rule",
        dupliquer: "Duplicate",
        exigence: "Expected value",
        tolerance: "Tolerance",
        propriete: "Property",
        identifiant: "Identifier",
        composant: "Component",
        exception: "Exception for this context",
        revision: "Revision",
        invalide: "Check identifiers, thresholds and units.",
        version: "Rules stay in the private file you choose. Reopen it if the project moves.",
        exact: "Pass",
        tolere: "Within tolerance",
        ecart: "Needs correction",
        manque: "Unverified",
        conflit: "Conflicting exceptions",
        absent: "Missing target",
        decalage: "Global translation",
        theme: "Theme",
        etat: "State",
        candidat: "Inspect another capture",
        rapport: "Save review",
        revenir: "Back to initial capture",
        conserver: "Session history",
        angle_indice: "Vertex A",
        gauche: "Left",
        haut: "Top",
        a_droite: "Right",
        bas: "Bottom",
        centre: "Center",
        espacement: "Spacing",
        methode: "Sample",
        source: "Source",
        alerte: "Action failed. Check the file and permissions.",
        ecrit: "Copy saved",
        confirmation: "Discard changes",
        detecter: "Suggest components",
        apercu: "Preview",
        varie: "Varying contrast at the marked points",
    },
    maquette: Maquette {
        titre: "Retouch a copy",
        observer: "Observed",
        proposer: "Proposed",
        nouvelle: "New screenshot",
        variante: "Variant",
        creer: "Duplicate variant",
        supprimer: "Remove",
        ouvrir: "Open mockup…",
        enregistrer: "Save private copy…",
        comparer: "Compare",
        controle: "Check the change",
        quitter: "Return to screenshot",
        abandonner: "Close without saving",
        gomme: "Erase",
        deplacer: "Move",
        copier: "Duplicate",
        libelle: "Label",
        aspect: "Appearance",
        detecter: "Detect components",
        analyse: "Detecting locally…",
        limite: "Text recognition unavailable. Draw a selection manually.",
        choisir: "Draw around a component. Alt selects the group. Arrow keys move the selection.",
        avertir: "Retouching does not redact data. Reconstructed backgrounds are approximations.",
        effets: "Edits",
        origine: "Source area",
        cible: "Destination",
        fond: "Solid fill",
        gras: "Bold",
        adapter: "Fit to text",
        couleur: "Color",
        police: "Embedded Inter · estimated metrics",
        normal: "Normal",
        actif: "Active",
        selection: "Selected",
        desactive: "Disabled",
        gauche: "Left",
        centre: "Center",
        droite: "Right",
        aligner: "Align to first",
        repartir: "Distribute row",
        alerte: "Review the result before approving this variant.",
        valider: "Approve variant",
        approuve: "Variant approved",

        ticket: "Local GitLab ticket",
        reperes: "Outline changes",
        apercu: "Prepare ticket",
        sortie: "Export locally…",
        fermer: "Back to edits",
        ecrit: "Copy saved",
        vide: "No visible pixels have changed.",
        illisible: "Inaccessible file, existing destination or invalid format.",
        autre: "Document or protection changed. Check the source and masks.",
        conflit: "Protected, cropped or illustrated area. Adjust the selection.",
        texture: "Ambiguous background. Adjust the selection or choose solid fill.",
        deborde: "Empty, sensitive, oversized or unsupported text. Adjust the area or the label.",
        chevauche: "Edits overlap. Check their positions.",
        accepter: "Accept this overlap",
        confidentiel: "Privacy or sharing settings prevent writing.",
        controle_manuel: "Visual check only. Test behavior separately.",
        explication: "Comment notes",
        notes: "Ticket title and description",

        reprendre: "Reapply on new screenshot",
        suite: "Separate new mockup",
        deja: "Already matches · edit skipped",
        incertain: "Confirm target",
        masques: "I reviewed the masks on the new screenshot",
        garder: "Reapply this edit",

        original: "Back to first mockup",
        suivi: "Compare another screenshot…",
        auto: "Global alignment",
        absent: "Unverified",
        ecart: "Difference",
        conforme: "Matches",
        avant: "Undo",
        apres: "Redo",
        annuler: "Cancel",

        lecture: "Reading width",
        controle_titre: "Comments and check",
        aucun: "No components found. Draw a manual selection.",
        entrer: "Use recognized text",
        distance: "Horizontal gap",
        reference: "Compare to variant",
        format: "Local folder · no upload to GitLab",
        analyse_erreur: "Calculation stopped. Run detection again.",
    },
    illustration: Illustration {
        commun: "Use shared shapes",
        variante: "Adapt to this step’s targets",
        passer: "Apply and continue",
        traite: "Processed",
        ecarte: "Excluded",
        echec_lot: "Failed",
        nouvel_essai: "Retry",
        copie: "Copy shapes for other steps using this screenshot",
        lot_pause: "Pause batch",
        lot_suite: "Resume batch",
        lot_aide: "Originals and earlier revisions stay unchanged. These steps will be saved in a new draft.",
        proposition: "Try this position",
        trouver: "Locate moved shapes",

        titre: "Simplify screenshot",
        originale: "Protected screenshot",
        simplifiee: "Illustration",
        autonome: "Solid paper without screenshot",
        avis: "Decorative shapes are removable. Use a mask in the editor to hide information.",
        choisir: "Select",
        barre: "Bar",
        aplat: "Fill",
        arrondi: "Button",
        disque: "Disc",
        image: "Image",
        plus: "Plus",
        palette: "Palette",
        extraire: "Sample visible colors",
        proposer: "Detect elements",
        categories: "Elements to suggest",
        detail: "Detail",
        textes: "Text",
        boutons: "Buttons",
        tableaux: "Tables",
        images: "Images and icons",
        entetes: "Keep headers",
        cibles: "Keep annotation targets",
        conflit: "A target is protected by a mask and remains hidden.",
        tracer: "Draw an area. In Select mode, use Shift to select multiple shapes and drag the bottom right corner to resize.",
        objets: "Shapes",
        conserver: "Restore detail",
        appliquer: "Simplify area",
        effacer: "Remove shapes",
        vider: "Remove all",
        gauche: "Align left",
        haut: "Align top",
        centrer: "Center",
        alerte: "Review shapes after changing the screenshot.",
        verifier: "Confirm placement",
        accepter: "Add suggestions",
        ignorer: "Discard suggestions",
        ocr: "Text unavailable. Suggestions use visible shapes.",
        indisponible: "Analysis unavailable. Manual tools remain available.",
        aucune: "No new elements detected.",
        controle: "Approve illustration",
        svg: "Export SVG…",
        pret: "Illustration approved",
        revoir: "Review the illustration before sharing.",
        svg_refus: "SVG needs solid paper, no frame or watermark, and only opaque rectangular masks as annotations. PNG remains available.",
        termine: "SVG saved",
        echec: "Unable to write. Check the folder and choose an unused name.",
        retour: "Apply to editor",
        styles: "Presets",
        associer: "Link to active profile",
        charger: "Apply preset",
        nom: "Preset name",
        lot: "Simplify series",
        exclure: "Exclude image",
        serie: "Finish batch",
    },
    procedure: Procedure {
        pause_action: "Pause",
        proposer: "Read control name",
        libelles: "format|csv|export|download|open|save|cancel|file|edit|copy|paste|next|back|close|ok|exporter|télécharger|ouvrir|enregistrer|valider|annuler|fichier|éditer|copier|coller|suivant|retour|fermer",
        aucun: "Uncertain label. Enter the instruction manually.",
        choix: "Click “{}”.",
        menu: "Possible menu and option",
        memoire: "Large draft. Review shots before continuing.",
        protection: "Shots stay in memory until you create a private draft. Review visible details before sharing.",

        titre: "Record a procedure",
        autorisation: "Allow screen recording and choose which windows to include. Only clicks and drags are recorded. Typed values may appear in screenshots.",
        choisir: "Choose windows",
        demarrer: "Start",
        pause: "Paused",
        actif: "Recording",
        arret: "Stop and review",
        reprendre: "Resume",
        retirer: "Remove last shot",
        abandonner: "Discard procedure",
        hors_perimetre: "Window covered, missing or changed. Select the window again.",
        indisponible: "Window capture unavailable. Add steps manually.",
        manuel: "Add manually",
        geste: "Gestures",
        groupes: "Suggest groups",
        grouper: "Group with next",
        separer: "Split",
        restaurer: "Undo removal",
        choisir_image: "Change image",
        cible: "Click or drag on the image to mark the gesture.",
        clic: "Click the indicated control.",
        glisser: "Drag the item to the target.",
        affecter: "Create steps",
        sans_suivi: "This system does not report clicks in other windows. Take a single shot or add an existing image.",
        prendre: "Capture this window",
        terminer: "Finish selection",
        meme_image: "Possible duplicate",
        perimetre: "Allowed windows",
    },
    mode_operatoire: ModeOperatoire {
        rapprocher: "Compare with a README…",
        texte_change: "The README changed or is no longer available. Compare again.",
        choix_texte: "Review changes",
        conflit: "Resolve conflict",
        base: "Previous version",
        auteur: "Author’s edits",
        proposition: "New version",
        fusion: "Markdown result",
        garder: "Keep this edit",
        resolu: "Reviewed",
        refuser: "Use new version",
        conserver: "Use author’s text",
        texte_perime: "The guide changed. Compare the README again before approving.",

        guides: "Guides and versions",
        guide_invalide: "Incomplete or altered guide. Check the files for this revision.",
        prive: "Guides are unavailable in Confidential mode.",
        validee: "Approved version",
        brouillon: "Draft",
        ouvrir: "Open a revision…",
        sauver: "Save draft",
        approuver: "Create approved version",
        revision_requise: "Check each step and create an approved revision before exporting.",
        enregistre: "New revision saved in your private guides.",
        dupliquer: "Duplicate this step",
        ajouter: "Add a screenshot…",
        rattacher: "Relink…",
        masques: "I checked the masks",
        valider: "Approve step",
        revoir: "Reopen step",
        filtre: "Pending only",
        suivante: "Next  F6",
        ouvrir_confirmer: "Replace the current work with this revision? Unsaved edits will be lost.",
        confirmer: "Open revision",
        absence: "Missing or ambiguous source",
        modifiee: "Source changed since this revision",
        apercu_guide: "Preview guide",
        termine: "Back to steps",
        aucune: "No revisions yet",
        agrandir: "Inspect rendered image",
        progression: "Pending",
        etats: [
            "Unchanged",
            "Review",
            "Unverified",
            "Check masks",
            "Approved",
        ],

        exporter: "Export a step-by-step guide…",
        titre_du_dialogue: "Export a step-by-step guide",
        explication: "A new folder: README.md, with the flattened image of each step next \
                      to it. Captions are text, not Markdown: they appear exactly as you \
                      type them.",
        titre: "Title",
        titre_par_defaut: "Step-by-step guide",
        etape: "Step",
        invite_de_legende: "What to do at this step",
        monter: "Move up",
        descendre: "Move down",
        retirer: "Remove from the guide",
        nombre_d_etapes: |n| match n {
            0 => "No steps".into(),
            1 => "1 step".into(),
            n => format!("{n} steps"),
        },
        exporter_vers: "Export…",
        en_cours: "Exporting…",
        choisir_le_dossier: "Where to put the guide's folder",
        exporte: "Guide exported",
        echec: |e| format!("The guide wasn't exported — {e}"),
        interrompu: "the export stopped without returning anything",
    },
};
