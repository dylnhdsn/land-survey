//! JSON override merging for `DocTheme` design tokens.

use crate::theme::DocTheme;
use crate::{Error, Result};
use serde_json::Value;

/// Applies partial JSON overrides (palette, framing, border/arrow/title styles, density, font scale).
pub fn apply_theme_overrides(theme: &mut DocTheme, ov: &Value) -> Result<()> {
    let obj = ov.as_object().ok_or_else(|| Error::new("theme_overrides must be a JSON object"))?;
    macro_rules! parse_enum {
        ($key:literal, $field:expr) => {
            if let Some(v) = obj.get($key).and_then(Value::as_str) {
                $field = serde_json::from_value(Value::String(v.to_owned()))
                    .map_err(|e| Error::new(format!("invalid {} override '{v}': {e}", $key)))?;
            }
        };
    }
    parse_enum!("framing", theme.framing);
    parse_enum!("border_style", theme.border_style);
    parse_enum!("north_arrow_style", theme.north_arrow_style);
    parse_enum!("title_layout", theme.title_layout);
    parse_enum!("table_style", theme.table_style);
    parse_enum!("density", theme.density);
    if let Some(p) = obj.get("palette").and_then(Value::as_object) {
        for (k, target) in [
            ("paper", &mut theme.palette.paper),
            ("ink", &mut theme.palette.ink),
            ("muted_ink", &mut theme.palette.muted_ink),
            ("boundary_ink", &mut theme.palette.boundary_ink),
            ("control_ink", &mut theme.palette.control_ink),
            ("easement_ink", &mut theme.palette.easement_ink),
            ("gis_ink", &mut theme.palette.gis_ink),
            ("building_fill", &mut theme.palette.building_fill),
            ("table_header_fill", &mut theme.palette.table_header_fill),
            ("callout_fill", &mut theme.palette.callout_fill),
            ("border_ink", &mut theme.palette.border_ink),
        ] {
            if let Some(v) = p.get(k).and_then(Value::as_str) {
                *target = v.to_owned();
            }
        }
    }
    if let Some(s) = obj.get("font_scale").and_then(Value::as_f64) {
        if !s.is_finite() || s <= 0.25 || s > 4.0 {
            return Err(Error::new("font_scale override must be in (0.25, 4.0]"));
        }
        theme.typography.scale = s;
    }
    if let Some(b) = obj.get("show_buildings_override").and_then(Value::as_bool) {
        theme.show_buildings_override = Some(b);
    }
    Ok(())
}
