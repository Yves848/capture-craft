//! Une série de prises ne vit qu'en mémoire : fermer la bibliothèque, ou « Quitter », la perdait
//! sans un mot. Elle les retient, et dit comment la garder. « Fermer et effacer » pose
//! la question. Une série dont quelque chose est déjà sorti ne retient plus personne.
use super::*;

#[derive(Default)]
pub(super) struct Retenue {
    /// Une vue, une séquence ou une démo de cette série a été copiée ou exportée.
    pub sortie: bool,
    /// Le nombre de prises qui se perdait quand la fermeture a été retenue.
    dite: Option<usize>,
    /// La question est à l'écran.
    pub posee: bool,
    /// C'est la fenêtre qu'on fermait.
    fenetre: bool,
    /// La réponse est d'abandonner la série.
    abandonnee: bool,
}

impl Atelier {
    /// Les prises de cette série, si elles viennent d'une fenêtre et que rien n'en est sorti.
    fn a_perdre(&self) -> usize {
        if self.exemple || self.retenue.sortie {
            0
        } else {
            self.film.nombre()
        }
    }

    /// La bibliothèque va se fermer. Vrai, une fois pour ce qui est là, si elle perdrait une
    /// série : l'atelier le dit. Des prises en cours s'arrêtent, et se relisent.
    pub fn retenir(&mut self) -> bool {
        if self.session.is_some() {
            self.relire();
        }
        let perdu = self.a_perdre();
        // La question encore à l'écran : cette redemande y répond. « Continuer » l'a refermée.
        let redemande = self.retenue.posee && self.retenue.dite == Some(perdu);
        if perdu == 0 || redemande {
            return false;
        }
        self.retenue.dite = Some(perdu);
        self.retenue.posee = true;
        self.retenue.fenetre = true;
        true
    }

    /// « Fermer et effacer ». Vrai s'il n'y a rien à perdre ; sinon la question se pose.
    pub(super) fn peut_finir(&mut self) -> bool {
        self.retenue.posee = self.a_perdre() > 0;
        self.retenue.fenetre = false;
        !self.retenue.posee
    }

    /// On a renoncé à cette série alors que la fenêtre se fermait : elle se ferme.
    pub fn ferme_la_fenetre(&self) -> bool {
        self.retenue.abandonnee && self.retenue.fenetre
    }

    /// La fenêtre qu'on fermait attend la réponse.
    pub fn retient_la_fermeture(&self) -> bool {
        self.retenue.posee && self.retenue.fenetre
    }

    /// La question, au-dessus de l'atelier. Vrai quand la réponse est d'abandonner la série.
    pub(super) fn question(&mut self, ui: &mut egui::Ui) -> bool {
        self.retenue.posee &= self.a_perdre() > 0;
        if !self.retenue.posee {
            return false;
        }
        let t = &tr().instant;
        let posee = &mut self.retenue.posee;
        self.retenue.abandonnee =
            crate::composants::question(ui, posee, t.a_perdre, t.abandon, tr().direct.rester);
        self.retenue.abandonnee
    }

    /// Ce que l'atelier vient de sortir : seules les images gardent quelque chose de la série.
    pub(super) fn noter_la_sortie(&mut self, action: Sortie) {
        self.retenue.sortie |= !matches!(action, Sortie::Regle | Sortie::Ouvrir);
    }
}

#[cfg(test)]
impl Atelier {
    /// Une série de deux prises, venue d'une vraie fenêtre.
    pub(crate) fn avec_des_prises(c: &Partage) -> Self {
        let mut a = Self::nouveau(c);
        let mut film = Film::default();
        for (ms, teinte) in [(0, 40), (500, 200)] {
            let image = ImageRvba::new(40, 30, [teinte; 40 * 30 * 4].to_vec()).unwrap();
            film.ajouter_arc(ms, Arc::new(image), 5000).unwrap();
        }
        a.dimensions = Some([40, 30]);
        a.remplacer(film, 0);
        a.onglet = Onglet::Film;
        a
    }
}
