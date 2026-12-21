use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Rectangle en pixels physiques, coordonnées absolues du bureau virtuel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn contains(&self, point: Point) -> bool {
        let right = i64::from(self.x) + i64::from(self.width);
        let bottom = i64::from(self.y) + i64::from(self.height);
        point.x >= self.x
            && point.y >= self.y
            && i64::from(point.x) <= right
            && i64::from(point.y) <= bottom
    }

    /// Les encodeurs H.264 exigent des dimensions paires.
    pub fn even(&self) -> Rect {
        Rect {
            width: self.width & !1,
            height: self.height & !1,
            ..*self
        }
    }

    /// Intersection avec `bounds` ; `None` si les rectangles sont disjoints.
    pub fn clamp_to(&self, bounds: &Rect) -> Option<Rect> {
        let left = self.x.max(bounds.x);
        let top = self.y.max(bounds.y);
        let right = (i64::from(self.x) + i64::from(self.width))
            .min(i64::from(bounds.x) + i64::from(bounds.width));
        let bottom = (i64::from(self.y) + i64::from(self.height))
            .min(i64::from(bounds.y) + i64::from(bounds.height));
        let width = u32::try_from(right - i64::from(left)).ok()?;
        let height = u32::try_from(bottom - i64::from(top)).ok()?;
        (width > 0 && height > 0).then_some(Rect {
            x: left,
            y: top,
            width,
            height,
        })
    }

    /// Position relative à l'origine de `origin` (recadrage `avfoundation`,
    /// décalage `ddagrab`).
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn relative_to(&self, origin: &Rect) -> Rect {
        Rect {
            x: self.x - origin.x,
            y: self.y - origin.y,
            ..*self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { x: 0, y: 0, width: 1920, height: 1080 };

    #[test]
    fn rounds_down_to_even_dimensions() {
        let r = Rect { x: 3, y: 4, width: 641, height: 359 }.even();
        assert_eq!((r.width, r.height), (640, 358));
    }

    #[test]
    fn clamps_to_bounds() {
        let r = Rect { x: -10, y: 1000, width: 100, height: 200 };
        assert_eq!(r.clamp_to(&SCREEN), Some(Rect { x: 0, y: 1000, width: 90, height: 80 }));
        let outside = Rect { x: 3000, y: 0, width: 10, height: 10 };
        assert_eq!(outside.clamp_to(&SCREEN), None);
    }

    #[test]
    fn contains_points() {
        assert!(SCREEN.contains(Point { x: 1920, y: 0 }));
        assert!(!SCREEN.contains(Point { x: -1, y: 5 }));
    }
}
