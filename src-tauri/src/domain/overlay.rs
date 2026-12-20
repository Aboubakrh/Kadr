use serde::{Deserialize, Serialize};

use super::geometry::{Point, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum AnnotationTool {
    #[default]
    Cursor,
    Brush,
    Laser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum OverlayPhase {
    #[default]
    Hidden,
    Selecting,
    Recording,
}

/// Le calque laisse passer les clics en mode Souris, sauf au-dessus du dock
/// (qui doit rester cliquable) ; Pinceau et Laser capturent toujours le pointeur.
pub fn should_pass_through(
    phase: OverlayPhase,
    tool: AnnotationTool,
    cursor: Option<Point>,
    interactive: &[Rect],
) -> bool {
    if phase != OverlayPhase::Recording || tool != AnnotationTool::Cursor {
        return false;
    }
    match cursor {
        Some(point) => !interactive.iter().any(|rect| rect.contains(point)),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCK: Rect = Rect { x: 700, y: 1000, width: 500, height: 52 };

    #[test]
    fn cursor_mode_passes_through_outside_dock() {
        let p = Some(Point { x: 10, y: 10 });
        assert!(should_pass_through(OverlayPhase::Recording, AnnotationTool::Cursor, p, &[DOCK]));
    }

    #[test]
    fn dock_stays_clickable_in_cursor_mode() {
        let p = Some(Point { x: 800, y: 1020 });
        assert!(!should_pass_through(OverlayPhase::Recording, AnnotationTool::Cursor, p, &[DOCK]));
    }

    #[test]
    fn drawing_tools_and_selection_capture_pointer() {
        let p = Some(Point { x: 10, y: 10 });
        assert!(!should_pass_through(OverlayPhase::Recording, AnnotationTool::Brush, p, &[DOCK]));
        assert!(!should_pass_through(OverlayPhase::Recording, AnnotationTool::Laser, p, &[DOCK]));
        assert!(!should_pass_through(OverlayPhase::Selecting, AnnotationTool::Cursor, p, &[DOCK]));
    }
}
