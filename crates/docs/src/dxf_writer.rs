//! Industry-standard AC1015 DXF writer emitting true Model Space geometry + Paper Space sheet.

use crate::cad_standards::{CadRole, get_cad_standard};
use crate::dxf_blocks::write_blocks;
use crate::dxf_tables::{
    DxfHandles, HandleGen, SURVEY_BLOCK_NAMES, gc, gcf, write_classes, write_header,
    write_objects, write_tables,
};
use crate::geom::{Pt, bearing_and_distance, line_angle_readable_deg};
use crate::plat_render::{layout_plat, plat_world_bounds};
use crate::spec::{PlatSpec, PointKind, SurveyLineKind};
use crate::Result;
use std::collections::BTreeMap;

struct EntityCtx<'a> {
    out: &'a mut String,
    hg: &'a mut HandleGen,
    owner: &'a str,
    pspace: bool,
}

impl EntityCtx<'_> {
    fn head(&mut self, etype: &str, layer: &str) {
        gc(self.out, 0, etype);
        gc(self.out, 5, &self.hg.next_hex());
        gc(self.out, 330, self.owner);
        gc(self.out, 100, "AcDbEntity");
        if self.pspace {
            gc(self.out, 67, "1");
        }
        gc(self.out, 8, layer);
    }

    fn line(&mut self, layer: &str, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.head("LINE", layer);
        gc(self.out, 100, "AcDbLine");
        gcf(self.out, 10, x1);
        gcf(self.out, 20, y1);
        gcf(self.out, 30, 0.0);
        gcf(self.out, 11, x2);
        gcf(self.out, 21, y2);
        gcf(self.out, 31, 0.0);
    }

    fn lwpoly(&mut self, layer: &str, verts: &[[f64; 2]], closed: bool) {
        if verts.len() < 2 {
            return;
        }
        self.head("LWPOLYLINE", layer);
        gc(self.out, 100, "AcDbPolyline");
        gc(self.out, 90, &verts.len().to_string());
        gc(self.out, 70, if closed { "1" } else { "0" });
        for v in verts {
            gcf(self.out, 10, v[0]);
            gcf(self.out, 20, v[1]);
        }
    }

    fn point(&mut self, layer: &str, x: f64, y: f64, z: f64) {
        self.head("POINT", layer);
        gc(self.out, 100, "AcDbPoint");
        gcf(self.out, 10, x);
        gcf(self.out, 20, y);
        gcf(self.out, 30, z);
    }

    fn insert(&mut self, layer: &str, block_name: &str, x: f64, y: f64, scale: f64) {
        self.head("INSERT", layer);
        gc(self.out, 100, "AcDbBlockReference");
        gc(self.out, 2, block_name);
        gcf(self.out, 10, x);
        gcf(self.out, 20, y);
        gcf(self.out, 30, 0.0);
        gcf(self.out, 41, scale);
        gcf(self.out, 42, scale);
        gcf(self.out, 43, scale);
    }

    fn text(&mut self, layer: &str, x: f64, y: f64, height: f64, rot_deg: f64, text: &str) {
        self.head("TEXT", layer);
        gc(self.out, 100, "AcDbText");
        gcf(self.out, 10, x);
        gcf(self.out, 20, y);
        gcf(self.out, 30, 0.0);
        gcf(self.out, 40, height);
        gc(self.out, 1, text);
        gcf(self.out, 50, rot_deg);
        gc(self.out, 7, "ROMANS");
        gc(self.out, 100, "AcDbText");
    }

    fn mtext(&mut self, layer: &str, x: f64, y: f64, height: f64, width: f64, text: &str) {
        let escaped = text.replace('\n', "\\P");
        self.head("MTEXT", layer);
        gc(self.out, 100, "AcDbMText");
        gcf(self.out, 10, x);
        gcf(self.out, 20, y);
        gcf(self.out, 30, 0.0);
        gcf(self.out, 40, height);
        gcf(self.out, 41, width);
        gc(self.out, 71, "1");
        gc(self.out, 7, "TIMES");
        gc(self.out, 1, &escaped);
    }

    fn viewport(&mut self, layer: &str, id: i32, rect: [f64; 4], target: [f64; 2], view_h: f64) {
        self.head("VIEWPORT", layer);
        gc(self.out, 100, "AcDbViewport");
        gcf(self.out, 10, rect[0]);
        gcf(self.out, 20, rect[1]);
        gcf(self.out, 30, 0.0);
        gcf(self.out, 40, rect[2]);
        gcf(self.out, 41, rect[3]);
        gc(out_ref(self), 69, &id.to_string());
        gcf(self.out, 12, target[0]);
        gcf(self.out, 22, target[1]);
        gcf(self.out, 45, view_h);
    }
}

fn out_ref<'a>(ctx: &'a mut EntityCtx<'_>) -> &'a mut String {
    ctx.out
}

/// Exports a `PlatSpec` to an industry-standard AC1015 (AutoCAD 2000+ / Civil 3D) ASCII DXF.
///
/// - **Model Space (`*Model_Space`)**: 1:1 true real-world coordinates on `ByLayer` NCS/Caltrans/Civil3D layers.
/// - **Paper Space (`*Paper_Space`)**: 1:1 sheet inches with border, scaled viewport, title block, and statements.
pub fn export_plat_dxf(spec: &PlatSpec) -> Result<String> {
    let layout = layout_plat(spec)?;
    let std_profile = get_cad_standard(spec.cad_standard);
    let (min_e, max_e, min_n, max_n) = plat_world_bounds(spec);
    let cx = 0.5 * (min_e + max_e);
    let cy = 0.5 * (min_n + max_n);
    let view_h = ((max_n - min_n).max((max_e - min_e) * 0.65)).max(10.0) * 1.25;
    let s = layout.scale_units_per_inch;
    let text_h = (0.08 * s).max(0.1);
    let sym_s = s.max(1.0);

    let mut hg = HandleGen::new();
    let mut symbol_brs = BTreeMap::new();
    let model_br = hg.next_hex();
    let paper_br = hg.next_hex();
    let plotstyle_normal = hg.next_hex();
    let model_layout = hg.next_hex();
    let paper_layout = hg.next_hex();
    let root_dict = hg.next_hex();
    for bname in SURVEY_BLOCK_NAMES {
        symbol_brs.insert(bname.to_owned(), hg.next_hex());
    }
    let handles = DxfHandles {
        model_br,
        paper_br,
        plotstyle_normal,
        model_layout,
        paper_layout,
        root_dict,
        symbol_brs,
    };

    let mut body = String::with_capacity(16 * 1024);
    write_classes(&mut body);
    write_tables(&mut body, &mut hg, &std_profile, (cx, cy), view_h, &handles);
    write_blocks(&mut body, &mut hg, &handles);

    // ENTITIES section: Model Space + Paper Space.
    gc(&mut body, 0, "SECTION");
    gc(&mut body, 2, "ENTITIES");
    {
        let mut ms = EntityCtx { out: &mut body, hg: &mut hg, owner: &handles.model_br, pspace: false };
        for p in &spec.gis.adjoining_parcels {
            ms.lwpoly(std_profile.layer_name(CadRole::AdjoiningParcel), &p.vertices, p.closed);
        }
        for p in &spec.gis.waterways {
            ms.lwpoly(std_profile.layer_name(CadRole::Waterway), &p.vertices, p.closed);
        }
        for p in &spec.gis.road_edges {
            ms.lwpoly(std_profile.layer_name(CadRole::RoadEdge), &p.vertices, p.closed);
        }
        for p in &spec.gis.road_centerlines {
            ms.lwpoly(std_profile.layer_name(CadRole::RoadCenterline), &p.vertices, p.closed);
        }
        if layout.show_buildings {
            for p in &spec.gis.buildings {
                ms.lwpoly(std_profile.layer_name(CadRole::BuildingOutline), &p.vertices, true);
            }
        }
        for sl in &spec.gis.street_labels {
            ms.text(std_profile.layer_name(CadRole::AnnotationText), sl.at[0], sl.at[1], text_h, -sl.angle_deg, &sl.text);
        }
        for parcel in &spec.parcels {
            let role = if parcel.is_subject { CadRole::PropertyLine } else { CadRole::AdjoiningParcel };
            ms.lwpoly(std_profile.layer_name(role), &parcel.vertices, true);
        }
        for line in &spec.lines {
            let role = match line.kind {
                SurveyLineKind::Property => CadRole::PropertyLine,
                SurveyLineKind::ControlTie => CadRole::ControlLine,
                SurveyLineKind::RightOfWay => CadRole::RightOfWay,
                SurveyLineKind::Easement => CadRole::Easement,
                SurveyLineKind::Record => CadRole::AdjoiningParcel,
            };
            ms.line(std_profile.layer_name(role), line.from[0], line.from[1], line.to[0], line.to[1]);
            let (brg, dist) = bearing_and_distance(Pt::new(line.from[0], line.from[1]), Pt::new(line.to[0], line.to[1]));
            let lbl = line.label.clone().unwrap_or_else(|| format!("{brg} {dist:.2}"));
            let mx = 0.5 * (line.from[0] + line.to[0]);
            let my = 0.5 * (line.from[1] + line.to[1]);
            let ang = line_angle_readable_deg(line.to[0] - line.from[0], line.to[1] - line.from[1]);
            ms.text(std_profile.layer_name(CadRole::DimensionLeader), mx, my, text_h * 0.85, ang, &lbl);
        }
        for pt in &spec.points {
            let (role, blk) = match pt.kind {
                PointKind::Control => (CadRole::ControlPoint, "SURV_CTRL_TRI"),
                PointKind::Cors => (CadRole::CorsStation, "SURV_CORS_STN"),
                PointKind::Benchmark => (CadRole::Benchmark, "SURV_CTRL_TRI"),
                PointKind::MonumentFound => (CadRole::BoundaryMonument, "SURV_MON_FOUND"),
                PointKind::MonumentSet => (CadRole::BoundaryMonument, "SURV_MON_SET"),
            };
            let z = pt.elevation.unwrap_or(0.0);
            let lyr = std_profile.layer_name(role);
            ms.point(lyr, pt.easting, pt.northing, z);
            ms.insert(lyr, blk, pt.easting, pt.northing, sym_s);
            ms.mtext(std_profile.layer_name(CadRole::ControlText), pt.easting + 0.08 * sym_s, pt.northing + 0.08 * sym_s, text_h * 0.9, 1.8 * sym_s, &pt.id);
        }
    }
    {
        // Paper Space (1:1 sheet inches, bottom-left origin).
        let sw = spec.sheet.width_in();
        let sh = spec.sheet.height_in();
        let bx = layout.border.x / 72.0;
        let by = sh - layout.border.bottom() / 72.0;
        let bw = layout.border.w / 72.0;
        let bh = layout.border.h / 72.0;
        let mv = layout.map_viewport;
        let mv_cx = (mv.x + mv.w * 0.5) / 72.0;
        let mv_cy = sh - (mv.y + mv.h * 0.5) / 72.0;
        let mv_w = mv.w / 72.0;
        let mv_h = mv.h / 72.0;
        let mut ps = EntityCtx { out: &mut body, hg: &mut hg, owner: &handles.paper_br, pspace: true };
        ps.lwpoly(std_profile.layer_name(CadRole::NonPlotGuide), &[[0.0, 0.0], [sw, 0.0], [sw, sh], [0.0, sh]], true);
        ps.lwpoly(std_profile.layer_name(CadRole::TitleBlockBorder), &[[bx, by], [bx + bw, by], [bx + bw, by + bh], [bx, by + bh]], true);
        ps.viewport(std_profile.layer_name(CadRole::NonPlotGuide), 1, [sw * 0.5, sh * 0.5, sw, sh], [sw * 0.5, sh * 0.5], sh);
        ps.viewport(std_profile.layer_name(CadRole::NonPlotGuide), 2, [mv_cx, mv_cy, mv_w, mv_h], [cx, cy], mv_h * s);
        ps.insert(std_profile.layer_name(CadRole::Symbol), "SURV_NORTH_ARROW", mv_cx - mv_w * 0.42, mv_cy + mv_h * 0.38, 1.0);
        ps.insert(std_profile.layer_name(CadRole::Symbol), "SURV_BAR_SCALE", mv_cx - mv_w * 0.42, mv_cy + mv_h * 0.25, 1.0);
        let tb_x = layout.title_block.x / 72.0 + 0.15;
        let tb_y = sh - layout.title_block.y / 72.0 - 0.2;
        ps.mtext(std_profile.layer_name(CadRole::AnnotationText), tb_x, tb_y, 0.18, 4.2, &format!("{}\n{}\n{}\n{}", spec.title_block.title, spec.title_block.subtitle, spec.title_block.firm_name, spec.title_block.pls_line));
        let st_x = layout.statutory_strip.x / 72.0 + 0.1;
        let st_y = sh - layout.statutory_strip.y / 72.0 - 0.15;
        let st_text = spec.statements.iter().map(|st| format!("{}: {}", st.heading, st.body)).collect::<Vec<_>>().join("\n\n");
        ps.mtext(std_profile.layer_name(CadRole::NotesStatements), st_x, st_y, 0.08, (layout.statutory_strip.w / 72.0 - 0.2).max(1.0), &st_text);
    }
    gc(&mut body, 0, "ENDSEC");

    write_objects(&mut body, &mut hg, &handles, spec.sheet.width_in(), spec.sheet.height_in());
    gc(&mut body, 0, "EOF");

    let mut dxf = String::with_capacity(body.len() + 1024);
    write_header(&mut dxf, spec.units, s, (min_e, min_n), (max_e, max_n), &hg.seed_hex());
    dxf.push_str(&body);
    Ok(dxf)
}
