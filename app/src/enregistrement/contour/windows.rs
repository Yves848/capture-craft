//! Sous Windows, quatre fenêtres sans bord, au-dessus de tout, que la souris traverse.

use super::{ROUGE, bandes};
use crate::capture::Ecran;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, LWA_ALPHA, RegisterClassW, SW_SHOWNOACTIVATE,
    SetLayeredWindowAttributes, ShowWindow, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

/// Posé tant qu'il vit.
pub struct Contour(Vec<HWND>);

unsafe extern "system" fn procedure(f: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: les paramètres du système, rendus tels quels à son traitement ordinaire.
    unsafe { DefWindowProcW(f, message, w, l) }
}

impl Contour {
    pub fn poser(ecran: &Ecran, zone: [f64; 4]) -> Result<Contour, String> {
        let cadre = ecran.cadre.ok_or("contour:cadre")?;
        let classe = w!("CaptureCraftContour");
        let [r, v, b] = ROUGE.map(u32::from);
        static INSCRITE: std::sync::Once = std::sync::Once::new();
        INSCRITE.call_once(|| {
            // SAFETY: la classe et son pinceau vivent autant que l'application.
            unsafe {
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    lpszClassName: classe,
                    hbrBackground: CreateSolidBrush(COLORREF(r | v << 8 | b << 16)),
                    ..Default::default()
                });
            }
        });
        let mut contour = Contour(Vec::new());
        for bande in bandes(zone, cadre, ecran.unite_par_point) {
            let [x, y, l, h] = bande.map(|v| v as i32);
            // SAFETY: une fenêtre de la classe inscrite, sans parent ni donnée ; elle vit
            // jusqu'au `Drop` du contour, sur ce même fil.
            unsafe {
                let fenetre = CreateWindowExW(
                    WS_EX_TOPMOST
                        | WS_EX_TOOLWINDOW
                        | WS_EX_NOACTIVATE
                        | WS_EX_TRANSPARENT
                        | WS_EX_LAYERED,
                    classe,
                    w!(""),
                    WS_POPUP,
                    x,
                    y,
                    l,
                    h,
                    None,
                    None,
                    None::<HINSTANCE>,
                    None,
                )
                .map_err(|e| e.to_string())?;
                contour.0.push(fenetre);
                // « Layered » laisse passer la souris ; il lui faut alors une opacité.
                SetLayeredWindowAttributes(fenetre, COLORREF(0), 255, LWA_ALPHA)
                    .map_err(|e| e.to_string())?;
                let _ = ShowWindow(fenetre, SW_SHOWNOACTIVATE);
            }
        }
        Ok(contour)
    }
}

impl Drop for Contour {
    fn drop(&mut self) {
        for fenetre in &self.0 {
            // SAFETY: créée sur ce fil, détruite une seule fois.
            let _ = unsafe { DestroyWindow(*fenetre) };
        }
    }
}
