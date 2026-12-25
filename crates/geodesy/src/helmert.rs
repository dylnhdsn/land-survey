//! Helmert transformations with 3, 7 and 14 parameters, the same about a local point
//! (Molodensky-Badekas), and the published parameters as data.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.2, D.3 and D.5.
//!
//! Rotations are always kept in the **position vector** convention (`docs/dev/CONVENTIONS.md`,
//! section 5). A constructor takes the convention of the publisher and turns the signs.

use crate::error::{Error, Result, finite};
use crate::matrix::{Matrix3, Row, cross, dot};
use crate::table::{damaged, fields, number, rows};
use landsurvey_core::{Component, Covariance, DecimalYear};

const PARAMETERS: &str = include_str!("../data/frame-parameters.tsv");

/// Radians in a milliarcsecond.
pub const MAS: f64 = std::f64::consts::PI / 648_000_000.0;

/// The sign of the three rotations, as a publisher prints them (D.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RotationConvention {
    /// A positive rotation about Z increases the longitude: IERS, EUREF, EPSG 1033 and 1053.
    PositionVector,
    /// A positive rotation about Z decreases the longitude: NGS, Australia, EPSG 1032 and 1056.
    CoordinateFrame,
}

impl RotationConvention {
    const fn sign(self) -> f64 {
        match self {
            Self::PositionVector => 1.0,
            Self::CoordinateFrame => -1.0,
        }
    }

    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PositionVector => "position-vector",
            Self::CoordinateFrame => "coordinate-frame",
        }
    }
}

fn add(a: Row, b: Row) -> Row {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax + bx, ay + by, az + bz]
}

/// Seven parameters at one epoch: X' = T + (1 + s) X + R × X (math/01-geodesy.md, D.2). As rates they
/// stand for a change per year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Helmert {
    /// T, metres.
    pub translation_m: Row,
    /// R, radians, position vector convention.
    pub rotation_rad: Row,
    /// s, a pure number.
    pub scale: f64,
}

impl Helmert {
    /// No change.
    pub const IDENTITY: Self = Self { translation_m: [0.0; 3], rotation_rad: [0.0; 3], scale: 0.0 };

    /// From translations in metres, rotations in radians in the convention of their publisher, and
    /// the scale difference. Three parameters: rotations and scale zero.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn new(
        translation_m: Row,
        rotation_rad: Row,
        convention: RotationConvention,
        scale: f64,
    ) -> Result<Self> {
        for value in translation_m.iter().chain(&rotation_rad).chain([&scale]) {
            finite(*value, "transformation parameter")?;
        }
        Ok(Self { translation_m, rotation_rad: rotation_rad.map(|r| r * convention.sign()), scale })
    }

    /// The same for a publisher that writes X' = T + (1 + s)(X + R × X), as EPSG does. The
    /// difference is s R |X|: nothing for frames of today, up to millimetres for old datums (D.2).
    ///
    /// # Errors
    /// `not-finite`.
    pub fn with_scaled_rotation(
        translation_m: Row,
        rotation_rad: Row,
        convention: RotationConvention,
        scale: f64,
    ) -> Result<Self> {
        Self::new(translation_m, rotation_rad.map(|r| r * (1.0 + scale)), convention, scale)
    }

    /// The transformed position, metres (D.2). Small-angle form, as published parameters need it.
    #[must_use]
    pub fn forward(&self, x_m: Row) -> Row {
        let turned = add(x_m.map(|v| v * (1.0 + self.scale)), cross(self.rotation_rad, x_m));
        add(self.translation_m, turned)
    }

    /// The exact inverse of [`Helmert::forward`], not the one with all signs turned (D.2).
    #[must_use]
    pub fn inverse(&self, x_m: Row) -> Row {
        let y = add(x_m, self.translation_m.map(|t| -t));
        let (c, r) = (1.0 + self.scale, self.rotation_rad);
        let along = dot(r, y);
        let divisor = c * (c * c + dot(r, r));
        let turned = cross(r, y).map(|v| -c * v);
        let sum = add(add(y.map(|v| c * c * v), turned), r.map(|v| v * along));
        sum.map(|v| v / divisor)
    }

    /// The position by three full rotations R(Z) R(Y) R(X) instead of small angles, for large
    /// rotations such as a site calibration (D.2). With published parameters use
    /// [`Helmert::forward`]: they were estimated with small angles.
    #[must_use]
    pub fn forward_by_full_rotation(&self, x_m: Row) -> Row {
        let turned = self.full_rotation().times(x_m);
        add(self.translation_m, turned.map(|v| v * (1.0 + self.scale)))
    }

    /// The inverse of [`Helmert::forward_by_full_rotation`].
    #[must_use]
    pub fn inverse_by_full_rotation(&self, x_m: Row) -> Row {
        let y = add(x_m, self.translation_m.map(|t| -t));
        self.full_rotation().after_row(y).map(|v| v / (1.0 + self.scale))
    }

    fn full_rotation(&self) -> Matrix3 {
        let [(sx, cx), (sy, cy), (sz, cz)] = self.rotation_rad.map(f64::sin_cos);
        let about_x = Matrix3([[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]]);
        let about_y = Matrix3([[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]]);
        let about_z = Matrix3([[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]]);
        about_z.product(&about_y).product(&about_x)
    }

    /// The derivatives of X' (rows) by X (columns): (1 + s) I + \[R\]× (D.2, D.9).
    #[must_use]
    pub fn by_position(&self) -> Matrix3 {
        let ([rx, ry, rz], c) = (self.rotation_rad, 1.0 + self.scale);
        Matrix3([[c, -rz, ry], [rz, c, -rx], [-ry, rx, c]])
    }

    /// The derivatives of X' (rows) by Tx, Ty, Tz, s, Rx, Ry, Rz (columns), rotations in the
    /// position vector convention (D.2). Scale the last four columns before you solve with them.
    #[must_use]
    pub const fn by_parameters([x, y, z]: Row) -> [[f64; 7]; 3] {
        [[1.0, 0.0, 0.0, x, 0.0, z, -y], [0.0, 1.0, 0.0, y, -z, 0.0, x], [0.0, 0.0, 1.0, z, y, -x, 0.0]]
    }

    /// The covariance of X' from that of X, both in the order X, Y, Z (D.9). The errors of the
    /// parameters are not in it: the sources of D.5 publish none.
    ///
    /// # Errors
    /// `component-mismatch`.
    pub fn propagate(&self, covariance: &Covariance, inverse: bool) -> Result<Covariance> {
        let matrix = if inverse {
            let [a, b, c] =
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|unit| self.inverse_direction(unit));
            Matrix3([a, b, c]).transposed()
        } else {
            self.by_position()
        };
        matrix.propagate(covariance, &Component::ECEF, &Component::ECEF)
    }

    fn inverse_direction(&self, y: Row) -> Row {
        Self { translation_m: [0.0; 3], ..*self }.inverse(y)
    }
}

/// Fourteen parameters: seven values at an epoch and their rates per year (D.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeDependentHelmert {
    /// The values at the reference epoch.
    pub at_epoch: Helmert,
    /// The rates per year.
    pub per_year: Helmert,
    /// The reference epoch, decimal year.
    pub epoch: DecimalYear,
}

impl TimeDependentHelmert {
    /// The parameters at the epoch of the coordinates: P(t) = P(t₀) + Ṗ (t − t₀) (D.2).
    #[must_use]
    pub fn at(&self, epoch: DecimalYear) -> Helmert {
        let years = epoch.years() - self.epoch.years();
        let moved = |value: Row, rate: Row| add(value, rate.map(|r| r * years));
        Helmert {
            translation_m: moved(self.at_epoch.translation_m, self.per_year.translation_m),
            rotation_rad: moved(self.at_epoch.rotation_rad, self.per_year.rotation_rad),
            scale: self.at_epoch.scale + self.per_year.scale * years,
        }
    }

    /// The velocity in the target frame from that in the source frame, metres per year, at a
    /// position (D.2): v' = v + Ṫ + ṡ X + Ṙ × X. Good to 1e-8 of the velocity.
    #[must_use]
    pub fn velocity_forward(&self, x_m: Row, velocity_m_per_year: Row) -> Row {
        add(velocity_m_per_year, self.frame_velocity(x_m))
    }

    /// The velocity in the source frame from that in the target frame.
    #[must_use]
    pub fn velocity_inverse(&self, x_m: Row, velocity_m_per_year: Row) -> Row {
        add(velocity_m_per_year, self.frame_velocity(x_m).map(|v| -v))
    }

    fn frame_velocity(&self, x_m: Row) -> Row {
        // Without the full coordinates in between, which would cost seven digits.
        let rate = &self.per_year;
        add(rate.translation_m, add(x_m.map(|v| v * rate.scale), cross(rate.rotation_rad, x_m)))
    }
}

/// What a published record serves for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordUse {
    /// Transformations between frames take it.
    Path,
    /// It defines a frame, and other records are linked to it.
    Definition,
    /// A second publication of the same relation.
    Comparison,
}

/// A published transformation between two frames, with its source (D.1, D.5).
#[derive(Debug, Clone, PartialEq)]
pub struct FrameTransformation {
    /// The stable name of the record.
    pub id: &'static str,
    /// The source frame, a name of [`crate::frames`].
    pub from: &'static str,
    /// The target frame.
    pub to: &'static str,
    /// The parameters.
    pub parameters: TimeDependentHelmert,
    /// How the publisher prints the rotations. The parameters are already turned.
    pub printed_convention: RotationConvention,
    /// What it serves for.
    pub serves: RecordUse,
    /// Whether the publisher calls it beta: it may change.
    pub beta: bool,
    /// The publication.
    pub source: &'static str,
    /// What to know about it.
    pub note: Option<&'static str>,
}

fn read(line: &'static str) -> Result<FrameTransformation> {
    let all: [&str; 23] = fields(line)?;
    let [id, from, to, convention, epoch, tx, ty, tz, rx, ry, rz, s, ..] = all;
    let [.., dtx, dty, dtz, drx, dry, drz, ds, serves, state, source, note] = all;
    let convention = match convention {
        "position-vector" => RotationConvention::PositionVector,
        "coordinate-frame" => RotationConvention::CoordinateFrame,
        _ => return Err(damaged(line)),
    };
    let three = |texts: [&str; 3], unit: f64| {
        let [a, b, c] = texts.map(|text| number(text, line).map(|value| value * unit));
        Ok::<_, Error>([a?, b?, c?])
    };
    let seven = |t, r, s| Helmert::new(three(t, 1e-3)?, three(r, MAS)?, convention, number(s, line)? * 1e-9);
    Ok(FrameTransformation {
        id,
        from,
        to,
        parameters: TimeDependentHelmert {
            at_epoch: seven([tx, ty, tz], [rx, ry, rz], s)?,
            per_year: seven([dtx, dty, dtz], [drx, dry, drz], ds)?,
            epoch: DecimalYear::new(number(epoch, line)?)?,
        },
        printed_convention: convention,
        serves: match serves {
            "path" => RecordUse::Path,
            "definition" => RecordUse::Definition,
            "comparison" => RecordUse::Comparison,
            _ => return Err(damaged(line)),
        },
        beta: match state {
            "final" => false,
            "beta" => true,
            _ => return Err(damaged(line)),
        },
        source,
        note: (note != "-").then_some(note),
    })
}

/// All published records of the crate (math/01-geodesy.md, D.1 and D.5).
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn published() -> Result<Vec<FrameTransformation>> {
    rows(PARAMETERS).map(read).collect()
}

/// A Helmert transformation about a local point, the Molodensky-Badekas model (D.3):
/// X' = (1 + s)(I + \[R\]×)(X − P) + P + T. The ten numbers belong together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MolodenskyBadekas {
    about: Helmert,
    pivot_m: Row,
}

impl MolodenskyBadekas {
    /// From translations in metres, rotations in radians in the convention of the publisher, the
    /// scale difference, and the rotation point in the **source** frame.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn new(
        translation_m: Row,
        rotation_rad: Row,
        convention: RotationConvention,
        scale: f64,
        pivot_m: Row,
    ) -> Result<Self> {
        for value in pivot_m {
            finite(value, "rotation point")?;
        }
        let about = Helmert::with_scaled_rotation(translation_m, rotation_rad, convention, scale)?;
        Ok(Self { about, pivot_m })
    }

    /// The transformed position (D.3).
    #[must_use]
    pub fn forward(&self, x_m: Row) -> Row {
        add(self.about.forward(add(x_m, self.pivot_m.map(|p| -p))), self.pivot_m)
    }

    /// The exact inverse (D.3).
    #[must_use]
    pub fn inverse(&self, x_m: Row) -> Row {
        add(self.about.inverse(add(x_m, self.pivot_m.map(|p| -p))), self.pivot_m)
    }

    /// The same transformation as seven parameters about the centre of the Earth (D.3).
    #[must_use]
    pub fn as_helmert(&self) -> Helmert {
        Helmert { translation_m: self.forward([0.0; 3]), ..self.about }
    }
}
