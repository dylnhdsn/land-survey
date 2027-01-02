//! Reusable DXF survey symbol blocks placed on layer `0` for `ByBlock` inheritance.

use crate::dxf_tables::{DxfHandles, HandleGen, SURVEY_BLOCK_NAMES, gc, gcf};

fn begin_block(out: &mut String, hg: &mut HandleGen, owner: &str, name: &str) {
    gc(out, 0, "BLOCK");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, owner);
    gc(out, 100, "AcDbEntity");
    gc(out, 8, "0");
    gc(out, 100, "AcDbBlockBegin");
    gc(out, 2, name);
    gc(out, 70, "0");
    gcf(out, 10, 0.0);
    gcf(out, 20, 0.0);
    gcf(out, 30, 0.0);
    gc(out, 3, name);
    gc(out, 1, "");
}

fn end_block(out: &mut String, hg: &mut HandleGen, owner: &str) {
    gc(out, 0, "ENDBLK");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, owner);
    gc(out, 100, "AcDbEntity");
    gc(out, 8, "0");
    gc(out, 100, "AcDbBlockEnd");
}

fn blk_line(out: &mut String, hg: &mut HandleGen, owner: &str, x1: f64, y1: f64, x2: f64, y2: f64) {
    gc(out, 0, "LINE");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, owner);
    gc(out, 100, "AcDbEntity");
    gc(out, 8, "0");
    gc(out, 100, "AcDbLine");
    gcf(out, 10, x1);
    gcf(out, 20, y1);
    gcf(out, 30, 0.0);
    gcf(out, 11, x2);
    gcf(out, 21, y2);
    gcf(out, 31, 0.0);
}

fn blk_circle(out: &mut String, hg: &mut HandleGen, owner: &str, r: f64) {
    gc(out, 0, "CIRCLE");
    gc(out, 5, &hg.next_hex());
    gc(out, 330, owner);
    gc(out, 100, "AcDbEntity");
    gc(out, 8, "0");
    gc(out, 100, "AcDbCircle");
    gcf(out, 10, 0.0);
    gcf(out, 20, 0.0);
    gcf(out, 30, 0.0);
    gcf(out, 40, r);
}

/// Emits the complete `BLOCKS` section (`*Model_Space`, `*Paper_Space`, and 6 survey symbols).
pub fn write_blocks(out: &mut String, hg: &mut HandleGen, handles: &DxfHandles) {
    gc(out, 0, "SECTION");
    gc(out, 2, "BLOCKS");

    begin_block(out, hg, &handles.model_br, "*Model_Space");
    end_block(out, hg, &handles.model_br);
    begin_block(out, hg, &handles.paper_br, "*Paper_Space");
    end_block(out, hg, &handles.paper_br);

    for name in SURVEY_BLOCK_NAMES {
        let Some(owner) = handles.symbol_brs.get(name) else {
            continue;
        };
        begin_block(out, hg, owner, name);
        match name {
            "SURV_MON_FOUND" => {
                blk_circle(out, hg, owner, 0.05);
                blk_line(out, hg, owner, -0.07, 0.0, 0.07, 0.0);
                blk_line(out, hg, owner, 0.0, -0.07, 0.0, 0.07);
            }
            "SURV_MON_SET" => {
                blk_circle(out, hg, owner, 0.05);
                blk_circle(out, hg, owner, 0.015);
            }
            "SURV_CTRL_TRI" => {
                blk_line(out, hg, owner, 0.0, 0.07, -0.06, -0.04);
                blk_line(out, hg, owner, -0.06, -0.04, 0.06, -0.04);
                blk_line(out, hg, owner, 0.06, -0.04, 0.0, 0.07);
            }
            "SURV_CORS_STN" => {
                blk_line(out, hg, owner, 0.0, 0.08, -0.07, -0.05);
                blk_line(out, hg, owner, -0.07, -0.05, 0.07, -0.05);
                blk_line(out, hg, owner, 0.07, -0.05, 0.0, 0.08);
                blk_circle(out, hg, owner, 0.02);
            }
            "SURV_NORTH_ARROW" => {
                blk_line(out, hg, owner, 0.0, -0.25, 0.0, 0.35);
                blk_line(out, hg, owner, 0.0, 0.35, -0.08, 0.12);
                blk_line(out, hg, owner, 0.0, 0.35, 0.08, 0.12);
                blk_line(out, hg, owner, -0.08, 0.12, 0.0, 0.18);
                blk_line(out, hg, owner, 0.08, 0.12, 0.0, 0.18);
            }
            "SURV_BAR_SCALE" => {
                blk_line(out, hg, owner, -0.5, 0.0, 0.5, 0.0);
                blk_line(out, hg, owner, -0.5, 0.05, 0.5, 0.05);
                blk_line(out, hg, owner, -0.5, 0.0, -0.5, 0.05);
                blk_line(out, hg, owner, 0.0, 0.0, 0.0, 0.05);
                blk_line(out, hg, owner, 0.5, 0.0, 0.5, 0.05);
            }
            _ => {}
        }
        end_block(out, hg, owner);
    }

    gc(out, 0, "ENDSEC");
}
