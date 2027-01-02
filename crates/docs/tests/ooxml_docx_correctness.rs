//! Independent ZIP/DEFLATE/CRC32, OOXML relationship graph, PNG DrawingML,
//! XML escaping, and PDF MediaBox correctness tests.
#![allow(clippy::unwrap_used)]

use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::ZlibEncoder;
use landsurvey_docs::zip_store::crc32_ieee;
use landsurvey_docs::{
    ChartSpec, ReportBlock, export_report_docx, export_report_markdown, find_headless_browser,
    preset_geodetic_report, preset_record_of_survey, render_html_to_pdf, render_plat_html,
    render_report_html, render_report_pdf_two_pass,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};

fn read_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn read_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// Independent ZIP reader that walks EOCD -> Central Directory -> Local Headers,
/// decompresses DEFLATE entries, and verifies CRC32 + raw length for every entry.
fn unpack_and_verify_zip(zip: &[u8]) -> BTreeMap<String, Vec<u8>> {
    assert!(zip.len() >= 22);
    let eocd = (0..=zip.len() - 22)
        .rev()
        .find(|&i| read_u32(zip, i) == 0x0605_4B50)
        .unwrap();
    let count = usize::from(read_u16(zip, eocd + 10));
    let mut cd = read_u32(zip, eocd + 16) as usize;
    let mut entries = BTreeMap::new();

    for _ in 0..count {
        assert_eq!(read_u32(zip, cd), 0x0201_4B50, "bad central directory sig");
        let method = read_u16(zip, cd + 10);
        let crc_exp = read_u32(zip, cd + 16);
        let comp_len = read_u32(zip, cd + 20) as usize;
        let raw_len = read_u32(zip, cd + 24) as usize;
        let name_len = usize::from(read_u16(zip, cd + 28));
        let extra_len = usize::from(read_u16(zip, cd + 30));
        let comm_len = usize::from(read_u16(zip, cd + 32));
        let lfh = read_u32(zip, cd + 42) as usize;
        let name = std::str::from_utf8(&zip[cd + 46..cd + 46 + name_len]).unwrap().to_owned();
        cd += 46 + name_len + extra_len + comm_len;

        assert_eq!(read_u32(zip, lfh), 0x0403_4B50, "bad local header sig for {name}");
        let lh_name_len = usize::from(read_u16(zip, lfh + 26));
        let lh_extra_len = usize::from(read_u16(zip, lfh + 28));
        let data_start = lfh + 30 + lh_name_len + lh_extra_len;
        let comp = &zip[data_start..data_start + comp_len];
        let raw = match method {
            0 => comp.to_vec(),
            8 => {
                let mut dec = DeflateDecoder::new(comp);
                let mut out = Vec::new();
                dec.read_to_end(&mut out).unwrap();
                out
            }
            other => {
                assert!(matches!(other, 0 | 8), "unexpected compression method {other} for {name}");
                Vec::new()
            }
        };
        assert_eq!(raw.len(), raw_len, "raw length mismatch for {name}");
        assert_eq!(crc32_ieee(&raw), crc_exp, "CRC32 mismatch for {name}");
        entries.insert(name, raw);
    }
    entries
}

fn build_test_png(width: u32, height: u32) -> Vec<u8> {
    let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let write_chunk = |out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(data);
        let mut crc_buf = Vec::with_capacity(4 + data.len());
        crc_buf.extend_from_slice(tag);
        crc_buf.extend_from_slice(data);
        out.extend_from_slice(&crc32_ieee(&crc_buf).to_be_bytes());
    };
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
    write_chunk(&mut png, b"IHDR", &ihdr);

    let mut raw = Vec::new();
    for _ in 0..height {
        raw.push(0);
        raw.extend(std::iter::repeat_n(0x40u8, (width * 3) as usize));
    }
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&raw).unwrap();
    write_chunk(&mut png, b"IDAT", &enc.finish().unwrap());
    write_chunk(&mut png, b"IEND", &[]);
    png
}

#[test]
fn docx_passes_zip_crc_relationship_graph_and_png_embedding() {
    let png = build_test_png(16, 8);
    let tmp = std::env::temp_dir().join(format!("landsurvey-png-test-{}.png", std::process::id()));
    std::fs::write(&tmp, &png).unwrap();

    let mut rep = preset_geodetic_report();
    rep.sections[0].blocks.push(ReportBlock::Chart(ChartSpec {
        chart_type: "residual_bars".to_owned(),
        caption: "Figure 1-1. Embedded PNG Test".to_owned(),
        unit: "mm".to_owned(),
        bars: Vec::new(),
        thresholds: Vec::new(),
        nodes: Vec::new(),
        edges: Vec::new(),
        png_path: Some(tmp.to_string_lossy().into_owned()),
    }));

    let docx = export_report_docx(&rep).unwrap();
    let _ = std::fs::remove_file(&tmp);
    let parts = unpack_and_verify_zip(&docx);

    // Every required OOXML part is present and CRC-verified.
    for req in [
        "[Content_Types].xml",
        "_rels/.rels",
        "docProps/core.xml",
        "word/_rels/document.xml.rels",
        "word/styles.xml",
        "word/settings.xml",
        "word/header1.xml",
        "word/footer1.xml",
        "word/document.xml",
        "word/media/image1.png",
    ] {
        assert!(parts.contains_key(req), "missing OOXML part {req}");
    }
    assert_eq!(parts["word/media/image1.png"], png, "embedded PNG bytes must match identically");

    let ct = std::str::from_utf8(&parts["[Content_Types].xml"]).unwrap();
    assert!(ct.contains("Extension=\"png\" ContentType=\"image/png\""));
    for part in ["/word/document.xml", "/word/styles.xml", "/word/header1.xml", "/word/footer1.xml"] {
        assert!(ct.contains(part), "[Content_Types].xml missing {part}");
    }

    let doc_rels = std::str::from_utf8(&parts["word/_rels/document.xml.rels"]).unwrap();
    assert!(doc_rels.contains("Id=\"rIdImg1\"") && doc_rels.contains("Target=\"media/image1.png\""));

    let doc_xml = std::str::from_utf8(&parts["word/document.xml"]).unwrap();
    assert!(doc_xml.contains("<wp:extent cx=\"5943600\" cy=\"2971800\"/>"), "exact 2:1 PNG aspect ratio");
    assert!(doc_xml.contains("r:embed=\"rIdImg1\""));
    assert!(doc_xml.contains("<w:tblHeader/>"));

    let ftr_xml = std::str::from_utf8(&parts["word/footer1.xml"]).unwrap();
    assert!(ftr_xml.contains("w:instr=\"PAGE\"") && ftr_xml.contains("w:instr=\"NUMPAGES\""));
}

#[test]
fn special_xml_and_unicode_characters_escape_cleanly_everywhere() {
    let mut rep = preset_geodetic_report();
    rep.sections[0].blocks.push(ReportBlock::Paragraph {
        text: "A & B < C > D \"quoted\" 'apos' — 38°27'10\" §8763 ±0.02'".to_owned(),
    });
    let html = render_report_html(&rep, None).unwrap();
    assert!(html.contains("A &amp; B &lt; C &gt; D"));
    assert!(html.contains("38°27'10\" §8763 ±0.02'"));

    let md = export_report_markdown(&rep);
    assert!(md.contains("A & B < C > D \"quoted\" 'apos' — 38°27'10\" §8763 ±0.02'"));

    let parts = unpack_and_verify_zip(&export_report_docx(&rep).unwrap());
    let doc_xml = std::str::from_utf8(&parts["word/document.xml"]).unwrap();
    assert!(doc_xml.contains("A &amp; B &lt; C &gt; D"));
    assert!(doc_xml.contains("38°27'10\" §8763 ±0.02'"));
}

#[test]
fn pdf_outputs_have_exact_physical_mediabox_when_browser_available() {
    if find_headless_browser().is_none() {
        return;
    }
    let tmp = std::env::temp_dir().join(format!("landsurvey-pdf-verify-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();

    let plat_pdf = tmp.join("ros.pdf");
    render_html_to_pdf(&render_plat_html(&preset_record_of_survey("sonoma_ca")).unwrap(), &plat_pdf).unwrap();
    let plat_bytes = std::fs::read(&plat_pdf).unwrap();
    assert!(plat_bytes.starts_with(b"%PDF-"));
    assert!(plat_bytes.windows(5).any(|w| w == b"%%EOF"));
    let plat_ascii = String::from_utf8_lossy(&plat_bytes);
    assert!(plat_ascii.contains("/MediaBox [0 0 1872 1296]"), "expected 26x18 in (1872x1296 pt) MediaBox");

    let rep_pdf = tmp.join("rep.pdf");
    render_report_pdf_two_pass(&preset_geodetic_report(), &rep_pdf).unwrap();
    let rep_bytes = std::fs::read(&rep_pdf).unwrap();
    let rep_ascii = String::from_utf8_lossy(&rep_bytes);
    assert!(rep_ascii.contains("/MediaBox [0 0 612 792]"), "expected 8.5x11 in (612x792 pt) MediaBox");

    let _ = std::fs::remove_dir_all(&tmp);
}
