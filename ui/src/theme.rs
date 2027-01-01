//! High-contrast engineering color palette for the land-survey GPUI shell.

use gpui::{Hsla, rgb};
use landsurvey_presenter::{CheckBadge, LineSource, PointRole};

/// Convert a 24-bit RGB hex literal into a GPUI color.
pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn bg_app() -> Hsla {
    c(0x0f1419)
}

pub fn bg_panel() -> Hsla {
    c(0x161d24)
}

pub fn bg_card() -> Hsla {
    c(0x1d2630)
}

pub fn bg_canvas() -> Hsla {
    c(0x0b1015)
}

pub fn border() -> Hsla {
    c(0x2b3642)
}

pub fn text_primary() -> Hsla {
    c(0xe6edf3)
}

pub fn text_muted() -> Hsla {
    c(0x8b98a5)
}

pub fn accent() -> Hsla {
    c(0x38bdf8)
}

pub fn ok() -> Hsla {
    c(0x34d399)
}

pub fn warn() -> Hsla {
    c(0xfbbf24)
}

pub fn danger() -> Hsla {
    c(0xf87171)
}

pub fn grid_line() -> Hsla {
    c(0x1b242e)
}

pub fn point_color(role: PointRole, out_of_date: bool) -> Hsla {
    if out_of_date {
        return warn();
    }
    match role {
        PointRole::Control => c(0x38bdf8),
        PointRole::Boundary => c(0x34d399),
        PointRole::Station => c(0xc084fc),
        PointRole::Topographic => c(0x94a3b8),
    }
}

pub fn line_color(source: LineSource) -> Hsla {
    match source {
        LineSource::Record => c(0xf59e0b),
        LineSource::Measured => c(0x38bdf8),
        LineSource::Decided => c(0x34d399),
    }
}

pub fn badge_color(badge: CheckBadge) -> (Hsla, &'static str) {
    match badge {
        CheckBadge::Pass => (ok(), "PASS"),
        CheckBadge::Fail => (danger(), "FAIL"),
        CheckBadge::Open => (warn(), "OPEN"),
        CheckBadge::Prepared => (accent(), "REVIEW"),
        CheckBadge::NotApplicable => (text_muted(), "N/A"),
    }
}
