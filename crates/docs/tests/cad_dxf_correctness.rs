//! Independent AC1015 DXF geometry round-trip, standards compliance, and fault-injection tests.
#![allow(clippy::unwrap_used)]

use landsurvey_docs::{
    CadStandardId, CadUnits, export_plat_dxf, layout_plat, preset_alta_exhibit,
    preset_corner_record, preset_record_of_survey, verify_dxf_ac1015,
};

const VALID_LINEWEIGHTS: &[i16] = &[
    -3, -2, -1, 0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120,
    140, 150, 158, 200, 211,
];

struct DxfPair {
    code: i32,
    val: String,
}

fn parse_pairs(dxf: &str) -> Vec<DxfPair> {
    let lines: Vec<&str> = dxf.lines().collect();
    assert!(lines.len().is_multiple_of(2));
    let mut out = Vec::with_capacity(lines.len() / 2);
    let mut i = 0;
    while i + 1 < lines.len() {
        out.push(DxfPair {
            code: lines[i].trim().parse().unwrap(),
            val: lines[i + 1].trim().to_owned(),
        });
        i += 2;
    }
    out
}

fn shoelace_area(verts: &[[f64; 2]]) -> f64 {
    let n = verts.len();
    let mut sum = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        sum += verts[i][0] * verts[j][1] - verts[j][0] * verts[i][1];
    }
    0.5 * sum.abs()
}

fn split_entities(pairs: &[DxfPair], section_name: &str) -> Vec<Vec<(i32, String)>> {
    let mut in_sec = false;
    let mut cur: Vec<(i32, String)> = Vec::new();
    let mut all = Vec::new();
    let mut idx = 0;
    while idx < pairs.len() {
        let p = &pairs[idx];
        if p.code == 0 && p.val == "SECTION" && idx + 1 < pairs.len() && pairs[idx + 1].code == 2 {
            in_sec = pairs[idx + 1].val == section_name;
            idx += 2;
            continue;
        }
        if in_sec && p.code == 0 && p.val == "ENDSEC" {
            if !cur.is_empty() {
                all.push(std::mem::take(&mut cur));
            }
            break;
        }
        if in_sec {
            if p.code == 0 {
                if !cur.is_empty() {
                    all.push(std::mem::take(&mut cur));
                }
                cur.push((0, p.val.clone()));
            } else {
                cur.push((p.code, p.val.clone()));
            }
        }
        idx += 1;
    }
    all
}

fn first_f64(ent: &[(i32, String)], code: i32) -> f64 {
    ent.iter().find(|(c, _)| *c == code).unwrap().1.parse().unwrap()
}

fn first_str(ent: &[(i32, String)], code: i32) -> Option<&str> {
    ent.iter().find(|(c, _)| *c == code).map(|(_, v)| v.as_str())
}

#[test]
fn dxf_model_space_round_trips_exact_coordinates_and_parcel_area() {
    let plat = preset_record_of_survey("sonoma_ca");
    let dxf = export_plat_dxf(&plat).unwrap();
    let pairs = parse_pairs(&dxf);
    let entities = split_entities(&pairs, "ENTITIES");

    // Extract Model Space POINT, LINE, and closed LWPOLYLINE entities.
    let mut ms_points: Vec<[f64; 3]> = Vec::new();
    let mut ms_lines: Vec<([f64; 2], [f64; 2])> = Vec::new();
    let mut ms_polys: Vec<Vec<[f64; 2]>> = Vec::new();

    for ent in &entities {
        let is_ps = first_str(ent, 67) == Some("1");
        if is_ps {
            continue;
        }
        match ent[0].1.as_str() {
            "POINT" => ms_points.push([first_f64(ent, 10), first_f64(ent, 20), first_f64(ent, 30)]),
            "LINE" => ms_lines.push((
                [first_f64(ent, 10), first_f64(ent, 20)],
                [first_f64(ent, 11), first_f64(ent, 21)],
            )),
            "LWPOLYLINE" if first_str(ent, 70) == Some("1") => {
                let mut xs = Vec::new();
                let mut ys = Vec::new();
                for (c, v) in ent {
                    if *c == 10 {
                        xs.push(v.parse::<f64>().unwrap());
                    } else if *c == 20 {
                        ys.push(v.parse::<f64>().unwrap());
                    }
                }
                assert_eq!(xs.len(), ys.len());
                ms_polys.push(xs.into_iter().zip(ys).map(|(x, y)| [x, y]).collect());
            }
            _ => {}
        }
    }

    for sp in &plat.points {
        let found = ms_points.iter().any(|p| {
            (p[0] - sp.easting).abs() < 1e-5
                && (p[1] - sp.northing).abs() < 1e-5
                && (p[2] - sp.elevation.unwrap_or(0.0)).abs() < 1e-5
        });
        assert!(found, "missing Model Space POINT for {}", sp.id);
    }

    for sl in &plat.lines {
        let found = ms_lines.iter().any(|(a, b)| {
            (a[0] - sl.from[0]).abs() < 1e-5
                && (a[1] - sl.from[1]).abs() < 1e-5
                && (b[0] - sl.to[0]).abs() < 1e-5
                && (b[1] - sl.to[1]).abs() < 1e-5
        });
        assert!(found, "missing Model Space LINE for {}", sl.id);
    }

    for parcel in &plat.parcels {
        let exp_area = shoelace_area(&parcel.vertices);
        let found = ms_polys.iter().any(|poly| {
            poly.len() == parcel.vertices.len() && (shoelace_area(poly) - exp_area).abs() < 1e-4
        });
        assert!(found, "missing closed LWPOLYLINE with matching area for {}", parcel.name);
    }
}

#[test]
fn dxf_paper_space_viewport_matches_sheet_and_exact_scale() {
    for plat in [
        preset_record_of_survey("sonoma_ca"),
        preset_alta_exhibit(),
        preset_corner_record(),
    ] {
        let layout = layout_plat(&plat).unwrap();
        let dxf = export_plat_dxf(&plat).unwrap();
        let pairs = parse_pairs(&dxf);
        let entities = split_entities(&pairs, "ENTITIES");

        let vps: Vec<_> = entities
            .iter()
            .filter(|e| e[0].1 == "VIEWPORT" && first_str(e, 67) == Some("1"))
            .collect();
        assert_eq!(vps.len(), 2, "Paper Space must contain overview + scaled model viewport");

        let vp1 = vps.iter().find(|e| first_str(e, 69) == Some("1")).unwrap();
        assert!((first_f64(vp1, 40) - plat.sheet.width_in()).abs() < 1e-4);
        assert!((first_f64(vp1, 41) - plat.sheet.height_in()).abs() < 1e-4);

        let vp2 = vps.iter().find(|e| first_str(e, 69) == Some("2")).unwrap();
        let vp_h = first_f64(vp2, 41);
        let view_h = first_f64(vp2, 45);
        assert!(
            (view_h / vp_h - layout.scale_units_per_inch).abs() < 1e-4,
            "Paper Space viewport scale mismatch"
        );
    }
}

#[test]
fn dxf_sections_tables_lineweights_and_bylayer_discipline() {
    for (std_id, nplt_name) in [
        (CadStandardId::NcsV6, "V-ANNO-NPLT"),
        (CadStandardId::CaltransCadd, "SH-NPLT"),
        (CadStandardId::Civil3dSurvey, "DEFPOINTS"),
    ] {
        let mut plat = preset_record_of_survey("sonoma_ca");
        plat.cad_standard = std_id;
        plat.units = CadUnits::UsSurveyFeet;
        let layout = layout_plat(&plat).unwrap();
        let dxf = export_plat_dxf(&plat).unwrap();
        let pairs = parse_pairs(&dxf);

        // Exact section order.
        let mut sections = Vec::new();
        for i in 0..pairs.len() {
            if pairs[i].code == 0 && pairs[i].val == "SECTION" {
                sections.push(pairs[i + 1].val.as_str());
            }
        }
        assert_eq!(sections, ["HEADER", "CLASSES", "TABLES", "BLOCKS", "ENTITIES", "OBJECTS"]);
        assert_eq!((pairs.last().unwrap().code, pairs.last().unwrap().val.as_str()), (0, "EOF"));

        // Exact 9-table order.
        let tables = split_entities(&pairs, "TABLES");
        let tbl_order: Vec<&str> = tables
            .iter()
            .filter(|e| e[0].1 == "TABLE")
            .map(|e| first_str(e, 2).unwrap())
            .collect();
        assert_eq!(
            tbl_order,
            ["VPORT", "LTYPE", "LAYER", "STYLE", "VIEW", "UCS", "APPID", "DIMSTYLE", "BLOCK_RECORD"]
        );

        // Header checks.
        let header = split_entities(&pairs, "HEADER");
        let flat_h = &header[0];
        let hval = |var: &str| -> String {
            let pos = flat_h.iter().position(|(c, v)| *c == 9 && v == var).unwrap();
            flat_h[pos + 1].1.clone()
        };
        assert_eq!(hval("$LUNITS"), "2");
        assert_eq!(hval("$AUNITS"), "4");
        assert_eq!(hval("$ANGDIR"), "0");
        assert_eq!(hval("$PSLTSCALE"), "1");
        assert_eq!(hval("$LWDISPLAY"), "1");
        assert!((hval("$ANGBASE").parse::<f64>().unwrap()).abs() < 1e-9);
        assert!((hval("$LTSCALE").parse::<f64>().unwrap() - layout.scale_units_per_inch).abs() < 1e-5);

        // Legal AutoCAD lineweight enum and non-plot layer 290=0.
        let mut saw_nplt = false;
        for rec in tables.iter().filter(|e| e[0].1 == "LAYER") {
            let lw: i16 = first_str(rec, 370).unwrap().parse().unwrap();
            assert!(VALID_LINEWEIGHTS.contains(&lw), "illegal DXF lineweight {lw}");
            let name = first_str(rec, 2).unwrap();
            let plot = first_str(rec, 290).unwrap();
            if name == nplt_name {
                assert_eq!(plot, "0", "{name} must be non-plotting");
                saw_nplt = true;
            }
        }
        assert!(saw_nplt, "missing non-plot layer {nplt_name}");

        // ByLayer discipline: zero entities hardcode color 62 or lineweight 370.
        for ent in split_entities(&pairs, "ENTITIES") {
            assert!(first_str(&ent, 62).is_none(), "entity {} hardcodes ACI color", ent[0].1);
            assert!(first_str(&ent, 370).is_none(), "entity {} hardcodes lineweight", ent[0].1);
        }
    }
}

#[test]
fn verify_dxf_ac1015_rejects_injected_faults() {
    let plat = preset_record_of_survey("sonoma_ca");
    let valid = export_plat_dxf(&plat).unwrap();
    assert!(verify_dxf_ac1015(&valid).is_ok());

    // 1. Dangling 330 owner pointer.
    let bad_ptr = valid.replacen("330\n1\n", "330\nDEAD\n", 1);
    assert_ne!(bad_ptr, valid);
    assert!(verify_dxf_ac1015(&bad_ptr).is_err());

    // 2. Duplicate handle 5.
    let dup_handle = valid.replacen("  5\n2\n", "  5\n1\n", 1);
    assert_ne!(dup_handle, valid);
    assert!(verify_dxf_ac1015(&dup_handle).is_err());

    // 3. Handle >= $HANDSEED.
    let bad_seed = valid.replacen("$HANDSEED\n  5\n", "$HANDSEED\n  5\n1\n", 1);
    assert_ne!(bad_seed, valid);
    assert!(verify_dxf_ac1015(&bad_seed).is_err());

    // 4. Undeclared layer on entity.
    let bad_layer = valid.replacen("  8\nV-CTRL-HVPT\n", "  8\nGHOST-LAYER\n", 1);
    assert_ne!(bad_layer, valid);
    assert!(verify_dxf_ac1015(&bad_layer).is_err());

    // 5. Undeclared INSERT block name.
    let bad_block = valid.replacen(
        "AcDbBlockReference\n  2\nSURV_CTRL_TRI\n",
        "AcDbBlockReference\n  2\nNO_SUCH_BLOCK\n",
        1,
    );
    assert_ne!(bad_block, valid);
    assert!(verify_dxf_ac1015(&bad_block).is_err());
}
