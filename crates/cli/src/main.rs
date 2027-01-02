//! The command line program `landsurvey`: JSON in, JSON out. The rules are in `docs/dev/CLI.md`.

mod adjust;
mod boundary;
mod cogo;
mod convert;
mod data;
mod doc;
mod frames;
mod geodesy;
mod gnss;
mod gnss_baseline;
mod gnss_files;
mod network;
mod observations;
mod project;
mod projection;
mod records;
mod reductions;
mod request;
mod spatial;
mod table;

use landsurvey_core::LeapSecondTable;
use request::{Failure, Request};
use serde_json::{Value, json};
use std::io::Write;
use std::process::ExitCode;

/// What a command returns: its result and warnings.
type Outcome = Result<(Value, Vec<String>), Failure>;

/// One command of the program.
#[derive(Clone, Copy)]
struct Command {
    /// One word, or a noun and a verb with one space between them.
    name: &'static str,
    does: &'static str,
    /// What the command changes; reads change nothing.
    changes: &'static str,
    fields: fn() -> Value,
    run: fn(Request) -> Outcome,
}

const LIST: &str = "Run `landsurvey help` for the list of commands.";

const COMMANDS: [Command; 114] = [
    Command {
        name: "version",
        does: "Names the program, its version and its leap second table.",
        changes: "nothing",
        fields: || json!({}),
        run: version,
    },
    Command {
        name: "help",
        does: "Lists all commands, or shows one.",
        changes: "nothing",
        fields: || json!({"command": "optional: the full name of one command, such as point add"}),
        run: help,
    },
    Command {
        name: "convert",
        does: "Converts one angle, length or epoch.",
        changes: "nothing",
        fields: convert::fields,
        run: convert::run,
    },
    Command {
        name: "network adjust",
        does: "Adjusts observations by least squares: linear equations with sigmas, priors and exact constraints.",
        changes: "nothing",
        fields: adjust::adjust_fields,
        run: adjust::adjust,
    },
    Command {
        name: "covariance propagate",
        does: "Carries the covariance of inputs over to results.",
        changes: "nothing",
        fields: adjust::propagate_fields,
        run: adjust::propagate,
    },
    Command {
        name: "line fit",
        does: "Fits y = intercept + slope * x to pairs of numbers with equal errors in x and y.",
        changes: "nothing",
        fields: adjust::line_fit_fields,
        run: adjust::line_fit,
    },
    Command {
        name: "ellipsoid show",
        does: "Shows the constants of an ellipsoid and its radii of curvature.",
        changes: "nothing",
        fields: geodesy::ellipsoid_fields,
        run: geodesy::ellipsoid_show,
    },
    Command {
        name: "latitude convert",
        does: "Converts between geodetic and auxiliary latitudes.",
        changes: "nothing",
        fields: geodesy::latitude_fields,
        run: geodesy::latitude_convert,
    },
    Command {
        name: "ecef from-geodetic",
        does: "Computes Earth-centred coordinates from latitude, longitude and ellipsoidal height.",
        changes: "nothing",
        fields: geodesy::from_geodetic_fields,
        run: geodesy::ecef_from_geodetic,
    },
    Command {
        name: "ecef to-geodetic",
        does: "Computes latitude, longitude and ellipsoidal height from Earth-centred coordinates.",
        changes: "nothing",
        fields: geodesy::to_geodetic_fields,
        run: geodesy::ecef_to_geodetic,
    },
    Command {
        name: "horizon observe",
        does: "Computes east, north, up, slope distance, azimuth and zenith angle from one station to another.",
        changes: "nothing",
        fields: geodesy::horizon_fields,
        run: geodesy::horizon_observe,
    },
    Command {
        name: "geodesic direct",
        does: "Computes the end of a geodesic from its start, azimuth and length.",
        changes: "nothing",
        fields: geodesy::direct_fields,
        run: geodesy::geodesic_direct,
    },
    Command {
        name: "geodesic inverse",
        does: "Computes length and azimuths of the geodesic between two places.",
        changes: "nothing",
        fields: geodesy::inverse_fields,
        run: geodesy::geodesic_inverse,
    },
    Command {
        name: "geodesic area",
        does: "Computes area and perimeter of a polygon with geodesic edges.",
        changes: "nothing",
        fields: geodesy::area_fields,
        run: geodesy::geodesic_area,
    },
    Command {
        name: "rhumb direct",
        does: "Computes the end of a line of constant azimuth.",
        changes: "nothing",
        fields: geodesy::rhumb_direct_fields,
        run: geodesy::rhumb_direct,
    },
    Command {
        name: "rhumb inverse",
        does: "Computes length and azimuth of the line of constant azimuth between two places.",
        changes: "nothing",
        fields: geodesy::curve_fields,
        run: geodesy::rhumb_inverse,
    },
    Command {
        name: "great-ellipse inverse",
        does: "Computes length and azimuths of the great ellipse between two places.",
        changes: "nothing",
        fields: geodesy::curve_fields,
        run: geodesy::great_ellipse_inverse,
    },
    Command {
        name: "azimuth convert",
        does: "Converts an azimuth between geodetic, grid and magnetic north.",
        changes: "nothing",
        fields: geodesy::azimuth_fields,
        run: geodesy::azimuth_convert,
    },
    Command {
        name: "point inverse",
        does: "Computes distance and direction from one point to another.",
        changes: "nothing",
        fields: cogo::inverse_fields,
        run: cogo::inverse,
    },
    Command {
        name: "point forward",
        does: "Computes the point at a direction and distance from a point.",
        changes: "nothing",
        fields: cogo::forward_fields,
        run: cogo::forward,
    },
    Command {
        name: "point fit-line",
        does: "Fits a line to coordinates of points by least squares.",
        changes: "nothing",
        fields: cogo::fit_line_fields,
        run: cogo::fit_line,
    },
    Command {
        name: "point fit-circle",
        does: "Fits a circle to coordinates of points by least squares.",
        changes: "nothing",
        fields: cogo::fit_circle_fields,
        run: cogo::fit_circle,
    },
    Command {
        name: "element intersect",
        does: "Finds all intersections of two lines, segments, circles or curves.",
        changes: "nothing",
        fields: cogo::intersect_fields,
        run: cogo::intersect_command,
    },
    Command {
        name: "curve solve",
        does: "Computes all elements of a circular curve from two of them.",
        changes: "nothing",
        fields: cogo::solve_curve_fields,
        run: cogo::solve_curve,
    },
    Command {
        name: "figure closure",
        does: "Computes misclosure, corners and area of a figure from its courses.",
        changes: "nothing",
        fields: cogo::close_figure_fields,
        run: cogo::close_figure,
    },
    Command {
        name: "figure cut",
        does: "Finds the lines that cut a given area from a figure.",
        changes: "nothing",
        fields: cogo::cut_area_fields,
        run: cogo::cut_area,
    },
    Command {
        name: "station resection",
        does: "Computes a station from directions to three known points.",
        changes: "nothing",
        fields: cogo::resection_fields,
        run: cogo::resection_command,
    },
    Command {
        name: "gnss-file summary",
        does: "Says what a RINEX, SP3, RINEX clock or ANTEX file is and holds, and what in it could not be read.",
        changes: "nothing",
        fields: gnss_files::summary_fields,
        run: gnss_files::summary,
    },
    Command {
        name: "rinex epoch",
        does: "Reads the observations of one epoch of a RINEX observation file.",
        changes: "nothing",
        fields: gnss_files::epoch_fields,
        run: gnss_files::epoch,
    },
    Command {
        name: "rinex ephemeris",
        does: "Reads the broadcast messages of one satellite from a RINEX navigation file.",
        changes: "nothing",
        fields: gnss_files::ephemeris_fields,
        run: gnss_files::ephemeris,
    },
    Command {
        name: "sp3 satellite",
        does: "Reads the positions and clocks of one satellite from an SP3 file.",
        changes: "nothing",
        fields: gnss_files::orbit_fields,
        run: gnss_files::orbit,
    },
    Command {
        name: "rinex-clock values",
        does: "Reads the clock values of one satellite or station from a RINEX clock file.",
        changes: "nothing",
        fields: gnss_files::clock_fields,
        run: gnss_files::clock,
    },
    Command {
        name: "antex antenna",
        does: "Reads the calibration of a receiver antenna from an ANTEX file, and its correction in one direction.",
        changes: "nothing",
        fields: gnss_files::antenna_fields,
        run: gnss_files::antenna,
    },
    Command {
        name: "grid zones",
        does: "Lists the zones of a state plane system with their foot and the source of their constants.",
        changes: "nothing",
        fields: projection::zones_fields,
        run: projection::grid_zones,
    },
    Command {
        name: "grid from-geodetic",
        does: "Computes easting, northing, scale and convergence in a zone of SPCS 83, SPCS2022, UTM or UPS.",
        changes: "nothing",
        fields: projection::from_geodetic_fields,
        run: projection::grid_from_geodetic,
    },
    Command {
        name: "grid to-geodetic",
        does: "Computes latitude and longitude from easting and northing in a zone.",
        changes: "nothing",
        fields: projection::to_geodetic_fields,
        run: projection::grid_to_geodetic,
    },
    Command {
        name: "projection forward",
        does: "Computes easting and northing in a projection with constants of your own.",
        changes: "nothing",
        fields: projection::projection_forward_fields,
        run: projection::projection_forward,
    },
    Command {
        name: "projection inverse",
        does: "Computes latitude and longitude from easting and northing in a projection of your own.",
        changes: "nothing",
        fields: projection::projection_inverse_fields,
        run: projection::projection_inverse,
    },
    Command {
        name: "projection line",
        does: "Computes scale factor, ellipsoidal length and t - T of a line on the grid.",
        changes: "nothing",
        fields: projection::projection_line_fields,
        run: projection::projection_line,
    },
    Command {
        name: "grid-reference encode",
        does: "Writes the grid reference of MGRS and USNG for a place.",
        changes: "nothing",
        fields: projection::encode_fields,
        run: projection::reference_encode,
    },
    Command {
        name: "grid-reference decode",
        does: "Reads a grid reference of MGRS or USNG.",
        changes: "nothing",
        fields: projection::decode_fields,
        run: projection::reference_decode,
    },
    Command {
        name: "ground factor",
        does: "Computes elevation factor and combined factor, and distances between grid and ground.",
        changes: "nothing",
        fields: projection::ground_fields,
        run: projection::ground,
    },
    Command {
        name: "plane adjust",
        does: "Adjusts a plane net of distances, azimuths, angles and directions, and tests every observation.",
        changes: "nothing",
        fields: network::plane_fields,
        run: network::plane,
    },
    Command {
        name: "levels adjust",
        does: "Adjusts a level net and tests every observation.",
        changes: "nothing",
        fields: network::levels_fields,
        run: network::levels,
    },
    Command {
        name: "ellipse describe",
        does: "Gives the error ellipse, the region of confidence and the circular radius of a point.",
        changes: "nothing",
        fields: network::ellipse_fields,
        run: network::ellipse,
    },
    Command {
        name: "precision check",
        does: "Checks the Relative Positional Precision of two adjacent corners against ALTA/NSPS 2026.",
        changes: "nothing",
        fields: network::precision_fields,
        run: network::precision,
    },
    Command {
        name: "quantile find",
        does: "Gives a quantile of the normal, chi-squared, Student, F or tau distribution.",
        changes: "nothing",
        fields: network::quantile_fields,
        run: network::quantile,
    },
    Command {
        name: "direction two-faces",
        does: "Reduces a direction and a zenith angle observed in both faces, with the index error.",
        changes: "nothing",
        fields: observations::two_faces_fields,
        run: observations::direction_two_faces,
    },
    Command {
        name: "direction adjust-sets",
        does: "Adjusts sets of directions of one station, also incomplete ones.",
        changes: "nothing",
        fields: observations::adjust_sets_fields,
        run: observations::direction_adjust_sets,
    },
    Command {
        name: "angle precision",
        does: "Computes the standard deviation of an angle to expect, by pointing, levelling and centring.",
        changes: "nothing",
        fields: observations::angle_precision_fields,
        run: observations::angle_precision,
    },
    Command {
        name: "sun azimuth",
        does: "Computes azimuth and altitude of the Sun, to about 1 arc minute.",
        changes: "nothing",
        fields: observations::sun_fields,
        run: observations::sun_azimuth,
    },
    Command {
        name: "air refractivity",
        does: "Computes the refractivity of the air for light by Ciddor and by the closed form.",
        changes: "nothing",
        fields: observations::air_refractivity_fields,
        run: observations::air_refractivity,
    },
    Command {
        name: "distance first-velocity",
        does: "Corrects a distance for the air (first velocity correction).",
        changes: "nothing",
        fields: observations::first_velocity_fields,
        run: observations::distance_first_velocity,
    },
    Command {
        name: "distance horizontal",
        does: "Reduces a slope distance to the horizontal at a chosen elevation, by the zenith angle.",
        changes: "nothing",
        fields: observations::horizontal_fields,
        run: observations::distance_horizontal,
    },
    Command {
        name: "distance ellipsoid",
        does: "Reduces a slope distance to the ellipsoid, by the ellipsoidal heights of both ends.",
        changes: "nothing",
        fields: observations::distance_ellipsoid_fields,
        run: observations::distance_ellipsoid,
    },
    Command {
        name: "distance calibrate",
        does: "Finds scale and constant of a distance meter from lengths on a base line.",
        changes: "nothing",
        fields: observations::distance_calibrate_fields,
        run: observations::distance_calibrate,
    },
    Command {
        name: "height trigonometric",
        does: "Computes a height difference from a slope distance and one zenith angle.",
        changes: "nothing",
        fields: observations::height_trigonometric_fields,
        run: observations::height_trigonometric,
    },
    Command {
        name: "height reciprocal",
        does: "Computes a height difference from zenith angles at both ends.",
        changes: "nothing",
        fields: observations::height_reciprocal_fields,
        run: observations::height_reciprocal,
    },
    Command {
        name: "level set-up",
        does: "Reduces one set-up of a level with unequal sights.",
        changes: "nothing",
        fields: observations::level_set_up_fields,
        run: observations::level_set_up,
    },
    Command {
        name: "level collimation-test",
        does: "Finds the collimation of a level from two set-ups.",
        changes: "nothing",
        fields: observations::collimation_test_fields,
        run: observations::level_collimation_test,
    },
    Command {
        name: "level double-run",
        does: "Computes means, misclosures, limits and precision of sections levelled twice.",
        changes: "nothing",
        fields: observations::double_run_fields,
        run: observations::level_double_run,
    },
    Command {
        name: "level gravity",
        does: "Computes geopotential, orthometric and dynamic differences of a levelled line.",
        changes: "nothing",
        fields: observations::level_gravity_fields,
        run: observations::level_gravity,
    },
    Command {
        name: "polyline offset",
        does: "Computes the parallel of a line and takes out its loops.",
        changes: "nothing",
        fields: records::offset_fields,
        run: records::offset,
    },
    Command {
        name: "curve join",
        does: "Finds the curve between two lines, through a point or touching three lines.",
        changes: "nothing",
        fields: records::join_fields,
        run: records::join,
    },
    Command {
        name: "curve check",
        does: "Compares every printed element of a curve with the others.",
        changes: "nothing",
        fields: records::curve_check_fields,
        run: records::curve_check,
    },
    Command {
        name: "figure area",
        does: "Computes the area of a figure on the grid, on the ground and on the ellipsoid.",
        changes: "nothing",
        fields: records::area_fields,
        run: records::figure_area,
    },
    Command {
        name: "figure check",
        does: "Checks closure, tangency, crossings and printed area of a description.",
        changes: "nothing",
        fields: records::figure_check_fields,
        run: records::figure_check,
    },
    Command {
        name: "figure blunder",
        does: "Looks for the one wrong call of a figure that does not close.",
        changes: "nothing",
        fields: records::blunder_fields,
        run: records::blunder,
    },
    Command {
        name: "description read",
        does: "Reads a metes and bounds description and gives every reading.",
        changes: "nothing",
        fields: records::read_fields,
        run: records::read,
    },
    Command {
        name: "description write",
        does: "Writes the sides of a figure as calls and says how the words close.",
        changes: "nothing",
        fields: records::write_fields,
        run: records::write,
    },
    Command {
        name: "basis compare",
        does: "Computes the rotation between two descriptions from common lines.",
        changes: "nothing",
        fields: records::basis_fields,
        run: records::basis_compare,
    },
    Command {
        name: "record fit",
        does: "Fits a record figure to found monuments, with residuals.",
        changes: "nothing",
        fields: records::fit_fields,
        run: records::fit,
    },
    Command {
        name: "proportion single",
        does: "Restores points between two found ones by single proportion.",
        changes: "nothing",
        fields: records::single_fields,
        run: records::single,
    },
    Command {
        name: "proportion double",
        does: "Restores a corner by double proportion, or by one or three found corners.",
        changes: "nothing",
        fields: records::double_fields,
        run: records::double,
    },
    Command {
        name: "proportion boundary",
        does: "Fits record courses between two found points.",
        changes: "nothing",
        fields: records::boundary_fields,
        run: records::boundary,
    },
    Command {
        name: "proportion weighted",
        does: "Joins several places of a corner by the lengths of their lines.",
        changes: "nothing",
        fields: records::weighted_fields,
        run: records::weighted,
    },
    Command {
        name: "section part",
        does: "Reads aliquot parts of a section and computes them on measured corners.",
        changes: "nothing",
        fields: records::part_fields,
        run: records::part,
    },
    Command {
        name: "frame list",
        does: "Lists the known reference frames with their state and source.",
        changes: "nothing",
        fields: frames::list_fields,
        run: frames::frame_list,
    },
    Command {
        name: "frame transform",
        does: "Brings a position to another frame and epoch, with every step and its source.",
        changes: "nothing",
        fields: frames::transform_fields,
        run: frames::frame_transform,
    },
    Command {
        name: "frame velocity",
        does: "Turns the velocity of a mark into another frame.",
        changes: "nothing",
        fields: frames::velocity_fields,
        run: frames::frame_velocity,
    },
    Command {
        name: "geoid height",
        does: "Computes geoid height and orthometric height from a grid file.",
        changes: "nothing",
        fields: frames::geoid_fields,
        run: frames::geoid_height,
    },
    Command {
        name: "datum-grid shift",
        does: "Shifts a position with an NTv2 file, a GeoTIFF grid or a pair of NADCON 5 files.",
        changes: "nothing",
        fields: frames::shift_fields,
        run: frames::datum_grid_shift,
    },
    Command {
        name: "gravity normal",
        does: "Computes normal gravity of GRS 80 on and above the ellipsoid.",
        changes: "nothing",
        fields: frames::gravity_fields,
        run: frames::gravity_normal,
    },
    Command {
        name: "gnss satellite",
        does: "Computes position, velocity and clock of a satellite from a navigation file or an orbit file.",
        changes: "nothing",
        fields: gnss::satellite_fields,
        run: gnss::satellite,
    },
    Command {
        name: "gnss corrections",
        does: "Computes every correction of one code measurement, by name and size.",
        changes: "nothing",
        fields: gnss::corrections_fields,
        run: gnss::corrections,
    },
    Command {
        name: "gnss position",
        does: "Computes the position of a receiver from the codes of one epoch or of a file.",
        changes: "nothing",
        fields: gnss::position_fields,
        run: gnss::position,
    },
    Command {
        name: "gnss baseline",
        does: "Computes the vector between two marks from the observation files of both receivers.",
        changes: "nothing",
        fields: gnss_baseline::baseline_fields,
        run: gnss_baseline::baseline,
    },
    Command {
        name: "gnss differences",
        does: "Shows single and double differences of two observation files and the cycle slips of each.",
        changes: "nothing",
        fields: gnss_baseline::differences_fields,
        run: gnss_baseline::differences,
    },
    Command {
        name: "gyro azimuth",
        does: "Computes the azimuth of a mark from the turning points of a gyro.",
        changes: "nothing",
        fields: reductions::gyro_fields,
        run: reductions::gyro_azimuth,
    },
    Command {
        name: "star azimuth",
        does: "Computes the azimuth of a mark from Polaris or another star, whose place is an input.",
        changes: "nothing",
        fields: reductions::star_fields,
        run: reductions::star_azimuth,
    },
    Command {
        name: "prism correct",
        does: "Corrects a distance that was recorded with the wrong prism constant.",
        changes: "nothing",
        fields: reductions::prism_fields,
        run: reductions::prism_correct,
    },
    Command {
        name: "direction from-eccentric",
        does: "Reduces a direction from an instrument beside the mark to the mark.",
        changes: "nothing",
        fields: reductions::eccentric_fields,
        run: reductions::direction_from_eccentric,
    },
    Command {
        name: "direction to-ellipsoid",
        does: "Reduces a direction or azimuth to the geodesic on the ellipsoid, with every correction.",
        changes: "nothing",
        fields: reductions::to_ellipsoid_fields,
        run: reductions::direction_to_ellipsoid,
    },
    Command {
        name: "sight compute",
        does: "Computes distance, azimuth and zenith angle between two marks in 3D, with their derivatives.",
        changes: "nothing",
        fields: reductions::sight_fields,
        run: reductions::sight_compute,
    },
    Command {
        name: "sight to-grid",
        does: "Reduces azimuth, direction and length from the ellipsoid to the grid of a zone.",
        changes: "nothing",
        fields: reductions::to_grid_fields,
        run: reductions::line_to_grid,
    },
    Command {
        name: "height leap-frog",
        does: "Computes a height difference from an instrument between two targets.",
        changes: "nothing",
        fields: reductions::leapfrog_fields,
        run: reductions::height_leapfrog,
    },
    Command {
        name: "level rod",
        does: "Corrects a levelled difference for scale, temperature and zero of the rods.",
        changes: "nothing",
        fields: reductions::rod_fields,
        run: reductions::level_rod,
    },
    Command {
        name: "level tide",
        does: "Corrects a levelled difference for the attraction of Moon and Sun.",
        changes: "nothing",
        fields: reductions::tide_fields,
        run: reductions::level_tide,
    },
    Command {
        name: "level three-wire",
        does: "Computes reading and length of a sight from three wires.",
        changes: "nothing",
        fields: reductions::three_wire_fields,
        run: reductions::level_three_wire,
    },
    Command {
        name: "baseline reduce",
        does: "Reduces a GNSS vector to the marks and scales its covariance.",
        changes: "nothing",
        fields: reductions::baseline_fields,
        run: reductions::baseline_reduce,
    },
    Command {
        name: "baseline repeat",
        does: "Finds the factors on the errors of a GNSS processor from repeated vectors.",
        changes: "nothing",
        fields: reductions::repeat_fields,
        run: reductions::baseline_repeat,
    },
    Command {
        name: "session plan",
        does: "Counts sessions, independent vectors and redundancy of a GNSS campaign.",
        changes: "nothing",
        fields: reductions::session_fields,
        run: reductions::session_plan,
    },
    Command {
        name: "space adjust",
        does: "Adjusts a net in space: GNSS vectors, slope distances, directions, zenith angles and levelled heights over a geoid.",
        changes: "nothing",
        fields: spatial::space_fields,
        run: spatial::space,
    },
    Command {
        name: "station free",
        does: "Computes the position of an instrument from directions and distances to known points, with its quality.",
        changes: "nothing",
        fields: spatial::station_fields,
        run: spatial::station,
    },
    Command {
        name: "traverse adjust",
        does: "Closes a traverse and adjusts it by the compass, transit or Crandall rule or by least squares.",
        changes: "nothing",
        fields: spatial::traverse_fields,
        run: spatial::traverse,
    },
    Command {
        name: "plane fit",
        does: "Fits one plane system to another from common points: shift, rigid, similarity, affine or projective.",
        changes: "nothing",
        fields: spatial::plane_fit_fields,
        run: spatial::plane_fit,
    },
    Command {
        name: "space fit",
        does: "Fits one system in space to another from common points with seven parameters, for any rotation.",
        changes: "nothing",
        fields: spatial::space_fit_fields,
        run: spatial::space_fit,
    },
    Command {
        name: "site calibrate",
        does: "Fits GNSS positions and heights to local control, and shows what the fit can hide.",
        changes: "nothing",
        fields: spatial::calibrate_fields,
        run: spatial::calibrate,
    },
    Command {
        name: "line precision",
        does: "Computes distance and azimuth between two adjusted points with their precision, and tests the positional rules of the states.",
        changes: "nothing",
        fields: spatial::line_fields,
        run: spatial::line,
    },
    Command {
        name: "area precision",
        does: "Computes the area of a parcel and its standard deviation from the covariance of its corners.",
        changes: "nothing",
        fields: spatial::area_fields,
        run: spatial::area,
    },
    Command {
        name: "magnetic declination",
        does: "Computes the magnetic declination at a place and date from the file WMM.COF.",
        changes: "nothing",
        fields: frames::declination_fields,
        run: frames::magnetic_declination,
    },
    Command {
        name: "data list",
        does: "Lists the public data that the catalogue knows, with terms and state.",
        changes: "nothing",
        fields: data::list_fields,
        run: data::list,
    },
    Command {
        name: "data plan",
        does: "Says which public files would be fetched from where. Fetches nothing.",
        changes: "nothing",
        fields: data::plan_fields,
        run: data::plan,
    },
    Command {
        name: "data fetch",
        does: "Fetches the files of a plan into a folder, with a record beside each, by the rules of the servers.",
        changes: "new folder",
        fields: data::fetch_fields,
        run: data::fetch,
    },
];

fn version(request: Request) -> Outcome {
    request.finish()?;
    let table = LeapSecondTable::built_in();
    let result = json!({
        "program": env!("CARGO_BIN_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
        "leap_seconds": {
            "source": table.source(),
            "read_on": table.read_on().to_string(),
            "expires_on": table.expires_on().to_string(),
        },
    });
    Ok((result, Vec::new()))
}

/// All commands: those of the mathematics, then those on projects, then document exports.
fn commands() -> Vec<Command> {
    COMMANDS.into_iter().chain(project::commands()).chain(doc::commands()).collect()
}

fn help(mut request: Request) -> Outcome {
    let wanted = request.optional_text("command")?;
    request.finish()?;
    let commands = commands();
    if let Some(wanted) = wanted {
        let Some(command) = commands.iter().position(|command| command.name == wanted) else {
            return Err(Failure::new("unknown-command", format!("no command \"{wanted}\""), LIST));
        };
        let one = commands.get(command..=command).map(describe).unwrap_or_default().pop();
        return Ok((one.unwrap_or_default(), Vec::new()));
    }
    let result = json!({
        "usage": [
            "landsurvey <command> --field value ...",
            "landsurvey <command> --json '{\"field\": \"value\"}'",
            "landsurvey <command> --json -",
        ],
        "commands": describe(&commands),
    });
    Ok((result, Vec::new()))
}

fn describe(commands: &[Command]) -> Vec<Value> {
    commands.iter().map(|command| table::entry(command).to_json()).collect()
}

/// Finds the command that the first one or two arguments name. Returns its name as given, and the
/// command with the arguments that are left.
fn find<'a>(
    commands: &'a [Command],
    arguments: &'a [String],
) -> (String, Result<(&'a Command, &'a [String]), Failure>) {
    let Some((noun, after_noun)) = arguments.split_first() else {
        let failure = Failure::new("unknown-command", "no command was given".to_owned(), LIST);
        return (String::new(), Err(failure));
    };
    let verb = after_noun.split_first().filter(|(verb, _)| !verb.starts_with('-'));
    if let Some((verb, after_verb)) = verb {
        let name = format!("{noun} {verb}");
        if let Some(command) = commands.iter().find(|command| command.name == name) {
            return (name, Ok((command, after_verb)));
        }
    }
    if let Some(command) = commands.iter().find(|command| command.name == noun) {
        return (noun.clone(), Ok((command, after_noun)));
    }
    let of_noun: Vec<&str> = commands
        .iter()
        .map(|command| command.name)
        .filter(|name| name.split_once(' ').is_some_and(|(first, _)| first == noun))
        .collect();
    if of_noun.is_empty() {
        let failure = Failure::new("unknown-command", format!("no command \"{noun}\""), LIST);
        return (noun.clone(), Err(failure));
    }
    let next = format!("Use one of: {}.", of_noun.join(", "));
    match verb {
        Some((verb, _)) => {
            let name = format!("{noun} {verb}");
            let failure = Failure::new("unknown-verb", format!("no command \"{name}\""), next);
            (name, Err(failure))
        }
        None => {
            let message = format!("\"{noun}\" needs a second word");
            (noun.clone(), Err(Failure::new("missing-verb", message, next)))
        }
    }
}

fn answer(commands: &[Command], arguments: &[String]) -> (Value, bool) {
    let (name, found) = find(commands, arguments);
    let outcome = found.and_then(|(command, rest)| Request::from_arguments(rest).and_then(command.run));
    match outcome {
        Ok((result, warnings)) => {
            (json!({"ok": true, "command": name, "result": result, "warnings": warnings}), true)
        }
        Err(failure) => (json!({"ok": false, "command": name, "error": failure.to_json()}), false),
    }
}

fn main() -> ExitCode {
    // Arguments that are not Unicode become readable text and then an error, not a panic.
    let arguments: Vec<String> =
        std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect();
    let (object, ok) = answer(&commands(), &arguments);
    let written = writeln!(std::io::stdout(), "{object}");
    if ok && written.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(name: &'static str) -> Command {
        Command {
            name,
            does: "Returns its field x.",
            changes: "nothing",
            fields: || json!({}),
            run: |mut request| {
                let x = request.number("x")?;
                request.finish()?;
                Ok((json!({ "x": x }), Vec::new()))
            },
        }
    }

    /// The answer of a program with one plain command and two of one noun.
    fn run(arguments: &str) -> Value {
        let commands = [command("plain"), command("noun first"), command("noun second")];
        let arguments: Vec<String> = arguments.split_whitespace().map(str::to_owned).collect();
        let (object, ok) = answer(&commands, &arguments);
        assert_eq!(object["ok"], ok);
        object
    }

    #[test]
    fn commands_of_one_and_two_words() {
        for (arguments, name) in [
            ("plain --x 1", "plain"),
            ("noun first --x 1", "noun first"),
            ("noun second --json {\"x\":1}", "noun second"),
        ] {
            let object = run(arguments);
            assert_eq!(object["command"], name, "{object}");
            assert_eq!(object["result"]["x"], 1.0, "{object}");
        }
    }

    #[test]
    fn wrong_and_missing_words() {
        for (arguments, command, error) in [
            ("noun", "noun", "missing-verb"),
            ("noun --x 1", "noun", "missing-verb"),
            ("noun third --x 1", "noun third", "unknown-verb"),
        ] {
            let object = run(arguments);
            assert_eq!(object["command"], command);
            assert_eq!(object["error"]["name"], error);
            assert_eq!(object["error"]["next"], "Use one of: noun first, noun second.");
        }
        for (arguments, command) in [("", ""), ("first", "first"), ("nou first", "nou")] {
            let object = run(arguments);
            assert_eq!(object["command"], command);
            assert_eq!(object["error"]["name"], "unknown-command");
        }
        // A plain command has no verbs: the second word is input that cannot be read.
        assert_eq!(run("plain first --x 1")["error"]["name"], "unreadable-input");
    }

    #[test]
    fn help_shows_names_in_full() {
        assert_eq!(describe(&[command("noun first")])[0]["name"], "noun first");
    }
}
