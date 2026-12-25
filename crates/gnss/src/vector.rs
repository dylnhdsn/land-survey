//! Small vector arithmetic of the crate, in the order X, Y, Z.

pub(crate) use landsurvey_geodesy::matrix::{Row, cross, dot, norm};

pub(crate) fn plus(a: Row, b: Row) -> Row {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax + bx, ay + by, az + bz]
}

pub(crate) fn minus(a: Row, b: Row) -> Row {
    plus(a, times(b, -1.0))
}

pub(crate) fn times(a: Row, factor: f64) -> Row {
    a.map(|value| value * factor)
}

/// The vector with length 1; `None` for a vector without length.
pub(crate) fn unit(a: Row) -> Option<Row> {
    let length = norm(a);
    (length > 0.0 && length.is_finite()).then(|| times(a, 1.0 / length))
}

/// R₃(θ)·a: the same vector in a frame turned by θ about the z axis (0.4).
pub(crate) fn turned_z([x, y, z]: Row, angle_rad: f64) -> Row {
    let (sin, cos) = angle_rad.sin_cos();
    [cos * x + sin * y, cos * y - sin * x, z]
}
