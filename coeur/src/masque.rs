//! Le masque : ce qui détruit l'information (spécification, § 5.3 ; docs/format-document.md).
//!
//! La règle tient en une phrase : **ce module n'a pas accès à l'image qu'il couvre**. Il
//! reçoit une toile où écrire et n'en lit jamais un octet — ni pour faire une moyenne, ni
//! pour choisir une teinte. Ce qu'il écrit ne dépend que du document : la zone, la couleur,
//! le grain, la graine.
//!
//! Une mosaïque « classique » fait la moyenne des pixels de chaque pavé. Elle garde donc
//! une trace de ce qu'elle couvre, et du texte pixellisé de cette façon se retrouve en
//! essayant des candidats jusqu'à obtenir les mêmes pavés. Celle-ci a l'allure d'une
//! mosaïque et rien de son contenu.

use crate::alea::{PAS, melanger};
use crate::{Couleur, GenreMasque, RectPx};

/// L'écart maximal d'un pavé à la couleur de la mosaïque, sur chaque composante.
const ECART: i32 = 40;

/// La couleur du pavé `(colonne, rangee)` d'une mosaïque. Les pavés se comptent depuis le
/// coin de la zone, pas depuis celui de l'image : déplacer un masque déplace son motif.
pub(crate) fn pave(couleur: Couleur, graine: u32, colonne: u32, rangee: u32) -> [u8; 4] {
    let tirage = melanger(
        melanger(u64::from(graine).wrapping_add(PAS))
            ^ (u64::from(rangee) << 32 | u64::from(colonne)),
    );
    let ecart = (tirage % (2 * ECART as u64 + 1)) as i32 - ECART;
    let teinte = |c: u8| (i32::from(c) + ecart).clamp(0, 255) as u8;
    [teinte(couleur.r), teinte(couleur.v), teinte(couleur.b), 255]
}

/// Écrit un masque sur une toile de `largeur` × `hauteur` pixels, 4 octets par pixel.
///
/// La toile n'est qu'**écrite**. Les pixels du masque sont opaques : prémultipliés ou non,
/// ils ont les mêmes octets, ce qui dispense ce module de savoir laquelle des deux
/// conventions tient la toile.
pub(crate) fn poser(
    toile: &mut [u8],
    largeur: u32,
    hauteur: u32,
    zone: RectPx,
    motif: GenreMasque,
) {
    let Some((x0, y0, x1, y1)) = zone.dans(largeur, hauteur) else {
        return;
    };
    for y in y0..y1 {
        for x in x0..x1 {
            let pixel = match motif {
                GenreMasque::Aplat { couleur } => [couleur.r, couleur.v, couleur.b, 255],
                GenreMasque::Mosaique {
                    couleur,
                    grain,
                    graine,
                } => pave(couleur, graine, (x - zone.x) / grain, (y - zone.y) / grain),
            };
            let i = (y as usize * largeur as usize + x as usize) * 4;
            toile[i..i + 4].copy_from_slice(&pixel);
        }
    }
}
