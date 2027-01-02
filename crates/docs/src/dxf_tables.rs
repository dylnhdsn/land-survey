//! AC1015 (AutoCAD 2000+) DXF handle generator, HEADER, CLASSES, and OBJECTS sections.

use crate::cad_standards::CadUnits;
pub use crate::dxf_symbol_tables::write_tables;
use std::collections::BTreeMap;

/// Sequential uppercase hexadecimal handle allocator guaranteeing unique DXF handles.
#[derive(Debug, Clone)]
pub struct HandleGen {
    next: u64,
}

impl HandleGen {
    /// Creates a new handle allocator starting at `1`.
    pub const fn new() -> Self {
        Self { next: 1 }
    }

    /// Allocates and returns the next uppercase hex handle string.
    pub fn next_hex(&mut self) -> String {
        let h = self.next;
        self.next += 1;
        format!("{h:X}")
    }

    /// Returns the `$HANDSEED` value strictly greater than every allocated handle.
    pub fn seed_hex(&self) -> String {
        format!("{:X}", self.next)
    }
}

impl Default for HandleGen {
    fn default() -> Self {
        Self::new()
    }
}

/// Appends one DXF `(group_code, value)` pair formatted cleanly.
pub fn gc(out: &mut String, code: i32, val: &str) {
    out.push_str(&format!("{code:>3}\n{val}\n"));
}

/// Appends one DXF floating-point `(group_code, value)` pair.
pub fn gcf(out: &mut String, code: i32, val: f64) {
    out.push_str(&format!("{code:>3}\n{val:.6}\n"));
}

/// Key object/table handles referenced across DXF sections.
#[derive(Debug, Clone)]
pub struct DxfHandles {
    /// Handle of `*Model_Space` `BLOCK_RECORD`.
    pub model_br: String,
    /// Handle of `*Paper_Space` `BLOCK_RECORD`.
    pub paper_br: String,
    /// Handle of the `Normal` `ACDBPLACEHOLDER` plot style object.
    pub plotstyle_normal: String,
    /// Handle of the `Model` `LAYOUT` object.
    pub model_layout: String,
    /// Handle of the `Sheet1` `LAYOUT` object.
    pub paper_layout: String,
    /// Handle of the root named-object dictionary.
    pub root_dict: String,
    /// Handles for the 6 survey symbol `BLOCK_RECORD` entries.
    pub symbol_brs: BTreeMap<String, String>,
}

/// Standard symbol block names generated in `BLOCKS` and registered in `BLOCK_RECORD`.
pub const SURVEY_BLOCK_NAMES: [&str; 6] = [
    "SURV_MON_FOUND",
    "SURV_MON_SET",
    "SURV_CTRL_TRI",
    "SURV_CORS_STN",
    "SURV_NORTH_ARROW",
    "SURV_BAR_SCALE",
];

/// Emits the AC1015 `HEADER` section with survey units and drawing extents.
pub fn write_header(
    out: &mut String,
    units: CadUnits,
    scale_units_per_inch: f64,
    ext_min: (f64, f64),
    ext_max: (f64, f64),
    handseed: &str,
) {
    gc(out, 0, "SECTION");
    gc(out, 2, "HEADER");
    gc(out, 9, "$ACADVER");
    gc(out, 1, "AC1015");
    gc(out, 9, "$DWGCODEPAGE");
    gc(out, 3, "ANSI_1252");
    gc(out, 9, "$INSUNITS");
    gc(out, 70, &units.dxf_insunits().to_string());
    gc(out, 9, "$MEASUREMENT");
    gc(out, 70, &units.dxf_measurement().to_string());
    gc(out, 9, "$LUNITS");
    gc(out, 70, "2");
    gc(out, 9, "$LUPREC");
    gc(out, 70, &units.dxf_luprec().to_string());
    gc(out, 9, "$AUNITS");
    gc(out, 70, "4");
    gc(out, 9, "$AUPREC");
    gc(out, 70, "4");
    gc(out, 9, "$ANGBASE");
    gcf(out, 50, 0.0);
    gc(out, 9, "$ANGDIR");
    gc(out, 70, "0");
    gc(out, 9, "$LTSCALE");
    gcf(out, 40, scale_units_per_inch.max(1.0));
    gc(out, 9, "$PSLTSCALE");
    gc(out, 70, "1");
    gc(out, 9, "$LWDISPLAY");
    gc(out, 290, "1");
    gc(out, 9, "$PDMODE");
    gc(out, 70, "34");
    gc(out, 9, "$PDSIZE");
    gcf(out, 40, -1.0);
    gc(out, 9, "$EXTMIN");
    gcf(out, 10, ext_min.0);
    gcf(out, 20, ext_min.1);
    gcf(out, 30, 0.0);
    gc(out, 9, "$EXTMAX");
    gcf(out, 10, ext_max.0);
    gcf(out, 20, ext_max.1);
    gcf(out, 30, 0.0);
    gc(out, 9, "$HANDSEED");
    gc(out, 5, handseed);
    gc(out, 0, "ENDSEC");
}

/// Emits the mandatory AC1015 `CLASSES` section.
pub fn write_classes(out: &mut String) {
    gc(out, 0, "SECTION");
    gc(out, 2, "CLASSES");
    for (rec_name, cpp, app) in [
        ("ACDBDICTIONARYWDFLT", "AcDbDictionaryWithDefault", "ObjectDBX Classes"),
        ("ACDBPLACEHOLDER", "AcDbPlaceHolder", "ObjectDBX Classes"),
        ("LAYOUT", "AcDbLayout", "ObjectDBX Classes"),
    ] {
        gc(out, 0, "CLASS");
        gc(out, 1, rec_name);
        gc(out, 2, cpp);
        gc(out, 3, app);
        gc(out, 90, "0");
        gc(out, 280, "0");
        gc(out, 281, "0");
    }
    gc(out, 0, "ENDSEC");
}

/// Emits the mandatory AC1015 `OBJECTS` section with root dictionary, layouts, and plot styles.
pub fn write_objects(
    out: &mut String,
    hg: &mut HandleGen,
    handles: &DxfHandles,
    sheet_w_in: f64,
    sheet_h_in: f64,
) {
    let grp_h = hg.next_hex();
    let lay_dict = hg.next_hex();
    let ps_dict = hg.next_hex();
    gc(out, 0, "SECTION");
    gc(out, 2, "OBJECTS");

    gc(out, 0, "DICTIONARY");
    gc(out, 5, &handles.root_dict);
    gc(out, 330, "0");
    gc(out, 100, "AcDbDictionary");
    gc(out, 281, "1");
    gc(out, 3, "ACAD_GROUP");
    gc(out, 350, &grp_h);
    gc(out, 3, "ACAD_LAYOUT");
    gc(out, 350, &lay_dict);
    gc(out, 3, "ACAD_PLOTSTYLENAME");
    gc(out, 350, &ps_dict);

    gc(out, 0, "DICTIONARY");
    gc(out, 5, &grp_h);
    gc(out, 330, &handles.root_dict);
    gc(out, 100, "AcDbDictionary");
    gc(out, 281, "1");

    gc(out, 0, "DICTIONARY");
    gc(out, 5, &lay_dict);
    gc(out, 330, &handles.root_dict);
    gc(out, 100, "AcDbDictionary");
    gc(out, 281, "1");
    gc(out, 3, "Model");
    gc(out, 350, &handles.model_layout);
    gc(out, 3, "Sheet1");
    gc(out, 350, &handles.paper_layout);

    gc(out, 0, "ACDBDICTIONARYWDFLT");
    gc(out, 5, &ps_dict);
    gc(out, 330, &handles.root_dict);
    gc(out, 100, "AcDbDictionary");
    gc(out, 281, "1");
    gc(out, 3, "Normal");
    gc(out, 350, &handles.plotstyle_normal);
    gc(out, 100, "AcDbDictionaryWithDefault");
    gc(out, 340, &handles.plotstyle_normal);

    gc(out, 0, "ACDBPLACEHOLDER");
    gc(out, 5, &handles.plotstyle_normal);
    gc(out, 330, &ps_dict);

    for (lh, owner_br, name, tab_order, w_in, h_in) in [
        (&handles.model_layout, &handles.model_br, "Model", 0, 11.0, 8.5),
        (&handles.paper_layout, &handles.paper_br, "Sheet1", 1, sheet_w_in, sheet_h_in),
    ] {
        gc(out, 0, "LAYOUT");
        gc(out, 5, lh);
        gc(out, 330, &lay_dict);
        gc(out, 100, "AcDbPlotSettings");
        gc(out, 1, "");
        gc(out, 2, "none_device");
        gc(out, 4, "");
        gcf(out, 44, w_in * 25.4);
        gcf(out, 45, h_in * 25.4);
        gc(out, 72, "0");
        gc(out, 100, "AcDbLayout");
        gc(out, 1, name);
        gc(out, 70, "1");
        gc(out, 71, &tab_order.to_string());
        gcf(out, 10, 0.0);
        gcf(out, 20, 0.0);
        gcf(out, 11, w_in);
        gcf(out, 21, h_in);
        gc(out, 330, owner_br);
    }
    gc(out, 0, "ENDSEC");
}
