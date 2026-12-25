//! The parallel of a polyline, with mitred corners.
//!
//! Reference: `docs/research/math/04-cogo.md` A.7. The parallel of a line is
//! [`crate::Line::parallel`], that of a curve [`crate::Curve::parallel`].

use crate::ROUNDING_M;
use crate::curve::Curve;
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
    /// The loops that were taken out where the raw parallel crossed itself, in running order.
    pub loops: Vec<RemovedLoop>,
    /// Sides of the result that come nearer to the old line than the smallest offset, from 0. Empty
    /// in the usual case. A side is named when another part of the old line runs close by, for
    /// example near an end of the line, where no crossing shows what to take out. Bevels and jogs
    /// are not named.
    pub too_close: Vec<usize>,
}

/// A loop between two sides of the raw parallel that crossed each other.
#[derive(Debug, Clone, PartialEq)]
pub struct RemovedLoop {
    /// The first and the last side of the loop, by their numbers in the raw parallel: from 0,
    /// finished corners included. These two cross.
    pub between: (usize, usize),
    /// The corners of the loop. It starts and ends at the first one, where the two sides cross.
    pub corners: Vec<Point>,
    /// The sides between them, as many as corners.
    pub sides: Vec<Shape>,
    /// Length of the loop.
    pub length_m: f64,
    /// Whether the whole loop keeps the smallest offset from the old line. Such a loop is a true
    /// second part of the parallel, cut off by a narrow place: a bay behind its entrance. The
    /// others are left over from the construction and mean nothing.
    pub is_island: bool,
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
/// [`OffsetLine::vanished`]. Where the parallel crosses itself, the loop between is taken out and
/// named in [`OffsetLine::loops`], so the result is one line without crossings from the start of
/// the parallel to its end. The parallel of a **closed** line is not made here.
///
/// # Errors
/// `offset-vanishes` when the first or the last segment vanishes, since then the end of the
/// parallel is not defined, or when the neighbours of a vanished one do not meet. `zero-length`
/// for equal neighbouring vertices, `self-crossing` when the old line crosses or touches itself, `too-few`, `count-mismatch`, `out-of-range`.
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
    check_old(vertices)?;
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
        return finish(&strips, corners, vanished, vertices);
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

fn finish(strips: &[Strip], corners: Vec<Corner>, vanished: Vec<usize>, old: &[Point]) -> Result<OffsetLine> {
    let (Some(first), Some(last)) = (strips.first(), strips.last()) else {
        return Err(Error::OffsetVanishes { segment: 0 });
    };
    let mut line = OffsetLine {
        vertices: vec![first.line.point_at(0.0, first.width)],
        sides: Vec::new(),
        vanished,
        loops: Vec::new(),
        too_close: Vec::new(),
    };
    let mut bevels = Vec::new();
    for (corner, pair) in corners.into_iter().zip(strips.windows(2)) {
        line.sides.push(Shape::Straight);
        match (corner, pair) {
            (Corner::Mitre(point), _) => line.vertices.push(point),
            (Corner::Open(end, start, round), [before, after]) => {
                let bend = before.line.azimuth.deflection_to(after.line.azimuth);
                line.vertices.extend([end, start]);
                bevels.push(line.sides.len());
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

    remove_loops(line, bevels, &strips.iter().map(|strip| strip.width).collect::<Vec<_>>(), old)
}

/// One side of the raw parallel, with its number there.
type RawSide = (usize, Element);

fn elements_of(vertices: &[Point], sides: &[Shape]) -> Result<Vec<RawSide>> {
    let mut found = Vec::with_capacity(sides.len());
    for (i, (pair, shape)) in vertices.windows(2).zip(sides).enumerate() {
        let [from, to] = pair else { continue };
        match shape {
            _ if from.distance_m(*to) <= ROUNDING_M => {}
            Shape::Straight => found.push((i, Element::Segment(Segment { from: *from, to: *to }))),
            Shape::Arc { turn, central_angle } => {
                found.push((i, Element::Curve(Curve::from_ends(*from, *to, *turn, *central_angle)?)));
            }
        }
    }
    Ok(found)
}

/// The first place on `side` where a later side, not the next one, crosses it: distance along both,
/// and the position of the later side in `rest`.
fn first_crossing(side: &Element, rest: &[RawSide]) -> Option<(f64, f64, usize)> {
    let mut first: Option<(f64, f64, usize)> = None;
    for (position, (_, later)) in rest.iter().enumerate().skip(1) {
        let Ok(all) = intersect(side, later, ROUNDING_M).and_then(super::Solutions::within) else { continue };
        for crossing in all.all() {
            if let (Some(here), Some(there)) = (crossing.first.along_m(), crossing.second.along_m())
                && first.is_none_or(|(least, ..)| here <= least)
            {
                first = Some((here, there, position));
            }
        }
    }
    first
}

fn length_of(element: &Element) -> f64 {
    match element {
        Element::Segment(segment) => segment.length_m(),
        Element::Curve(curve) => curve.length_m(),
        Element::Line(_) | Element::Circle(_) => 0.0,
    }
}

/// The part of a side between two distances along it. `None` when nothing is left.
fn part(element: &Element, from_m: f64, to_m: f64) -> Result<Option<Element>> {
    if to_m - from_m <= ROUNDING_M {
        return Ok(None);
    }
    Ok(Some(match element {
        Element::Segment(segment) => {
            let along = segment.from.to(segment.to).times(1.0 / segment.length_m());
            let at = |distance: f64| segment.from.moved(along.times(distance));
            let to = if to_m >= segment.length_m() { segment.to } else { at(to_m) };
            Element::Segment(Segment { from: if from_m <= 0.0 { segment.from } else { at(from_m) }, to })
        }
        Element::Curve(curve) => Element::Curve(curve.part(from_m.max(0.0), to_m.min(curve.length_m()))?),
        Element::Line(_) | Element::Circle(_) => return Ok(None),
    }))
}

/// Whether a side keeps the distance `clear_m` from the old line.
fn keeps_clear(element: &Element, old: &[Point], clear_m: f64) -> bool {
    // Two segments that do not cross are closest at an end of one of them.
    let limit = clear_m - 1e-6;
    let probes = match element {
        Element::Segment(segment) => vec![segment.from, segment.to],
        Element::Curve(curve) => vec![curve.start(), curve.at(curve.length_m() / 2.0), curve.end()],
        Element::Line(_) | Element::Circle(_) => Vec::new(),
    };
    let from_old = old.windows(2).all(|pair| match pair {
        [from, to] => {
            let side = Segment { from: *from, to: *to };
            probes.iter().all(|probe| side.nearest(*probe).1 >= limit)
        }
        _ => true,
    });
    let to_old = |segment: &Segment| old.iter().all(|vertex| segment.nearest(*vertex).1 >= limit);
    from_old && if let Element::Segment(segment) = element { to_old(segment) } else { true }
}

fn ends(side: &Element) -> (Point, Point) {
    match side {
        Element::Curve(curve) => (curve.start(), curve.end()),
        Element::Segment(segment) => (segment.from, segment.to),
        Element::Line(line) => (line.through, line.through),
        Element::Circle(circle) => (circle.centre, circle.centre),
    }
}

fn shape_of(side: &Element) -> Shape {
    match side {
        Element::Curve(curve) => {
            Shape::Arc { turn: curve.turn(), central_angle: curve.elements().central_angle() }
        }
        _ => Shape::Straight,
    }
}

/// Divides a closed chain at every place where it crosses itself, until no part does.
fn simple_loops(chain: Vec<RawSide>) -> Result<Vec<Vec<RawSide>>> {
    let (mut open, mut simple) = (vec![chain], Vec::new());
    while let Some(chain) = open.pop() {
        // The first and the last side meet at the start of the chain; that is no crossing.
        let found = chain.iter().enumerate().find_map(|(i, (_, side))| {
            let rest = chain.get(i + 1..chain.len() - usize::from(i == 0)).unwrap_or_default();
            first_crossing(side, rest).map(|(here, there, later)| (i, here, i + 1 + later, there))
        });
        let Some((i, here, j, there)) = found else {
            simple.push(chain);
            continue;
        };
        let (mut inner, mut outer) = (Vec::new(), Vec::new());
        for (position, (number, side)) in chain.iter().enumerate() {
            let whole = length_of(side);
            let add = |list: &mut Vec<RawSide>, from, to| -> Result<()> {
                list.extend(part(side, from, to)?.map(|piece| (*number, piece)));
                Ok(())
            };
            if position == i {
                add(&mut outer, 0.0, here)?;
                add(&mut inner, here, whole)?;
            } else if position == j {
                add(&mut inner, 0.0, there)?;
                add(&mut outer, there, whole)?;
            } else {
                add(if position > i && position < j { &mut inner } else { &mut outer }, 0.0, whole)?;
            }
        }
        // A part of fewer sides than the chain, or shorter: this comes to an end.
        open.extend([outer, inner]);
    }
    Ok(simple)
}

fn removed(chain: &[RawSide], old: &[Point], clear_m: f64) -> Option<RemovedLoop> {
    let ((first, _), (last, _)) = (chain.first()?, chain.last()?);
    Some(RemovedLoop {
        between: (*first, *last),
        corners: chain.iter().map(|(_, side)| ends(side).0).collect(),
        sides: chain.iter().map(|(_, side)| shape_of(side)).collect(),
        length_m: chain.iter().map(|(_, side)| length_of(side)).sum(),
        is_island: chain.iter().all(|(_, side)| keeps_clear(side, old, clear_m)),
    })
}

/// Walks along the raw parallel. Where a later side crosses the present one, the walk goes on along
/// the later one, and what lies between is taken out.
fn remove_loops(raw: OffsetLine, open: Vec<usize>, widths: &[f64], old: &[Point]) -> Result<OffsetLine> {
    let clear_m = widths.iter().fold(f64::INFINITY, |least, width| least.min(width.abs()));
    let sides = elements_of(&raw.vertices, &raw.sides)?;
    let mut kept: Vec<RawSide> = Vec::with_capacity(sides.len());
    let mut loops = Vec::new();
    let mut position = 0;
    let mut start_m = 0.0;
    while let Some((number, whole)) = sides.get(position) {
        let length = length_of(whole);
        let here = part(whole, start_m, length)?;
        let rest = sides.get(position + 1..).unwrap_or_default();
        let crossing = here.as_ref().and_then(|side| first_crossing(side, rest));
        let Some((along, later_along, later)) = crossing else {
            kept.extend(here.map(|side| (*number, side)));
            position += 1;
            start_m = 0.0;
            continue;
        };
        kept.extend(part(whole, start_m, start_m + along)?.map(|side| (*number, side)));
        let next = position + 1 + later;
        let mut taken: Vec<RawSide> =
            part(whole, start_m + along, length)?.into_iter().map(|side| (*number, side)).collect();
        taken.extend(rest.iter().take(later).copied());
        if let Some((last, side)) = sides.get(next) {
            taken.extend(part(side, 0.0, later_along)?.map(|side| (*last, side)));
            loops.extend(simple_loops(taken)?.iter().filter_map(|one| removed(one, old, clear_m)));
        }
        position = next;
        start_m = later_along;
    }
    let mut line =
        OffsetLine { vertices: Vec::new(), sides: Vec::new(), loops, too_close: Vec::new(), ..raw };
    for (number, side) in &kept {
        let (from, to) = ends(side);
        if line.vertices.is_empty() {
            line.vertices.push(from);
        }
        if !open.contains(number) && !keeps_clear(side, old, clear_m) {
            line.too_close.push(line.sides.len());
        }
        line.vertices.push(to);
        line.sides.push(shape_of(side));
    }
    Ok(line)
}

/// Refuses a line that crosses or touches itself: its parallel has no clear course.
fn check_old(vertices: &[Point]) -> Result<()> {
    let sides = elements_of(vertices, &vec![Shape::Straight; vertices.len().saturating_sub(1)])?;
    for (i, (number, side)) in sides.iter().enumerate() {
        let rest = sides.get(i + 1..).unwrap_or_default();
        if let Some((.., later)) = first_crossing(side, rest)
            && let Some((other, _)) = rest.get(later)
        {
            return Err(Error::SelfCrossing { sides: (*number, *other) });
        }
    }
    Ok(())
}

/// Length of the mitre at a corner, from the old vertex to the new one, for one width:
/// math/04-cogo.md, A.7. Infinite where the line doubles back.
#[must_use]
pub fn mitre_length_m(offset_m: f64, deflection: Angle) -> f64 {
    offset_m.abs() / (deflection * 0.5).cos().abs()
}
