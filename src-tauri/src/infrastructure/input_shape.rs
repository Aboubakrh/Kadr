//! Linux : zones de saisie natives du calque (forme d'entrée GTK, valable sous
//! X11 comme sous Wayland). Hors de ces zones, le pointeur traverse la fenêtre
//! sans qu'il faille suivre le curseur, ce que Wayland interdit.

use gtk::cairo::{RectangleInt, Region};
use gtk::prelude::WidgetExt;
use tauri::WebviewWindow;

use crate::domain::overlay::PointerCapture;

/// Applique la forme sur le thread de l'interface, seul autorisé à toucher GTK.
pub fn apply(window: &WebviewWindow, capture: &PointerCapture) -> tauri::Result<()> {
    let target = window.clone();
    let capture = capture.clone();
    window.run_on_main_thread(move || {
        let Ok(gtk_window) = target.gtk_window() else { return };
        match &capture {
            PointerCapture::Everywhere => gtk_window.input_shape_combine_region(None),
            PointerCapture::Only(zones) => {
                let rectangles: Vec<RectangleInt> = zones
                    .iter()
                    .map(|z| RectangleInt::new(z.x, z.y, z.width as i32, z.height as i32))
                    .collect();
                gtk_window.input_shape_combine_region(Some(&Region::create_rectangles(&rectangles)));
            }
        }
    })
}
