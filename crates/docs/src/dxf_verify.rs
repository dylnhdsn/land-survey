//! Structural AC1015 DXF auditor verifying handles, pointers, layers, linetypes, and blocks.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Summary metrics emitted when `verify_dxf_ac1015` succeeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DxfAuditSummary {
    /// DXF version string (expected `"AC1015"`).
    pub acad_ver: String,
    /// Drawing `$INSUNITS` code (`21` = US Survey Feet, `6` = Meters, `2` = International Feet).
    pub insunits: i32,
    /// Drawing `$AUNITS` code (`4` = Surveyor's Units).
    pub aunits: i32,
    /// Number of declared layers.
    pub layer_count: usize,
    /// Number of declared linetypes.
    pub linetype_count: usize,
    /// Number of unique handles parsed.
    pub handle_count: usize,
    /// Number of dangling pointer references detected (must be `0`).
    pub dangling_pointers: usize,
}

/// Parses and structurally validates an AC1015 DXF string against AutoCAD audit rules.
pub fn verify_dxf_ac1015(dxf: &str) -> Result<DxfAuditSummary> {
    let lines: Vec<&str> = dxf.lines().collect();
    if lines.len() < 4 || !lines.len().is_multiple_of(2) {
        return Err(Error::new("DXF line count must be an even number of group-code pairs"));
    }
    let mut acad_ver = String::new();
    let mut insunits = 0i32;
    let mut aunits = 0i32;
    let mut handseed: Option<u64> = None;
    let mut section = String::new();
    let mut active_table = String::new();
    let mut active_entity = String::new();
    let mut handles = BTreeSet::new();
    let mut ptrs: Vec<(i32, String)> = Vec::new();
    let mut layers = BTreeSet::new();
    let mut ltypes = BTreeSet::new();
    let mut blocks = BTreeSet::new();
    let mut used_layers = Vec::new();
    let mut used_ltypes = Vec::new();
    let mut used_blocks = Vec::new();
    let mut last_var = String::new();

    let mut i = 0usize;
    while i + 1 < lines.len() {
        let code_str = lines.get(i).map(|s| s.trim()).unwrap_or("");
        let val = lines.get(i + 1).map(|s| s.trim()).unwrap_or("");
        let code: i32 = code_str
            .parse()
            .map_err(|_| Error::new(format!("invalid DXF group code '{code_str}' at line {}", i + 1)))?;
        i += 2;

        if code == 0 {
            active_entity = val.to_owned();
            if val == "ENDSEC" {
                section.clear();
                active_table.clear();
            } else if val == "ENDTAB" {
                active_table.clear();
            }
            continue;
        }
        if section.is_empty() && code == 2 {
            section = val.to_owned();
            continue;
        }
        match section.as_str() {
            "HEADER" => {
                if code == 9 {
                    last_var = val.to_owned();
                } else if last_var == "$ACADVER" && code == 1 {
                    acad_ver = val.to_owned();
                } else if last_var == "$INSUNITS" && code == 70 {
                    insunits = val.parse().unwrap_or(0);
                } else if last_var == "$AUNITS" && code == 70 {
                    aunits = val.parse().unwrap_or(0);
                } else if last_var == "$HANDSEED" && code == 5 {
                    handseed = match u64::from_str_radix(val, 16) {
                        Ok(v) => Some(v),
                        Err(_) => return Err(Error::new(format!("invalid hex $HANDSEED '{val}'"))),
                    };
                }
            }
            "TABLES" => {
                if active_entity == "TABLE" && code == 2 {
                    active_table = val.to_owned();
                } else if code == 5 || (code == 105 && active_entity != "TABLE") {
                    insert_handle(&mut handles, val)?;
                } else if matches!(code, 330 | 340 | 350 | 390) && val != "0" {
                    ptrs.push((code, val.to_owned()));
                } else if active_table == "LAYER" && active_entity == "LAYER" {
                    if code == 2 {
                        layers.insert(val.to_owned());
                    } else if code == 6 {
                        used_ltypes.push(val.to_owned());
                    }
                } else if active_table == "LTYPE" && active_entity == "LTYPE" && code == 2 {
                    ltypes.insert(val.to_owned());
                }
            }
            "BLOCKS" => {
                if code == 5 {
                    insert_handle(&mut handles, val)?;
                } else if matches!(code, 330 | 340 | 350 | 390) && val != "0" {
                    ptrs.push((code, val.to_owned()));
                } else if active_entity == "BLOCK" && code == 2 {
                    blocks.insert(val.to_owned());
                }
            }
            "ENTITIES" => {
                if code == 5 {
                    insert_handle(&mut handles, val)?;
                } else if matches!(code, 330 | 340 | 350 | 390) && val != "0" {
                    ptrs.push((code, val.to_owned()));
                } else if code == 8 {
                    used_layers.push(val.to_owned());
                } else if active_entity == "INSERT" && code == 2 {
                    used_blocks.push(val.to_owned());
                }
            }
            "OBJECTS" => {
                if code == 5 {
                    insert_handle(&mut handles, val)?;
                } else if matches!(code, 330 | 340 | 350 | 390) && val != "0" {
                    ptrs.push((code, val.to_owned()));
                }
            }
            _ => {}
        }
    }

    if acad_ver != "AC1015" {
        return Err(Error::new(format!("expected AC1015 DXF version, got '{acad_ver}'")));
    }
    let seed = handseed.ok_or_else(|| Error::new("missing or invalid $HANDSEED"))?;
    for h in &handles {
        let num = u64::from_str_radix(h, 16)
            .map_err(|_| Error::new(format!("non-hex DXF handle '{h}'")))?;
        if num >= seed {
            return Err(Error::new(format!("DXF handle '{h}' >= $HANDSEED '{seed:X}'")));
        }
    }
    for (code, target) in &ptrs {
        if !handles.contains(target) {
            return Err(Error::new(format!("dangling DXF pointer ({code} -> {target})")));
        }
    }
    let dangling = 0usize;
    for lyr in &used_layers {
        if !layers.contains(lyr) {
            return Err(Error::new(format!("entity references undeclared layer '{lyr}'")));
        }
    }
    for lt in &used_ltypes {
        if !ltypes.contains(lt) {
            return Err(Error::new(format!("layer references undeclared linetype '{lt}'")));
        }
    }
    for blk in &used_blocks {
        if !blocks.contains(blk) {
            return Err(Error::new(format!("INSERT references undeclared block '{blk}'")));
        }
    }
    Ok(DxfAuditSummary {
        acad_ver,
        insunits,
        aunits,
        layer_count: layers.len(),
        linetype_count: ltypes.len(),
        handle_count: handles.len(),
        dangling_pointers: dangling,
    })
}

fn insert_handle(handles: &mut BTreeSet<String>, h: &str) -> Result<()> {
    if !handles.insert(h.to_owned()) {
        return Err(Error::new(format!("duplicate DXF handle '{h}'")));
    }
    Ok(())
}
