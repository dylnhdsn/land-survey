//! The parallel of a polyline, with mitred corners.
//!
//! Reference: `docs/research/math/04-cogo.md` A.7. The parallel of a line is
//! [`crate::Line::parallel`], that of a curve [`crate::Curve::parallel`].

use crate::ROUNDING_M;
use crate::error::{Error, Result, finite};
use crate::figure::Shape;
use crate::intersect::{Element, Line, Segment, intersect};
use crate::plane::{Point, Turn, Vector, inverse};
use landsurvey_core::Angle;

/// What replaces a mitre that is longer than allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LongMitre {
    /// A straight line between the ends of the two offset segments.
    Bevel,
    /// An arc around the corner. Where the widths differ there is no such arc, and a bevel is used.
    Round,
}

/// The parallel of a polyline.
#[derive(Debug, Clone, PartialEq)]
pub struct OffsetLine {
    /// The vertices, one more than sides.
    pub vertices: Vec<Point>,
    /// The sides between them. All are straight but the arcs of [`LongMitre::Round`].
    pub sides: Vec<Shape>,
    /// Indices of the segments that vanished, from 0. Their neighbours were brought together.
    pub vanished: Vec<usize>,
    /// Pairs of straight sides, from 0, that cross each other. The loops between them do not belong
    /// to the parallel; they are reported and **not** removed.
    pub crossings: Vec<(usize, usize)>,
}

/// One segment that is still part of the parallel.
struct Strip {
    index: usize,
    line: Line,
    width: f64,
    length: f64,
}

enum Corner {
    Mitre(Point),
    Open(Point, Point, bool),
}

/// The parallel of a polyline at an offset, right positive: math/04-cogo.md, A.7.
///
/// `widths_m` has one offset for each segment, or a single one for all. `mitre_limit` is the
/// greatest length of a mitre divided by the offset, often 2 to 4 and at least 1; beyond it an
/// **outer** corner is finished as `long_mitre` says.
///
/// Near the cases without a solution: where the line doubles back, the outer corner is always open
/// and gets the finish. Where the widths differ on segments that run on nearly straight, a jog
/// joins them. A segment whose parallel has no length left is dropped and named in
/// [`OffsetLine::vanished`]. Loops are named, not removed.
///
/// # Errors
/// `offset-vanishes` when the first or the last segment vanishes, since then the end of the
/// parallel is not defined, or when the neighbours of a vanished one do not meet. `zero-length`
/// for equal neighbouring vertices, `too-few`, `count-mismatch`, `out-of-range`.
pub fn offset_polyline(
    vertices: &[Point],
    widths_m: &[f64],
    mitre_limit: f64,
    long_mitre: LongMitre,
) -> Result<OffsetLine> {
    if vertices.len() < 2 {
        return Err(Error::TooFew { what: "vertices", needed: 2, found: vertices.len() });
    }
    let segments = vertices.len() - 1;
    let widths = match widths_m {
        [one] => vec![*one; segments],
        many if many.len() == segments => many.to_vec(),
        many => {
            return Err(Error::CountMismatch { what: "offsets", needed: segments, found: many.len() });
        }
    };
    if finite("mitre limit", mitre_limit)? < 1.0 {
        return Err(landsurvey_core::Error::OutOfRange {
            quantity: "mitre limit",
            value: mitre_limit.to_string(),
            allowed: "1 or more",
        }
        .into());
    }
    let mut strips = Vec::with_capacity(segments);
    for (index, (pair, width)) in vertices.windows(2).zip(widths).enumerate() {
        if let [from, to] = pair {
            let whole = inverse(*from, *to)?;
            finite("offset", width)?;
            let line = Line { through: *from, azimuth: whole.azimuth };
            strips.push(Strip { index, line, width, length: whole.distance_m });
        }
    }
    let mut vanished = Vec::new();
    loop {
        let corners = strips
            .windows(2)
            .map(|pair| match pair {
                [before, after] => corner(before, after, mitre_limit, long_mitre),
                _ => Err(Error::OffsetVanishes { segment: 0 }),
            })
            .collect::<Result<Vec<_>>>()?;
        // What is left of every strip between its two corners, as a share of its old length.
        let mut worst: Option<(usize, f64)> = None;
        for (i, strip) in strips.iter().enumerate() {
            let start = match i.checked_sub(1).and_then(|before| corners.get(before)) {
                Some(Corner::Mitre(point) | Corner::Open(_, point, _)) => strip.line.locate(*point).along_m,
                None => 0.0,
            };
            let end = match corners.get(i) {
                Some(Corner::Mitre(point) | Corner::Open(point, _, _)) => strip.line.locate(*point).along_m,
                None => strip.length,
            };
            let share = (end - start) / strip.length;
            if share <= 0.0 && worst.is_none_or(|(_, least)| share < least) {
                worst = Some((i, share));
            }
        }
        if let Some((i, _)) = worst {
            let last = strips.len() - 1;
            let gone = strips.remove(i);
            if i == 0 || i == last {
                return Err(Error::OffsetVanishes { segment: gone.index });
            }
            vanished.push(gone.index);
            continue;
        }
        vanished.sort_unstable();
        return finish(&strips, corners, vanished);
    }
}

fn corner(before: &Strip, after: &Strip, limit: f64, finish: LongMitre) -> Result<Corner> {
    let bend = before.line.azimuth.deflection_to(after.line.azimuth);
    let (w1, w2) = (before.width, after.width);
    let widest = w1.abs().max(w2.abs());
    let neighbours = after.index == before.index + 1;
    if !neighbours {
        // Something between them has vanished: bring the two parallels together.
        let lines = [before, after].map(|strip| Element::Line(strip.line.parallel(strip.width)));
        let [first, second] = &lines;
        return intersect(first, second, ROUNDING_M)
            .and_then(super::Solutions::only)
            .map(|crossing| Corner::Mitre(crossing.point))
            .map_err(|_| Error::OffsetVanishes { segment: before.index + 1 });
    }
    let vertex = after.line.through;
    let (u1, u2) = (Vector::along(before.line.azimuth), Vector::along(after.line.azimuth));
    let ends = (vertex.moved(u1.right().times(w1)), vertex.moved(u2.right().times(w2)));
    let same_width = w1 == w2;
    let half_cosine = (bend.radians() / 2.0).cos();
    // The vector from the corner to its place in the parallel.
    let mitre = if same_width {
        // |r₁ + r₂|² = 2 (1 + r₁·r₂), and 1 + r₁·r₂ = 2 cos²(δ/2).
        u1.right().plus(u2.right()).times(w1 / (2.0 * half_cosine * half_cosine))
    } else {
        u2.times(w1).plus(u1.times(-w2)).times(1.0 / bend.sin())
    };
    let is_long = mitre.length().is_nan() || mitre.length() > limit * widest;
    // The parallel lies outside the corner when it is on the other side than the bend.
    // Where the line doubles back the sense of the bend is only rounding, and there is no inside.
    let is_outer = bend.radians() * (w1 + w2) <= 0.0 || half_cosine < 1e-9;
    if widest == 0.0 {
        Ok(Corner::Mitre(vertex))
    } else if is_long && (is_outer || (!same_width && bend.sin().abs() < 0.1)) {
        Ok(Corner::Open(ends.0, ends.1, finish == LongMitre::Round && same_width))
    } else if mitre.length().is_finite() && half_cosine > 1e-9 {
        Ok(Corner::Mitre(vertex.moved(mitre)))
    } else {
        Err(Error::OffsetVanishes { segment: after.index })
    }
}

fn finish(strips: &[Strip], corners: Vec<Corner>, vanished: Vec<usize>) -> Result<OffsetLine> {
    let (Some(first), Some(last)) = (strips.first(), strips.last()) else {
        return Err(Error::OffsetVanishes { segment: 0 });
    };
    let mut line = OffsetLine {
        vertices: vec![first.line.point_at(0.0, first.width)],
        sides: Vec::new(),
        vanished,
        crossings: Vec::new(),
    };
    for (corner, pair) in corners.into_iter().zip(strips.windows(2)) {
        line.sides.push(Shape::Straight);
        match (corner, pair) {
            (Corner::Mitre(point), _) => line.vertices.push(point),
            (Corner::Open(end, start, round), [before, after]) => {
                let bend = before.line.azimuth.deflection_to(after.line.azimuth);
                line.vertices.extend([end, start]);
                // Outside a corner the arc turns away from the side of the offset.
                line.sides.push(match Turn::of(-before.width) {
                    Some(turn) if round => Shape::Arc { turn, central_angle: bend.abs() },
                    _ => Shape::Straight,
                });
            }
            _ => {}
        }
    }
    line.sides.push(Shape::Straight);
    line.vertices.push(last.line.point_at(last.length, last.width));

    let straight: Vec<(usize, Segment)> = line
        .vertices
        .windows(2)
        .zip(&line.sides)
        .enumerate()
        .filter_map(|(i, (pair, shape))| match (pair, shape) {
            ([from, to], Shape::Straight) if from != to => Some((i, Segment { from: *from, to: *to })),
            _ => None,
        })
        .collect();
    for (n, (i, a)) in straight.iter().enumerate() {
        for (j, b) in straight.iter().skip(n + 1).filter(|(j, _)| *j > i + 1) {
            let common = intersect(&Element::Segment(*a), &Element::Segment(*b), ROUNDING_M);
            if common.is_ok_and(|all| all.within().is_ok()) {
                line.crossings.push((*i, *j));
            }
        }
    }
    Ok(line)
}

/// Length of the mitre at a corner, from the old vertex to the new one, for one width:
/// math/04-cogo.md, A.7. Infinite where the line doubles back.
#[must_use]
pub fn mitre_length_m(offset_m: f64, deflection: Angle) -> f64 {
    offset_m.abs() / (deflection * 0.5).cos().abs()
}
