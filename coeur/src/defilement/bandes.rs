//! Les bandes fixes d'une page, déduites de deux vues. Ce qui reste immobile entre elles
//! n'est pas toujours fixe : la marge vide d'une cellule ressemble à celle de la suivante. Le
//! déplacement départage. Une ligne qu'on retrouve plus loin dans l'autre vue a défilé ; une
//! ligne d'en-tête, non.
use super::*;

/// Ce que deux vues disent des bandes fixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimation {
    pub bandes: Bandes,
    /// Le contenu a défilé de côté : seule la colonne se voit. Vers le haut ou le bas, ce
    /// sont l'en-tête et le pied. L'autre axe reste à régler, ou à estimer d'une autre vue.
    pub horizontal: bool,
}

/// Une vue, lue par lignes le long du déplacement.
#[derive(Clone, Copy)]
struct Rangs<'a> {
    image: &'a ImageRvba,
    horizontal: bool,
}
impl Rangs<'_> {
    fn nombre(self) -> u32 {
        if self.horizontal {
            self.image.largeur()
        } else {
            self.image.hauteur()
        }
    }
    fn meme(self, i: u32, autre: Self, j: u32) -> bool {
        if self.horizontal {
            (0..self.image.hauteur()).all(|y| self.image.pixel(i, y) == autre.image.pixel(j, y))
        } else {
            (0..self.image.largeur()).all(|x| self.image.pixel(x, i) == autre.image.pixel(x, j))
        }
    }
}

impl Bandes {
    /// Les bandes fixes que deux vues d'un même contenu laissent voir, à montrer avant de s'en
    /// servir. `None` quand aucun déplacement ne se reconnaît entre elles.
    pub fn estimer(a: &ImageRvba, b: &ImageRvba) -> Option<Estimation> {
        if a.largeur() != b.largeur() || a.hauteur() != b.hauteur() || a == b {
            return None;
        }
        [false, true].into_iter().find_map(|horizontal| {
            let (a, b) = (
                Rangs {
                    image: a,
                    horizontal,
                },
                Rangs {
                    image: b,
                    horizontal,
                },
            );
            let n = a.nombre();
            // Au plus large : tout ce qui n'a pas bougé d'un bord à la première différence.
            let debut = (0..n / 3).take_while(|&i| a.meme(i, b, i)).count() as u32;
            let fin = if horizontal {
                0
            } else {
                (1..=n / 3).take_while(|&i| a.meme(n - i, b, n - i)).count() as u32
            };
            let bandes = if horizontal {
                Self {
                    gauche: debut,
                    ..Self::default()
                }
            } else {
                Self {
                    haut: debut,
                    bas: fin,
                    gauche: 0,
                }
            };
            let Raccord::Ajout { dx, dy, .. } = Planche::commencer(a.image, bandes, BUDGET)
                .ok()?
                .ajouter(b.image)
                .ok()?
            else {
                return None;
            };
            let (pas, travers) = if horizontal { (dx, dy) } else { (dy, dx) };
            if pas == 0 || travers != 0 {
                return None;
            }
            // Puis au plus juste : `i` dans la vue la plus avancée est `i + pas` dans l'autre.
            let (loin, pres) = if pas > 0 { (b, a) } else { (a, b) };
            let pas = pas.unsigned_abs();
            let debut = (0..debut)
                .rev()
                .take_while(|&i| i + pas < n - fin && loin.meme(i, pres, i + pas))
                .last()
                .unwrap_or(debut);
            let fin = n
                - (n - fin..n)
                    .take_while(|&i| i >= debut + pas && pres.meme(i, loin, i - pas))
                    .last()
                    .map_or(n - fin, |i| i + 1);
            Some(Estimation {
                horizontal,
                bandes: if horizontal {
                    Self {
                        gauche: debut,
                        ..Self::default()
                    }
                } else {
                    Self {
                        haut: debut,
                        bas: fin,
                        gauche: 0,
                    }
                },
            })
        })
    }
}
