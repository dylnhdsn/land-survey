//! Emits the 9 required AC1015 DXF symbol tables in strict AutoCAD order.

use crate::cad_standards::{CadStandardProfile, standard_linetypes};
use crate::dxf_tables::{DxfHandles, HandleGen, SURVEY_BLOCK_NAMES, gc, gcf};

fn write_table_head(out: &mut String, name: &str, h: &str, count: usize) {
    gc(out, 0, "TABLE");
    gc(out, 2, name);
    gc(out, 5, h);
    gc(out, 330, "0");
    gc(out, 100, "AcDbSymbolTable");
    gc(out, 70, &count.to_string());
}

/// Emits all 9 required AC1015 symbol tables in strict order.
pub fn write_tables(
    out: &mut String,
    hg: &mut HandleGen,
    std_profile: &CadStandardProfile,
    center: (f64, f64),
    view_h: f64,
    handles: &DxfHandles,
) {
    gc(out, 0, "SECTION");
    gc(out, 2, "TABLES");

    // 1. VPORT
    let t = hg.next_hex();
    write_table_head(out, "VPORT", &t, 1);
    gc(out, 0, "VPORT");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, &t);
    gc(out, 100, "AcDbSymbolTableRecord");
    gc(out, 100, "AcDbViewportTableRecord");
    gc(out, 2, "*ACTIVE");
    gc(out, 70, "0");
    gcf(out, 10, 0.0);
    gcf(out, 20, 0.0);
    gcf(out, 11, 1.0);
    gcf(out, 21, 1.0);
    gcf(out, 12, center.0);
    gcf(out, 22, center.1);
    gcf(out, 40, view_h.max(10.0));
    gcf(out, 41, 1.44);
    gc(out, 0, "ENDTAB");

    // 2. LTYPE
    let ltypes = standard_linetypes();
    let t = hg.next_hex();
    write_table_head(out, "LTYPE", &t, ltypes.len() + 2);
    for special in ["BYBLOCK", "BYLAYER"] {
        gc(out, 0, "LTYPE");
        gc(out, 5, &hg.next_hex());
        gc(out, 330, &t);
        gc(out, 100, "AcDbSymbolTableRecord");
        gc(out, 100, "AcDbLinetypeTableRecord");
        gc(out, 2, special);
        gc(out, 70, "0");
        gc(out, 3, "");
        gc(out, 72, "65");
        gc(out, 73, "0");
        gcf(out, 40, 0.0);
    }
    for lt in &ltypes {
        gc(out, 0, "LTYPE");
        gc(out, 5, &hg.next_hex());
        gc(out, 330, &t);
        gc(out, 100, "AcDbSymbolTableRecord");
        gc(out, 100, "AcDbLinetypeTableRecord");
        gc(out, 2, &lt.name);
        gc(out, 70, "0");
        gc(out, 3, &lt.description);
        gc(out, 72, "65");
        gc(out, 73, &lt.pattern.len().to_string());
        let total: f64 = lt.pattern.iter().map(|v| v.abs()).sum();
        gcf(out, 40, total);
        for d in &lt.pattern {
            gcf(out, 49, *d);
            gc(out, 74, "0");
        }
    }
    gc(out, 0, "ENDTAB");

    // 3. LAYER (layer 0 + all industry-standard layers).
    let t = hg.next_hex();
    write_table_head(out, "LAYER", &t, std_profile.layers.len() + 1);
    gc(out, 0, "LAYER");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, &t);
    gc(out, 100, "AcDbSymbolTableRecord");
    gc(out, 100, "AcDbLayerTableRecord");
    gc(out, 2, "0");
    gc(out, 70, "0");
    gc(out, 62, "7");
    gc(out, 6, "CONTINUOUS");
    gc(out, 290, "1");
    gc(out, 370, "-3");
    gc(out, 390, &handles.plotstyle_normal);
    for lyr in &std_profile.layers {
        gc(out, 0, "LAYER");
        gc(out, 5, &hg.next_hex());
        gc(out, 330, &t);
        gc(out, 100, "AcDbSymbolTableRecord");
        gc(out, 100, "AcDbLayerTableRecord");
        gc(out, 2, &lyr.name);
        gc(out, 70, "0");
        gc(out, 62, &lyr.aci_color.to_string());
        gc(out, 6, &lyr.linetype);
        gc(out, 290, if lyr.plottable { "1" } else { "0" });
        gc(out, 370, &lyr.lineweight_100mm.to_string());
        gc(out, 390, &handles.plotstyle_normal);
    }
    gc(out, 0, "ENDTAB");

    // 4. STYLE
    let t = hg.next_hex();
    write_table_head(out, "STYLE", &t, 4);
    for (name, font) in [
        ("STANDARD", "txt"),
        ("ROMANS", "romans.shx"),
        ("SIMPLEX", "simplex.shx"),
        ("TIMES", "times.ttf"),
    ] {
        gc(out, 0, "STYLE");
        gc(out, 5, &hg.next_hex());
        gc(out, 330, &t);
        gc(out, 100, "AcDbSymbolTableRecord");
        gc(out, 100, "AcDbTextStyleTableRecord");
        gc(out, 2, name);
        gc(out, 70, "0");
        gcf(out, 40, 0.0);
        gcf(out, 41, 1.0);
        gcf(out, 50, 0.0);
        gc(out, 71, "0");
        gcf(out, 42, 0.1);
        gc(out, 3, font);
        gc(out, 4, "");
    }
    gc(out, 0, "ENDTAB");

    // 5. VIEW & 6. UCS
    for tbl_name in ["VIEW", "UCS"] {
        let t = hg.next_hex();
        write_table_head(out, tbl_name, &t, 0);
        gc(out, 0, "ENDTAB");
    }

    // 7. APPID
    let t = hg.next_hex();
    write_table_head(out, "APPID", &t, 1);
    gc(out, 0, "APPID");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, &t);
    gc(out, 100, "AcDbSymbolTableRecord");
    gc(out, 100, "AcDbRegAppTableRecord");
    gc(out, 2, "ACAD");
    gc(out, 70, "0");
    gc(out, 0, "ENDTAB");

    // 8. DIMSTYLE
    let t = hg.next_hex();
    write_table_head(out, "DIMSTYLE", &t, 1);
    gc(out, 0, "DIMSTYLE");
    gc(out, 105, &hg.next_hex());
    gc(out, 330, &t);
    gc(out, 100, "AcDbSymbolTableRecord");
    gc(out, 100, "AcDbDimStyleTableRecord");
    gc(out, 2, "Standard");
    gc(out, 70, "0");
    gc(out, 0, "ENDTAB");

    // 9. BLOCK_RECORD
    let t = hg.next_hex();
    write_table_head(out, "BLOCK_RECORD", &t, 2 + SURVEY_BLOCK_NAMES.len());
    for (bname, br_h, layout_h) in [
        ("*Model_Space", handles.model_br.as_str(), Some(handles.model_layout.as_str())),
        ("*Paper_Space", handles.paper_br.as_str(), Some(handles.paper_layout.as_str())),
    ] {
        gc(out, 0, "BLOCK_RECORD");
        gc(out, 5, br_h);
        gc(out, 330, &t);
        gc(out, 100, "AcDbSymbolTableRecord");
        gc(out, 100, "AcDbBlockTableRecord");
        gc(out, 2, bname);
        if let Some(lh) = layout_h {
            gc(out, 340, lh);
        }
    }
    for bname in SURVEY_BLOCK_NAMES {
        if let Some(bh) = handles.symbol_brs.get(bname) {
            gc(out, 0, "BLOCK_RECORD");
            gc(out, 5, bh);
            gc(out, 330, &t);
            gc(out, 100, "AcDbSymbolTableRecord");
            gc(out, 100, "AcDbBlockTableRecord");
            gc(out, 2, bname);
        }
    }
    gc(out, 0, "ENDTAB");
    gc(out, 0, "ENDSEC");
}
