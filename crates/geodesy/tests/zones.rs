//! Every zone of SPCS 83 and SPCS2022 against points of NGS, and round trips in every zone
//! (math/01-geodesy.md, C.8). The points are in `testdata/zones/`, each file with its source.
#![allow(clippy::unwrap_used)]

use landsurvey_core::{Frame, FrameAtEpoch, Geodetic, Length};
use landsurvey_geodesy::ground::ground_factors;
use landsurvey_geodesy::projection::PointFactors;
use landsurvey_geodesy::state_plane::{
    StatePlaneZone, spcs27, spcs27_zones, spcs83, spcs83_zones, spcs2022, spcs2022_zones,
};
use landsurvey_geodesy::utm::UniversalZone;
use landsurvey_geodesy::{Conformal, Ellipsoid, PlanePoint, SurfacePoint};
use std::collections::BTreeSet;

fn table(name: &str) -> Vec<Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/zones").join(name);
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect()
}

fn number(text: &str) -> f64 {
    text.trim().parse().unwrap()
}

/// Degrees from "-00 02 58.71" or `-0°02'58.71"`.
fn dms(text: &str) -> f64 {
    let parts: Vec<f64> = text
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter(|part| !part.is_empty())
        .map(number)
        .collect();
    let size = parts[0] + parts[1] / 60.0 + parts[2] / 3600.0;
    if text.trim_start().starts_with('-') { -size } else { size }
}

/// How far the code is from a printed point: coordinate in metres, scale, convergence in seconds.
struct Gap {
    coordinate_m: f64,
    scale: f64,
    convergence_arcsec: f64,
}

fn compare(
    zone: &StatePlaneZone,
    at: SurfacePoint,
    printed: PlanePoint,
    scale: f64,
    turn: f64,
) -> (Gap, f64) {
    let projection = zone.grid.projection();
    let point = projection.forward(at).unwrap();
    let PointFactors { scale_factor, convergence } = projection.factors(at).unwrap();
    let east = (point.easting_m - printed.easting_m).abs();
    let north = (point.northing_m - printed.northing_m).abs();
    let gap = Gap {
        coordinate_m: east.max(north),
        scale: (scale_factor - scale).abs(),
        convergence_arcsec: (convergence.east_positive().degrees() - turn).abs() * 3600.0,
    };
    (gap, scale_factor)
}

/// NGS published one point for each of the 953 zones.
#[test]
fn every_zone_of_2022_at_its_published_point() {
    let points = table("spcs2022-points.tsv");
    assert_eq!(points.len(), 953);
    let mut worst = [0.0f64; 5];
    let mut seen = BTreeSet::new();
    for row in &points {
        let zone = spcs2022(&row[0]).unwrap();
        let at = SurfacePoint::from_degrees(number(&row[1]), number(&row[2])).unwrap();
        let printed = PlanePoint { northing_m: number(&row[4]), easting_m: number(&row[5]) };
        let (gap, k) = compare(&zone, at, printed, number(&row[6]), dms(&row[9]));
        let radius = zone.grid.projection().ellipsoid().radii(at.latitude_rad()).gaussian_mean_m();
        // At this one point NGS prints a scale that is 1.974e-9 too large, 4.4° from the central
        // meridian (FINDINGS.md). Three calculations agree on 1.000379816026, the third by integration of
        // the complex latitude, without the Krüger mapping: 1.0003798160260. The difference itself is tested, so that a change on either side is
        // seen; the two values that NGS forms from its scale are tested with its scale.
        let printed_scale = number(&row[6]);
        let known = row[0] == "492020";
        let scale_gap = if known { (printed_scale - k - 1.974e-9).abs() } else { gap.scale };
        let ground = ground_factors(if known { printed_scale } else { k }, number(&row[3]), radius).unwrap();
        let gaps = [
            gap.coordinate_m,
            scale_gap,
            gap.convergence_arcsec,
            (ground.combined_factor - number(&row[7])).abs(),
            (ground.distortion * 1e6 - number(&row[8])).abs(),
        ];
        // Half a unit of the last printed digit, and a hair for the rounding of the print.
        let mut limits = [5.1e-4, 5.1e-10, 5.1e-3, 5.1e-10, 5.1e-4];
        if known {
            // The scale to 1e-12; the other two get half a digit of the printed scale on top.
            (limits[1], limits[3], limits[4]) = (1e-12, 1.02e-9, 1.02e-3);
        }
        for ((slot, gap), limit) in worst.iter_mut().zip(gaps).zip(limits) {
            assert!(gap <= limit, "zone {}: {gap:e} against {limit:e}", row[0]);
            *slot = slot.max(gap);
        }
        seen.insert(row[0].clone());
    }
    let zones: BTreeSet<String> = spcs2022_zones().unwrap().iter().map(|z| z.code.to_owned()).collect();
    assert_eq!(zones, seen);
    println!("SPCS2022: 953 zones, largest gaps {worst:?} (m, scale, arc seconds, combined factor, ppm)");
}

/// One computed point of NCAT for each zone.
#[test]
fn every_zone_of_1983_against_ncat() {
    let points = table("spcs83-ncat.tsv");
    let mut worst = [0.0f64; 3];
    let mut seen = BTreeSet::new();
    for row in &points {
        let zone = spcs83(&row[0]).unwrap();
        let at = SurfacePoint::from_degrees(number(&row[1]), number(&row[2])).unwrap();
        let printed = PlanePoint { northing_m: number(&row[3]), easting_m: number(&row[4]) };
        let (gap, _) = compare(&zone, at, printed, number(&row[6]), dms(&row[5]));
        for ((slot, gap), limit) in worst
            .iter_mut()
            .zip([gap.coordinate_m, gap.scale, gap.convergence_arcsec])
            .zip([5.1e-4, 5.1e-9, 5.1e-3])
        {
            assert!(gap <= limit, "zone {}: {gap:e} against {limit:e}", row[0]);
            *slot = slot.max(gap);
        }
        seen.insert(row[0].clone());
    }
    let zones: BTreeSet<String> = spcs83_zones().unwrap().iter().map(|z| z.code.to_owned()).collect();
    assert_eq!(zones, seen);
    println!("SPCS 83: {} zones, largest gaps {worst:?} (m, scale, arc seconds)", zones.len());
}

/// Coordinates of marks as NGS datasheets print them.
/// The limit is half a millimetre of the print and 0.16 mm for the last digit of the latitude.
#[test]
fn zones_of_1983_at_published_marks() {
    let points = table("spcs83-datasheets.tsv");
    let mut zones = BTreeSet::new();
    let mut worst = 0.0f64;
    for row in &points {
        let zone = spcs83(&row[0]).unwrap();
        let at = SurfacePoint::from_degrees(number(&row[2]), number(&row[3])).unwrap();
        let point = zone.grid.projection().forward(at).unwrap();
        let gap = (point.northing_m - number(&row[4])).abs().max((point.easting_m - number(&row[5])).abs());
        assert!(gap <= 6.7e-4, "zone {}, mark {}: {gap:e}", row[0], row[1]);
        worst = worst.max(gap);
        zones.insert(row[0].clone());
    }
    println!("{} marks in {} zones, largest gap {worst:e} m", points.len(), zones.len());
}

/// Grid to geodetic and back, 25 places in every zone, as far out as 3° and 300 km.
#[test]
fn round_trips_in_every_zone() {
    let mut worst = 0.0f64;
    let mut close = 0;
    let mut all = 0;
    // The largest error in steps of the last digit, and how many errors above 1 nm are how large.
    let mut steps_of_worst = 0.0f64;
    let mut above = [0; 5];
    let step = |x: f64| x.abs().next_up() - x.abs();
    let points: Vec<_> = table("spcs2022-points.tsv")
        .into_iter()
        .map(|row| (spcs2022(&row[0]).unwrap(), number(&row[1]), number(&row[2])))
        .chain(
            table("spcs83-ncat.tsv")
                .into_iter()
                .map(|row| (spcs83(&row[0]).unwrap(), number(&row[1]), number(&row[2]))),
        )
        .collect();
    for (zone, latitude, longitude) in points {
        let projection = zone.grid.projection();
        for i in 0..5 {
            for j in 0..5 {
                let at = SurfacePoint::from_degrees(
                    latitude + 0.37 * f64::from(i - 2),
                    longitude + 0.61 * f64::from(j - 2),
                )
                .unwrap();
                let point = projection.forward(at).unwrap();
                let again = projection.forward(projection.inverse(point).unwrap()).unwrap();
                let gap = (again.easting_m - point.easting_m).hypot(again.northing_m - point.northing_m);
                worst = worst.max(gap);
                // One step of a double: in the coordinates, and in latitude and longitude on the ground.
                let radius = 6.378e6;
                let size = [
                    step(point.easting_m),
                    step(point.northing_m),
                    step(at.latitude_rad()) * radius,
                    step(at.longitude_rad()) * radius * at.latitude_rad().cos(),
                ]
                .into_iter()
                .fold(0.0, f64::max);
                let steps = gap / size;
                steps_of_worst = steps_of_worst.max(steps);
                if gap >= 1e-9 {
                    above[(steps.ceil() as usize).min(5) - 1] += 1;
                    if gap > 4.5e-9 {
                        println!(
                            "{}: {gap:e} m = {steps:.2} steps at {:.3} {:.3}, E {:.0} N {:.0}, one step {size:e} m",
                            zone.code,
                            latitude,
                            at.longitude_rad().to_degrees(),
                            point.easting_m,
                            point.northing_m
                        );
                    }
                }
                all += 1;
                close += i32::from(gap < 1e-9);
            }
        }
    }
    println!("above 1 nm, by steps up to 1, 2, 3, 4 and more: {above:?}; most steps {steps_of_worst:.2}");
    println!("{all} round trips, {close} below 1e-9 m, largest {worst:e} m");
    // Not below 1e-9 m everywhere: one step of a latitude above 57° in radians is 1.4e-9 m already.
    assert!(steps_of_worst < 4.0, "{steps_of_worst}");
    assert!(worst < 1e-8, "{worst:e}");
}

#[test]
fn a_coordinate_keeps_its_zone_and_frame() {
    let nad83 = || -> FrameAtEpoch { Frame::fixed("NAD 83(2011)").without_epoch().unwrap() };
    let north = spcs83("0501").unwrap();
    let central = spcs83("0502").unwrap();
    let at = SurfacePoint::from_degrees(39.75, -104.75).unwrap().in_frame(nad83());
    let coordinate = central.grid.from_geodetic(&at).unwrap();
    assert_eq!(coordinate.zone(), "SPCS 83 0502");
    let back = central.grid.to_geodetic(&coordinate).unwrap();
    assert_eq!(back.frame(), at.frame());
    assert!((back.latitude.north_positive().degrees() - 39.75).abs() < 1e-13);
    assert_eq!(north.grid.to_geodetic(&coordinate).unwrap_err().name(), "other-zone");
    // NAD 83 through a zone of the 2022 frames would be wrong by metres.
    let new = spcs2022("080001").unwrap();
    assert_eq!(new.grid.from_geodetic(&at).unwrap_err().name(), "other-zone");
    assert_eq!(central.grid.ground_factors(&at).unwrap_err().name(), "missing-height");
    let feet = central
        .grid
        .coordinate(
            Length::new(3_210_884.0, landsurvey_core::LengthUnit::Foot(landsurvey_core::Foot::UsSurvey)),
            coordinate.northing,
            nad83(),
        )
        .unwrap();
    assert!((feet.plane().easting_m - 978_679.442).abs() < 0.5);
    assert_eq!(spcs83("9999").unwrap_err().name(), "unknown-zone");
}

fn placed(latitude: f64, longitude: f64, frame: &str) -> Geodetic {
    let frame = Frame::fixed(frame).without_epoch().unwrap();
    SurfacePoint::from_degrees(latitude, longitude).unwrap().in_frame(frame)
}

/// No place that NGS published for a zone gives the warning, and none is refused for its frame.
#[test]
fn published_places_are_not_far_outside() {
    let mut seen = 0;
    for (name, new) in [("spcs2022-points.tsv", true), ("spcs83-datasheets.tsv", false)] {
        for line in table(name) {
            let zone = if new { spcs2022(&line[0]) } else { spcs83(&line[0]) }.unwrap();
            let [latitude, longitude] = [1, 2].map(|k| number(&line[if new { k } else { k + 1 }]));
            let frame = if new { zone.grid.frame_family().unwrap() } else { "NAD 83(2011)" };
            let at = placed(latitude, longitude, frame);
            assert!(!zone.grid.is_far_outside(&at).unwrap(), "{} at {latitude} {longitude}", zone.code);
            seen += 1;
        }
    }
    assert!(seen >= 1072, "{seen}");
}

#[test]
fn a_place_far_outside_is_noticed_and_still_computed() {
    let zone = spcs83("0405").unwrap().grid;
    let far = |latitude, longitude| {
        let at = placed(latitude, longitude, "NAD 83(2011)");
        assert!(zone.from_geodetic(&at).is_ok());
        zone.is_far_outside(&at).unwrap()
    };
    assert!(far(40.2, -74.7), "New Jersey");
    assert!(far(39.75, -104.75), "Colorado");
    // The corners of the counties of the zone, and a neighbouring zone, which the law allows.
    assert!(!far(33.3, -121.0) && !far(35.8, -114.1) && !far(37.5, -120.5));
    // The ends of the wide zones.
    let wide = |code: &str, latitude, longitude| {
        spcs2022(code).unwrap().grid.is_far_outside(&placed(latitude, longitude, "NATRF2022")).unwrap()
    };
    assert!(!wide("020001", 71.4, -156.5) && !wide("020001", 51.3, -179.0));
    assert!(!wide("480001", 25.85, -97.4) && !wide("480001", 36.5, -103.0));
    let aleutians = spcs83("5010").unwrap().grid;
    assert!(!aleutians.is_far_outside(&placed(52.9, 172.5, "NAD 83(2011)")).unwrap());
}

#[test]
fn a_zone_reads_the_full_name_of_the_frame() {
    let old = spcs83("0405").unwrap().grid;
    let new = spcs2022("061005").unwrap().grid;
    let refused = |zone: &landsurvey_geodesy::GridZone, frame: &str| {
        zone.from_geodetic(&placed(34.7, -117.7, frame)).err().map(|error| error.name())
    };
    for frame in ["NAD 83(2011)", "NAD83 (1992)", "NAD 83"] {
        assert_eq!(refused(&old, frame), None, "{frame}");
    }
    for frame in ["NAD 83(2011) moved by hand", "NAD 27", "NATRF2022"] {
        assert_eq!(refused(&old, frame), Some("other-zone"), "{frame}");
    }
    assert_eq!(refused(&new, "NATRF2022"), None);
    assert_eq!(refused(&new, "NATRF2022 epoch 2025"), Some("other-zone"));
    let zone = UniversalZone::Utm { number: 11, south: false };
    let tied = zone.grid_in("NAD83(2011)").unwrap();
    assert_eq!(refused(&tied, "NAD 83(2011)"), None);
    assert_eq!(refused(&tied, "NAD 27"), Some("other-zone"));
    assert_eq!(zone.grid_in("NAD 27").unwrap().projection().ellipsoid(), &Ellipsoid::CLARKE_1866);
    assert_eq!(zone.grid_in("my frame").unwrap_err().name(), "unknown-frame");
}

/// SPCS 27 (SP 13, Appendix B): NGS computed the ratio of each Lambert zone from its parallels, so the
/// ratio proves that both parallels were read right.
#[test]
fn zones_of_1927_give_back_the_printed_ratio() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/spcs27.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    let rows: Vec<Vec<&str>> =
        text.lines().filter(|line| !line.starts_with('#')).map(|line| line.split('\t').collect()).collect();
    let zones = spcs27_zones().unwrap();
    assert_eq!((zones.len(), rows.len()), (133, 133));
    let mut compared = 0;
    for (zone, row) in zones.iter().zip(&rows) {
        let projection = zone.grid.projection();
        let degrees = |text: &str| dms(&format!("{text} 0"));
        let place = |latitude: f64, west: f64| SurfacePoint::from_degrees(latitude, -west).unwrap();
        // The origin of a transverse or a Lambert zone has the false coordinates.
        if row[3] != "OM" {
            let origin = projection.forward(place(degrees(row[7]), degrees(row[8]))).unwrap();
            let feet = |metres: f64| metres * 3937.0 / 1200.0;
            assert!((feet(origin.easting_m) - number(row[9])).abs() < 1e-5, "{}", zone.code);
            assert!((feet(origin.northing_m) - number(row[10])).abs() < 1e-5, "{}", zone.code);
        }
        if row[3] == "LC" && row[5] != row[6] {
            let scale =
                |latitude: f64| projection.factors(place(latitude, degrees(row[8]))).unwrap().scale_factor;
            let (mut low, mut high) = (degrees(row[5]), degrees(row[6]));
            for _ in 0..80 {
                let third = (high - low) / 3.0;
                if scale(low + third) < scale(high - third) { high -= third } else { low += third }
            }
            let ratio = 1.0 / (1.0 - scale(low));
            assert!((ratio - number(row[4])).abs() < 0.51, "{}: {ratio}", zone.code);
            compared += 1;
        }
    }
    assert_eq!(compared, 74);
    let zone = spcs27("0405").unwrap();
    assert_eq!((zone.name.as_str(), zone.datum), ("California 5", Some("NAD 27")));
    assert_eq!(spcs27("5103").unwrap().datum, Some("Old Hawaiian Datum"));
    assert_eq!(spcs27("5400").unwrap_err().name(), "unknown-zone");
}
