//! 2D drafting geometry, map projection transform, and survey angle formatting.

/// A 2D point in either real-world `(easting, northing)` or sheet coordinates.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pt {
    /// Horizontal coordinate (`x` or Easting).
    pub x: f64,
    /// Vertical coordinate (`y` or Northing).
    pub y: f64,
}

impl Pt {
    /// Creates a new point.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns whether both coordinates are finite numbers.
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Axis-aligned rectangle in sheet units (inches or points).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rect {
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate (SVG/sheet top-down coordinates).
    pub y: f64,
    /// Width (must be non-negative for valid boxes).
    pub w: f64,
    /// Height (must be non-negative for valid boxes).
    pub h: f64,
}

impl Rect {
    /// Creates a new rectangle.
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    /// Right edge X coordinate.
    pub fn right(self) -> f64 {
        self.x + self.w
    }

    /// Bottom edge Y coordinate.
    pub fn bottom(self) -> f64 {
        self.y + self.h
    }

    /// Center point of the rectangle.
    pub fn center(self) -> Pt {
        Pt::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    /// Returns a rectangle inset by `pad` on all four sides.
    pub fn inset(self, pad: f64) -> Self {
        Self {
            x: self.x + pad,
            y: self.y + pad,
            w: (self.w - 2.0 * pad).max(0.0),
            h: (self.h - 2.0 * pad).max(0.0),
        }
    }

    /// Returns whether `self` overlaps `other` with strict positive area.
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    /// Returns whether `self` overlaps `other` beyond a small floating-point tolerance.
    pub fn intersects_tol(self, other: Self, tol: f64) -> bool {
        self.x + tol < other.right()
            && self.right() - tol > other.x
            && self.y + tol < other.bottom()
            && self.bottom() - tol > other.y
    }

    /// Returns whether point `p` lies within this rectangle (inclusive).
    pub fn contains_pt(self, p: Pt) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }

    /// Maximum diameter of a circle that fits wholly inside this rectangle.
    pub fn min_clear_circle_inside(self) -> f64 {
        self.w.min(self.h).max(0.0)
    }
}

/// Linear transform from real-world `(E, N)` project units to sheet points (Y-down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapTransform {
    /// Center easting of the world window.
    pub world_cx: f64,
    /// Center northing of the world window.
    pub world_cy: f64,
    /// Target viewport rectangle in sheet points (`1 in = 72 pt`).
    pub viewport: Rect,
    /// World units per inch (`scale_units_per_inch`).
    pub units_per_inch: f64,
    /// Points per world unit (`72.0 / units_per_inch`).
    pub pt_per_unit: f64,
}

impl MapTransform {
    /// Fits a world bounding box inside `viewport` using a chosen engineering scale.
    pub fn fit_with_scale(
        min_e: f64,
        max_e: f64,
        min_n: f64,
        max_n: f64,
        viewport: Rect,
        units_per_inch: f64,
    ) -> Self {
        let safe_scale = if units_per_inch.is_finite() && units_per_inch > 0.0 {
            units_per_inch
        } else {
            100.0
        };
        Self {
            world_cx: 0.5 * (min_e + max_e),
            world_cy: 0.5 * (min_n + max_n),
            viewport,
            units_per_inch: safe_scale,
            pt_per_unit: 72.0 / safe_scale,
        }
    }

    /// Computes a clean engineering scale (`units_per_inch`) that fits the extents with padding.
    pub fn auto_scale(
        min_e: f64,
        max_e: f64,
        min_n: f64,
        max_n: f64,
        viewport: Rect,
        pad_fraction: f64,
    ) -> f64 {
        let w_in = (viewport.w / 72.0).max(0.5);
        let h_in = (viewport.h / 72.0).max(0.5);
        let span_e = ((max_e - min_e).max(1.0)) * (1.0 + pad_fraction);
        let span_n = ((max_n - min_n).max(1.0)) * (1.0 + pad_fraction);
        let needed = (span_e / w_in).max(span_n / h_in);
        let steps = [
            10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 80.0, 100.0, 150.0, 200.0, 250.0, 300.0, 400.0,
            500.0, 600.0, 800.0, 1000.0, 1200.0, 1500.0, 2000.0, 2500.0, 3000.0, 5000.0,
        ];
        for s in steps {
            if s >= needed {
                return s;
            }
        }
        (needed / 1000.0).ceil() * 1000.0
    }

    /// Projects a world `(easting, northing)` coordinate to sheet points (Y-down).
    pub fn to_sheet(self, easting: f64, northing: f64) -> Pt {
        let c = self.viewport.center();
        Pt::new(
            c.x + (easting - self.world_cx) * self.pt_per_unit,
            c.y - (northing - self.world_cy) * self.pt_per_unit,
        )
    }
}

/// Formats an angle in degrees `[0, 360)` as `DD°MM'SS"`.
pub fn dms_from_deg(deg: f64) -> String {
    let norm = deg.rem_euclid(360.0);
    let total_sec = (norm * 3600.0).round() as i64;
    let d = (total_sec / 3600) % 360;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    format!("{d:02}\u{00B0}{m:02}'{s:02}\"")
}

/// Computes surveyor quadrant bearing (`N 45°12'34" E`) and planar distance from `from` to `to`.
///
/// Rounds to whole arc-seconds modulo `360°` (`1,296,000"`) and normalizes cardinal axes to
/// canonical survey form (`N 00°00'00" E`, `N 90°00'00" E`, `S 00°00'00" E`, `N 90°00'00" W`),
/// matching `landsurvey_core::Bearing::normalised`.
pub fn bearing_and_distance(from: Pt, to: Pt) -> (String, f64) {
    const FULL_CIRCLE_SEC: i64 = 360 * 3600;
    const RIGHT_SEC: i64 = 90 * 3600;
    const HALF_SEC: i64 = 180 * 3600;
    const THREE_QUARTER_SEC: i64 = 270 * 3600;

    let de = to.x - from.x;
    let dn = to.y - from.y;
    let dist = de.hypot(dn);
    let az_deg = de.atan2(dn).to_degrees().rem_euclid(360.0);
    let total_sec = ((az_deg * 3600.0).round() as i64).rem_euclid(FULL_CIRCLE_SEC);

    let (ns, ew, quad_sec) = if total_sec <= RIGHT_SEC {
        ('N', 'E', total_sec)
    } else if total_sec < HALF_SEC {
        ('S', 'E', HALF_SEC - total_sec)
    } else if total_sec == HALF_SEC {
        ('S', 'E', 0)
    } else if total_sec < THREE_QUARTER_SEC {
        ('S', 'W', total_sec - HALF_SEC)
    } else if total_sec == THREE_QUARTER_SEC {
        ('N', 'W', RIGHT_SEC)
    } else {
        ('N', 'W', FULL_CIRCLE_SEC - total_sec)
    };
    let d = quad_sec / 3600;
    let m = (quad_sec % 3600) / 60;
    let s = quad_sec % 60;
    (format!("{ns} {d:02}\u{00B0}{m:02}'{s:02}\" {ew}"), dist)
}

/// Computes a readable SVG rotation angle (degrees, kept in `[-90, 90]`) along `(dx, dy)`.
pub fn line_angle_readable_deg(dx: f64, dy: f64) -> f64 {
    let mut deg = dy.atan2(dx).to_degrees();
    if deg > 90.0 {
        deg -= 180.0;
    } else if deg < -90.0 {
        deg += 180.0;
    }
    deg
}
