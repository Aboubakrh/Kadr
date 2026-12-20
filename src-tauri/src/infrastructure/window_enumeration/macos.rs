//! macOS : `CGWindowListCopyWindowInfo` (fenêtres à l'écran, couche normale).

use core_foundation::base::{CFType, TCFType};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::display::CGRect;
use core_graphics::window::{
    copy_window_info, kCGNullWindowID, kCGWindowListExcludeDesktopElements, kCGWindowListOptionOnScreenOnly,
};

use super::NativeWindow;
use crate::application::error::{AppError, AppResult};
use crate::domain::capture::WindowInfo;
use crate::domain::geometry::Rect;

fn number(dict: &CFDictionary<CFString, CFType>, key: &'static str) -> Option<i64> {
    dict.find(CFString::from_static_string(key))?.downcast::<CFNumber>()?.to_i64()
}

fn text(dict: &CFDictionary<CFString, CFType>, key: &'static str) -> Option<String> {
    Some(dict.find(CFString::from_static_string(key))?.downcast::<CFString>()?.to_string())
}

fn describe(dict: &CFDictionary<CFString, CFType>) -> Option<NativeWindow> {
    if number(dict, "kCGWindowLayer")? != 0 {
        return None;
    }
    let bounds_value = dict.find(CFString::from_static_string("kCGWindowBounds"))?;
    let bounds_dict = bounds_value.downcast::<CFDictionary>()?;
    let rect = CGRect::from_dict_representation(&bounds_dict)?;
    let owner = text(dict, "kCGWindowOwnerName").unwrap_or_default();
    let name = text(dict, "kCGWindowName").unwrap_or_default();
    let title = if name.is_empty() { owner } else { format!("{owner} — {name}") };
    Some(NativeWindow {
        info: WindowInfo {
            id: number(dict, "kCGWindowNumber")?.to_string(),
            title,
            bounds: Rect {
                x: rect.origin.x.round() as i32,
                y: rect.origin.y.round() as i32,
                width: rect.size.width.max(0.0).round() as u32,
                height: rect.size.height.max(0.0).round() as u32,
            },
        },
        pid: number(dict, "kCGWindowOwnerPID").and_then(|p| u32::try_from(p).ok()),
    })
}

/// Les bornes sont en points ; `capture_targets` les convertit en pixels physiques.
pub fn list_windows() -> AppResult<Vec<NativeWindow>> {
    let options = kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements;
    let list = copy_window_info(options, kCGNullWindowID).ok_or_else(|| AppError::Window("liste des fenêtres indisponible".into()))?;
    Ok(list
        .iter()
        .filter_map(|item| {
            // SAFETY : chaque élément de la liste est un CFDictionary détenu par `list`.
            let dict: CFDictionary<CFString, CFType> = unsafe { CFDictionary::wrap_under_get_rule(*item as CFDictionaryRef) };
            describe(&dict)
        })
        .collect())
}
