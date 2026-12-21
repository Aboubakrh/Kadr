//! Windows : sorties DXGI de l'adaptateur graphique par défaut, celui
//! qu'emploie `ddagrab` pour dupliquer le bureau.

use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};

use crate::domain::geometry::Rect;

/// Au-delà, aucune machine réelle : borne de sécurité de l'énumération.
const MAX_OUTPUTS: u32 = 16;

/// Écrans branchés sur l'adaptateur par défaut, en pixels physiques.
pub fn outputs() -> Vec<Rect> {
    // SAFETY : appels COM en lecture seule, sans pointeur fourni par l'appelant.
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Vec::new();
    };
    let Ok(adapter) = (unsafe { factory.EnumAdapters1(0) }) else {
        return Vec::new();
    };
    (0..MAX_OUTPUTS)
        .map_while(|index| unsafe { adapter.EnumOutputs(index) }.ok())
        .map(|output| {
            unsafe { output.GetDesc() }.map_or(Rect { x: 0, y: 0, width: 0, height: 0 }, |desc| {
                let r = desc.DesktopCoordinates;
                Rect {
                    x: r.left,
                    y: r.top,
                    width: u32::try_from(r.right - r.left).unwrap_or(0),
                    height: u32::try_from(r.bottom - r.top).unwrap_or(0),
                }
            })
        })
        .collect()
}

/// Sortie qui contient entièrement `area`, et la zone relative à celle-ci.
/// `None` si la zone déborde ou si l'écran dépend d'un autre adaptateur.
pub fn locate(area: Rect) -> Option<(u32, Rect)> {
    outputs().into_iter().zip(0u32..).find_map(|(bounds, index)| {
        (area.clamp_to(&bounds) == Some(area)).then(|| (index, area.relative_to(&bounds)))
    })
}
