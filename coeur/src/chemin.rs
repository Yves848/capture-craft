//! Le chemin d'une forme de tampon vectoriel (issue #53) : la syntaxe de l'attribut `d` d'un
//! chemin SVG, sans les arcs.
//!
//! Un chemin s'écrit comme en SVG, pour qu'un tracé pris à une icône garde son sens :
//!
//! - `M` `L` `H` `V` `C` `S` `Q` `T` `Z`, en majuscule pour des coordonnées absolues, en
//!   minuscule pour des coordonnées relatives au point courant ;
//! - les nombres séparés par des espaces ou des virgules, une commande répétée sans sa
//!   lettre, et après `M` des paires qui valent des `L`.
//!
//! L'arc `A` est refusé en le nommant : il se dessinerait par une approximation que rien ne
//! fige, et un cercle s'écrit tout aussi bien en quatre courbes `C`.
//!
//! **La lecture est stricte**, comme celle du base64 : un caractère inconnu, un nombre qui
//! manque, un chemin qui ne commence pas par `M` sont refusés, avec la position fautive. Une
//! lecture tolérante dessinerait autre chose que ce que dit le document, sans le dire.

use tiny_skia::{Path, PathBuilder, PathSegment};

/// Lit un chemin. Refuse ce qui ne se lit pas, et un chemin qui ne trace rien.
pub(crate) fn lire(texte: &str) -> Result<Path, String> {
    let mut l = Lecteur {
        octets: texte.as_bytes(),
        i: 0,
    };
    let mut b = PathBuilder::new();
    let mut commande: Option<u8> = None;
    // Le point courant, le début du sous-chemin, et le dernier point de contrôle avec la
    // commande qui l'a posé : `S` et `T` le reflètent.
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let (mut debut_x, mut debut_y) = (0.0f32, 0.0f32);
    let mut controle: Option<(u8, f32, f32)> = None;
    loop {
        l.sauter();
        if l.fini() {
            break;
        }
        let position = l.i;
        let c = l.octets[l.i];
        let lettre = if c.is_ascii_alphabetic() {
            l.i += 1;
            c
        } else {
            match commande {
                None => return Err("un chemin commence par « M »".into()),
                Some(b'M') => b'L',
                Some(b'm') => b'l',
                Some(b'Z' | b'z') => {
                    return Err(format!(
                        "position {} : un nombre après « Z », sans commande",
                        position + 1
                    ));
                }
                Some(c) => c,
            }
        };
        if commande.is_none() && !matches!(lettre, b'M' | b'm') {
            return Err(format!(
                "position {} : un chemin commence par « M », pas par « {} »",
                position + 1,
                char::from(lettre)
            ));
        }
        let relatif = lettre.is_ascii_lowercase();
        let (ox, oy) = if relatif { (x, y) } else { (0.0, 0.0) };
        let mut nouveau_controle = None;
        match lettre.to_ascii_uppercase() {
            b'M' => {
                let [a, b2] = l.nombres::<2>()?;
                (x, y) = (ox + a, oy + b2);
                (debut_x, debut_y) = (x, y);
                b.move_to(x, y);
            }
            b'L' => {
                let [a, b2] = l.nombres::<2>()?;
                (x, y) = (ox + a, oy + b2);
                b.line_to(x, y);
            }
            b'H' => {
                let [a] = l.nombres::<1>()?;
                x = ox + a;
                b.line_to(x, y);
            }
            b'V' => {
                let [a] = l.nombres::<1>()?;
                y = oy + a;
                b.line_to(x, y);
            }
            b'C' => {
                let [x1, y1, x2, y2, x3, y3] = l.nombres::<6>()?;
                let (x2, y2) = (ox + x2, oy + y2);
                b.cubic_to(ox + x1, oy + y1, x2, y2, ox + x3, oy + y3);
                (x, y) = (ox + x3, oy + y3);
                nouveau_controle = Some((b'C', x2, y2));
            }
            b'S' => {
                let [x2, y2, x3, y3] = l.nombres::<4>()?;
                let (x1, y1) = reflet(controle, b'C', x, y);
                let (x2, y2) = (ox + x2, oy + y2);
                b.cubic_to(x1, y1, x2, y2, ox + x3, oy + y3);
                (x, y) = (ox + x3, oy + y3);
                nouveau_controle = Some((b'C', x2, y2));
            }
            b'Q' => {
                let [x1, y1, x2, y2] = l.nombres::<4>()?;
                let (x1, y1) = (ox + x1, oy + y1);
                b.quad_to(x1, y1, ox + x2, oy + y2);
                (x, y) = (ox + x2, oy + y2);
                nouveau_controle = Some((b'Q', x1, y1));
            }
            b'T' => {
                let [x2, y2] = l.nombres::<2>()?;
                let (x1, y1) = reflet(controle, b'Q', x, y);
                b.quad_to(x1, y1, ox + x2, oy + y2);
                (x, y) = (ox + x2, oy + y2);
                nouveau_controle = Some((b'Q', x1, y1));
            }
            b'Z' => {
                b.close();
                (x, y) = (debut_x, debut_y);
            }
            b'A' => {
                return Err(format!(
                    "position {} : l'arc « {} » n'est pas pris ; un arc s'écrit en courbes « C »",
                    position + 1,
                    char::from(lettre)
                ));
            }
            _ => {
                return Err(format!(
                    "position {} : « {} » n'est pas une commande de chemin (M L H V C S Q T Z)",
                    position + 1,
                    char::from(lettre)
                ));
            }
        }
        if !x.is_finite() || !y.is_finite() {
            return Err(format!(
                "position {} : une coordonnée n'est pas un nombre fini",
                position + 1
            ));
        }
        controle = nouveau_controle;
        commande = Some(lettre);
    }
    b.finish()
        .ok_or_else(|| "il ne trace rien : il lui faut au moins un segment".into())
}

/// Le reflet du dernier point de contrôle autour du point courant, s'il a été posé par la
/// même sorte de courbe ; le point courant sinon — la règle de SVG.
fn reflet(controle: Option<(u8, f32, f32)>, sorte: u8, x: f32, y: f32) -> (f32, f32) {
    match controle {
        Some((s, cx, cy)) if s == sorte => (2.0 * x - cx, 2.0 * y - cy),
        _ => (x, y),
    }
}

struct Lecteur<'a> {
    octets: &'a [u8],
    i: usize,
}

impl Lecteur<'_> {
    fn fini(&self) -> bool {
        self.i >= self.octets.len()
    }

    fn sauter(&mut self) {
        while self
            .octets
            .get(self.i)
            .is_some_and(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c'))
        {
            self.i += 1;
        }
    }

    /// `N` nombres, séparés par des espaces ou une virgule.
    fn nombres<const N: usize>(&mut self) -> Result<[f32; N], String> {
        let mut valeurs = [0.0; N];
        for (rang, valeur) in valeurs.iter_mut().enumerate() {
            self.sauter();
            if rang > 0 && self.octets.get(self.i) == Some(&b',') {
                self.i += 1;
                self.sauter();
            }
            *valeur = self.nombre()?;
        }
        // Une virgule peut suivre le dernier nombre, avant la répétition de la commande.
        self.sauter();
        if self.octets.get(self.i) == Some(&b',') {
            self.i += 1;
        }
        Ok(valeurs)
    }

    /// Un nombre à la façon de SVG : un signe, des chiffres, une partie décimale, un
    /// exposant. `1.5.5` en fait deux, `1.5` et `.5`, et `3-2` aussi.
    fn nombre(&mut self) -> Result<f32, String> {
        let debut = self.i;
        let chiffres = |l: &mut Self| {
            let d = l.i;
            while l.octets.get(l.i).is_some_and(u8::is_ascii_digit) {
                l.i += 1;
            }
            l.i > d
        };
        if matches!(self.octets.get(self.i), Some(b'+' | b'-')) {
            self.i += 1;
        }
        let entiers = chiffres(self);
        let mut decimales = false;
        if self.octets.get(self.i) == Some(&b'.') {
            self.i += 1;
            decimales = chiffres(self);
        }
        if !entiers && !decimales {
            self.i = debut;
            return Err(match self.octets.get(debut) {
                None => "un nombre manque à la fin du chemin".into(),
                Some(c) => format!(
                    "position {} : un nombre est attendu, pas « {} »",
                    debut + 1,
                    char::from(*c)
                ),
            });
        }
        if matches!(self.octets.get(self.i), Some(b'e' | b'E')) {
            let avant = self.i;
            self.i += 1;
            if matches!(self.octets.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if !chiffres(self) {
                self.i = avant;
            }
        }
        let texte = std::str::from_utf8(&self.octets[debut..self.i])
            .expect("des chiffres et des signes ASCII");
        match texte.parse::<f32>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => Err(format!(
                "position {} : « {texte} » n'est pas un nombre fini",
                debut + 1
            )),
        }
    }
}

/// Écrit un chemin dans la même syntaxe, en coordonnées absolues, au centième : ce que la
/// bibliothèque des tampons tire des contours de la police.
pub(crate) fn ecrire(chemin: &Path) -> String {
    let mut texte = String::new();
    let point = |texte: &mut String, p: tiny_skia::Point| {
        texte.push(' ');
        texte.push_str(&nombre(p.x));
        texte.push(' ');
        texte.push_str(&nombre(p.y));
    };
    for segment in chemin.segments() {
        if !texte.is_empty() {
            texte.push(' ');
        }
        match segment {
            PathSegment::MoveTo(p) => {
                texte.push('M');
                point(&mut texte, p);
            }
            PathSegment::LineTo(p) => {
                texte.push('L');
                point(&mut texte, p);
            }
            PathSegment::QuadTo(a, p) => {
                texte.push('Q');
                point(&mut texte, a);
                point(&mut texte, p);
            }
            PathSegment::CubicTo(a, b, p) => {
                texte.push('C');
                point(&mut texte, a);
                point(&mut texte, b);
                point(&mut texte, p);
            }
            PathSegment::Close => texte.push('Z'),
        }
    }
    texte
}

/// Un nombre au centième, sans zéro inutile : `12.5`, `3`, `-0.25`.
pub(crate) fn nombre(v: f32) -> String {
    let arrondi = (v * 100.0).round() / 100.0;
    if arrondi == 0.0 {
        "0".into()
    } else {
        format!("{arrondi}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(chemin: &Path) -> Vec<(f32, f32)> {
        chemin.points().iter().map(|p| (p.x, p.y)).collect()
    }

    #[test]
    fn lit_les_commandes_absolues_et_relatives() {
        let absolu = lire("M10 10 L20 10 L20 20 Z").unwrap();
        let relatif = lire("m10 10 l10 0 l0 10 z").unwrap();
        assert_eq!(points(&absolu), points(&relatif));
        let hv = lire("M10 10 H20 V20 Z").unwrap();
        assert_eq!(points(&absolu), points(&hv));
        let hv_relatif = lire("M10 10 h10 v10 z").unwrap();
        assert_eq!(points(&absolu), points(&hv_relatif));
    }

    #[test]
    fn les_paires_qui_suivent_m_sont_des_l() {
        let implicite = lire("M0 0 10 0 10 10").unwrap();
        let explicite = lire("M0 0 L10 0 L10 10").unwrap();
        assert_eq!(points(&implicite), points(&explicite));
        let relatif = lire("m5 5 10 0 0 10").unwrap();
        assert_eq!(
            points(&relatif),
            vec![(5.0, 5.0), (15.0, 5.0), (15.0, 15.0)]
        );
    }

    #[test]
    fn lit_les_nombres_a_la_facon_de_svg() {
        // Virgules, signes collés, décimales enchaînées, exposant.
        let chemin = lire("M1,2L-3-4 .5.5 1e1,2E-1").unwrap();
        assert_eq!(
            points(&chemin),
            vec![(1.0, 2.0), (-3.0, -4.0), (0.5, 0.5), (10.0, 0.2)]
        );
    }

    #[test]
    fn s_et_t_refletent_le_controle_precedent() {
        let s = lire("M0 0 C0 10 10 10 10 0 S20 -10 20 0").unwrap();
        // Le premier contrôle de S est le reflet de (10, 10) autour de (10, 0).
        assert_eq!(points(&s)[4], (10.0, -10.0));
        let t = lire("M0 0 Q5 10 10 0 T20 0").unwrap();
        assert_eq!(points(&t)[3], (15.0, -10.0));
        // Sans courbe de sa sorte avant lui, le contrôle est le point courant.
        let s_seul = lire("M0 0 L5 5 S10 10 10 0").unwrap();
        assert_eq!(points(&s_seul)[2], (5.0, 5.0));
    }

    #[test]
    fn refuse_ce_qui_ne_se_lit_pas_en_disant_ou() {
        for (texte, attendu) in [
            ("", "ne trace rien"),
            ("M10 10", "ne trace rien"),
            ("L10 10", "commence par « M »"),
            ("10 10", "commence par « M »"),
            ("M0 0 L10", "un nombre manque"),
            ("M0 0 L10 x", "position 10"),
            ("M0 0 A5 5 0 0 1 10 10", "l'arc « A »"),
            ("M0 0 B10 10", "« B » n'est pas une commande"),
            ("M0 0 L10 10 Z 5 5", "après « Z »"),
            ("M0 0 L1e39 0", "pas un nombre fini"),
        ] {
            let erreur = lire(texte).expect_err(texte);
            assert!(erreur.contains(attendu), "{texte} : {erreur}");
        }
    }

    #[test]
    fn ce_qui_s_ecrit_se_relit() {
        let chemin = lire("M10 10 C20 0 30 0 40 10 Q50 20 40 30 L10.25 30 Z").unwrap();
        let ecrit = ecrire(&chemin);
        assert_eq!(
            ecrit,
            "M 10 10 C 20 0 30 0 40 10 Q 50 20 40 30 L 10.25 30 Z"
        );
        assert_eq!(points(&lire(&ecrit).unwrap()), points(&chemin));
    }
}
