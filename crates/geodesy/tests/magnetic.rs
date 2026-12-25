//! Magnetic declination (math/01-geodesy.md, G.4) against the published values of WMM2025.
//!
//! The coefficients are not in the repository: set `LANDSURVEY_WMM` to the file `WMM.COF` of WMM2025.
//! Without it the tests of published values print `SKIPPED`; the vector of Example 3 needs no file.
#![allow(clippy::unwrap_used)]

use landsurvey_core::DecimalYear;
use landsurvey_geodesy::magnetic::{MagneticField, MagneticModel, read_wmm};

const HEAD: &str = "    2025.0            WMM-2025     11/13/2024\r\n";
const NINES: &str = "999999999999999999999999999999999999999999999999\r\n";
const ROWS: &str = "  1  0  -29351.8       0.0       12.0        0.0\r\n  1  1   -1410.8    4545.4        9.7      -21.5\r\n";

fn model() -> Option<MagneticModel> {
    let bytes = std::env::var_os("LANDSURVEY_WMM").and_then(|path| std::fs::read(path).ok());
    let Some(bytes) = bytes else {
        println!("SKIPPED: set LANDSURVEY_WMM to the file WMM.COF of WMM2025");
        return None;
    };
    let model = read_wmm(&bytes).unwrap();
    assert_eq!((model.name.as_str(), model.degree), ("WMM-2025", 12));
    Some(model)
}

fn field(model: &MagneticModel, date: f64, height_m: f64, latitude: f64, longitude: f64) -> MagneticField {
    model.field(latitude, longitude, height_m, DecimalYear::new(date).unwrap()).unwrap()
}

fn near(found: f64, published: f64, within: f64) {
    assert!((found - published).abs() < within * 1.000_001, "{found} against {published}");
}

/// Tables 3a and 3b of the report of WMM2025.
#[test]
fn the_worked_example_of_the_report() {
    let Some(model) = model() else { return };
    let found = field(&model, 2027.5, 100_000.0, -80.0, 240.0);
    let vector = [5_983.976_049_651_8, 14_760.135_975_786_8, -49_317.670_615_425_5];
    let change = [30.555_353_353_0, -8.049_422_899_5, 89.217_406_938_2];
    for axis in 0..3 {
        // The report prints 1e-10 nT; double numbers of this size carry 1e-11.
        near(found.north_east_down_nt[axis], vector[axis], 1e-9);
        near(found.change_nt_per_year[axis], change[axis], 1e-9);
    }
    near(found.horizontal_nt(), 15_927.007_986_013_0, 1e-9);
    near(found.total_nt(), 51_825.690_717_231_4, 1e-9);
    near(found.declination().unwrap().east_positive().radians(), 1.185_630_840_7, 0.5e-10);
    near(found.inclination().radians(), -1.258_422_154_1, 0.5e-10);
    near(found.declination_change_per_year().radians(), -0.001_967_791_0, 0.5e-10);
    near(found.inclination_change_per_year().radians(), 0.000_602_866_3, 0.5e-10);
}

/// The list of test values of WMM2025: X, Y, Z in nT, D and its yearly change in degrees.
#[test]
fn the_published_test_values() {
    let Some(model) = model() else { return };
    let rows = [
        (2025.0, 80.0, 0.0, [6521.6, 145.9, 54791.5, 1.28, 0.52]),
        (2025.0, 0.0, 120.0, [39677.8, -109.6, -10580.2, -0.16, -0.03]),
        (2025.0, -80.0, 240.0, [6117.5, 15751.9, -52022.5, 68.78, -0.12]),
        (2027.5, 80.0, 0.0, [6500.8, 294.5, 54869.4, 2.59, 0.53]),
        (2027.5, 0.0, 120.0, [39701.6, -167.4, -10381.8, -0.24, -0.03]),
        (2027.5, -80.0, 240.0, [6200.7, 15730.3, -51783.7, 68.49, -0.12]),
    ];
    for (date, latitude, longitude, [x, y, z, declination, change]) in rows {
        let found = field(&model, date, 0.0, latitude, longitude);
        for (value, published) in found.north_east_down_nt.iter().zip([x, y, z]) {
            near(*value, published, 0.05);
        }
        near(found.declination().unwrap().east_positive().degrees(), declination, 0.005);
        near(found.declination_change_per_year().degrees(), change, 0.005);
    }
    // Example 4, derived in the document: 40° N 105° W.
    let found = field(&model, 2025.0, 1600.0, 40.0, -105.0);
    near(found.declination().unwrap().east_positive().degrees(), 7.664, 0.0005);
    near(found.declination_sigma().degrees(), 0.37, 0.005);
    assert!(!found.needs_caution());
}

#[test]
fn a_file_or_place_outside_the_model_is_refused() {
    let read = |text: &str| read_wmm(text.as_bytes());
    let whole = format!("{HEAD}{ROWS}{NINES}{NINES}");
    let small = read(&whole).unwrap();
    assert_eq!((small.degree, small.epoch, small.released.as_str()), (1, 2025.0, "11/13/2024"));
    assert_eq!(small.sha256.len(), 64);
    // The page of NCEI writes the end of a line the other way round.
    assert_eq!(read(&whole.replace("\r\n", "\n\r")).unwrap().degree, 1);
    let refused = |text: String| {
        let error = read(&text).unwrap_err();
        assert_eq!(error.name(), "unreadable-grid");
        error.to_string()
    };
    assert!(refused(format!("{HEAD}{ROWS}")).contains("cut off"));
    assert!(refused(whole.replace("  1  1 ", "  2  1 ")).contains("degree 1 and order 1"));
    assert!(refused(whole.replace("    4545.4", "          ")).contains("six numbers"));
    assert!(refused(whole.replace("4545.4", "4545.x")).contains("six numbers"));
    assert!(refused(whole.replace("    2025.0  ", "  ")).contains("first line"));
    assert!(refused(format!("{HEAD}{NINES}")).contains("cut off"));
    let one_row: String = ROWS.lines().take(1).map(|line| format!("{line}\n")).collect();
    assert!(refused(format!("{HEAD}{one_row}{NINES}")).contains("cut off"));

    let ask = |latitude: f64, height: f64, date: f64| {
        small.field(latitude, 0.0, height, DecimalYear::new(date).unwrap()).map_err(|error| error.name())
    };
    assert_eq!(ask(40.0, 0.0, 2024.9), Err("outside-method"));
    assert_eq!(ask(40.0, 0.0, 2030.1), Err("outside-method"));
    assert_eq!(ask(40.0, 900_000.0, 2026.0), Err("outside-method"));
    assert_eq!(ask(90.0, 0.0, 2026.0), Err("undefined"));
    assert!(ask(40.0, 0.0, 2030.0).is_ok());
    // Where the level field is weak, there is no declination.
    let weak = MagneticField { north_east_down_nt: [1000.0, 1000.0, 5e4], change_nt_per_year: [0.0; 3] };
    assert_eq!(weak.declination().map_err(|error| error.name()), Err("undefined"));
}
