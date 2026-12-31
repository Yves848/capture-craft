//! Sous macOS, quatre fenêtres sans bord ni contenu : leur fond fait le contour. Elles sont à
//! nous : ScreenCaptureKit ne les voit pas non plus.

use super::{ROUGE, bandes};
use crate::capture::Ecran;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSScreen, NSStatusWindowLevel, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};

/// Posé tant qu'il vit.
pub struct Contour(Vec<Retained<NSWindow>>);

impl Contour {
    pub fn poser(ecran: &Ecran, zone: [f64; 4]) -> Result<Contour, String> {
        let fil =
            MainThreadMarker::new().ok_or(crate::langue::tr().systeme.hors_du_fil_principal)?;
        let cadre = ecran.cadre.ok_or("contour:cadre")?;
        // AppKit compte vers le haut, depuis le bas de l'écran principal, le premier.
        let hauteur = NSScreen::screens(fil)
            .firstObject()
            .map(|e| e.frame().size.height)
            .ok_or("contour:NSScreen")?;
        let couleur = |c: u8| f64::from(c) / 255.0;
        let [r, v, b] = ROUGE.map(couleur);
        let fenetres = bandes(zone, cadre, 1.0)
            .into_iter()
            .map(|[x, y, l, h]| {
                let place = NSRect::new(NSPoint::new(x, hauteur - y - h), NSSize::new(l, h));
                // SAFETY: une fenêtre créée puis gardée sur le fil principal ; elle ne se libère
                // pas d'elle-même en se fermant.
                let fenetre = unsafe {
                    let f = NSWindow::initWithContentRect_styleMask_backing_defer(
                        NSWindow::alloc(fil),
                        place,
                        NSWindowStyleMask::Borderless,
                        NSBackingStoreType::Buffered,
                        false,
                    );
                    f.setReleasedWhenClosed(false);
                    f
                };
                fenetre.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(
                    r, v, b, 1.0,
                )));
                fenetre.setIgnoresMouseEvents(true);
                fenetre.setHasShadow(false);
                fenetre.setLevel(NSStatusWindowLevel);
                fenetre.setCollectionBehavior(
                    NSWindowCollectionBehavior::CanJoinAllSpaces
                        | NSWindowCollectionBehavior::FullScreenAuxiliary
                        | NSWindowCollectionBehavior::Stationary
                        | NSWindowCollectionBehavior::IgnoresCycle,
                );
                fenetre.orderFrontRegardless();
                fenetre
            })
            .collect();
        Ok(Contour(fenetres))
    }
}

impl Drop for Contour {
    fn drop(&mut self) {
        for fenetre in &self.0 {
            fenetre.close();
        }
    }
}
