//! Ellipsoids, geodesics, projections, frame transformations, heights, magnetic declination.
//!
//! Reference: `docs/research/math/01-geodesy.md`. The table in `README.md` says which entries are
//! there and which tests prove them; `FINDINGS.md` says where the reference was unclear.
//!
//! Every number is in metres or radians. Formulas that need only a place on the ellipsoid take a
//! [`SurfacePoint`]; functions on [`landsurvey_core::Geodetic`] and [`landsurvey_core::Ecef`] keep
//! the frame and refuse to mix two.
//!
//! ```
//! use landsurvey_geodesy::{Ellipsoid, Geodesic, SurfacePoint};
//! let line = Geodesic::new(&Ellipsoid::GRS_80)?;
//! let from = SurfacePoint::from_degrees(40.0, 0.0)?;
//! let to = SurfacePoint::from_degrees(40.368_370_099_707, 0.337_661_686_280)?;
//! let result = line.inverse(from, to)?;
//! assert!((result.distance_m - 50_000.0).abs() < 1e-6);
//! # Ok::<(), landsurvey_geodesy::Error>(())
//! ```
//!
//! # Layout
//!
//! One module for each group of entries. A later part is a module of its own beside these.
#![deny(clippy::indexing_slicing)]

// Group A: ellipsoid and coordinates.
pub mod auxiliary_latitudes;
pub mod deflection;
pub mod earth_centred;
pub mod ellipsoid;
pub mod horizon;
// Group B: lines on the ellipsoid.
pub mod geodesic;
pub mod lines;
pub mod meridian;
pub mod normal_section;
pub mod other_curves;
pub mod short_lines;
pub mod vincenty;
// Group C: map projections.
pub mod equal_area;
pub mod grid_reference;
pub mod ground;
pub mod lambert_conic;
pub mod oblique_mercator;
pub mod projection;
pub mod state_plane;
pub mod stereographic;
pub mod transverse_mercator;
pub mod utm;
pub mod zone;
// Group D: frames and transformations.
pub mod earthquakes;
pub mod frames;
pub mod geotiff;
pub mod grid;
pub mod grid_files;
pub mod helmert;
pub mod molodensky;
pub mod nadcon;
pub mod path;
pub mod plate;
pub mod velocity_model;
// Group E: gravity and heights.
pub mod geoid;
pub mod gravity;
pub mod harmonics;
pub mod tidal;
// Group G.3: the norths.
pub mod earth_rotation;
pub mod magnetic;
pub mod norths;

pub mod error;
pub mod matrix;
mod series;
mod table;

pub use deflection::Deflection;
pub use ellipsoid::Ellipsoid;
pub use error::{Error, Result};
pub use geodesic::Geodesic;
pub use horizon::LocalHorizon;
pub use lines::{DirectSolution, InverseSolution, SurfacePoint};
pub use projection::{Conformal, PlanePoint, Projection};
pub use zone::{GridCoordinate, GridZone, ZoneReach};
