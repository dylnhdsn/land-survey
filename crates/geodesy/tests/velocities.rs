//! Motion between epochs (math/01-geodesy.md, D.6): the velocity model HTDP and the earthquakes.
//!
//! Small files made here show the reader. The published examples need the real files of NGS, which
//! are not in the repository: set `LANDSURVEY_HTDP` to a folder with `initvl.f`, `initbd.f` and the
//! station files `p225_20.coord.txt` and so on. What is absent prints `SKIPPED`.
#![allow(clippy::unwrap_used)]

use landsurvey_core::{Component, Confidence, Covariance, DecimalYear, Ecef, Geodetic, Length};
use landsurvey_geodesy::earthquakes::{self, EarthquakeShifts};
use landsurvey_geodesy::horizon::rotation_to_enu;
use landsurvey_geodesy::path::{Motion, transform, transform_with};
use landsurvey_geodesy::velocity_model::{VelocityModel, VelocitySigma, read_htdp};
use landsurvey_geodesy::{Ellipsoid, SurfacePoint, frames};
use std::fmt::Write as _;
use std::path::PathBuf;

fn year(value: f64) -> DecimalYear {
    DecimalYear::new(value).unwrap()
}

fn at(latitude: f64, longitude: f64, height: f64, frame: &str, epoch: f64) -> Ecef {
    let place = SurfacePoint::from_degrees(latitude, longitude).unwrap();
    let frame = frames::find(frame).unwrap().at(year(epoch));
    let height = Some(Length::from_metres(height));
    Ellipsoid::GRS_80.to_ecef(&Geodetic::new(place.latitude, place.longitude, height, frame)).unwrap()
}

fn back(position: &Ecef) -> [f64; 3] {
    let place = Ellipsoid::GRS_80.to_geodetic(position).unwrap();
    [
        place.latitude.north_positive().degrees(),
        place.longitude.east_positive().degrees(),
        place.ellipsoidal_height.unwrap().metres(),
    ]
}

/// East, north, up of a vector at a place.
fn local(position: &Ecef, xyz: [f64; 3]) -> [f64; 3] {
    let place = Ellipsoid::GRS_80.to_geodetic(position).unwrap();
    rotation_to_enu(place.latitude, place.longitude).times(xyz)
}

/// Two grids of our own in the form of HTDP: a fine one of 3 × 3 nodes inside a coarse one, whose
/// region is an L. North is 10 + row + 0.1 column in the first and 50 in the second; east is −20.
fn small_files() -> (String, String) {
    let mut grids = String::from("      BLOCK DATA INITVL\n      IMPLICIT DOUBLE PRECISION (A-H, O-Z)\n");
    let shapes = [(240.0, 241.0, 35.0, 36.0, 2, 2, 0), (238.0, 244.0, 33.0, 39.0, 3, 3, 27)];
    for (number, (west, east, south, north, across, along, base)) in (1..).zip(shapes) {
        write!(
            grids,
            "      DATA GRDLX({number}) / {west} /,\n     *     GRDUX({number}) / {east} /,\n     *     GRDLY({number}) / {south} /,\n     *     GRDUY({number}) / {north} /,\n     *     ICNTX({number}) / {across} /,\n     *     ICNTY({number}) / {along} /,\n     *     NBASE({number}) / {base} /\n"
        )
        .unwrap();
        for row in 0..=along {
            for column in 0..=across {
                let first = base + 3 * (row * (across + 1) + column) + 1;
                let speed = if number == 1 { 10.0 + f64::from(row) + 0.1 * f64::from(column) } else { 50.0 };
                writeln!(
                    grids,
                    "      DATA B({first}), B({}), B({}) / {speed}, -20.0, 0.0 /",
                    first + 1,
                    first + 2
                )
                .unwrap();
            }
        }
    }
    grids.push_str("      END\n");
    let mut limits = String::from("      BLOCK DATA INITBD\n\n* A comment.\n");
    let corners = [
        (35, 241),
        (36, 241),
        (36, 240),
        (35, 240), // the first grid
        (33, 238),
        (39, 238),
        (39, 241),
        (37, 241),
        (37, 244),
        (33, 244), // an L in the second
    ];
    for (number, (latitude, longitude)) in (1..).zip(corners) {
        writeln!(limits, "      DATA  X({number}), Y({number}) / {latitude}.0, {longitude}.0/  !a corner")
            .unwrap();
    }
    limits.push_str("      DATA\n     * NPOINT(1) / 1/,  !first\n     * NPOINT(2) / 5/,\n     * NPOINT(3) / 11/\n      END\n");
    (grids, limits)
}

fn small_model() -> VelocityModel {
    let (grids, limits) = small_files();
    read_htdp(grids.as_bytes(), limits.as_bytes()).unwrap()
}

#[test]
fn the_first_region_that_holds_the_place_gives_the_velocity() {
    let model = small_model();
    let ask = |latitude: f64, longitude: f64| {
        model.velocity_at(&at(latitude, longitude, 0.0, "ITRF2008", 2010.0), None)
    };
    // Between the nodes of the first grid: row 0.5, column 1.5 of steps of 0.5°.
    let found = ask(35.25, -119.25).unwrap();
    let [east, north, up] = found.enu_m_per_year.map(|metres| metres * 1000.0);
    assert!((north - 10.65).abs() < 1e-6 && (east + 20.0).abs() < 1e-6 && up == 0.0, "{north} {east} {up}");
    assert!(found.region.starts_with('1'));
    let second = ask(34.0, -118.0).unwrap();
    assert!((second.enu_m_per_year[1] - 0.05).abs() < 1e-9 && second.region.starts_with('2'));
    // On the common edge the first one counts; in the missing corner of the L nobody answers.
    assert!(ask(35.0, -119.5).unwrap().region.starts_with('1'));
    assert_eq!(ask(38.0, -117.0).unwrap_err().name(), "outside-the-model");
    assert_eq!(ask(10.0, 100.0).unwrap_err().name(), "outside-the-model");
    // Not the files of NGS: no version is claimed, and the hash of the file is there.
    assert!(model.version.is_none() && model.title().contains("not known"));
    assert!(model.files.iter().all(|file| file.sha256.len() == 64));
    assert!(found.in_frame_of_position.source.contains(&model.files[0].sha256));
}

#[test]
fn files_of_another_form_are_refused() {
    let (grids, limits) = small_files();
    let refused = |grids: &str, limits: &str| {
        let error = read_htdp(grids.as_bytes(), limits.as_bytes()).unwrap_err();
        assert_eq!(error.name(), "unreadable-grid");
        error.to_string()
    };
    assert!(refused(&limits, &limits).contains("BLOCK DATA INITVL"));
    assert!(refused(grids.trim_end().trim_end_matches("END"), &limits).contains("cut off"));
    let other = grids.replacen("      DATA B(1)", "      B(1) = 3\n      DATA B(1)", 1);
    assert!(refused(&other, &limits).contains("unknown form at line"));
    let repeated = grids.replacen(
        "DATA B(4), B(5), B(6) / 10.1, -20.0, 0.0 /",
        "DATA B(4), B(5), B(6) / 2*10.1, 0.0 /",
        1,
    );
    assert!(refused(&repeated, &limits).contains("unknown form at line"));
    let twice = grids.replacen("DATA B(4),", "DATA B(1),", 1);
    assert!(refused(&twice, &limits).contains("unknown form"));
    let lost: Vec<&str> = grids.lines().filter(|line| !line.contains("DATA B(4),")).collect();
    assert!(refused(&lost.join("\n"), &limits).contains("no number for B(4)"));
    let more =
        grids.replace("      END\n", "      DATA B(900), B(901), B(902) / 1.0, 1.0, 1.0 /\n      END\n");
    assert!(refused(&more, &limits).contains("more velocities than nodes"));
    let fast = grids.replacen("/ 10.1, -20.0", "/ 1010.1, -20.0", 1);
    assert!(refused(&fast, &limits).contains("no velocity"));
    assert!(refused(&grids, &limits.replacen("/ 35.0, 241.0/", "/ 55.0, 241.0/", 1)).contains("do not fit"));
}

#[test]
fn the_covariance_takes_the_stated_sigma_of_the_velocity() {
    let model = small_model();
    let start = at(34.0, -118.0, 100.0, "NAD 83(2011)", 2012.0);
    let covariance =
        Covariance::from_deviations(&Component::ECEF, &[0.003; 3], Confidence::OneSigma, None).unwrap();
    let sigma = VelocitySigma { enu_m_per_year: [0.001; 3], source: "assumed for this test".to_owned() };
    let go = |sigma: Option<&VelocitySigma>| {
        let velocity = model.velocity_at(&start, sigma).unwrap();
        let motion = velocity.motion();
        transform(&start, Some(&covariance), "NAD 83(2011)", year(2016.0), Some(&motion)).unwrap()
    };
    // 3 mm and 4 years of 1 mm a year: 5 mm along every axis.
    let with = go(Some(&sigma));
    for axis in &Component::ECEF {
        let found = with.covariance.as_ref().unwrap().one_sigma(axis).unwrap();
        assert!((found - 0.005).abs() < 1e-12, "{found}");
    }
    assert!(with.steps[0].source.contains("assumed for this test"));
    let without = go(None);
    assert!(without.steps[0].source.contains("no uncertainty stated"));
    assert!(without.warnings.iter().any(|line| line.contains("does not hold the error of the velocity")));
}

#[test]
fn the_list_of_earthquakes_is_whole() {
    let list = earthquakes::all().unwrap();
    assert_eq!(list.len(), 32);
    let of = |region: &str| list.iter().filter(|one| one.region == region).count();
    assert_eq!([of("California"), of("Alaska"), of("Mexico")], [27, 4, 1]);
    for one in &list {
        assert!(one.first_day.mjd() <= one.last_day.mjd() && one.longitude_deg < -110.0);
        assert!((1e5..=2e6).contains(&one.radius_m), "{}", one.name);
    }
    assert!(list.windows(2).all(|two| two[0].last_day.mjd() <= two[1].last_day.mjd()));
}

/// The four cases: refused, accepted, none in reach, beyond the end of the list.
#[test]
fn an_earthquake_between_the_epochs_is_never_hidden() {
    let model = small_model();
    let go = |latitude: f64, longitude: f64, from: f64, to: f64, shifts: EarthquakeShifts| {
        let start = at(latitude, longitude, 0.0, "NAD 83(2011)", from);
        let motion = model.velocity_at(&start, None).unwrap().motion();
        transform_with(&start, None, "NAD 83(2011)", year(to), Some(&motion), shifts)
    };
    let (latitude, longitude) = (35.0 + 43.6 / 60.0, -(117.0 + 34.0 / 60.0 + 31.0 / 3600.0));
    let refused = go(latitude, longitude, 2012.0, 2020.0, EarthquakeShifts::Refuse).unwrap_err();
    assert_eq!(refused.name(), "earthquakes-between");
    let text = refused.to_string();
    assert!(text.contains("2019-07-06 Ridgecrest (magnitude 6.4, 7.1, California"), "{text}");
    // Backwards it is the same.
    assert!(go(latitude, longitude, 2020.0, 2012.0, EarthquakeShifts::Refuse).is_err());

    let accepted = go(latitude, longitude, 2012.0, 2020.0, EarthquakeShifts::AcceptWithoutThem).unwrap();
    assert_eq!(accepted.earthquakes.as_ref().unwrap().in_reach.len(), 1);
    let said = accepted.warnings.join("\n");
    assert!(said.contains("NOT COMPUTED") && said.contains("Ridgecrest"), "{said}");
    assert!(said.contains("goes beyond the end of the list") && said.contains("2019-07-06"));

    let none = go(latitude, longitude, 2012.0, 2018.0, EarthquakeShifts::Refuse).unwrap();
    let said = none.warnings.join("\n");
    assert!(none.earthquakes.unwrap().in_reach.is_empty());
    assert!(said.contains("none of the list") && said.contains("ends on 2019-07-06"), "{said}");
    assert!(!said.contains("goes beyond"));

    let later = go(latitude, longitude, 2020.0, 2025.0, EarthquakeShifts::Refuse).unwrap();
    let check = later.earthquakes.unwrap();
    assert!(check.in_reach.is_empty() && check.goes_beyond_the_list && !check.starts_before_the_list);
    assert!(later.warnings.join("\n").contains("goes beyond the end of the list"));
}

#[test]
fn the_day_itself_counts() {
    let place = SurfacePoint::from_degrees(35.7, -117.5).unwrap();
    let names = |from: f64, to: f64| -> Vec<&str> {
        let found = earthquakes::check(place, year(from), year(to)).unwrap();
        found.in_reach.iter().map(|one| one.earthquake.name).collect()
    };
    let day = |number: f64| 2019.0 + (number - 1.0) / 365.0;
    // 6 July 2019 is day 187. An epoch on it, before or behind, is near enough to count.
    assert_eq!(names(2018.0, day(187.0)), ["Ridgecrest"]);
    assert_eq!(names(day(187.5), 2020.0), ["Ridgecrest"]);
    assert!(names(2018.0, day(180.0)).is_empty() && names(day(195.0), 2020.0).is_empty());
    // The guide prints October 2004 for an earthquake of September: neither month passes it.
    let parkfield = SurfacePoint::from_degrees(35.9, -120.4).unwrap();
    for epoch in [2004.75, 2004.82] {
        let found = earthquakes::check(parkfield, year(epoch), year(epoch + 0.001)).unwrap();
        assert_eq!(found.in_reach.len(), 1, "{epoch}");
        let said = found.in_reach[0].describe();
        assert!(said.starts_with("2004-10-28 Parkfield") && said.contains("in doubt"), "{said}");
    }
    let early = earthquakes::check(place, year(1900.0), year(1920.0)).unwrap();
    assert!(early.starts_before_the_list && early.in_reach.is_empty());
}

fn real_file(name: &str) -> Option<Vec<u8>> {
    let folder = std::env::var_os("LANDSURVEY_HTDP").map(PathBuf::from);
    let bytes = folder.and_then(|folder| std::fs::read(folder.join(name)).ok());
    if bytes.is_none() {
        println!("SKIPPED: {name} is not here; set LANDSURVEY_HTDP to the folder with the files of NGS");
    }
    bytes
}

fn htdp() -> Option<VelocityModel> {
    let model = read_htdp(&real_file("initvl.f")?, &real_file("initbd.f")?).unwrap();
    // The exact values below belong to these very files.
    assert!(model.version.is_some_and(|version| version.starts_with("3.6.0")), "{:?}", model.files);
    Some(model)
}

/// HTDP User Guide 3.6.0, Exercises 2, 3 and 7: published velocities in California, mm a year.
#[test]
fn published_velocities_of_htdp_in_california() {
    let Some(model) = htdp() else { return };
    let ridgecrest = (35.0 + 43.6 / 60.0, 117.0 + 34.0 / 60.0 + 31.0 / 3600.0);
    let cases = [
        ("NAD 83(2011)", ridgecrest.0, ridgecrest.1, [-5.84, 10.55, -1.26]),
        ("NAD 83(2011)", 37.0, 122.0, [-24.88, 36.08, -1.34]),
        ("ITRF2008", 37.0, 122.0, [-38.37, 23.06, 0.0]),
        ("ITRF2008", 35.0, 117.0, [-20.48, -0.07, 0.0]),
        ("ITRF2008", 35.0, 117.0 + 1.0 / 6.0, [-21.45, 1.63, 0.0]),
        ("ITRF2008", 35.0, 117.0 + 1.0 / 3.0, [-21.87, 2.43, 0.0]),
        ("ITRF2008", 35.0, 117.5, [-22.05, 2.87, 0.0]),
        ("ITRF2008", 35.0, 117.0 + 2.0 / 3.0, [-22.13, 3.17, 0.0]),
        ("ITRF2008", 36.0, 117.0 + 1.0 / 3.0, [-17.79, -3.49, 0.0]),
        ("ITRF2008", 36.0, 117.5, [-18.57, -2.83, 0.0]),
        ("ITRF2008", 36.0, 117.0 + 2.0 / 3.0, [-19.17, -2.54, 0.0]),
        ("ITRF2008", 36.0, 117.0 + 5.0 / 6.0, [-21.46, 0.36, 0.0]),
        ("ITRF2008", 36.0, 118.0, [-21.62, 0.21, 0.0]),
    ];
    for (frame, latitude, west, expected) in cases {
        let place = at(latitude, -west, 0.0, frame, 2010.0);
        let found = model.velocity_at(&place, None).unwrap();
        let enu = local(&place, found.in_frame_of_position.xyz_m_per_year).map(|metres| metres * 1000.0);
        println!("{frame} {latitude:.4} {west:.4}: {enu:.4?}, published {expected:?}, {}", found.region);
        for (value, published) in enu.iter().zip(expected) {
            // Half a unit of the last printed digit, and 1e-6 for values that end in a 5.
            assert!((value - published).abs() < 0.005 + 1e-6, "{latitude} {west}: {enu:?} {expected:?}");
        }
    }
}

/// HTDP User Guide 3.6.0, Exercises 1 and 6: published positions and displacements.
#[test]
fn published_changes_of_epoch_in_california() {
    let Some(model) = htdp() else { return };
    // Latitude, west longitude, height; the same published. Puerto Rico lies in no grid.
    let exercise_6 = [
        ("Kansas", [39.0, 98.0, 370.0], [39.000_006_035_0, 98.000_012_410_8, 368.974]),
        ("California", [37.0, 122.0, 30.0], [37.000_005_484_0, 122.000_019_335_7, 29.452]),
        ("Washington", [48.0, 124.0, 550.0], [48.000_003_445_1, 124.000_018_430_5, 549.713]),
        ("Maine", [45.0, 69.0, 70.0], [45.000_010_741_4, 69.000_004_881_6, 68.862]),
        ("Florida", [28.0, 81.0, -10.0], [28.000_005_818_5, 81.000_005_883_3, -11.555]),
        ("Alaska", [65.0, 152.0, 120.0], [64.999_996_629_8, 152.000_030_445_8, 120.482]),
    ];
    for (name, [latitude, west, height], published) in exercise_6 {
        let start = at(latitude, -west, height, "NAD 83(2011)", 2010.0);
        let motion = model.velocity_at(&start, None).unwrap().motion();
        let moved = transform(&start, None, "ITRF2020", year(2020.0), Some(&motion)).unwrap();
        let [found_latitude, found_longitude, found_height] = back(&moved.position);
        let north_mm = (found_latitude - published[0]).to_radians() * 6.37e9;
        let east_mm = (found_longitude + published[1]).to_radians() * 6.37e9 * latitude.to_radians().cos();
        println!(
            "Exercise 6 {name} {latitude} {west}: north {north_mm:.4} mm, east {east_mm:.4} mm, height {found_height:.4}"
        );
        // 0.1 mm, not the 0.01 mm of the last digit: Table 5 prints the rates of the translations to
        // 0.01 mm a year, so ten years of half a unit can make 0.05 mm on each axis. That is a bound,
        // not a proof: one common shift does NOT explain the differences (FINDINGS.md, D.6).
        assert!(north_mm.abs() < 0.1 && east_mm.abs() < 0.1, "{name}: {north_mm} {east_mm}");
        assert!((found_height - published[2]).abs() < 0.0006, "{name}: {found_height}");
    }

    // Exercise 1: 3.275, −2.146, −0.369 m in ten years, of which the earthquake 3.170, −2.088, −0.357.
    let start = at(35.0 + 43.6 / 60.0, -(117.0 + 34.0 / 60.0 + 31.0 / 3600.0), 0.0, "NAD 83(2011)", 2010.0);
    let motion = model.velocity_at(&start, None).unwrap().motion();
    let to = year(2020.0);
    assert!(transform(&start, None, "NAD 83(2011)", to, Some(&motion)).is_err());
    let accept = EarthquakeShifts::AcceptWithoutThem;
    let moved = transform_with(&start, None, "NAD 83(2011)", to, Some(&motion), accept).unwrap();
    let end = &moved.position;
    let steady = local(&start, [end.x_m - start.x_m, end.y_m - start.y_m, end.z_m - start.z_m]);
    println!("Exercise 1, steady part, east north up: {steady:.4?} m");
    // Two printed numbers, each rounded to 1 mm, and two days of motion in the second: 1.1 mm.
    for (value, published) in steady.iter().zip([-2.146 + 2.088, 3.275 - 3.170, -0.369 + 0.357]) {
        assert!((value - published).abs() < 0.0011, "{steady:?}");
    }
    let names: Vec<_> = moved.earthquakes.unwrap().in_reach.iter().map(|one| one.earthquake.name).collect();
    assert_eq!(names, ["El Mayor/Cucapah", "Ridgecrest"]);
}

/// The numbers of one block of a station file: the first line after `title` that has each key.
fn numbers(text: &str, title: &str) -> [f64; 3] {
    let block = text.split_once(title).unwrap().1;
    ["X", "Y", "Z"].map(|axis| {
        let line = block
            .lines()
            .find(|line| {
                let key = line.trim_start_matches(['|', ' ']);
                key.starts_with(&format!("{axis} =")) || key.starts_with(&format!("V{axis} ="))
            })
            .unwrap();
        line.split('=').nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap()
    })
}

/// Two stations of NGS in California: the published velocity against the model, and the published
/// position at 2010.0 (ITRF2014) moved to 2020.0 (ITRF2020).
///
/// Expected before the comparison, and the limits here: 3 mm a year for each level part of the
/// velocity, 30 mm in ten years for the position of P225. P473 lies in reach of El Mayor/Cucapah
/// (4 April 2010): some centimetres more, so 60 mm. Up is not modelled: no limit.
#[test]
fn stations_with_coordinates_at_two_epochs() {
    let Some(model) = htdp() else { return };
    for (station, limit_m) in [("p225", 0.030), ("p473", 0.060)] {
        let Some(new) = real_file(&format!("{station}_20.coord.txt")) else { return };
        let Some(old) = real_file(&format!("{station}_14.coord.txt")) else { return };
        let (new, old) = (String::from_utf8_lossy(&new), String::from_utf8_lossy(&old));
        let [x, y, z] = numbers(&old, "ITRF2014 POSITION (EPOCH 2010.0)");
        let start = Ecef::from_metres(x, y, z, frames::find("ITRF2014").unwrap().at(year(2010.0)));
        let velocity = model.velocity_at(&start, None).unwrap();
        let of_model = local(&start, velocity.in_frame_of_position.xyz_m_per_year);
        let published = local(&start, numbers(&old, "ITRF2014 VELOCITY"));
        let accept = EarthquakeShifts::AcceptWithoutThem;
        let motion: Motion = velocity.motion();
        let moved = transform_with(&start, None, "ITRF2020", year(2020.0), Some(&motion), accept).unwrap();
        let [x, y, z] = numbers(&new, "ITRF2020 POSITION (EPOCH 2020.0)");
        let gap = [moved.position.x_m - x, moved.position.y_m - y, moved.position.z_m - z];
        let gap = local(&start, gap).map(|metres| metres * 1000.0);
        let (model_mm, published_mm) = (of_model.map(|v| v * 1000.0), published.map(|v| v * 1000.0));
        let names: Vec<_> =
            moved.earthquakes.unwrap().in_reach.iter().map(|one| one.earthquake.name).collect();
        println!(
            "{station}: velocity of the model {model_mm:.1?}, of NGS {published_mm:.1?} mm a year (east, north, up)"
        );
        println!("{station}: moved position minus published {gap:.1?} mm; earthquakes in reach: {names:?}");
        for part in 0..2 {
            assert!((model_mm[part] - published_mm[part]).abs() < 3.0, "{station}");
            assert!(gap[part].abs() < limit_m * 1000.0, "{station}");
        }
    }
}
