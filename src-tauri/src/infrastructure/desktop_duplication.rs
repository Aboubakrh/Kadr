//! Windows : écrans vus par DXGI, sur toutes les cartes graphiques, pour
//! que `ddagrab` duplique le bureau depuis la carte qui affiche l'écran
//! (indispensable sur les portables à deux cartes graphiques).

use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1};

use crate::domain::geometry::Rect;

/// Au-delà, aucune machine réelle : borne de sécurité des énumérations.
const MAX_ITEMS: u32 = 16;

/// Écran branché sur une carte graphique, en pixels physiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicationOutput {
    pub adapter: u32,
    pub output: u32,
    pub bounds: Rect,
}

fn adapter_outputs(adapter: u32, device: &IDXGIAdapter1) -> Vec<DuplicationOutput> {
    // SAFETY : appels COM en lecture seule, sans pointeur fourni par l'appelant.
    (0..MAX_ITEMS)
        .map_while(|output| unsafe { device.EnumOutputs(output) }.ok().map(|o| (output, o)))
        .filter_map(|(output, o)| {
            let r = unsafe { o.GetDesc() }.ok()?.DesktopCoordinates;
            let width = u32::try_from(r.right - r.left).ok()?;
            let height = u32::try_from(r.bottom - r.top).ok()?;
            Some(DuplicationOutput { adapter, output, bounds: Rect { x: r.left, y: r.top, width, height } })
        })
        .collect()
}

/// Tous les écrans, carte graphique par carte graphique.
pub fn outputs() -> Vec<DuplicationOutput> {
    // SAFETY : fabrique DXGI créée et interrogée en lecture seule.
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Vec::new();
    };
    (0..MAX_ITEMS)
        .map_while(|adapter| unsafe { factory.EnumAdapters1(adapter) }.ok().map(|a| (adapter, a)))
        .flat_map(|(adapter, device)| adapter_outputs(adapter, &device))
        .collect()
}

/// Écran qui contient entièrement `area`, et la zone relative à celui-ci.
/// `None` si la zone chevauche plusieurs écrans.
pub fn locate(area: Rect) -> Option<(DuplicationOutput, Rect)> {
    outputs()
        .into_iter()
        .find(|o| area.clamp_to(&o.bounds) == Some(area))
        .map(|o| (o, area.relative_to(&o.bounds)))
}
