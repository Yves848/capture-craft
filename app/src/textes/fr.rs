//! Le français, la langue source de l'interface.

use super::*;
use crate::langue::Langue;

pub static TEXTES: Textes = Textes {
    comparaison: Comparaison {
        reperes: "Repères des écarts",
        essais: "Tests visuels",
        version: "Référence et historique",
        nom_essai: "Nom du test",
        definir: "Enregistrer la référence et ce résultat",
        adopter: "Adopter Après comme référence…",
        confirmation: "La référence précédente restera disponible. Confirme ce changement après avoir vérifié les deux images.",
        confirmer: "Confirmer la nouvelle référence",
        rejouer: "Rejouer avec un fichier…",
        restaurer: "Reprendre cette référence",
        prive: "Les références et l’historique sont indisponibles pour une capture confidentielle.",
        introuvable: "Essai incomplet ou modifié. Vérifie les fichiers de la référence.",
        enregistre: "Test enregistré avec ses deux rendus protégés.",
        rejouer_zone: "Reprendre la zone du test",

        comparer: "Comparer",
        autre: "Comparer avec un fichier…",
        coller: "Comparer avec le presse-papiers",
        reprendre: "Comparer avec une nouvelle sélection",
        depot: "Comment utiliser cette image ?",
        assembler: "Assembler",
        ouvrir: "Ouvrir",
        avant: "Avant",
        apres: "Après",
        inverser: "Inverser",
        vues: ["Côte à côte", "Volet", "Superposition"],
        regles: ["Standard", "Stricte", "Ignorée"],
        calages: ["Sans alignement", "Automatique", "Manuel"],
        seuil: "Seuil",
        ajouter: "Tracer une zone",
        retirer: "Retirer la zone",
        precedent: "Précédent",
        suivant: "Suivant",
        legende: "Les exclusions restent visibles. Vérifie les masques de chaque capture séparément.",
        incompatible: "Dimensions différentes. Vérifie le cadrage ou essaie l’alignement automatique.",
        attente: "Calcul des écarts…",
        verdicts: [
            "Identique",
            "Accepté avec écarts",
            "Régression",
            "Comparaison impossible",
        ],
        erreurs: [
            "Dimensions incompatibles",
            "Seuil hors limites",
            "Zone vide ou hors de la référence",
            "Une zone stricte recouvre une exclusion",
            "Aucun pixel comparable",
            "Alignement incertain",
            "La zone stricte exige les pixels d’origine à la même échelle",
            "Trop de régions distinctes",
            "Image trop grande",
        ],
        exporter: "Exporter le rapport PNG…",
        exporte: "Rapport exporté",
        original: "Original non protégé. Choisis le document annoté.",
        impossible: "Le contrôle a été interrompu. Relance la comparaison.",
        choisir: "Tracer sur la référence. Échap pour renoncer.",
        remise: "Images remises à la même échelle",
        position: "Position du volet",
        opacite: "Opacité",
        invalide: "Les réglages ont changé. Rouvre la comparaison.",
        bilan: |n, d, p, taux| format!("{n} régions   ·   {d} / {p} pixels   ·   {taux:.4} %"),
        deplacement: |x, y, p| format!("Décalage ({x}, {y})   ·   {p} px sans correspondance"),
        densite: |n| format!("{n:.0} ppp"),
        dimensions: |l, h| format!("{l} × {h} px"),
    },
    partage: PartageImage {
        confidentiel: "Confidentiel",
        memoire: "En mémoire uniquement. Après fermeture, seul un PNG exporté pourra être rouvert, sans ses annotations modifiables.",
        existant: "Le fichier déjà enregistré reste sur disque. Le profil Confidentiel ne l’efface pas.",
        limites: "Copie image seule. Le système, son historique ou l’application destinataire peuvent en conserver une copie. Pour un fichier, exporte le PNG.",
        verification_requise: "Ce profil exige une vérification. Ouvre la capture dans l’éditeur pour la vérifier avant partage.",
        sans_archive: "En mémoire · Pas d’archivage",
        impossible: "Impossible d’ouvrir l’annotation sécurisée. Aucune capture enregistrée.",
        fermeture: "Abandonner la capture en mémoire ?",
        ignorer: "Abandonner",

        titre: "Aperçu avant partage",
        retour: "Revenir à l’annotation",
        copie: "Presse-papiers",
        png: "Fichier PNG",
        aucun: "Sans filigrane",
        ajuster: "Ajuster",
        perso: "Largeur libre",
        ticket: "Ticket",
        message: "Messagerie",
        document: "Document",
        reperes: "Repérer les masques",
        limite: "Les repères ne sont pas exportés. La détection peut manquer un secret.",
        attente: "Vérification locale de l’image…",
        interrompu: "Le contrôle s’est interrompu. Reviens à l’annotation pour réessayer.",
        controle: "Vérifier avant partage",
        sur_demande: "À la demande",
        alerte: "En cas d’alerte",
        toujours: "Toujours",
        regles: "Cocher pour bloquer la sortie. Sinon, l’aperçu affiche un avertissement.",
        risques: [
            "Information sensible visible",
            "Pixelisation",
            "Filigrane différent",
            "Annotation coupée",
            "Lecture indisponible",
        ],
        conseils: [
            "Vérifie les zones en rouge. Masque les informations sensibles.",
            "Remplace la pixelisation par un aplat ou une mosaïque.",
            "Harmonise le filigrane des deux destinations dans les réglages.",
            "Élargis le cadrage ou déplace l’annotation coupée.",
            "Texte non vérifié. Vérifie le moteur de reconnaissance et sa langue.",
        ],
        bloque: "Sortie bloquée",
        continuer: "Confirmer malgré les alertes",
        ok: "Aucune alerte détectée",
        corriger: "Masquer les zones en rouge et revérifier",
        ranger_copier: "Copier et ranger",
        revoir: "Le document ou les réglages ont changé. Vérifie le nouveau rendu.",
        infos: |l, h, n, m| {
            format!(
                "PNG   {l} × {h} px   ·   {n} octets   ·   {m} masque{}",
                if m > 1 { "s" } else { "" }
            )
        },
        largeur: |l, p| format!("Affichage   {l} px   ·   {p:.0} %"),
    },
    profils: Profils {
        titre: "Profils d’annotation",
        complet: "Complet",
        autres: "Tous les outils",
        personnaliser: "Personnaliser les profils…",
        nom: "Nom du profil",
        nouveau: "Nouveau profil",
        dupliquer: "Dupliquer",
        reinitialiser: "Réinitialiser",
        avant: "Avant",
        apres: "Après",
        retirer: "Retirer",
        ajouter: "Ajouter",
        visible: "Outils de la barre",
        masque: "Autres outils",
        aide: "Glisse un outil pour le déplacer. Ses raccourcis restent disponibles.",
        invalide: "Choisis un nom unique de 1 à 40 caractères.",
        prereglage: "Profil d’annotation",
        dernier: "Dernier utilisé",
        basculer: "Déplacer la barre de l’autre côté",
        proprietes: "Propriétés",
        commandes: "Autres actions",
        indisponible: "Les profils ont changé dans une autre fenêtre. Rouvre la personnalisation.",
        echec: |raison| format!("Profils non enregistrés — {raison}"),
    },
    commun: Commun {
        copier: "Copier",
        copier_et_fermer: "Copier et fermer",
        copier_l_image: "Copier l'image annotée, à coller ailleurs",
        annoter: "Annoter",
        fermer: "Fermer",
        annuler: "Annuler",
        enregistrer: "Enregistrer",
        ne_pas_enregistrer: "Ne pas enregistrer",
        ouvrir_la_bibliotheque: "Ouvrir la bibliothèque",
        ouvrir_l_editeur: "Ouvrir l'éditeur",
        capturer_une_zone: "Capturer une zone",
        touche_echap: "Échap",
        touche_suppr: "Suppr",
        touche_entree: "Entrée",
        image_png: "Image PNG",
        separateur: " ; ",
        un_de_moins: "Un de moins",
        un_de_plus: "Un de plus",
        effacer_la_recherche: "Effacer la recherche",
        aucun: "Aucun",
        mois: [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
        date_courte: |jour, mois, heure, minute| {
            let mois = TEXTES.bibliotheque.mois_courts[usize::from(mois.clamp(1, 12)) - 1];
            format!("{jour} {mois} · {heure:02}:{minute:02}")
        },
        mois_et_annee: |mois, annee| format!("{} {annee}", TEXTES.commun.mois[mois - 1]),
        deux_points: |a, b| format!("{a} : {b}"),
        impossible_de_copier: |e| format!("Impossible de copier — {e}"),
        glisser_impossible: |e| format!("Glisser impossible — {e}"),
        nombre_d_annotations: |n| match n {
            0 => "aucune annotation".to_owned(),
            1 => "1 annotation".to_owned(),
            n => format!("{n} annotations"),
        },
        avec_le_filigrane: "avec le filigrane",
        sans_filigrane: |raison| format!("sans filigrane : {raison}"),
        decimal: |v| format!("{v:.1}").replace('.', ","),
        lire_un_decimal: |texte| texte.trim().replace(',', ".").parse().ok(),
        pourcent: |v| format!("{v}\u{202f}%"),
        suffixe_pourcent: " %",
    },
    couleurs: Couleurs {
        rouge: "Rouge",
        orange: "Orange",
        jaune: "Jaune",
        vert: "Vert",
        bleu: "Bleu",
        noir: "Noir",
        blanc: "Blanc",
        gris: "Gris",
        creme: "Crème",
        bois: "Bois",
    },
    outils: Outils {
        selection: "Sélection",
        fleche: "Flèche",
        ligne: "Ligne",
        rectangle: "Rectangle",
        ellipse: "Ellipse",
        crayon: "Crayon",
        surligneur: "Surligneur",
        texte: "Texte",
        bulle: "Bulle",
        masque: "Masque",
        numero: "Numéro",
        projecteur: "Projecteur",
        loupe: "Loupe",
        tampon: "Tampon",
        cadre: "Cadre",
        rogner: "Recadrer",
        opacites: [
            "Opacité pleine",
            "Opacité aux trois quarts",
            "Opacité à moitié",
            "Opacité au quart",
        ],
        traits: ["Trait fin", "Trait moyen", "Trait épais"],
        tailles_d_etape: ["Petite étape", "Étape moyenne", "Grande étape"],
        tailles_de_texte: ["Petit texte", "Texte moyen", "Grand texte"],
        fleche_courbe: "Flèche courbe — tirer son milieu la plie",
        double_pointe: "Double pointe",
        styles_de_fleche: ["Classique", "Standard", "Élégante", "Courbe", "Double"],
        styles_de_texte: [
            "Texte à liseré",
            "Texte simple",
            "Texte encadré",
            "Bulle — un clic pose sa pointe ; tirer la pointe la mène où elle désigne",
        ],
        voiles: ["Voile léger", "Voile moyen", "Voile dense"],
        grossissements: [
            "Agrandir deux fois",
            "Agrandir trois fois",
            "Agrandir quatre fois",
        ],
        formes_du_projecteur: [
            "Projecteur rectangulaire — voile l'image autour, pour y mener l'œil",
            "Projecteur en ellipse — voile l'image autour, pour y mener l'œil",
        ],
        formes_de_la_loupe: [
            "Loupe rectangulaire — tirer la lentille la pose où elle ne cache rien",
            "Loupe ronde — tirer la lentille la pose où elle ne cache rien",
        ],
        grains: ["Grain fin", "Grain moyen", "Gros grain"],
        etape_ronde: "Étape ronde",
        etape_carree: "Étape carrée",
        mosaique: "Mosaïque — ne garde rien de ce qu'elle couvre",
        aplat: "Aplat noir — ne garde rien de ce qu'il couvre",
        pixelisation: "Pixelisation — garde la teinte de la zone ; un texte court se \
                       reconstitue : pour un secret, la mosaïque ou l'aplat",
        masque_rectangulaire: "Masque rectangulaire",
        masque_en_ellipse: "Masque en ellipse",
        choisir_dans_un_rectangle: "Choisir dans un rectangle — ce qu'il entoure entièrement",
        choisir_dans_une_ellipse: "Choisir dans une ellipse — ce qu'elle entoure entièrement",
        lasso: "Lasso — un clic par sommet ; double-clic, Entrée ou clic sur le premier sommet \
                pour le fermer ; ⌫ retire le dernier",
        main_levee: "Main levée — le tracé se referme au relâché",
        cotes_dechires: [
            "Bord du haut déchiré",
            "Bord droit déchiré",
            "Bord du bas déchiré",
            "Bord gauche déchiré",
        ],
        coins_arrondis: "Coins arrondis",
        fond_blanc: "Fond blanc — sinon transparent, pour se poser sur toute page",
        en_creux: "En creux — sinon saillant",
        aide_du_numero: "Le numéro de l'étape choisie",
        suivant: "Suivant",
        aide_du_suivant: "Le numéro de la prochaine étape — les suivantes continuent après lui",
        formes_de_bulle: [
            "Bulle arrondie",
            "Bulle rectangulaire",
            "Bulle ovale",
            "Bulle en nuage : une pensée",
            "Bulle en éclat : un cri",
        ],
        queues: [
            "Queue en pointe",
            "Queue courbe",
            "Queue de pensée : des ronds",
            "Queue en trait",
        ],
        bord_de_bulle: "Bord à l'encre du texte",
        ombre_portee: "Ombre portée",
        alignements: ["Lignes à gauche", "Lignes centrées", "Lignes à droite"],
        liens: [
            "Sans lien : la lentille seule",
            "Lien net : le détail cerné, relié à la lentille",
            "Lien pointillé",
            "Faisceau : le détail éclaire la lentille",
            "Bulle : la lentille pointe le détail",
            "Éclair : un zigzag du détail à la lentille",
        ],
    },
    mise_en_page: MiseEnPage {
        aligner: [
            "Aligner les bords gauches",
            "Aligner les centres",
            "Aligner les bords droits",
            "Aligner les hauts",
            "Aligner les milieux",
            "Aligner les bas",
        ],
        repartir: ["Répartir à l'horizontale", "Répartir à la verticale"],
        references: [
            "Par rapport à la sélection",
            "Par rapport à l'image",
            "Par rapport aux repères",
        ],
        ecart: "Écart",
        aide_de_l_ecart: "L'écart entre les annotations réparties, en pixels ; à zéro, des vides égaux",
        regles: "Règles",
        grille: "Grille",
        aimant: "Aimant",
        pas: "Pas",
        aide_du_pas: "Le pas de la grille, en pixels de l'image",
        aide_des_regles: "Tirez une règle sur l'image pour poser un repère ; rendez-le à la règle pour le retirer",
    },
    menus: Menus {
        outil: "Outil",
        couleur: "Couleur",
        style: "Style",
        disposition: "Disposition",
        zone: "Zone",
        texte: "Texte",
        forme: "Forme",
        queue: "Queue",
        bord_et_ombre: "Bord et ombre",
        ombre: "Ombre",
        alignement: "Alignement",
        lien: "Lien",
        effet: "Effet",
        epaisseur: "Épaisseur",
        taille: "Taille",
        grain: "Grain",
        voile: "Voile",
        grossissement: "Grossissement",
        opacite: "Opacité",
        degrades: "Dégradés",
        couleurs: "Couleurs",
        options: "Options",
        bords_dechires: "Bords déchirés",
        aligner: "Aligner",
        repartir: "Répartir",
        par_rapport_a: "Par rapport à",
    },
    cadres: Cadres {
        sans_cadre: "Sans cadre : la capture telle qu'annotée",
        filet: "Filet : un trait autour, pour qu'une capture claire se détache d'une page blanche",
        ombre: "Ombre : la capture flotte au-dessus de la page",
        dechire: "Déchiré : des bords arrachés, pour un extrait d'un écran plus grand",
        relief: "Relief : un cadre en biseau, saillant ou en creux",
        passe_partout: "Passe-partout : une large marge colorée, la capture posée dessus",
        fond: "Fond : la capture posée sur un dégradé, coins arrondis et ombre douce — pour \
               une page de présentation",
        tailles_du_filet: ["Filet fin", "Filet moyen", "Filet épais"],
        tailles_de_l_ombre: ["Ombre légère", "Ombre moyenne", "Ombre forte"],
        tailles_de_la_dechirure: ["Déchirure fine", "Déchirure moyenne", "Déchirure profonde"],
        tailles_du_relief: ["Cadre étroit", "Cadre moyen", "Cadre large"],
        tailles_du_passe_partout: ["Marge étroite", "Marge moyenne", "Marge large"],
        tailles_du_fond: ["Fond étroit", "Fond moyen", "Fond large"],
        degrades: ["Aurore", "Lagon", "Pêche", "Menthe", "Brume", "Ardoise"],
    },
    editeur: Editeur {
        nom: "Éditeur",
        ouvrir_une_capture: "Ouvrir une capture",
        capture_ou_document: "Capture ou document",
        enregistrer_la_capture: "Enregistrer la capture",
        exporter_l_image_annotee: "Exporter l'image annotée",
        masquer_la_bibliotheque: "Masquer la bibliothèque",
        afficher_la_bibliotheque: "Afficher la bibliothèque",
        ouvrir_une_capture_menu: "Ouvrir une capture…",
        enregistrer_le_document: "Enregistrer le document, modifiable, à côté de son image",
        annuler: "Annuler",
        retablir: "Rétablir",
        exporter_en_png: "Exporter l'image annotée en PNG…",
        supprimer_les_annotations: "Supprimer les annotations choisies",
        supprimer_l_annotation: "Supprimer l'annotation",
        ouvert: |nom| format!("Ouvert : {nom}"),
        volante_ouverte: "Capture pour le presse-papiers : rien n'est enregistré. Enregistrer la \
                          range dans la bibliothèque ; en fermant, l'image annotée est copiée",
        reprises: |n| {
            let accord = if n > 1 { "s" } else { "" };
            format!(
                "{} reprise{accord}",
                (TEXTES.commun.nombre_d_annotations)(n)
            )
        },
        impossible_d_ouvrir: |e| format!("Impossible d'ouvrir — {e}"),
        texte_en_cours_ne_s_ecrit_pas: |raison| {
            format!("Le texte en cours ne s'écrit pas : {raison}")
        },
        impossible_d_enregistrer: |e| format!("Impossible d'enregistrer — {e}"),
        enregistre_dans_la_bibliotheque: "Enregistré dans la bibliothèque",
        enregistre_a_cote: |nom| format!("Enregistré : {nom}, à côté de son image"),
        rendu_echoue: |e| format!("Le rendu a échoué — {e}"),
        exporte: "Exporté",
        impossible_d_exporter: |e| format!("Impossible d'exporter — {e}"),
        autres_sorties: "Enregistrer, ou copier et fermer",
        copier_et_fermer_detail: "Copier l’image annotée et fermer l’éditeur sans enregistrer le document",
        image_annotee_copiee: "Image annotée copiée",
        colle_la: " : colle-la où tu veux",
        texte_abandonne: |raison| format!("Texte abandonné : {raison}"),
        rien_a_annuler: "Rien à annuler",
        rien_a_retablir: "Rien à rétablir",
        image_collee_illisible: |e| format!("Image collée illisible — {e}"),
        presse_papiers_sans_image: "Le presse-papiers contient du texte, pas une image",
        enregistrer_avant_de_fermer: "Enregistrer avant de fermer ?",
        enregistrer_avant_d_ouvrir: "Enregistrer avant d'ouvrir l'autre capture ?",
        annotations_non_enregistrees: |nom| {
            format!(
                "Les annotations de «\u{a0}{nom}\u{a0}» ne sont pas enregistrées. Sans \
                 enregistrer, elles sont perdues."
            )
        },
        taille_d_affichage: "Taille d'affichage de l'image : à 100 %, un pixel de l'image \
                             occupe un pixel de l'écran",
        aide_du_zoom: |commande| {
            format!(
                "{commande}+molette ou pincement : zoomer\nMolette, ou Espace tenu et glisser : \
                 défiler"
            )
        },
        ajuster: "Ajuster",
        zoom_avant: "Zoom avant",
        zoom_arriere: "Zoom arrière",
        non_enregistre: "Non enregistré",
        encadree: |l, h| format!("encadrée : {l} × {h} px"),
        depose_ta_capture: "Dépose ta capture",
        ouvre_une_capture: "Ouvre une capture",
        glisse_un_fichier: "Glisse un fichier PNG ou un document ici, ou colle une image.",
        ouvrir_une_image: "Ouvrir une image…",
        ou_coller: "ou coller",
        ce_texte_ne_s_ecrit_pas: |raison| format!("Ce texte ne s'écrit pas : {raison}"),
        depose_pour_ouvrir: "Dépose pour ouvrir cette capture",
        ton_texte: "Ton texte",
        aide_de_la_saisie: "Entrée : valider · Maj+Entrée : à la ligne · Échap : annuler",
        image_trop_grande: |l, h, max| {
            format!(
                "Image de {l} × {h} pixels : plus grande que ce que cet écran affiche ({max} \
                 pixels de côté au plus)"
            )
        },
        bibliotheque_ne_s_ouvre_pas: "La bibliothèque ne s'ouvre pas",
        depose_pour_accoler: |cote| match cote {
            Cote::Haut => "Dépose pour l'accoler en haut",
            Cote::Droite => "Dépose pour l'accoler à droite",
            Cote::Bas => "Dépose pour l'accoler en bas",
            Cote::Gauche => "Dépose pour l'accoler à gauche",
        },
        pres_d_un_bord_pour_accoler: "Près d'un bord, pour l'y accoler",
        accolee: |nom, cote| {
            let ou = match cote {
                Cote::Haut => "en haut",
                Cote::Droite => "à droite",
                Cote::Bas => "en bas",
                Cote::Gauche => "à gauche",
            };
            format!("«\u{a0}{nom}\u{a0}» accolée {ou}")
        },
        cadre_de_la_piece_ecarte: " — son cadre n'est pas repris",
        densite_de_la_piece: " — d'une autre densité, elle garde ses pixels",
        voile_de_la_piece: " — son projecteur prend le voile de la capture",
        garder_toute_l_image: "Garder toute l'image",
        finir_de_recadrer: "Voir la capture recadrée",
        annotations_fixees: " — les annotations d'une capture recadrée sont fixées dans l'image",
        annuler_la_retire: " — Annuler la retire",
        impossible_d_accoler: |nom, e| format!("Impossible d'accoler «\u{a0}{nom}\u{a0}» — {e}"),
    },
    selection: Selection {
        zone: "Zone",
        fenetre: "Fenêtre",
        ecran: "Écran",
        texte: "Texte",
        consigne_zone: |ctrl| {
            format!(
                "Trace une zone · ⇧ : un carré · Espace en traçant : la déplacer · {ctrl} : \
                 presse-papiers seul · L : la dernière · Échap pour annuler"
            )
        },
        consigne_fenetre: |ctrl| {
            format!("Clique une fenêtre · {ctrl} : presse-papiers seul · Échap pour annuler")
        },
        consigne_ecran: |ctrl| {
            format!(
                "Clique un écran, ou Entrée · {ctrl} : presse-papiers seul · Échap pour annuler"
            )
        },
        consigne_texte: "Trace autour du texte · ⇧ en lâchant : sur une ligne · Échap pour annuler",
        presse_papiers_seulement: "Presse-papiers seulement",
        copier_la_couleur: "C : copier",
        consigne_taille: |ctrl| {
            format!(
                "Clique pour capturer cette taille · {ctrl} : presse-papiers seul · Échap pour \
                 annuler"
            )
        },
        consigne_posee: "Poignées : étirer · Espace et glisser : déplacer · Flèches : 1 px, ⇧ 10 · Entrée ou clic : capturer · Échap pour annuler",
        sans_derniere: "Pas encore de zone à reprendre · Échap pour annuler",
        libre: "Libre",
        largeur: "largeur",
        hauteur: "hauteur",
        imposer: "Imposer",
        taille_rognee: |l, h| format!("l'écran est plus petit que {l} × {h}"),
    },
    sur_l_ecran: SurLEcran {
        copier: "Copier l'image annotée, la ranger dans la bibliothèque, et fermer",
        enregistrer: "Ranger dans la bibliothèque, et fermer",
        epingler: "Ranger dans la bibliothèque, et épingler l'image à sa place",
        fermer: "Fermer sans rien garder",
        consigne: "Entrée : copier · Échap : fermer · Espace : déplacer la zone, voir dessous",
        aplaties: "Le bord coupe une annotation : elles entreront toutes dans l'image",
    },
    accueil: Accueil {
        sous_titre: "Capturer, annoter, conserver, retrouver.",
        capturer_detail: "Fige les écrans, puis trace la zone",
        editeur_detail: "Annoter une image, ou en coller une",
        pret: "Prêt à capturer",
        dernieres_captures: "Dernières captures",
        reessayer: "Réessayer",
        bibliotheque_introuvable: |e| format!("Bibliothèque introuvable : {e}"),
        configuration_illisible: |e| {
            format!("Configuration illisible, aucun filigrane n'est posé : {e}")
        },
        filigrane_pose: |copie, enregistrement| {
            let ou = match (copie, enregistrement) {
                (true, true) => "à la copie et à l'enregistrement",
                (true, false) => "à la copie",
                _ => "à l'enregistrement",
            };
            format!("Filigrane posé {ou}")
        },
        icone_indisponible: |e| {
            format!(
                "Icône indisponible ({e}) : fermer cette fenêtre quitte \
                 Capture-Craft."
            )
        },
        reste_dans_la_barre_des_menus: "Reste dans la barre des menus, fenêtre fermée",
        reste_dans_la_zone_de_notification: "Reste dans la zone de notification, fenêtre fermée",
        fermer_quitte: "Fermer cette fenêtre quitte Capture-Craft.",
        capture_par: |capteur| format!("Capture : {capteur}"),
        densite_refusee: |e| format!("densité par écran refusée par le système : {e}"),
        aucun_ecran_capture: |e| format!("Aucun écran n'a pu être capturé — {e}"),
        images_unies: |capteur, detail| {
            format!(
                "Le système n'a rendu que des images unies ({capteur}) : il refuse sans doute la \
                 capture sans le dire. Aucune image n'a été gardée. {detail}"
            )
        },
        non_capture: |e| format!("non capturé — {e}"),
        ecran_inconnu: "écran inconnu",
        selection_introuvable: |nom| {
            format!(
                "{nom} : la fenêtre de sélection n'a pas été retrouvée pour la poser au-dessus de \
                 la barre des menus"
            )
        },
        selection_sous_la_barre: |nom, detail| {
            format!(
                "{nom} : la fenêtre de sélection n'a pas pu passer au-dessus de la barre des \
                 menus ({detail})"
            )
        },
        rangee: "Rangée",
        rangee_seulement: "Capture rangée dans la bibliothèque.",
        couleur_copiee: |couleur| format!("Couleur copiée : {couleur}"),
        capture_non_rangee: |e| format!("La capture n'a pas pu être rangée — {e}"),
        capture_non_copiee: |e| format!("La capture n'a pas pu être copiée — {e}"),
        vignette_ne_relit_pas: |e| format!("La vignette n'a pas pu relire l'image — {e}"),
        bibliotheque_ne_s_ouvre_pas: |e| format!("La bibliothèque ne s'ouvre pas — {e}"),
    },
    vignette: Vignette {
        glisse_l_image: "Glisse l'image vers une autre application",
        copiee: "Copiée",
        tout_fermer: "Tout fermer",
        enregistrer_sous: "Enregistrer sous…",
        enregistrer_l_image: "Enregistrer l'image",
        enregistree: "Enregistrée",
        impossible_d_enregistrer: |e| format!("Impossible d'enregistrer — {e}"),
        fermee: |quoi| format!("Vignette fermée : {quoi}"),
        texte_lu: "texte lu",
        rouvrir: "Rouvrir",
        ne_se_rouvre_pas: |e| format!("La vignette ne se rouvre pas — {e}"),
        enregistrer: "Enregistrer",
        ranger_dans_la_bibliotheque: "Enregistrer dans la bibliothèque",
        pas_enregistree: "pas enregistrée",
        copiee_seulement: "Copiée, pas enregistrée",
        rangee: "Enregistrée",
    },
    lecture: Lecture {
        en_cours: "Lecture du texte…",
        texte_lu: "Le texte lu dans la zone",
        sur_une_ligne: "Sur une ligne",
        ligne_a_ligne: "Ligne à ligne",
        texte_copie: |lignes, sauts| match (lignes, sauts) {
            (_, false) => "Texte copié sur une ligne".into(),
            (1, true) => "Texte copié · 1 ligne".into(),
            (n, true) => format!("Texte copié · {n} lignes"),
        },
        codes_copies: |n| match n {
            1 => "Code QR copié".into(),
            n => format!("{n} codes QR copiés"),
        },
        legende_texte: |n| match n {
            1 => "1 ligne".into(),
            n => format!("{n} lignes"),
        },
        legende_codes: |n| match n {
            1 => "Code QR".into(),
            n => format!("{n} codes QR"),
        },
        aucun_texte: "Aucun texte reconnu dans la zone.",
        tesseract_introuvable: "Pas de reconnaissance du texte : Tesseract, qui lit le texte sous \
                                Linux, est introuvable. Installe le paquet « tesseract ». Les \
                                codes QR, eux, se lisent.",
        nom_de_langue: |code| match code {
            "fr" => "français".into(),
            "en" => "anglais".into(),
            "de" => "allemand".into(),
            "es" => "espagnol".into(),
            "it" => "italien".into(),
            "pt" => "portugais".into(),
            "nl" => "néerlandais".into(),
            autre => format!("« {autre} »"),
        },
        langue_absente_macos: |langue, lues| {
            format!(
                "macOS ne reconnaît pas le texte en {}, la langue choisie dans les réglages. Il \
                 lit : {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        langue_absente_windows: |langue, lues| {
            format!(
                "Windows n'a pas la reconnaissance du texte en {}, la langue choisie dans les \
                 réglages : elle s'installe avec la langue, dans Paramètres › Heure et langue › \
                 Langue et région. Il lit : {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        langue_absente_linux: |langue, lues, donnees| {
            format!(
                "Tesseract n'a pas les données du texte en {}, la langue choisie dans les \
                 réglages : installe le paquet « tesseract-data-{donnees} ». Il lit : {lues}.",
                (crate::langue::tr().lecture.nom_de_langue)(langue)
            )
        },
        aucune_langue_de_tesseract: "Tesseract n'a les données d'aucune langue : installe le \
                                     paquet de la tienne, « tesseract-data-fra » pour le français.",
        aucune_langue_du_profil: |lues| {
            format!(
                "Windows ne reconnaît le texte dans aucune de tes langues : ajoutes-en une dans \
                 Paramètres › Heure et langue › Langue et région, ou choisis dans les réglages \
                 l'une de celles qu'il lit : {lues}."
            )
        },
        aucune: "aucune",
        moteur_en_echec: |e| format!("La reconnaissance du texte a échoué : {e}"),
        fil_refuse: |e| format!("La lecture n'a pas pu commencer : {e}"),
        interrompue: "La lecture s'est arrêtée sans rien rendre.",
    },
    epingle: Epingle {
        epingler: "Épingler",
        epingler_un_fichier: "Épingler un fichier…",
        epingler_le_presse_papiers: "Épingler le presse-papiers",
        masquer_les_epingles: "Masquer les épingles",
        montrer_les_epingles: "Montrer les épingles",
        deverrouiller_les_epingles: "Déverrouiller les épingles",
        image_ou_document: "Image PNG ou document",
        taille: "Taille",
        opacite: "Opacité",
        taille_reelle: |pourcent| format!("{pourcent} — taille réelle"),
        coins_arrondis: "Coins arrondis",
        bordure: "Bordure",
        ombre: "Ombre",
        verrouiller: "Verrouiller — les clics la traversent",
        opacite_de: |pourcent| format!("Opacité {pourcent}"),
        glisse_pour_deplacer: "Image épinglée : glisse-la pour la déplacer, la molette change sa taille, ⌥ ou Alt et la molette son opacité",
        sur_l_ecran: |nombre, verrouillees, masquees| {
            let mut ligne = if nombre == 1 {
                "Une image épinglée".to_owned()
            } else {
                format!("{nombre} images épinglées")
            };
            if verrouillees > 0 {
                let s = if verrouillees > 1 { "s" } else { "" };
                ligne += &if verrouillees == nombre {
                    format!(", verrouillée{s}")
                } else {
                    format!(", dont {verrouillees} verrouillée{s}")
                };
            }
            if masquees {
                let s = if nombre > 1 { "s" } else { "" };
                ligne += &format!(" — masquée{s}");
            }
            ligne
        },
        deverrouiller: "Déverrouiller",
        montrer: "Montrer",
        ne_s_epingle_pas: |e| format!("L'image ne s'épingle pas — {e}"),
        presse_papiers_vide: "le presse-papiers ne porte ni image ni fichier",
        ni_png_ni_document: |nom| {
            format!("{nom} n'est ni une image PNG, ni un document de Capture-Craft")
        },
    },
    bibliotheque: Bibliotheque {
        nom: "Bibliothèque",
        ne_se_relit_pas: |e| format!("La bibliothèque ne se relit pas — {e}"),
        lecture_arretee: "La lecture de la bibliothèque s'est arrêtée sans rien rendre",
        lecture_du_texte_refusee: |e| {
            format!("La lecture du texte des captures ne démarre pas — {e}")
        },
        texte_ne_se_lit_pas: |e| format!("Le texte des images ne se lit pas — {e}"),
        texte_a_lire: |n| match n {
            1 => "Le texte d'une capture n'est pas encore lu : la recherche ne l'y trouve pas \
                  encore."
                .to_owned(),
            n => format!(
                "Le texte de {n} captures n'est pas encore lu : la recherche ne l'y trouve pas \
                 encore."
            ),
        },
        texte_a_lire_court: |n| format!(", texte de {n} à lire"),
        dossier_ne_s_ouvre_pas: |e| format!("Le dossier ne s'ouvre pas — {e}"),
        capture_ne_se_lit_pas: |e| format!("La capture ne se lit pas — {e}"),
        dans_la_corbeille: |nom| format!("« {nom} » est dans la corbeille"),
        corbeille_interrompue: |e| {
            format!(
                "Mise à la corbeille interrompue — {e}. La capture reste dans la bibliothèque : \
                 réessaie pour jeter ce qui en reste."
            )
        },
        images_restaurees: |n| match n {
            1 => "Image visible restaurée".to_owned(),
            n => format!("{n} images visibles restaurées"),
        },
        restauration_incomplete: |e| format!("Restauration incomplète — {e}"),
        originaux_a_la_corbeille: "Les originaux sans image visible sont dans la corbeille",
        corbeille_incomplete: |e| format!("Mise à la corbeille incomplète — {e}"),
        invite_de_recherche: "Chercher : application, fenêtre, date, texte",
        mettre_a_la_corbeille: "Mettre à la corbeille",
        annoter_dans_l_editeur: "Annoter dans l'éditeur",
        ouvrir_dans_l_editeur: "Ouvrir dans l'éditeur",
        ouvrir_la_fenetre: "Ouvrir la fenêtre de la bibliothèque — la corbeille y est",
        chercher: "Chercher",
        tout_choisir: "Tout choisir",
        lecture: "Lecture…",
        sans_document_detail: "sans document : ses annotations ne se modifient plus",
        nombre_de_captures: |n| match n {
            0 => "Aucune capture".to_owned(),
            1 => "1 capture".to_owned(),
            n => format!("{n} captures"),
        },
        affichees: |n| format!(", {n} affichées"),
        lecture_de_la_bibliotheque: "Lecture de la bibliothèque…",
        aucune_capture: "Aucune capture pour l'instant",
        aucune_capture_detail: |touche| {
            format!("{touche} fige les écrans ; ce que tu captures vient ici, rangé par mois.")
        },
        rien_ne_repond: |recherche| format!("Rien ne répond à « {recherche} »"),
        portee_de_la_recherche: "La recherche porte sur l'application, le titre de la fenêtre, \
                                 le projet, la date et le texte des images.",
        afficher_dans_le_finder: "Afficher dans le Finder",
        afficher_dans_l_explorateur: "Afficher dans l'Explorateur",
        ouvrir_son_dossier: "Ouvrir son dossier",
        orphelines_du_tiroir: |n| match n {
            1 => "Un original reste sans son image visible, masques ôtés, dans le dossier caché."
                .to_owned(),
            n => format!(
                "{n} originaux restent sans leur image visible, masques ôtés, dans le dossier \
                 caché."
            ),
        },
        orphelines: |n| match n {
            1 => "Une capture n'a plus d'image visible — effacée, ou son projet renommé, hors \
                  de Capture-Craft ? Son original, avec ce que cachaient ses masques, reste dans \
                  le dossier caché .originaux."
                .to_owned(),
            n => format!(
                "{n} captures n'ont plus d'image visible — effacées, ou leur projet renommé, \
                 hors de Capture-Craft ? Leurs originaux, avec ce que cachaient leurs masques, \
                 restent dans le dossier caché .originaux."
            ),
        },
        ne_se_lit_pas: |e| format!("Ne se lit pas : {e}"),
        restaurer_les_images: "Restaurer les images",
        jeter_les_originaux: "Mettre les originaux à la corbeille",
        mois_courts: [
            "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
            "nov.", "déc.",
        ],
        apercu_illisible: |e| format!("\nAperçu illisible — {e}"),
        document_illisible: "document illisible",
        sans_document: "sans document",
        dossier_images_inconnu: "le système ne dit pas où est le dossier Images de l'utilisateur",
        aucun_nom_libre: "dix mille captures sous le même nom : aucun nom libre",
        ni_document_ni_original: "ni document ni image d'origine",
        nom_de_projet_refuse: |nom| {
            format!(
                "« {nom} » ne peut pas nommer un projet : il en faut un qui ne soit pas un mois \
                 (AAAA-MM), ni un nom que Windows réserve, avec au moins une lettre ou un chiffre"
            )
        },
        ne_se_deplace_pas: |nom| {
            format!("« {nom} » ne se déplace pas : son nom n'est pas celui d'une capture")
        },
        nom_deja_pris: |chemin| {
            format!("Rien n'a bougé : {chemin} existe déjà, et rien ne se remplace")
        },
        deplacement_annule: |e| format!("Rien n'a bougé — {e}"),
        projets: "Projets",
        toutes_les_captures: "Toutes les captures",
        sans_projet: "Sans projet",
        nouveau_projet: "Nouveau projet",
        nom_du_projet: "Nom du projet",
        nouvelles_captures: |projet| match projet {
            Some(projet) => format!("Nouvelles captures : {projet}"),
            None => "Nouvelles captures : sans projet".to_owned(),
        },
        ranger_ici: "Y ranger les nouvelles captures",
        vont_ici: "Les nouvelles captures vont ici",
        nouvelles_vont: |projet| match projet {
            Some(projet) => format!("Les nouvelles captures vont dans « {projet} »"),
            None => "Les nouvelles captures vont sans projet".to_owned(),
        },
        deplacer_vers: "Déplacer vers",
        deplacee: |nom, projet| match projet {
            Some(projet) => format!("« {nom} » est dans « {projet} »"),
            None => format!("« {nom} » est sans projet"),
        },
        ouverte_dans_l_editeur: "Cette capture est ouverte dans l'éditeur : ferme-la avant de \
                                 la déplacer, ou l'enregistrer referait son image à l'ancienne \
                                 place, sans son original",
        projet_vide: |projet| match projet {
            Some(projet) => format!("Aucune capture dans « {projet} »"),
            None => "Aucune capture sans projet".to_owned(),
        },
        projet_vide_detail: "Y ranger les nouvelles captures, en bas à gauche, ou y déplacer \
                             une capture d'un clic droit.",
        deplacement_interrompu: |e, restes| {
            format!(
                "Déplacement interrompu — {e}. Ces fichiers ne sont pas revenus à leur place : \
                 {restes}"
            )
        },
        captures_choisies: |n| format!("{n} captures choisies"),
    },
    reglages: Reglages {
        nom_macos: "Réglages",
        nom_ailleurs: "Paramètres",
        ancienne_gardee: |nom| {
            format!("L'ancienne configuration, illisible, est gardée sous « {nom} »")
        },
        choisir_le_logo: "Choisir le logo du filigrane",
        logo_trop_lourd: |kio, max| format!("{kio} Kio : un logo en fait {max} au plus"),
        pas_un_logo: |nom, e| format!("{nom} ne sert pas de logo — {e}"),
        langue: "Langue",
        langue_du_systeme: "Système",
        nom_dans_la_phrase: |langue| match langue {
            Langue::Francais => "le français",
            Langue::Anglais => "l'anglais",
        },
        suit_le_systeme: |langue| {
            format!("Capture-Craft parle la langue du système : aujourd'hui {langue}.")
        },
        par_defaut: |langue| {
            format!(
                "Le système ne demande aucune langue que Capture-Craft parle : Capture-Craft \
                 prend {langue}."
            )
        },
        langue_inconnue: |code, langue| {
            format!(
                "La configuration demande la langue « {code} », que cette version ne parle pas : \
                 Capture-Craft suit le système, et prend {langue}."
            )
        },
        au_prochain_lancement: "La langue change au prochain lancement de Capture-Craft.",
        captures: "Captures",
        reduire_a_1x: "Réduire à 1× les captures d'un écran haute densité",
        reduire_a_1x_detail: "L'image qui sort — copie, glisser-déposer, bibliothèque, export — \
                              prend la taille qu'elle a à l'écran : deux fois moins de pixels de \
                              côté sur un écran Retina. L'original garde tous ses pixels.",
        sans_reduction_detail: "L'image qui sort garde tous ses pixels, et dit sa densité : les \
                                applications qui la lisent l'affichent à sa taille d'écran ; une \
                                page web, au double.",
        fenetres_detourees: "Détourer les fenêtres capturées",
        fenetres_detourees_detail: "Une fenêtre capturée garde ses coins arrondis, sur un fond \
                                    transparent, avec son ombre. C'est un cadre : l'éditeur le \
                                    change ou le retire.",
        fenetres_brutes_detail: "Une fenêtre capturée sort telle que l'écran la montrait, \
                                 coins de bureau compris.",
        texte_reconnu: "Texte reconnu",
        langue_automatique: "Automatique",
        langue_du_texte_macos: "Automatique : macOS reconnaît la langue de chaque texte.",
        langue_du_texte_windows: "Automatique : Windows lit le texte dans la première de tes \
                                  langues dont il a la reconnaissance — il ne la devine pas.",
        langue_du_texte_linux: "Automatique : Tesseract lit le texte dans tes langues dont il a les \
                                données, et en anglais — il ne la devine pas.",
        langue_du_texte_choisie: "Une langue que le système ne lit pas se dit à la lecture, et \
                                  rien n'est copié.",

        cadre_de_chaque_capture: "Cadre de chaque capture",
        styles_du_cadre: [
            "Aucun",
            "Filet",
            "Ombre",
            "Déchiré",
            "Relief",
            "Passe-partout",
        ],
        cadre_de_chaque_capture_detail: "Posé dans le document de chaque capture : l'éditeur le \
                                         change ou le retire, l'original n'en garde rien. Sur une \
                                         fenêtre détourée, il prend ses coins arrondis et, s'il \
                                         n'en a pas, son ombre.",
        vignette: "Vignette",
        cotes_de_la_vignette: ["À gauche", "À droite"],
        cote_de_la_vignette_detail: "Le coin bas de l'écran où paraît la vignette, après une \
                                     capture.",
        fermer_apres_glisser: "Fermer la vignette après un glisser-déposer",
        fermer_apres_glisser_detail: "Une fois la capture déposée ailleurs. Un glisser \
                                      abandonné la laisse ouverte.",
        delai_du_presse_papiers: "Presse-papiers seul",
        delai: "Délai",
        suffixe_secondes: " s",
        delai_du_presse_papiers_detail: |ctrl| {
            format!(
                "{ctrl} tenue en prenant la capture : elle va au presse-papiers, rien n'est \
                 enregistré. Sa vignette propose de l'annoter ou de l'enregistrer, puis se ferme \
                 d'elle-même après ce délai ; la survoler le suspend."
            )
        },
        filigrane: "Filigrane",
        filigrane_pose_sur: "Posé sur l'image qui sort de Capture-Craft.",
        refus: |refus| {
            format!(
                "Ce réglage ne s'applique pas — {refus}. Le filigrane d'avant reste en vigueur."
            )
        },
        pas_enregistre: |echec| {
            format!("Appliqué, mais pas enregistré — {echec}. Il sera perdu en quittant.")
        },
        rien_n_est_applique: |illisible| {
            format!("Rien n'est appliqué : {illisible}. Le premier réglage la met de côté.")
        },
        enregistrement: "Appliqué ; enregistrement…",
        enregistres_dans: |fichier| format!("Enregistrés dans {fichier}"),
        nulle_part: |e| format!("Nulle part où les enregistrer : {e}"),
        ou_le_poser: "Où le poser",
        a_la_copie: "À la copie",
        a_la_copie_detail: "L'image copiée depuis la vignette, la bibliothèque et l'éditeur.",
        a_l_enregistrement: "À l'enregistrement",
        a_l_enregistrement_detail: "L'image de la bibliothèque, et l'image exportée. Une image \
                                    déjà rangée le prend quand on l'enregistre, la copie ou la \
                                    glisse.",
        pose_nulle_part: "Le filigrane n'est posé nulle part.",
        ni_texte_ni_logo: "Le filigrane n'a ni texte ni logo : rien n'est posé.",
        ce_qu_il_dit: "Ce qu'il dit",
        invite_du_texte: "© 2026 Ton nom — une ou plusieurs lignes",
        graisse: "Graisse",
        normale: "Normale",
        grasse: "Grasse",
        couleur: "Couleur",
        couleur_du_fichier: |c| format!("Couleur du fichier : {c}"),
        lisere: "Liseré",
        lisere_du_fichier: |c| format!("Liseré du fichier : {c}"),
        logo: "Logo",
        retirer: "Retirer",
        changer: "Changer…",
        choisir_une_image: "Choisir une image PNG…",
        logo_detail: "À gauche du texte, à sa hauteur. Il est copié dans la configuration : le \
                      fichier d'origine peut ensuite bouger ou disparaître.",
        son_allure: "Son allure",
        opacite: "Opacité",
        hauteur: "Hauteur",
        selon_l_image: "Selon l'image",
        en_pixels: "En pixels",
        hauteur_detail: "Selon l'image, en % de son petit côté : il garde sa place d'une petite \
                         capture à un écran entier, Retina ou non. Trop grand pour l'image, il \
                         est réduit jusqu'à y tenir.",
        angle: "Angle",
        droit: "Droit",
        sa_place: "Sa place",
        un_seul: "Un seul",
        en_mosaique: "En mosaïque",
        coin: "Coin",
        marge: "Marge",
        marge_detail: "La marge est en % du petit côté de l'image.",
        ecart: "Écart",
        ecart_detail: "Répété en quinconce sur toute l'image, incliné de l'angle choisi. \
                       L'écart est en % du petit côté de l'image.",
        encadree_detail: "Sur une capture encadrée, il se pose sur la capture, sous le cadre : \
                          tailles et place se mesurent sur elle, et la marge, l'ombre ou la \
                          déchirure restent nettes.",
        apercu: |l, h, copie, enregistrement| {
            let ou = match (copie, enregistrement) {
                (true, true) => "posé à la copie et à l'enregistrement",
                (true, false) => "posé à la copie seulement",
                (false, true) => "posé à l'enregistrement seulement",
                (false, false) => "posé nulle part pour l'instant",
            };
            format!("Aperçu sur une capture inventée de {l} × {h} pixels — {ou}")
        },
        ancres: [
            "en haut à gauche",
            "en haut",
            "en haut à droite",
            "à gauche",
            "au centre",
            "à droite",
            "en bas à gauche",
            "en bas",
            "en bas à droite",
        ],
        apres_la_capture: "Après la capture",
        apres_la_capture_detail: "Ce qui suit une capture, rangée dans la bibliothèque dans tous \
                                  les cas.",
        chaque_capture: |touche| format!("Chaque capture — {touche}"),
        chaque_capture_detail: "Une capture faite par ce raccourci, par le menu ou par \
                                l'accueil. Un préréglage fait ce qu'il dit, à la place.",
        ranger_dans_la_bibliotheque: "Ranger dans la bibliothèque",
        annoter_sur_l_ecran: "Annoter sur l'écran",
        montrer_la_vignette: "Montrer la vignette",
        copier_l_image: "Copier l'image",
        ouvrir_dans_l_editeur: "Ouvrir dans l'éditeur",
        rien_que_ranger: "Rien d'autre : la capture entre dans la bibliothèque sans rien montrer.",
        prereglages: "Préréglages",
        prereglages_detail: "Un raccourci qui fait d'un geste « zone puis action ». Ses actions \
                             remplacent celles de chaque capture ; la sélection change de mode \
                             comme d'habitude.",
        regle_des_raccourcis: |commande, option| {
            format!(
                "{commande} ou {option}, avec une lettre à la même place en AZERTY et en QWERTY \
                 — toutes sauf A, M, Q, W et Z —, un chiffre de la rangée du haut, ou F1 à F12."
            )
        },
        ajouter_un_prereglage: "Ajouter un préréglage",
        nouveau_prereglage: |n| format!("Préréglage {n}"),
        nom_du_prereglage: "Nom",
        raccourci: "Raccourci",
        aucune_touche: "Aucune",
        mode: "Mode",
        sans_raccourci: "Sans raccourci, ce préréglage ne se déclenche pas.",
        raccourci_en_attente: "Enregistrement du raccourci…",
        raccourci_reserve: |touche| {
            format!(
                "{touche} est le raccourci de la capture sous macOS : un préréglage ne le prend pas."
            )
        },
        meme_raccourci: |autre| format!("C'est déjà le raccourci de « {autre} »."),
        trop_de_prereglages: |n| format!("{n} préréglages au plus."),
    },
    raccourci: Raccourci {
        impr_ecran: "Impr. écran",
        reglage_macos: "Réglages Système › Clavier › Raccourcis clavier… › Captures d'écran : \
                        décocher « Enregistrer une image de la zone sélectionnée dans un \
                        fichier »",
        reglage_windows: "Paramètres › Accessibilité › Clavier : désactiver « Utiliser la touche \
                          Impr. écran pour ouvrir la capture d'écran », puis Réessayer",
        pret: |touche| format!("{touche} capture une zone de l'écran."),
        pris_par_le_systeme: |touche, reglage| {
            format!(
                "{touche} est encore pris par le système : c'est sa capture qui part, pas celle \
                 de Capture-Craft. Pour le rendre : {reglage}."
            )
        },
        refuse_avec_conseil: |touche, raison, conseil| {
            format!("{touche} n'a pas pu être enregistré ({raison}). {conseil}.")
        },
        refuse: |touche, raison| format!("{touche} n'a pas pu être enregistré ({raison})."),
        incertain: |touche, raison| format!("{touche} est enregistré, mais {raison}."),
        reglage_macos_illisible: |e| {
            format!(
                "le réglage des captures d'écran de macOS est illisible ({e}) : si la capture du \
                 système part à la place, {}",
                TEXTES.raccourci.reglage_macos
            )
        },
        autre_application: "Une autre application la garde peut-être déjà — Greenshot, ShareX, \
                            OneDrive : la fermer, puis Réessayer",
        outil_capture: |reglage| {
            format!("Windows peut ouvrir aussi l'Outil Capture ; si c'est le cas : {reglage}")
        },
        wayland: "Hors de Hyprland, les raccourcis globaux passent par X11, que Wayland ne sert \
                  pas",
        hyprland_la_donne: |par| match par {
            "" => "Hyprland la donne déjà à autre chose".into(),
            par => format!("Hyprland la donne déjà à « {par} »"),
        },
        reglage_hyprland: "Pour la donner à Capture-Craft : ajouter la ligne hl.unbind(\"PRINT\") \
                           à ~/.config/hypr/bindings.lua",
        reglage_pas_un_dictionnaire: "AppleSymbolicHotKeys n'est pas un dictionnaire",
        entree_pas_un_dictionnaire: "l'entrée 30 n'est pas un dictionnaire",
        code: |code| format!("code {code}"),
        ctrl_maj: "Ctrl+Maj",
        alt_maj: "Alt+Maj",
        deja_pris: "déjà pris par une autre application",
        autre_raccourci: "En choisir un autre dans les réglages, ou fermer l'application qui le \
                          garde, puis Réessayer",
        reglage_macos_clavier: "Réglages Système › Clavier › Raccourcis clavier…",
        prereglage_dans_la_liste: |touche, nom| format!("{touche} « {nom} »"),
        prereglages_prets: |liste| format!("Préréglages : {liste}."),
        prereglage_pret: |nom, touche| format!("{touche} lance « {nom} »."),
        prereglage_pris: |nom, touche, reglage| {
            format!(
                "« {nom} » : {touche} est gardé par le système, et ne parvient pas à \
                 Capture-Craft. Pour le rendre : {reglage} ; ou en choisir un autre."
            )
        },
        prereglage_refuse: |nom, touche, raison, conseil| {
            format!("« {nom} » : {touche} n'a pas pu être enregistré ({raison}). {conseil}.")
        },
        prereglage_incertain: |nom, touche, raison| {
            format!("« {nom} » : {touche} est enregistré, mais {raison}.")
        },
    },
    menu: Menu {
        quitter: "Quitter Capture-Craft",
        sans_zone_de_notification: "la barre du bureau n'a pas de zone de notification",
        capturer_une_fenetre: "Capturer une fenêtre",
        capturer_l_ecran: "Capturer l'écran entier",
        capturer_du_texte: "Capturer du texte",
        copier_une_capture_recente: "Copier une capture récente",
        aucune_capture: "Aucune capture pour l'instant",
        capture_recente: |quand, application| format!("{quand} — {application}"),
        prereglage_disparu: "Ce préréglage n'existe plus : rien n'a été capturé.",
        rouvrir_la_vignette: "Rouvrir la dernière vignette fermée",
        projet_en_cours: |projet| match projet {
            Some(projet) => format!("Projet : {projet}"),
            None => "Projet : aucun".to_owned(),
        },
        sans_projet: "Sans projet",
        nouveau_projet: "Nouveau projet…",
    },
    capture: Capture {
        factice: "capture factice",
        factice_accordee: "capture factice : deux écrans inventés",
        factice_refusee: "capture factice refusée",
        ecran_factice_a: "Factice A — densité 1",
        ecran_factice_b: "Factice B — densité 2",
        mire: "Mire",
        mire_de_l_ecran: "Mire de l'écran A",
        bureau_factice: "Bureau factice",
        ecran: |nom| format!("écran {nom}"),
        aucune_image_en: |secondes| format!("aucune image reçue en {secondes} secondes"),
        session_interrompue: "la session de capture s'est interrompue sans rendre d'image ni de \
                              raison",
        session_echouee: |e| format!("la session de capture a échoué : {e}"),
        session_terminee: "la session de capture s'est terminée sans rendre d'image",
        fil_en_panique: "le fil de capture s'est arrêté sur une panique",
        zone_vide: "zone vide",
        zone_hors_de_l_image: |zone, l, h| format!("zone {zone} hors de l'image {l}×{h}"),
        image_vide: "image vide",
        pas_de_ligne: |pas, utile| {
            format!("pas de ligne {pas} inférieur à la largeur utile {utile}")
        },
        tampon_trop_court: |recus, requis| format!("tampon de {recus} octets, {requis} attendus"),
        demi_flottants: |recus, l, h, attendus| {
            format!(
                "{recus} octets reçus pour {l}×{h} pixels en demi-flottants, {attendus} attendus"
            )
        },
        blanc_sdr_invalide: |blanc| format!("niveau du blanc SDR invalide : {blanc}"),
        erreur_sans_description: "erreur sans description",
        erreur_et_code: |description, code| format!("{description} (code {code})"),
        ecran_autorise: "enregistrement de l'écran autorisé",
        ecran_non_autorise: "macOS n'autorise pas Capture-Craft à enregistrer l'écran. \
                             L'accorder dans Réglages Système › Confidentialité et sécurité › \
                             Enregistrement de l'écran et de l'audio du système, puis quitter \
                             et relancer Capture-Craft.",
        aucun_ecran: "le système ne liste aucun écran",
        liste_refusee: |e| format!("liste des écrans refusée : {e}"),
        liste_sans_reponse: "liste des écrans : aucune réponse du système en 10 secondes",
        format_d_image: |f| format!("format d'image inattendu : {f}"),
        alpha_inattendu: |f| format!("place de l'alpha inattendue : {f}"),
        sens_inattendu: |f| format!("sens des octets inattendu : {f}"),
        sans_fournisseur: "image sans fournisseur de données",
        sans_donnees: "image sans données",
        ecran_de_taille_nulle: "le système annonce un écran de taille nulle",
        aucune_image_du_systeme: "aucune image reçue du système en 10 secondes",
        format_detail: |l, h, bits, pas, alpha, sens| {
            format!(
                "{l}×{h}, {bits} bits par pixel, {pas} octets par ligne, alpha {alpha}, sens {sens}"
            )
        },
        lecture_de_l_image: |e| format!("lecture de l'image : {e}"),
        windows_sans_autorisation: "Windows ne demande pas d'autorisation pour capturer l'écran",
        enumeration: |e| format!("énumération des écrans : {e}"),
        etat_hdr_inconnu: |e| {
            format!(
                "état HDR de l'écran inconnu ({e}) : capturé comme un écran ordinaire ; si les \
                 couleurs sont délavées, c'est lui"
            )
        },
        bordure_jaune: |e| {
            format!(
                "Windows refuse de capturer sans la bordure jaune ({e}) : elle a paru un instant"
            )
        },
        ecran_hdr: |nits| format!("écran HDR : ramené au blanc SDR de {nits:.0} nits"),
        taille_de_la_configuration: |e| format!("taille de la configuration d'affichage : {e}"),
        configuration_d_affichage: |e| format!("configuration d'affichage : {e}"),
        couleur_avancee_illisible: |code| {
            format!("état de la couleur avancée illisible (code {code})")
        },
        blanc_sdr_illisible: |code| format!("niveau du blanc SDR illisible (code {code})"),
        absent_de_la_configuration: |p| format!("{p} absent de la configuration d'affichage"),
        linux_autorise: "Hyprland ne demande pas d'autorisation pour capturer l'écran",
        linux_sans_hyprland: "Sous Linux, Capture-Craft capture l'écran sous Hyprland, le bureau \
                              d'Omarchy, et cette session n'en est pas une : rien n'a été capturé.",
        grim_introuvable: "« grim », l'outil qui capture l'écran sous Wayland, est introuvable : \
                           installe le paquet « grim »",
        grim_en_echec: |e| format!("grim n'a pas capturé l'écran : {e}"),
        image_de_grim_illisible: "l'image que grim a rendue est illisible",
    },
    systeme: Systeme {
        hors_du_fil_principal: "appelée hors du fil principal",
        macos_sans_ecran: "macOS ne liste aucun écran",
        niveau_au_lieu_de: |niveau, voulu| format!("niveau {niveau} au lieu de {voulu}"),
        posee_au_lieu_de: |obtenu, voulu| format!("posée en {obtenu} au lieu de {voulu}"),
        glisser_sans_wayland: "le glisser-déposer vers une autre application demande une session \
                               Wayland",
        glisser_sans_bouton: "le bouton de la souris n'est plus enfoncé",
        sans_hyprland: "cette session n'est pas menée par Hyprland",
        hyprland_muet: |e| format!("Hyprland n'a pas répondu comme attendu : {e}"),
        presse_papiers_refuse: "le presse-papiers a refusé l'image",
        dossier_des_copies_inconnu: "le système ne dit pas où écrire le fichier de la copie",
        fichier_de_la_copie: |e| format!("le fichier de la copie ne s'écrit pas — {e}"),
        fenetre_introuvable: |titre| format!("fenêtre « {titre} » introuvable"),
        fenetre_sans_contenu: |titre| format!("fenêtre « {titre} » sans contenu"),
        fenetre_introuvable_car: |titre, e| format!("fenêtre « {titre} » introuvable : {e}"),
    },
    fichiers: Fichiers {
        image_illisible: |e| format!("l'image que ce document annote est illisible — {e}"),
        nom_illisible: |chemin| format!("{chemin} : nom de fichier illisible"),
        aucun_emplacement: "aucun emplacement choisi pour ce document",
        image_perdue: "l'image d'origine en mémoire n'est pas celle du document : rien n'est \
                       écrit",
    },
    configuration: Configuration {
        filigrane_ne_se_pose_pas: |e| format!("le filigrane ne se pose pas — {e}"),
        dossier_inconnu: "le système ne dit pas où ranger la configuration de l'utilisateur",
        illisible: |raison| format!("la configuration est illisible — {raison}"),
        pas_mise_de_cote: |fichier, e| {
            format!(
                "{fichier} est illisible et n'a pas pu être mis de côté — {e} ; il n'est pas \
                 remplacé"
            )
        },
        projet_pas_change: |raison| {
            format!(
                "Le projet en cours n'a pas changé — {raison}. Un réglage fait dans les \
                 réglages la remplace ; d'ici là, rien ne l'écrase"
            )
        },
    },
    tampons: Tampons {
        titre: "Tampons",
        icones: "Icônes",
        encreurs: "Encreurs",
        textes_des_encreurs: [
            "APPROUVÉ",
            "REFUSÉ",
            "CONFIDENTIEL",
            "BROUILLON",
            "URGENT",
            "À VÉRIFIER",
            "CORRIGÉ",
            "NOUVEAU",
        ],
        les_miens: "Mes tampons",
        aucun_des_miens: "Détoure une partie d'une capture, ou importe une image PNG : elle \
                          rejoint tes tampons.",
        detourer: "Détourer dans la capture",
        aide_du_detourage: "Trace sur la capture la zone à détourer : son bord ne doit \
                            toucher que le fond. Échap pour renoncer.",
        importer: "Importer une image…",
        image_png: "Image PNG",
        choisir_une_image: "L'image d'un tampon",
        mettre_a_la_corbeille: "Mettre à la corbeille",
        choisir_un_tampon: "Choisis d'abord un tampon, dans le tiroir de droite",
        titre_du_detourage: "Détourer",
        tolerance: "Tolérance",
        aide_de_la_tolerance: "Plus haute, elle prend pour du fond des couleurs plus éloignées \
                               de lui",
        partout: "Retirer aussi le fond enfermé",
        aide_de_partout: "Le fond que le sujet entoure part aussi : le dedans d'un « o », \
                          d'un anneau",
        ajouter: "Ajouter à mes tampons",
        rien_ne_se_detache: "Rien ne se détache du fond. Baisse la tolérance, ou trace une \
                             zone dont le bord ne touche que le fond.",
        ajoute: "Le tampon a rejoint tes tampons",
        impossible_d_importer: |e| format!("Cette image ne fait pas un tampon — {e}"),
        impossible_d_enregistrer: |e| format!("Le tampon ne s'enregistre pas — {e}"),
        impossible_de_lire: |e| format!("Tes tampons ne se lisent pas — {e}"),
        impossible_de_jeter: |e| format!("Le tampon reste — {e}"),
    },
    masquage_assiste: MasquageAssiste {
        bouton: "Masquage assisté : lire l'image et proposer les zones à masquer",
        titre: "Masquage assisté",
        lecture_en_cours: "Lecture de l'image…",
        genres: [
            "Courriels",
            "Adresses IP",
            "Jetons et mots de passe",
            "Numéros",
        ],
        genre_et_nombre: |genre, n| format!("{genre} ({n})"),
        proposees: |n| match n {
            0 => "Aucune zone proposée".into(),
            1 => "1 zone proposée".into(),
            n => format!("{n} zones proposées"),
        },
        deja_masquees: |n| match n {
            1 => "1 déjà sous un masque".into(),
            n => format!("{n} déjà sous un masque"),
        },
        ne_voit_pas_tout: "La lecture ne voit pas tout : un secret qu'elle n'a pas lu n'est \
                           pas proposé. Relis l'image avant de la partager.",
        masquer_par: "Masquer par",
        mosaique: "Mosaïque",
        aplat: "Aplat noir",
        masquer: |n| match n {
            0 => "Masquer".into(),
            1 => "Masquer 1 zone".into(),
            n => format!("Masquer {n} zones"),
        },
        poses: |n| match n {
            1 => "1 masque posé — Annuler le retire. La lecture ne voit pas tout : relis \
                  l'image."
                .into(),
            n => format!(
                "{n} masques posés — Annuler les retire. La lecture ne voit pas tout : relis \
                 l'image."
            ),
        },
        fil_arrete: "La lecture s'est arrêtée sans rien rendre.",
    },
    mise_a_jour: MiseAJour {
        titre: "Mises à jour",
        detail: "Les nouvelles versions viennent des releases du projet, sur \
                 gitlab.yg-devworks.com.",
        modes: ["Automatiques", "Proposées", "À la demande"],
        modes_detail: [
            "Capture-Craft cherche une nouvelle version au lancement, puis chaque jour, et \
             l'installe. Elle prend effet quand tu le relances.",
            "Capture-Craft cherche une nouvelle version au lancement, puis chaque jour, et te \
             demande avant de l'installer.",
            "Capture-Craft ne contacte aucun serveur de lui-même : cherche d'ici quand tu veux.",
        ],
        version_installee: |v| format!("Version installée : {v}"),
        version_d_essai: |v| {
            format!(
                "Version {v}, d'essai : elle ne se met pas à jour. Seules les versions publiées \
                 le font."
            )
        },
        version_simulee: |v, reelle| {
            format!("Version {reelle}, qui se fait passer pour la {v} publiée.")
        },
        sans_version_publiee: |v| {
            format!(
                "Version {v} : aucune version n'est publiée pour ce système, elle ne se met pas \
                 à jour."
            )
        },
        configuration_illisible: "La configuration est illisible : Capture-Craft ne sait pas \
                                  quel mode tu as choisi, et ne cherche pas de lui-même.",
        pas_encore: "Aucune recherche encore.",
        recherche: "Recherche d'une nouvelle version…",
        a_jour: |quand| format!("À jour — dernière recherche {quand}."),
        disponible: |v| format!("La version {v} est disponible."),
        telechargement: |v| format!("Téléchargement et installation de la version {v}…"),
        installee: |v| {
            format!(
                "La version {v} est installée : elle prend effet quand Capture-Craft se relance."
            )
        },
        echec: |raison, quand| {
            format!(
                "Échec de la mise à jour, {quand} : {}",
                fin_de_phrase(raison)
            )
        },
        quand: |aujourd_hui, date, heure| {
            if aujourd_hui {
                format!("à {heure}")
            } else {
                format!("le {date} à {heure}")
            }
        },
        rechercher: "Rechercher maintenant",
        installer: "Installer",
        relancer: "Relancer",
        accueil_disponible: |v| format!("La version {v} de Capture-Craft est disponible."),
        accueil_installee: |v| {
            format!("La version {v} est installée : relance Capture-Craft pour la prendre.")
        },
        accueil_echec: |raison| format!("La mise à jour a échoué : {}", fin_de_phrase(raison)),
        menu_installer: |v| format!("Installer la version {v}…"),
        menu_relancer: |v| format!("Relancer pour passer à la version {v}"),
        outil_introuvable: |outil| format!("{outil} introuvable : la mise à jour s'en sert"),
        outil_en_echec: |outil, detail| format!("{outil} a échoué — {detail}"),
        release_illisible: |e| format!("la release lue sur le serveur est illisible — {e}"),
        release_a_venir: "la dernière release n'est pas encore publiée",
        numero_illisible: |tag| format!("« {tag} » n'est pas un numéro de version"),
        archive_absente: |nom| format!("la release ne propose pas {nom}"),
        lien_etranger: |lien| format!("lien refusé, hors du serveur des versions : {lien}"),
        empreinte_absente: |nom| format!("{nom} n'a pas d'empreinte dans SHA256SUMS"),
        empreinte_fausse: |nom| {
            format!(
                "{nom} ne correspond pas à son empreinte : téléchargement abîmé ou substitué, \
                 rien n'est installé"
            )
        },
        archive_incomplete: |chemin| format!("l'archive ne contient pas {chemin}"),
        signature_refusee: |detail| {
            format!(
                "la nouvelle version n'est pas signée par l'auteur de Capture-Craft, rien n'est \
                 installé — {detail}"
            )
        },
        gatekeeper_refuse: |detail| {
            format!("macOS refuse d'ouvrir la nouvelle version, rien n'est installé — {detail}")
        },
        version_inattendue: |lue, attendue| {
            format!("l'archive contient la version {lue}, la release annonce la {attendue}")
        },
        systeme_trop_ancien: |v, minimum, systeme| {
            format!("la version {v} demande macOS {minimum} ou plus récent, ce Mac a {systeme}")
        },
        translocation: "macOS fait tourner Capture-Craft depuis une copie en lecture seule, \
                        parce qu'il n'a jamais été déplacé depuis son téléchargement : glisse-le \
                        dans le dossier Applications, puis relance-le",
        hors_paquet: "Capture-Craft ne tourne pas depuis un paquet .app : rien à remplacer",
        emplacement_inconnu: |e| {
            format!("le système ne dit pas d'où Capture-Craft est lancé — {e}")
        },
        dossier_ferme: |dossier, e| {
            format!(
                "Capture-Craft ne peut pas écrire dans {dossier} — {e}. Installe la nouvelle \
                 version à la main, ou range Capture-Craft dans un dossier où tu écris"
            )
        },
        pas_remplacee: |chemin, e| {
            format!("{chemin} n'a pas pu être remplacé — {e} ; la version installée reste")
        },
        pas_relancee: |e| format!("la nouvelle version ne s'est pas lancée — {e}"),
    },
    themes: Themes {
        theme: "Thème",
        themes: "Thèmes",
        enregistrer_dans: |nom| format!("Enregistrer dans « {nom} »"),
        nouveau_theme: "Nouveau thème…",
        titre_du_nouveau_theme: "Nouveau thème",
        explication_du_nouveau_theme: "Le style de chaque outil, tel qu'il est maintenant, \
            sous un nom. Il devient le thème où s'ouvre l'éditeur.",
        nom: "Nom",
        nom_propose: |n| format!("Thème {n}"),
        creer: "Créer",
        nom_vide: "Un thème a un nom.",
        nom_pris: |nom| format!("« {nom} » est déjà le nom d'un thème."),
        nom_trop_long: |n| format!("Un nom de thème tient en {n} caractères."),
        trop_de_themes: |n| {
            format!("{n} thèmes au plus : retirez-en un dans les réglages pour en créer un autre.")
        },
        configuration_illisible: |illisible| {
            crate::textes::fin_de_phrase(&format!("Les thèmes ne s'enregistrent pas : {illisible}"))
        },
        enregistre: |nom| format!("Thème « {nom} » enregistré."),
        pas_enregistre: |raison| format!("Le thème ne s'est pas enregistré : {raison}"),
        groupe: "Thèmes",
        detail: "Un thème est le style de chaque outil : sa couleur, sa taille, ses variantes, \
            son ombre. Il s'enregistre dans l'éditeur, par son menu Thème.",
        aucun: "Aucun thème enregistré : l'éditeur s'ouvre sur Capture-Craft, le thème fourni.",
        en_cours: "Thème en cours",
        ouvrir_sur: "L'éditeur s'ouvre sur",
    },
    actualisation: Actualisation {
        actualiser: "Actualiser la capture…",
        ouvrir_image: "Choisir une image…",
        coller_image: "Depuis le presse-papiers",
        conserver_objets: "Créer la révision",
        precedente_position: "Position initiale",
        cible: "Cible",
        objet: "Objet",
        replacer: "Clique dans Après pour désigner la cible.",
        choix: "Correspondances possibles",
        examiner_placement: "Position vérifiée",
        ocr_indisponible: "Reconnaissance de texte indisponible. Recherche visuelle uniquement.",
        chercher: "Recherche locale des cibles…",
        aucune_cible: "Aucune correspondance fiable. Vérifie la position.",
        renomme: "Le libellé a peut-être changé.",
        coupure: "Objet coupé ou en dehors de la zone.",
        chevauche: "Chevauchement possible avec un autre objet.",
        original_seul: "Ce rendu aplati ne permet pas de retrouver les objets d’origine.",
        taille_change: "Les dimensions ont changé. Vérifie le cadrage et chaque objet.",
        prive: "La capture confidentielle reste en mémoire. Aucun guide ne peut la conserver.",
        correction: "Corriger cette occurrence",
        consigne: "Consigne",
        echelle: "Échelle des annotations",
        lot: "Actualiser la série",
        suspendre: "Suspendre",
        reprendre: "Reprendre la série",
        passer: "Sauter cette étape",
        arreter: "Arrêter la série",
        masque: "Contrôler le masque",
        lentille: "Lentille",
        retour: "Annuler le déplacement",
        vue: "Nouvelle prise",
        choix_zone: "Sélectionner une autre zone",
        pas_de_lecture: "La capture doit être vérifiée avant tout export.",
    },
    lecture_guide: LectureGuide {
        langues: "Versions linguistiques",
        redaction: "Langue de rédaction",
        interface: "Langue de l’application illustrée",
        instruction: "Consigne",
        sous_titre: "Légende de l’image",
        alternative_traduction: "Description pour un lecteur d’écran",
        autre_image: "Disposition différente · utiliser une autre étape",
        neutre: "Vérifie les libellés, montants et dates encore visibles. Choisis une autre image si la disposition change.",
        choisir_langue: "Langue de l’aperçu et de l’export",
        originale: "Texte initial",
        manque_traduction: "Choisis une version complète et relue pour exporter ce guide.",
        relu: "Traduction validée",
        confirmer_traduction: "Valider les textes et l’image",
        enlever: "Retirer cette traduction",
        sensible: "Donnée potentiellement sensible. Corrige le texte avant d’enregistrer.",
        revoir: "Traduction à compléter ou à revoir",
        brouillon: "Enregistre une révision avant de traduire cette étape.",
        traduire: "Ajouter cette langue",

        titre: "Résultats et parcours",
        resultat: "Résultat attendu",
        depannage: "Dépannage",
        facultative: "Étape facultative",
        reponse: "Réponse observée",
        erreur: "Erreur observée",
        attente: "En cours",
        inconnue: "Non vérifié",
        choix: "Ajouter un choix",
        libelle: "Réponse du lecteur",
        vers: "Aller à",
        fin: "Fin de ce parcours",
        aucune: "Sans image",
        image: "Image du résultat",
        alternative: "Image de cette réponse",
        comparer: "Comparer avant et après",
        conserver: "Garder les zones strictes et ignorées",
        retirer: "Retirer les zones",
        zone: "Zone incorrecte ou plusieurs zones strictes.",
        masques: "Vérifie les masques des deux images avant de comparer.",
        lecture: "Chercher un message dans le résultat",
        pret: "Fichier prêt",
        refus: "Accès refusé",
        charge: "Chargement en cours",
        aucun: "Aucune réponse certaine. Décris ce que tu observes.",
        controle: "La suggestion reste à confirmer. Un clic seul ne prouve pas le résultat.",
        manque: "La destination de ce choix n’existe plus.",
        impasse: "Ce parcours ne permet pas de sortir.",
        inaccessible: "Aucun choix ne mène à cette étape.",
        perime: "L’image liée a changé ou a disparu. Choisis à nouveau la référence.",
        doublon: "Donne à chaque choix un libellé distinct.",
        lire: "Suivre le guide",
        apercu: "Essayer le parcours",
        pause: "Suspendre",
        reprendre: "Reprendre",
        recommencer: "Recommencer",
        retour: "Revenir",
        suivante: "Valider et continuer",
        passer: "Passer cette étape",
        inconnu: "Autre réponse, non vérifiée",
        manuelle: "Validation manuelle",
        visuelle: "Vérification visuelle",
        ignoree: "Étape passée",
        reduire: "Réduire le panneau",
        agrandir: "Développer le panneau",
        devant: "Toujours devant",
        parcourues: "Étapes parcourues",
        version: "Une autre version a été utilisée. La progression ne sera pas transférée.",
        memoire: "Progression en mémoire uniquement",
        verifier: "Vérifier une fenêtre…",
        confirmer: "Vérifier une seule fois",
        portee: "Toute la fenêtre choisie sera capturée une seule fois. La comparaison reste en mémoire.",
        impossible: "Vérification impossible. Indique la réponse à la main.",
        different: "Résultat inconnu. Indique la réponse à la main.",
        correspond: "L’image correspond au résultat attendu.",
        autre: "Réponse reconnue",
        quitter: "Quitter la lecture",
        rectifier: "Corriger ma réponse",
    },
    defilement: Defilement {
        unite: "Mio",

        titre: "Défilement",
        aide: "Trace la zone à faire défiler dans une seule fenêtre.",
        manuel: "Manuel",
        auto: "Automatique",
        parcours: "Fais défiler le contenu dans la fenêtre choisie. Le raccourci de capture suspend la prise.",
        pilotage: "Le pilotage ciblé est indisponible. Fais défiler manuellement.",
        depart: "Démarrer",
        pause: "Pause",
        reprendre: "Reprendre",
        terminer: "Ouvrir dans l’éditeur",
        abandon: "Abandonner",
        annuler: "Annuler la dernière prise",
        reessayer: "Reprendre le raccord",
        portion: "Garder la partie vérifiée",
        stable: "Vue immobile",
        retour: "Zone déjà acquise",
        ajout: "Zone ajoutée",
        manque: "Aucun repère commun. Reviens en arrière et prends une zone intermédiaire.",
        doute: "Plusieurs raccords possibles. Cherche un repère distinctif.",
        change: "Le contenu a changé. Vérifie les deux vues avant de reprendre.",
        trou: "Zone manquante. Reviens sur la partie vide de la carte.",
        budget: "Limite mémoire atteinte. Termine sur la partie vérifiée ou réduis la zone.",
        taille: "Dimensions ou densité incompatibles. Reprends la sélection.",
        cible: "Choisis une zone dans une seule fenêtre visible et autorise la capture de cette fenêtre.",
        attente: "En attente de stabilisation",
        fin: "Fin possible ou contenu immobile. Vérifie la dernière vue.",
        limite: "Limite de durée atteinte. Reprends manuellement si nécessaire.",
        bandes: "Bandes fixes en pixels",
        gauche: "Colonne",
        haut: "En-tête",
        bas: "Pied",
        garder: "Conserver les bandes une fois",
        estimer: "Estimer les limites",
        horizontal: "Horizontal",
        vertical: "Vertical",
        carte: "Carte des prises",
        fiable: "Dernière vue fiable",
        conflit: "Vue à vérifier",
        memoire: "Mémoire des tuiles",
        pages: "Découper et paginer…",
        paginer: "Pages et images",
        png: "PNG entier",
        pieces: "Images numérotées",
        pdf: "PDF paginé",
        largeur: "Largeur",
        hauteur: "Hauteur",
        coupures: "Ajuster les coupures",
        espaces: "Chercher les espaces libres",
        page: "Page",
        repeter: "Bandes à répéter en pixels",
        exporter: "Exporter dans un nouveau dossier…",
        existe: "Dossier déjà présent, inaccessible ou écriture interrompue.",
        ecrit: "Export terminé",
        fermer: "Fermer",
        interrompre: "Interrompre",
        suivi: "Texte reconnu",
        recherche: "Rechercher dans les zones lues",
        partiel: "Lecture partielle",
        lire: "Lire les zones",
        vide: "Aucun texte reconnu",
        arreter: "Arrêter la lecture",
        complet: "Lecture terminée",
        bloc: "Une coupure traverse encore du contenu. Vérifie la page suivante.",
    },
    mesures: Mesures {
        windows: "Windows",
        linux: "Linux",
        regle: "Nouvelle règle",
        non_conserve: "La cote courante reste temporaire tant que tu ne la conserves pas.",

        titre: "Mesurer",
        aide: "Trace la zone à inspecter. Les repères restent temporaires.",
        cotes: "Cotations",
        couleurs: "Couleurs",
        contraste: "Contraste",
        composants: "Composants",
        regles: "Règles",
        annuler: "Annuler",
        appliquer: "Revenir à l’éditeur",
        zone: "Dimensions",
        angle: "Angle",
        libre: "Distance",
        largeur: "Largeur",
        hauteur: "Hauteur",
        accroche: "Accrocher aux contours",
        aide_cote: "Trace de A vers B. Déplace un point avec les flèches. Alt suspend l’accrochage. Pour l’angle, déplace aussi C.",
        copier: "Copier",
        garder: "Conserver la cote",
        modifier: "Remplacer",
        nouvelle: "Nouvelle cote",
        libelle: "Libellé",
        supprimer: "Retirer",
        ambigu: "Plusieurs repères possibles. Ajuste le point à la main.",
        inconnu: "Échelle inconnue. Les mesures restent en pixels.",
        etalonnage: "Étalonner",
        logique: "Unités logiques",
        densite: "Échelle de la prise",
        systeme: "Système de la prise",
        indetermine: "Non déterminé",
        partiel: "Zone incomplète ou masquée",
        prive: "Confidentiel · Contrôles en mémoire, sans sauvegarde des règles ni export de palette.",
        pipette: "Clique pour prélever un pixel ou trace une zone pour obtenir la moyenne et la palette.",
        espace: "sRGB · Canaux 8 bits. Moyenne des pixels visibles, alpha inclus. Un composite ne donne pas l’opacité source.",
        palette: "Palette retenue",
        palette_locale: "Teintes locales",
        fond: "Fond",
        encre: "Premier plan",
        permuter: "Inverser",
        ajouter: "Ajouter à la palette",
        fusion: "Fusionner avec la précédente",
        collision: "Choisis des noms uniques. Lettres latines, chiffres, tiret ou souligné, avec une lettre au début.",
        css: "Copier le CSS",
        json: "Copier le JSON",
        degrade: "Dégradé estimé",
        complexe: "Fond complexe. L’estimation est peu fiable.",
        direction: "Direction",
        estimation: "Estimation sur capture. Vérifie le lissage et chaque fond avant de conclure.",
        style: "Style fourni",
        categorie: "Catégorie à confirmer",
        courant: "Texte courant",
        grand: "Grand texte",
        objet: "Élément graphique",
        succes: "Atteint",
        echec: "Insuffisant",
        na: "Sans objet",
        correction: "Suggestion pour AA",
        simulation: "Simulation de vision",
        original: "Original protégé",
        protanopie: "Protanopie",
        deuteranopie: "Deutéranopie",
        tritanopie: "Tritanopie",
        symbole: "Aide à la revue. Ajoute un symbole ou un texte si la couleur seule transmet l’état.",
        opaque: "Le calcul exige deux couleurs opaques.",
        observer: "Mesurer cette zone",
        typo: "Typographie estimée",
        taille: "Taille apparente",
        graisse: "Graisse",
        normale: "Normale",
        grasse: "Grasse",
        base: "Ligne de base",
        interligne: "Interligne",
        rayon: "Rayon apparent",
        famille: "Famille proche",
        mono: "Chasse fixe possible",
        proportionnel: "Chasse variable possible",
        incertain: "Estimation géométrique. La police du code source reste inconnue.",
        groupe: "Groupe de même rôle et état",
        repere: "Repère du groupe",
        hypothese: "Valeur fréquente à confirmer",
        exclure: "Exclure",
        alignement_x: "Alignement horizontal",
        alignement_y: "Alignement vertical",
        projet: "Projet privé",
        ouvrir: "Ouvrir les règles",
        sauver: "Enregistrer une copie",
        relire: "Vérifier cette prise",
        creer: "Valider la règle",
        dupliquer: "Dupliquer",
        exigence: "Valeur attendue",
        tolerance: "Tolérance",
        propriete: "Propriété",
        identifiant: "Identifiant",
        composant: "Composant",
        exception: "Exception pour ce contexte",
        revision: "Révision",
        invalide: "Vérifie les identifiants, les seuils et les unités.",
        version: "Les règles restent dans le fichier privé que tu choisis. Ouvre-le de nouveau si le projet a été déplacé.",
        exact: "Conforme",
        tolere: "Écart toléré",
        ecart: "À corriger",
        manque: "Non vérifié",
        conflit: "Exceptions en conflit",
        absent: "Cible absente",
        decalage: "Translation globale",
        theme: "Thème",
        etat: "État",
        candidat: "Examiner une autre prise",
        rapport: "Enregistrer la revue",
        revenir: "Revenir à la prise de départ",
        conserver: "Historique de la session",
        angle_indice: "Sommet A",
        gauche: "Gauche",
        haut: "Haut",
        a_droite: "Droite",
        bas: "Bas",
        centre: "Centre",
        espacement: "Espacement",
        methode: "Prélèvement",
        source: "Origine",
        alerte: "L’action n’a pas abouti. Vérifie le fichier et les autorisations.",
        ecrit: "Copie enregistrée",
        confirmation: "Abandonner les changements",
        detecter: "Proposer les composants",
        apercu: "Aperçu",
        varie: "Contraste variable aux points indiqués",
    },
    studio: Studio {
        titre: "Studio de présentation",
        plan: "Composition",
        page: "Page",
        format: "Format",
        langue: "Langue du visuel",
        disposition: "Disposition",
        grille: "Grille",
        avant: "Avant / après",
        libre: "Libre",
        superposition: "Superposition",
        editorial: "Texte et image",
        calques: "Éléments",
        ajouter: "Ajouter",
        capture: "Capture",
        detail: "Agrandissement",
        texte: "Titre",
        legende: "Légende",
        description: "Description",
        forme: "Forme",
        logo: "Logo",
        fond: "Fond",
        papier: "Image de fond",
        transparent: "Transparent",
        uni: "Uni",
        texture: "Texture",
        degrade: "Dégradé",
        harmoniser: "Harmoniser avec la capture",
        marges: "Marges",
        ombre: "Ombre",
        coins: "Coins",
        bord: "Bordure",
        ecart: "Espacement",
        charte: "Charte",
        modele: "Modèle",
        importer: "Importer une palette",
        ouvrir: "Ouvrir",
        sauver: "Enregistrer sous…",
        sauver_modele: "Créer un modèle sans contenu",
        sortir: "Fermer",
        fermer: "Abandonner les modifications",
        annuler: "Annuler",
        retablir: "Rétablir",
        changer: "Remplacer la source",
        confirmer: "Vérifié dans cette langue",
        commun: "Toutes les pages",
        universel: "Contenu indépendant de la langue",
        masquer: "Visible",
        verrouiller: "Verrouiller",
        habillage: "Habillage",
        aucun: "Aucun",
        navigateur: "Navigateur",
        ordinateur: "Ordinateur",
        tablette: "Tablette",
        telephone: "Téléphone",
        barre: "Afficher la barre",
        adresse: "Adresse fictive facultative",
        rogner: "Remplir et recadrer",
        origine: "Source protégée",
        mise_en_scene: "L’habillage est un décor. Il ne désigne pas le système d’origine.",
        conserver: "Valider ce visuel",
        valide: "Validé",
        accorder: "J’ai vérifié le recadrage et les superpositions",
        lot: "Vérifier le lot",
        exporter: "Exporter le lot",
        partiel: "Exporter les visuels prêts uniquement",
        apercu: "Revenir à la composition",
        partage: "Réglages partagés",
        local: "Cette variante uniquement",
        reinitialiser: "Rétablir le placement partagé",
        grouper: "Grouper",
        degrouper: "Dégrouper",
        aligner: "Aligner à gauche",
        distribuer: "Répartir",
        centrer: "Centrer",
        copier: "Dupliquer",
        retirer: "Retirer",
        haut: "Avancer",
        bas: "Reculer",
        guide: "Repères de travail",
        lien: "Relier les détails",
        alternative: "Texte alternatif",
        ajuster: "Proposer une taille qui tient",
        accepter: "Accepter",
        rejeter: "Rejeter",
        source: "Source absente ou illisible",
        change: "La source a changé. Vérifie la nouvelle version et ses masques.",
        protection: "Protection à vérifier. Contrôle les données privées et les réglages de partage.",
        ressource: "Ressource indisponible",
        traduction: "Traduction ou contenu manquant",
        langue_erreur: "La langue de la capture ne correspond pas.",
        police: "Police indisponible. Choisis Inter et vérifie la mise en page.",
        cible: "Cible à revoir ou détail sous un masque",
        debordement: "Le contenu dépasse de son emplacement.",
        illisible: "Élément trop petit",
        coupe: "Image recadrée",
        collision: "Éléments superposés",
        relecture: "À vérifier",
        destination: "Impossible de créer le fichier sans remplacer un contenu existant.",
        vide: "Ajoute une capture ou un titre.",
        invalide: "Vérifie les dimensions, le fichier et les identifiants.",
        pret: "Prêt",
        inchange: "Inchangé",
        ecrit: "Enregistré",
        echec: "Échec",
        arrete: "Interrompu",
        prive: "Confidentiel · Composition en mémoire, sans sauvegarde ni export.",
        non_enregistre: "Une source reste en mémoire. Enregistre-la avant de conserver un projet lié.",
        taille: "Taille réelle",
        adapter: "Ajuster",
        titre_min: "Corps minimum",
        rechercher: "Chercher la cible",
        nom: "Nom",
        autres: "Autres formats",
        choix: "Sélectionner",
        correction: "Ajustement local",
        telecharger: "Regrouper les ressources graphiques",
        controle: "Tout sélectionner",
        references: "Les captures restent liées à leurs fichiers. Le modèle retire les images, les textes et l’historique.",
    },
    classement: Classement {
        projet: "Projet",
        date: "AAAA-MM-JJ",
        exemple_couleur: "#rrvvbb",

        endommage: "Registre privé illisible. Classement et nettoyage suspendus.",
        grille: "Grille",
        liste: "Liste",
        chrono: "Chronologie",
        taille: "Taille des vignettes",

        apercu: "Aperçu rapide",
        retour: "Retour",
        favoris: "Favoris",
        favori: "Favori",
        ajouter: "Ajouter",
        retirer: "Retirer",
        renommer: "Renommer partout",
        etiquettes: "Étiquettes",
        note: "Note privée",
        titre: "Titre privé",

        destination: "Prochaines prises",
        consultation: "Vue",
        toutes: "Toutes",
        sans: "Sans projet",
        adapter: "Ajuster",
        classement: "Classer",
        chercher: "Filtres",
        restaurer: "Réinitialiser",
        partiels: "Résultats partiels",
        attente: "En attente",
        perime: "Périmé",
        echec: "Erreur de lecture",
        indisponible: "Indisponible",
        du: "Du",
        au: "Au",
        application: "Application",
        fenetre: "Titre de fenêtre",
        largeur: "Largeur",
        hauteur: "Hauteur",
        couleur: "Couleur dominante",
        annotee: "Annotées",
        vierge: "Sans annotation",
        annotation: "Type d’annotation",
        champs: "Champs de recherche",
        identite: "Nom, application et fenêtre",
        ocr: "Texte reconnu, y compris sous les masques",
        textes: "Annotations visibles",
        notes: "Notes privées",
        collections: "Collections",
        nom: "Nom",
        enregistrer: "Enregistrer",
        effacer: "Effacer",
        historique: "Mémoriser les recherches validées",
        retenir: "Ajouter aux recherches récentes",
        recherche: "Recherche",
        aucun: "Aucun résultat",
        reconstruire: "Reconstruire l’index",
        revoir: "À revoir",
        cibles: "Captures choisies",
        mixte: "Mixte",
        simuler: "Prévisualiser",

        annuler: "Annuler",
        refus: "Bloqué",
        conflit: "La sélection, les usages ou les fichiers ont changé. Vérifie le bilan.",
        succes: "Appliqué",
        precedent: "Annuler le dernier classement",
        suggestion: "Suggestion locale",
        ignorer: "Ignorer",
        corriger: "Reprendre et corriger",
        terminal: "Session de terminal",
        formulaire: "Formulaire possible",
        portrait: "Vue verticale",
        paysage: "Vue horizontale",
        annote: "Écran annoté",
        indice: "Indice",
        pixels: "Pixels identiques",
        octets: "PNG identiques",
        similaire: "Ressemblance visuelle",
        rafale: "Prises rapprochées",
        forme: "Disposition et couleurs",
        regles: "Règles",
        nouvelle: "Nouvelle règle à partir des filtres et actions",
        activer: "Activer",
        desactiver: "Désactiver",
        appliquer: "Appliquer aux captures choisies",
        regle_aide: "Les règles actives s’appliquent aux nouvelles prises. Les corrections manuelles sont préservées. Deux actions incompatibles suspendent le classement.",
        similaires: "Images proches",
        analyser: "Analyser les rendus",
        par_image: "Rechercher par image",
        externe: "Choisir un PNG local",
        differente: "Une différence minime peut être importante. Les documents et leurs usages restent distincts.",
        empiler: "Empiler la sélection",
        separer: "Sortir de la pile",
        exclure: "Exclure cette paire",
        couverture: "Utiliser en couverture",
        deplier: "Déplier les piles",
        pile: "Pile",
        affiches: "affichés",
        comparer: "Comparer",
        suivi: "Versions et usages",
        instantane: "Conserver cette version protégée",
        retouche: "Retouche",
        prise: "Nouvelle prise",
        guide: "Guide",
        studio: "Visuel",
        export: "Export figé",
        ticket: "Ticket partagé",
        usage: "Associer un fichier",
        aucune: "Aucune utilisation connue",
        rompu: "Lien rompu",
        ouvrir: "Afficher dans le dossier",
        approuver: "Marquer cet usage comme vérifié",
        protection: "Aperçu indisponible ou protection modifiée",
        nettoyer: "Espace et nettoyage",
        espace: "Taille mesurée en octets",
        fichiers: "fichiers",
        partages: "liens physiques",
        attention: "Seuls les usages connus sont vérifiés. Des originaux sensibles peuvent rester dans la corbeille. L’espace ne sera pas forcément libéré.",
        corbeille: "Confirmer la mise à la corbeille",
        arrivee: "Déplacer vers",

        sauver: "Appliquer le classement",

        verrou: "Cette capture est ouverte, protégée ou utilisée.",
        analyse: "Analyse en cours",

        selection: "Sur la sélection visible uniquement",
        aide_rapide: "Espace pour l’aperçu, flèches pour naviguer, Échap pour revenir",
    },
    espaces: Espaces {
        petit: "Petite",
        normal: "Moyenne",
        grand: "Grande",

        titre: "Espace de travail",
        express: "Express",
        documentation: "Documentation",
        prive: "Confidentiel",
        comparaison: "Comparaison",
        studio: "Studio",
        personnalise: "Personnalisé",
        navigation: "Panneaux",
        objets: "Objets",
        reglages: "Propriétés",
        bibliotheque: "Bibliothèque",
        masques: "Masques protégés",
        reperer: "Repérer les masques",
        repere: "Retirer les repères des masques",
        protege: "Les masques restent actifs. Utilise l’outil Masquer sur la toile pour les retoucher.",
        vide: "Les annotations apparaîtront ici.",
        nom: "Nom de l’objet",
        texte: "Texte de l’annotation",
        corriger: "Appliquer",
        invalide: "Modification refusée. Vérifie le texte et sa taille.",
        verrouiller: "Verrouiller",
        deverrouiller: "Déverrouiller",
        cacher: "Masquer l’objet dans le rendu",
        montrer: "Afficher l’objet dans le rendu",
        caches: "Objets cachés",
        verrouilles: "Objets verrouillés",
        selection: "Sélection",
        choisis: "Objets sélectionnés",
        mixte: "Valeurs différentes",
        annotation: "Annotations",
        outil: "Outil actif",
        tip: "Choisis une annotation pour régler son style.",
        couleur: "Couleur",
        taille: "Taille",
        groupe: "Groupe",
        grouper: "Grouper",
        dissocier: "Dissocier",
        plan: "Ordre",
        monter: "Monter",
        descendre: "Descendre",
        premier: "Premier plan",
        dernier: "Arrière-plan",
        aligner: "Aligner",
        gauche: "Gauche",
        droite: "Droite",
        milieu: "Centre horizontal",
        haut: "Haut",
        bas: "Bas",
        centre: "Centre vertical",
        horizontal: "Répartir horizontalement",
        vertical: "Répartir verticalement",
        actions: "Actions",
        chercher: "Chercher une commande…",
        aucun: "Aucune commande trouvée",
        indisponible: "Indisponible dans ce contexte",
        clavier: "↑ ↓ Parcourir     Entrée Exécuter     Échap Fermer",
        ancrer: "Ancrer le panneau",
        fermer: "Fermer le panneau",
        reinitialiser: "Réinitialiser cet espace",
        concentration: "Concentration",
        sortir: "Quitter la concentration",
        ajuster: "Ajuster à la fenêtre",
        reel: "Taille réelle",
        proteger: "Profil Confidentiel actif",
        ordinaire: "Profil ordinaire · conservation possible",
        precaution: "L’espace de travail organise les panneaux. Le profil de capture détermine la conservation.",
        disposition: "Disposition conservée pour cet écran",
        incident: "Disposition temporaire. Impossible de conserver ces réglages sur ce poste.",
        retablir: "Rétablir",
        annuler: "Annuler",
        copier: "Copier l’image",
        ouvrir: "Ouvrir une capture",
        exporter: "Exporter en PNG",
        apercu: "Vérifier avant partage",
        supprimer: "Supprimer la sélection",
        tout: "Tout sélectionner",
        publier: "Aperçu",
        aide_choix: "Maj + clic pour ajouter ou retirer un objet de la sélection.",
        presentation: "Ouvrir le Studio",
        desancrer: "Disposition du panneau",
        pas_de_sortie: "Les objets cachés restent modifiables dans le document. Ils sont absents des images exportées.",
        modifier_profil: "Personnaliser les profils",
        reduire: "Réduire le panneau",
        agrandir: "Agrandir le panneau",
        zoomer: "Zoom avant",
        dezoomer: "Zoom arrière",
        masque_unique: "Masque protégé",
        filtrer: "Filtrer les objets",
        aucun_objet: "Aucun objet correspondant",
    },
    maquette: Maquette {
        titre: "Retoucher une copie",
        observer: "Observé",
        proposer: "Proposé",
        nouvelle: "Nouvelle capture",
        variante: "Variante",
        creer: "Dupliquer la variante",
        supprimer: "Retirer",
        ouvrir: "Ouvrir une maquette…",
        enregistrer: "Enregistrer une copie privée…",
        comparer: "Comparer",
        controle: "Contrôler la correction",
        quitter: "Revenir à la capture",
        abandonner: "Fermer sans enregistrer",
        gomme: "Gomme",
        deplacer: "Déplacer",
        copier: "Dupliquer",
        libelle: "Libellé",
        aspect: "Apparence",
        detecter: "Repérer les composants",
        analyse: "Détection locale…",
        limite: "Reconnaissance indisponible. Dessine la sélection à la main.",
        choisir: "Trace le contour du composant. Alt choisit le groupe. Les flèches déplacent la sélection.",
        avertir: "Une retouche ne masque aucune donnée. Reconstituer le fond donne une approximation.",
        effets: "Retouches",
        origine: "Zone de départ",
        cible: "Destination",
        fond: "Fond uni",
        gras: "Gras",
        adapter: "Ajuster au texte",
        couleur: "Couleur",
        police: "Inter incorporée · métriques estimées",
        normal: "Normal",
        actif: "Actif",
        selection: "Sélectionné",
        desactive: "Désactivé",
        gauche: "Gauche",
        centre: "Centrer",
        droite: "Droite",
        aligner: "Aligner sur la première",
        repartir: "Répartir la rangée",
        alerte: "Revois le résultat avant de valider la variante.",
        valider: "Valider la variante",
        approuve: "Variante validée",

        ticket: "Ticket GitLab local",
        reperes: "Entourer les retouches",
        apercu: "Préparer le ticket",
        sortie: "Exporter localement…",
        fermer: "Retour aux retouches",
        ecrit: "Copie enregistrée",
        vide: "La proposition ne modifie aucun pixel visible.",
        illisible: "Fichier inaccessible, déjà présent ou format incorrect.",
        autre: "Le document ou sa protection a changé. Vérifie la source et les masques.",
        conflit: "Zone protégée, hors cadre ou confondue avec une illustration. Corrige les limites.",
        texture: "Fond ambigu. Modifie la sélection ou choisis un fond uni.",
        deborde: "Texte vide, sensible, trop long ou non représentable. Ajuste la zone ou le texte.",
        chevauche: "Des retouches se chevauchent. Vérifie les positions.",
        accepter: "Accepter ce chevauchement",
        confidentiel: "La confidentialité ou les règles de sortie empêchent l’écriture.",
        controle_manuel: "Contrôle visuel uniquement. Teste le comportement séparément.",
        explication: "Ajout au commentaire",
        notes: "Titre et description du ticket",

        reprendre: "Reprendre sur la nouvelle capture",
        suite: "Nouvelle maquette indépendante",
        deja: "Déjà conforme · opération ignorée",
        incertain: "Cible à confirmer",
        masques: "J’ai vérifié les masques de la nouvelle capture",
        garder: "Reprendre cette retouche",

        original: "Retour à la première maquette",
        suivi: "Comparer une autre capture…",
        auto: "Alignement global",
        absent: "Non vérifié",
        ecart: "Écart",
        conforme: "Conforme",
        avant: "Annuler",
        apres: "Rétablir",
        annuler: "Annuler",

        lecture: "Largeur de lecture",
        controle_titre: "Commentaires et contrôle",
        aucun: "Aucun élément repéré. Trace la sélection à la main.",
        entrer: "Choisir le texte détecté",
        distance: "Écart horizontal",
        reference: "Comparer à la variante",
        format: "Dossier local · aucun envoi à GitLab",
        analyse_erreur: "Calcul interrompu. Relance la détection.",
    },
    illustration: Illustration {
        commun: "Reprendre les formes communes",
        variante: "Adapter aux cibles de cette étape",
        passer: "Appliquer et continuer",
        traite: "Traitées",
        ecarte: "Exclues",
        echec_lot: "En échec",
        nouvel_essai: "Réessayer",
        copie: "Copier les formes pour les autres étapes de cette capture",
        lot_pause: "Suspendre la série",
        lot_suite: "Reprendre la série",
        lot_aide: "Les originaux et les révisions existantes restent inchangés. Les étapes ci-dessous seront enregistrées dans un nouveau brouillon.",
        proposition: "Essayer cette position",
        trouver: "Retrouver les formes déplacées",

        titre: "Simplifier la capture",
        originale: "Capture protégée",
        simplifiee: "Illustration",
        autonome: "Papier uni sans capture",
        avis: "Une forme décorative peut être retirée. Pour cacher des informations, pose un masque dans l’éditeur.",
        choisir: "Sélection",
        barre: "Barre",
        aplat: "Aplat",
        arrondi: "Bouton",
        disque: "Disque",
        image: "Image",
        plus: "Plus",
        palette: "Palette",
        extraire: "Reprendre les couleurs visibles",
        proposer: "Détecter les éléments",
        categories: "Éléments à proposer",
        detail: "Détail",
        textes: "Textes",
        boutons: "Boutons",
        tableaux: "Tableaux",
        images: "Images et icônes",
        entetes: "Conserver les en-têtes",
        cibles: "Conserver les cibles des annotations",
        conflit: "Une cible est protégée par un masque. Elle reste cachée.",
        tracer: "Trace une zone. Avec Sélection, utilise Maj pour choisir plusieurs formes et tire le coin inférieur droit pour les redimensionner.",
        objets: "Formes",
        conserver: "Restaurer le détail",
        appliquer: "Simplifier la zone",
        effacer: "Retirer les formes",
        vider: "Tout retirer",
        gauche: "Aligner à gauche",
        haut: "Aligner en haut",
        centrer: "Centrer",
        alerte: "Contrôle les formes après changement de capture.",
        verifier: "Confirmer la position",
        accepter: "Ajouter les propositions",
        ignorer: "Écarter les propositions",
        ocr: "Texte indisponible. Les propositions reposent sur les formes visibles.",
        indisponible: "Analyse impossible. Les outils manuels restent disponibles.",
        aucune: "Aucun nouvel élément détecté.",
        controle: "Valider l’illustration",
        svg: "Exporter le SVG…",
        pret: "Illustration validée",
        revoir: "Vérifie l’illustration avant sa diffusion.",
        svg_refus: "Le SVG nécessite du papier uni, sans cadre, filigrane ni annotation autre qu’un masque rectangulaire opaque. Le PNG reste disponible.",
        termine: "SVG enregistré",
        echec: "Écriture impossible. Vérifie le dossier et choisis un nom disponible.",
        retour: "Appliquer dans l’éditeur",
        styles: "Préréglages",
        associer: "Associer au profil actif",
        charger: "Appliquer le préréglage",
        nom: "Nom du préréglage",
        lot: "Simplifier la série",
        exclure: "Exclure cette image",
        serie: "Terminer la série",
    },
    procedure: Procedure {
        pause_action: "Mettre en pause",
        proposer: "Lire le nom de la commande",
        libelles: "format|csv|exporter|télécharger|ouvrir|enregistrer|valider|annuler|fichier|éditer|copier|coller|suivant|retour|fermer|export|download|open|save|cancel|file|edit|copy|paste|next|back|close|ok",
        aucun: "Libellé incertain. Saisis la consigne à la main.",
        choix: "Clique sur « {} ».",
        menu: "Menu et option possibles",
        memoire: "Brouillon volumineux. Relis les prises avant de continuer.",
        protection: "Les prises restent en mémoire jusqu’à la création du brouillon privé. Vérifie les informations visibles avant de le partager.",

        titre: "Enregistrer une procédure",
        autorisation: "Autorise la capture d’écran et choisis les fenêtres à inclure. Seuls les clics et les glissements sont retenus. Les saisies peuvent être visibles dans l’image.",
        choisir: "Choisir les fenêtres",
        demarrer: "Démarrer",
        pause: "En pause",
        actif: "Enregistrement en cours",
        arret: "Arrêter et relire",
        reprendre: "Reprendre",
        retirer: "Retirer la dernière prise",
        abandonner: "Abandonner la procédure",
        hors_perimetre: "Fenêtre masquée, absente ou modifiée. Rechoisis la fenêtre.",
        indisponible: "Capture ciblée indisponible. Ajoute les étapes à la main.",
        manuel: "Ajouter à la main",
        geste: "Gestes",
        groupes: "Proposer des regroupements",
        grouper: "Regrouper avec la suivante",
        separer: "Séparer",
        restaurer: "Annuler le retrait",
        choisir_image: "Changer d’image",
        cible: "Clique dans l’image ou trace un glissement pour indiquer le geste.",
        clic: "Clique sur la commande indiquée.",
        glisser: "Fais glisser l’élément vers la cible.",
        affecter: "Créer les étapes",
        sans_suivi: "Ce système ne fournit pas les clics dans les autres fenêtres. Utilise la prise à la demande ou ajoute une capture existante.",
        prendre: "Prendre cette fenêtre",
        terminer: "Terminer la sélection",
        meme_image: "Doublon possible",
        perimetre: "Fenêtres autorisées",
    },
    mode_operatoire: ModeOperatoire {
        rapprocher: "Rapprocher un README…",
        texte_change: "Le README a changé ou ne peut plus être lu. Relance le rapprochement.",
        choix_texte: "Relire les corrections",
        conflit: "Conflit à résoudre",
        base: "Ancienne version",
        auteur: "Texte de l’auteur",
        proposition: "Nouvelle version",
        fusion: "Résultat Markdown",
        garder: "Garder cette correction",
        resolu: "Correction relue",
        refuser: "Utiliser la proposition",
        conserver: "Utiliser le texte de l’auteur",
        texte_perime: "Le plan a changé. Rapproche à nouveau le README avant de valider.",

        guides: "Guides et versions",
        guide_invalide: "Guide incomplet ou modifié. Vérifie les fichiers de cette révision.",
        prive: "Les guides sont indisponibles en mode Confidentiel.",
        validee: "Version validée",
        brouillon: "Brouillon",
        ouvrir: "Ouvrir une version…",
        sauver: "Garder un brouillon",
        approuver: "Créer la version validée",
        revision_requise: "Vérifie chaque étape puis crée une version validée avant d’exporter.",
        enregistre: "Nouvelle révision enregistrée dans tes guides privés.",
        dupliquer: "Dupliquer cette étape",
        ajouter: "Ajouter une capture…",
        rattacher: "Rattacher…",
        masques: "J’ai vérifié les masques",
        valider: "Valider l’étape",
        revoir: "Rouvrir l’étape",
        filtre: "À traiter seulement",
        suivante: "Suivante  F6",
        ouvrir_confirmer: "Remplacer le travail en cours par cette version ? Les modifications non enregistrées seront perdues.",
        confirmer: "Ouvrir la version",
        absence: "Source absente ou ambiguë",
        modifiee: "Source modifiée depuis cette version",
        apercu_guide: "Aperçu du guide",
        termine: "Revenir aux étapes",
        aucune: "Aucune version enregistrée",
        agrandir: "Examiner le rendu",
        progression: "À traiter",
        etats: [
            "Inchangée",
            "À revoir",
            "Non vérifiée",
            "Masques à vérifier",
            "Validée",
        ],

        exporter: "Exporter un mode opératoire…",
        titre_du_dialogue: "Exporter un mode opératoire",
        explication: "Un dossier neuf : README.md, et l'image aplatie de chaque étape à \
                      côté. Les légendes sont du texte, pas du Markdown : elles paraissent \
                      comme tu les tapes.",
        titre: "Titre",
        titre_par_defaut: "Mode opératoire",
        etape: "Étape",
        invite_de_legende: "Ce qu'on fait à cette étape",
        monter: "Monter",
        descendre: "Descendre",
        retirer: "Retirer du mode opératoire",
        nombre_d_etapes: |n| match n {
            0 => "Aucune étape".into(),
            1 => "1 étape".into(),
            n => format!("{n} étapes"),
        },
        exporter_vers: "Exporter…",
        en_cours: "Export en cours…",
        choisir_le_dossier: "Où ranger le dossier du mode opératoire",
        exporte: "Mode opératoire exporté",
        echec: |e| format!("Le mode opératoire ne s'est pas exporté — {e}"),
        interrompu: "l'export s'est arrêté sans rien rendre",
    },
};
