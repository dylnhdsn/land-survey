//! Finds figures, segments and the items of each call.

use super::scan::{Item, Kind, Scan, Token, tokens};
use super::{
    Call, CallShape, CurveCall, CurveKind, DescribedFigure, Digit, Heading, Measure, Reckoned, Units, Unread,
};
use crate::area::AreaUnit;
use crate::plane::Turn;
use crate::stated::{Document, Written};
use landsurvey_core::reading::Found;
use landsurvey_core::{Angle, Foot};
use std::ops::Range;
use std::sync::Arc;

const CURVE_WORDS: [&str; 4] = ["curve", "curves", "arc", "curvature"];

fn found<T>(scan: &Scan<'_>, value: T, range: Range<usize>) -> Found<T> {
    Found { value, place: scan.place(range.start) }
}

/// Step 2: the start words of figures, by their tokens.
fn starts(scan: &Scan<'_>) -> Vec<usize> {
    (0..scan.all.len())
        .filter(|&i| {
            if !scan.is_word(i, &["commencing", "commence", "beginning", "begin"]) {
                return false;
            }
            let before = |back: usize| i.checked_sub(back).map_or("", |at| scan.word(at));
            if before(1) == "of" || before(1) == "the" || scan.word(i + 1) == "of" {
                return false;
            }
            (i + 1..scan.all.len())
                .take_while(|&j| scan.gap(i, j) < 55 && scan.whole(j).is_none())
                .any(|j| scan.is_word(j, &["at", "on", "from"]))
        })
        .collect()
}

/// The end of `point of beginning` or `POB` when it stands at `i`.
fn beginning(scan: &Scan<'_>, i: usize) -> Option<usize> {
    if scan.word(i) == "pob" {
        return Some(i + 1);
    }
    ["point", "place"].iter().find_map(|word| {
        scan.phrase(i, &[word, "of", "beginning"])
            .or_else(|| scan.phrase(i, &[word, "of", "the", "beginning"]))
    })
}

pub(super) fn figures(text: &str, units: Units, document: &Arc<Document>) -> Vec<DescribedFigure> {
    let all = tokens(text);
    let scan = Scan { text, all: &all, units };
    let mut starts = starts(&scan);
    if starts.is_empty() {
        starts.push(0);
    }
    let ends = starts.iter().skip(1).copied().chain([all.len()]).collect::<Vec<_>>();
    starts.iter().zip(ends).filter_map(|(start, end)| figure(&scan, *start..end, document)).collect()
}

fn figure(scan: &Scan<'_>, range: Range<usize>, document: &Arc<Document>) -> Option<DescribedFigure> {
    let first = range.clone().find(|&i| scan.word(i) == "thence")?;
    let cuts = segments(scan, first..range.end);
    let is_strip = |i: usize| {
        scan.is_word(i, &["centerline", "centreline", "strip"])
            || scan.phrase(i, &["center", "line"]).is_some()
            || scan.phrase(i, &["centre", "line"]).is_some()
    };
    let ends = |i: usize| {
        scan.is_word(i, &["point", "place"])
            && scan.word(i + 1) == "of"
            && scan.is_word(i + 2, &["termination", "terminus", "ending"])
    };
    // The caption of a strip stands before the start word.
    let caption = (0..range.start).rev().take_while(|&i| scan.gap(i, range.start) < 400);
    let is_open = range.clone().any(ends)
        || (range.start..first).chain(caption).any(is_strip)
            && !range.clone().skip(first - range.start).any(|i| beginning(scan, i).is_some());

    let mut figure = DescribedFigure {
        start: scan.words(range.start..first),
        tie: Vec::new(),
        sides: Vec::new(),
        has_leading_course: false,
        is_open,
        area_m2: None,
        beside: Vec::new(),
        unread: Vec::new(),
    };
    // Step 13: where the tie ends and where the figure closes.
    let reaches: Vec<(usize, usize, usize)> = cuts
        .iter()
        .enumerate()
        .filter_map(|(k, cut)| cut.clone().find_map(|i| beginning(scan, i).map(|end| (k, i, end))))
        .collect();
    let commences = scan.word(range.start).starts_with("commenc");
    let is_true = |i: usize| i.checked_sub(1).is_some_and(|before| scan.word(before) == "true");
    let tie_end = match reaches.as_slice() {
        [(k, ..), _, ..] if commences => Some(*k),
        [(k, i, _), _, ..] if is_true(*i) => Some(*k),
        [(k, ..)] if commences && k + 1 < cuts.len() => Some(*k),
        _ => None,
    };
    let closing = reaches.iter().find(|(k, ..)| tie_end.is_none_or(|tie| *k > tie)).copied();
    if commences && tie_end.is_none() {
        figure.unread.push(Unread {
            words: figure.start.clone(),
            place: scan.place(range.start),
            reason: "no course ends at the point of beginning before the last one: the figure is taken from the point \
                     of commencement",
        });
    }
    let mut state = Walk { carried: None, document, figure: &mut figure, in_tie: false };
    // Step 3: a direction and at once its distance, directly before the first "thence".
    let leading =
        (range.start..first).rev().find(|&i| scan.quadrant(i).is_some() || scan.cardinal(i).is_some());
    if let Some(from) = leading.filter(|_| tie_end.is_none()) {
        let end = scan.quadrant(from).map(|(_, end)| end).or_else(|| scan.cardinal(from).map(|(_, end)| end));
        let end = end.unwrap_or(from);
        let end = end + usize::from(scan.sign(end) == Some(','));
        let closes = |end: usize| {
            end + 1 == first || end == first || (end + 2 == first && scan.word(end + 1) == "and")
        };
        if scan.distance(end).is_some_and(|(_, end)| closes(end)) {
            state.line(scan, from..first);
            state.figure.has_leading_course = !state.figure.sides.is_empty();
        }
    }
    for (k, cut) in cuts.iter().enumerate() {
        state.in_tie = tie_end.is_some_and(|tie| k <= tie);
        let end = match closing {
            Some((last, _, after)) if last == k => after,
            Some((last, ..)) if k > last => break,
            _ => cut.end,
        };
        let follows = cuts.get(k + 1).is_some_and(|next| runs_along_curve(scan, next));
        state.segment(scan, cut.start..end, follows);
    }
    if let Some((range, _)) = state.carried.take() {
        state.unread(scan, range, "the beginning of a curve, and no curve follows");
    }
    let tail = closing.map_or(first, |(.., after)| after)..range.end;
    figure.area_m2 = area(scan, tail);
    Some(figure)
}

/// Step 3: cuts at each `thence`, in numbered lists, and where a new course follows without one.
fn segments(scan: &Scan<'_>, range: Range<usize>) -> Vec<Range<usize>> {
    let mut cuts = Vec::new();
    let mut list: Option<u32> = None;
    let mut has_course = false;
    for i in range.clone() {
        let number = |wanted: u32| {
            let open = scan.sign(i) == Some('(');
            let at = i + usize::from(open);
            let is_it = scan.whole(at) == Some(wanted) || (open && wanted == 1 && scan.word(at) == "l");
            let closes = if open {
                Some(')') == scan.sign(at + 1)
            } else {
                matches!(scan.sign(at + 1), Some('.' | ')'))
            };
            // Between other tokens, and not the digits of a bracket that was looked at already.
            is_it && closes && i.checked_sub(1).is_none_or(|before| scan.sign(before) != Some('('))
        };
        if scan.word(i) == "thence" {
            cuts.push(i);
            has_course = false;
        } else if scan.word(i) == "courses"
            && (range.start..i).rev().take(12).any(|j| scan.word(j) == "following")
        {
            list = Some(1);
        } else if let Some(wanted) = list.filter(|wanted| number(*wanted)) {
            cuts.push(i);
            list = Some(wanted + 1);
            has_course = false;
        } else if has_course && (scan.sign(i) == Some(';') || scan.word(i) == "and") {
            let mut at = i + 1;
            while scan.word(at) == "and" || scan.sign(at) == Some(',') {
                at += 1;
            }
            let along = || {
                scan.compass(at).is_some()
                    && (at..range.end).take(8).any(|j| scan.phrase(j, &["along", "the", "arc"]).is_some())
            };
            // "and a chord which bears N ..." does not follow directly.
            if (scan.quadrant(at).is_some() || along()) && scan.compass(i.saturating_sub(1)).is_none() {
                cuts.push(i);
                has_course = false;
            }
        } else if scan.quadrant(i).is_some() {
            has_course = true;
        }
    }
    let ends = cuts.iter().skip(1).copied().chain([range.end]).collect::<Vec<_>>();
    cuts.into_iter().zip(ends).map(|(start, end)| start..end).collect()
}

fn runs_along_curve(scan: &Scan<'_>, range: &Range<usize>) -> bool {
    near_curve(scan, range, &["said", "same", "the", "along", "with"])
}

/// Whether one of the words stands closely before "curve" or "arc".
fn near_curve(scan: &Scan<'_>, range: &Range<usize>, names: &[&str]) -> bool {
    let mut words = range.clone().filter(|&i| scan.is_word(i, names));
    words.any(|i| (i + 1..i + 4).any(|j| j < range.end && scan.is_word(j, &CURVE_WORDS)))
}

/// Step 15: the printed area after the closing call.
fn area(scan: &Scan<'_>, range: Range<usize>) -> Option<Found<(f64, Digit<f64>)>> {
    range.clone().find_map(|i| {
        let (value, step, mut at) = scan.mixed(i)?;
        while matches!(scan.sign(at), Some('+' | '/' | '-' | '±')) {
            at += 1;
        }
        let survey = scan.units.foot == Foot::UsSurvey;
        let square = scan.is_word(at, &["square", "sq"]);
        let after = at + 1 + usize::from(scan.sign(at + 1) == Some('.'));
        let (unit, end) = if scan.is_word(at, &["acres", "acre"]) {
            (if survey { AreaUnit::AcreUsSurvey } else { AreaUnit::AcreInternational }, at + 1)
        } else if scan.is_word(at, &["hectares", "hectare"]) {
            (AreaUnit::Hectare, at + 1)
        } else if square && scan.is_word(after, &["feet", "ft", "foot"]) {
            (if survey { AreaUnit::SquareFootUsSurvey } else { AreaUnit::SquareFootInternational }, after + 1)
        } else {
            return None;
        };
        Some(found(scan, (value * unit.square_metres(), Digit(step * unit.square_metres())), i..end))
    })
}

struct Walk<'a> {
    /// The beginning of a curve whose rest is in the next segment, step 10.
    carried: Option<(Range<usize>, CurveCall)>,
    document: &'a Arc<Document>,
    figure: &'a mut DescribedFigure,
    in_tie: bool,
}

impl Walk<'_> {
    fn unread(&mut self, scan: &Scan<'_>, range: Range<usize>, reason: &'static str) {
        self.figure.unread.push(Unread {
            words: scan.words(range.clone()),
            place: scan.place(range.start),
            reason,
        });
    }

    fn call(&mut self, scan: &Scan<'_>, range: Range<usize>, shape: CallShape, after: usize) {
        let place = scan.place(range.start);
        let written = Written {
            document: Arc::clone(self.document),
            place: format!("line {}, column {}", place.line(), place.column().unwrap_or(1)),
            words: scan.words(range.clone()),
        };
        // The words of what the course runs along and to; the numbers are used, not they.
        let along = range.clone().find(|&i| scan.word(i) == "along").map(|i| {
            let stop = (i + 1..range.end)
                .find(|&j| {
                    scan.sign(j) == Some(',')
                        || scan.quadrant(j).is_some()
                        || scan.distance(j).is_some()
                        || scan.word(j) == "through"
                })
                .unwrap_or(range.end);
            scan.words(i + 1..stop)
        });
        let to = (after..range.end)
            .find(|&i| {
                scan.word(i) == "to"
                    && !(scan.word(i + 1) == "the" && scan.is_word(i + 2, &["right", "left"]))
            })
            .map(|i| {
                let last = range.end - usize::from(matches!(scan.sign(range.end - 1), Some(',' | ';' | '.')));
                scan.words(i + 1..last)
            });
        let call = Call {
            written: Arc::new(written),
            place,
            shape,
            along: along.filter(|words| !words.is_empty()),
            to: to.filter(|words| !words.is_empty()),
        };
        if self.in_tie { self.figure.tie.push(call) } else { self.figure.sides.push(call) }
    }

    /// Steps 4 to 10 for one segment. `follows`: the next one runs along a curve.
    fn segment(&mut self, scan: &Scan<'_>, range: Range<usize>, follows: bool) {
        // Step 4. What is taken out leaves blank signs, so that the places stay.
        let mut all = scan.all.to_vec();
        let mut blank = |range: Range<usize>| {
            for token in all.get_mut(range).into_iter().flatten() {
                token.kind = Kind::Sign('\u{0}');
            }
        };
        let mut end = range.end;
        if let Some(cut) = side_tie(scan, &range) {
            self.beside(scan, cut..end, "a tie to another point");
            end = cut;
        }
        for bracket in brackets(scan, range.start..end) {
            self.beside(scan, bracket.clone(), "a second value in brackets");
            blank(bracket);
        }
        let scan = &Scan { all: &all, ..scan.clone() };

        // Step 5.
        let mut pieces = vec![range.start];
        let mut has_item = false;
        for i in range.start..end {
            let opens = scan.word(i) == "beginning" && scan.word(i + 1) == "of"
                || scan.word(i) == "point" && scan.is_word(i + 1, &["on", "of", "being"]);
            let near = || (i..end).any(|j| scan.gap(i, j) < 60 && scan.is_word(j, &CURVE_WORDS));
            if has_item && opens && beginning(scan, i).is_none() && near() {
                pieces.push(i);
                has_item = false;
            }
            has_item |= scan.distance(i).is_some();
        }
        let ends: Vec<usize> = pieces.iter().skip(1).copied().chain([end]).collect();
        let count = pieces.len();
        for (k, piece) in pieces.into_iter().zip(ends).map(|(start, end)| start..end).enumerate() {
            self.piece(scan, piece, k > 0, k + 1 == count && follows);
        }
    }

    fn beside(&mut self, scan: &Scan<'_>, range: Range<usize>, reason: &'static str) {
        self.figure.beside.push(Unread {
            words: scan.words(range.clone()),
            place: scan.place(range.start),
            reason,
        });
    }

    fn piece(&mut self, scan: &Scan<'_>, range: Range<usize>, is_later: bool, follows: bool) {
        let any = |words: &[&str]| range.clone().any(|i| scan.is_word(i, words));
        if any(&["tapered", "spiral"]) {
            return self.unread(
                scan,
                range,
                "a tapered curve or spiral: which one is a question for a person",
            );
        }
        let degree = range
            .clone()
            .find(|&i| scan.sign(i) == Some('°') && (i + 1..i + 3).any(|j| scan.is_word(j, &["curve"])));
        if degree.is_some() {
            return self.unread(scan, range, "a curve by its degree: whether by arc or by chord is not said");
        }
        let has_curve = any(&CURVE_WORDS);
        let mut curve = curve_items(scan, &range);
        let sizes = |curve: &CurveCall| {
            [
                curve.radius.is_some(),
                curve.arc.is_some(),
                curve.chord.is_some(),
                curve.central_angle.is_some(),
            ]
            .iter()
            .filter(|is| **is)
            .count()
        };
        let labelled = curve.radius.is_some()
            || curve.central_angle.is_some()
            || curve.chord_bearing.is_some()
            || curve.radial_bearing.is_some();
        let along = range.clone().any(|i| {
            scan.word(i) == "along"
                && (i..range.end).any(|j| scan.gap(i, j) < 45 && scan.is_word(j, &CURVE_WORDS))
        });
        // "Tangent to said curve, N 18° E, 367 feet" and "to the end of said curve" are lines.
        let own_bearing = range.clone().find(|&i| scan.quadrant(i).is_some()).is_some_and(|i| {
            !range.clone().take_while(|&j| j < i).any(|j| {
                scan.is_word(j, &["chord", "radial", "radius", "tangent", "along", "center", "point"])
            }) || range
                .clone()
                .next()
                .is_some_and(|first| scan.phrase(first + 1, &["tangent", "to"]).is_some())
        });
        let is_curve = curve.central_angle.is_some()
            || (has_curve && (labelled || along) && !own_bearing)
            || (has_curve && is_later && (curve.side.is_some() || curve.kind.is_some() || labelled));
        if !is_curve {
            if is_later {
                return;
            }
            return self.line(scan, range);
        }
        curve.goes_on = !is_later && near_curve(scan, &range, &["said", "same"]);
        let mut whole = range.clone();
        if let Some((before, begun)) = self.carried.take() {
            curve = CurveCall {
                radius: curve.radius.or(begun.radius),
                central_angle: curve.central_angle.or(begun.central_angle),
                arc: curve.arc.or(begun.arc),
                chord: curve.chord.or(begun.chord),
                chord_bearing: curve.chord_bearing.or(begun.chord_bearing),
                tangent_bearing: curve.tangent_bearing.or(begun.tangent_bearing),
                radial_bearing: curve.radial_bearing.or(begun.radial_bearing),
                side: curve.side.or(begun.side),
                concave: curve.concave.or(begun.concave),
                general: curve.general.or(begun.general),
                kind: curve.kind.or(begun.kind),
                goes_on: false,
            };
            whole.start = before.start;
        }
        if is_later && (follows || sizes(&curve) < 2) {
            self.carried = Some((whole, curve));
            return;
        }
        if sizes(&curve) == 0 || (sizes(&curve) == 1 && !curve.goes_on) {
            return self.unread(scan, whole, "a curve with fewer than two of radius, angle, arc and chord");
        }
        let after = range
            .clone()
            .rev()
            .find(|&i| scan.distance(i).is_some() || scan.dms(i).is_some())
            .map_or(range.start, |i| i + 1);
        self.call(scan, whole, CallShape::Curve(Box::new(curve)), after);
    }

    /// Steps 7 and 8.
    fn line(&mut self, scan: &Scan<'_>, range: Range<usize>) {
        let quadrant = first(range.clone(), |i| scan.quadrant(i));
        let azimuth = || {
            range.clone().find(|&i| scan.word(i) == "azimuth").and_then(|i| {
                let (value, end) = scan.after(i + 1, |j| scan.dms(j))?;
                Some((value, i..end))
            })
        };
        let stated = |(angle, Digit(last_digit)): (Angle, Digit<Angle>)| {
            Heading::Stated(Reckoned { angle, last_digit })
        };
        let mut heading = quadrant.or_else(azimuth).map(|(value, at)| (value.map(stated), at));
        if heading.is_none() {
            heading = turned(scan, &range).map(|(value, at)| (Ok(value), at));
        }
        let has_degrees =
            range.clone().any(|i| scan.sign(i) == Some('°') || scan.is_word(i, &["degrees", "degree"]));
        if heading.is_none() && has_degrees {
            return self.unread(scan, range, "a direction in degrees that is no bearing");
        }
        if heading.is_none() {
            heading = cardinal(scan, &range).map(|(value, at)| (Ok(value), at));
        }
        let distance = |at: &Range<usize>| line_distance(scan, &range, at);
        let Some((heading, at)) = heading else {
            let goes_on = range.clone().find(|&i| scan.is_word(i, &["continuing", "continue"]));
            let parallel = range.clone().any(|i| scan.is_word(i, &["parallel", "along"]));
            if let Some(i) = goes_on.filter(|_| !parallel)
                && let Some((Ok(length), end)) = distance(&(i..i + 1))
            {
                let shape = CallShape::Line { heading: found(scan, Heading::Continued, i..i + 1), length };
                return self.call(scan, range, shape, end);
            }
            let is_lead = range.clone().any(|i| scan.word(i) == "following");
            let has_number = range.clone().any(|i| scan.distance(i).is_some());
            if is_lead && !has_number {
                return;
            }
            let reason = if has_number { "a distance without an exact direction" } else { "no number" };
            return self.unread(scan, range, reason);
        };
        let heading = match heading {
            Ok(heading) => found(scan, heading, at.clone()),
            Err(reason) => return self.unread(scan, range, reason),
        };
        match distance(&at) {
            Some((Ok(length), end)) => {
                self.call(scan, range, CallShape::Line { heading, length }, end.max(at.end));
            }
            Some((Err(reason), _)) => self.unread(scan, range, reason),
            None => self.unread(scan, range, "a direction without a distance"),
        }
    }
}

type At<T> = (Result<T, &'static str>, Range<usize>);

fn first<T>(range: Range<usize>, item: impl Fn(usize) -> Item<T>) -> Option<At<T>> {
    let end = range.end;
    range
        .into_iter()
        .find_map(|i| item(i).filter(|(_, last)| *last <= end).map(|(value, last)| (value, i..last)))
}

/// Right angles and deflections.
fn turned(scan: &Scan<'_>, range: &Range<usize>) -> Option<(Heading, Range<usize>)> {
    let side = |from: usize| {
        (from..range.end).take_while(|&j| scan.gap(from, j) < 45).find_map(|j| match scan.word(j) {
            "right" if !scan.is_word(j + 1, &["angle", "angles", "of"]) => Some(Turn::Right),
            "left" => Some(Turn::Left),
            _ => None,
        })
    };
    for i in range.clone() {
        if scan.word(i) == "right" && scan.is_word(i + 1, &["angle", "angles"]) {
            let by = Reckoned { angle: Angle::RIGHT, last_digit: Angle::from_degrees(0.0) };
            return Some((Heading::Turned { by, side: side(i + 2) }, i..i + 2));
        }
        if scan.is_word(i, &["deflecting", "deflection"]) {
            let (Ok((angle, Digit(last_digit))), end) = scan.after(i + 1, |j| scan.dms(j))? else {
                return None;
            };
            let by = Reckoned { angle, last_digit };
            return Some((Heading::Turned { by, side: side(i + 1) }, i..end));
        }
    }
    None
}

fn cardinal(scan: &Scan<'_>, range: &Range<usize>) -> Option<(Heading, Range<usize>)> {
    let all: Vec<(Angle, Range<usize>)> =
        range.clone().filter_map(|i| scan.cardinal(i).map(|(angle, end)| (angle, i..end))).collect();
    let near = all
        .iter()
        .find(|(_, at)| scan.after(at.end, |j| scan.distance(j)).is_some() && names_no_side(scan, at.end));
    let (angle, at) = near.or_else(|| all.iter().find(|(_, at)| names_no_side(scan, at.end)))?;
    let last_digit = Angle::from_degrees(0.0);
    Some((Heading::Stated(Reckoned { angle: *angle, last_digit }), at.clone()))
}

/// Whether a compass word before token `i` is a direction and no name, such as "the west line of".
fn names_no_side(scan: &Scan<'_>, i: usize) -> bool {
    const NOUNS: [&str; 12] = [
        "line", "corner", "side", "boundary", "half", "quarter", "one", "right", "limit", "of", "and",
        "along",
    ];
    scan.sign(i) != Some('-') && !scan.is_word(i, &NOUNS)
}

/// Step 8: the distance that belongs to a direction, and the token after it.
fn line_distance(
    scan: &Scan<'_>,
    range: &Range<usize>,
    heading: &Range<usize>,
) -> Option<(Result<Found<Measure>, &'static str>, usize)> {
    let next = (heading.end..range.end).find(|&i| scan.quadrant(i).is_some()).unwrap_or(range.end);
    // "10.00 feet North of" is an offset and no course.
    let is_offset = |end: usize| scan.compass(end).is_some_and(|(_, after)| scan.word(after) == "of");
    let distances = |range: Range<usize>| {
        let mut list: Vec<At<Measure>> = Vec::new();
        for i in range {
            // A size of something, such as "a 1/2 inch pipe", has another unit and is no distance.
            if list.last().is_some_and(|(_, at)| at.contains(&i)) {
                continue;
            }
            if let Some((value, end)) = scan.distance(i).filter(|(_, end)| !is_offset(*end)) {
                list.push((value, i..end));
            }
        }
        list
    };
    let made = |(value, at): &At<Measure>| (value.map(|value| found(scan, value, at.clone())), at.end);
    let after = distances(heading.end..next);
    let named = (heading.end..next)
        .filter_map(|i| scan.phrase(i, &["distance", "of"]))
        .find_map(|from| after.iter().find(|(_, at)| at.start >= from && scan.gap(from, at.start) < 45));
    if let Some(one) = named.or_else(|| after.first()) {
        return Some(made(one));
    }
    let from = heading.end + usize::from(scan.sign(heading.end) == Some(','));
    if scan.mixed(from).is_some_and(|(.., end)| end <= next) {
        return Some((Err("a distance without a unit"), from));
    }
    distances(range.start..heading.start).last().map(made)
}

/// Step 4: where a tie to another point begins.
fn side_tie(scan: &Scan<'_>, range: &Range<usize>) -> Option<usize> {
    const CURVE_DATA: [&str; 8] =
        ["curve", "arc", "curvature", "radius", "radial", "tangent", "chord", "curves"];
    let mut has_course = false;
    for i in range.clone() {
        let direct =
            (scan.word(i) == "bears").then_some(i + 1).or_else(|| scan.phrase(i, &["to", "a", "point"]));
        let loose = scan
            .phrase(i, &["said", "point"])
            .or_else(|| scan.phrase(i, &["from", "which"]))
            .or_else(|| scan.phrase(i, &["which", "bears"]))
            .or_else(|| (scan.word(i) == "whence").then_some(i + 1));
        let reached = direct.filter(|&at| scan.quadrant(at).is_some()).or_else(|| {
            loose.and_then(|from| {
                (from..range.end)
                    .take_while(|&j| scan.gap(from, j) < 90)
                    .find(|&j| scan.quadrant(j).is_some())
            })
        });
        if let Some(reached) = reached.filter(|_| has_course) {
            let before = range.clone().filter(|&j| j <= i && scan.gap(j, i) < 40).min().unwrap_or(i);
            if !(before..reached).any(|j| scan.is_word(j, &CURVE_DATA)) {
                return Some(i);
            }
        }
        has_course |= scan.distance(i).is_some();
    }
    None
}

/// Step 4: brackets with a second value.
fn brackets(scan: &Scan<'_>, range: Range<usize>) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for i in range.clone() {
        let close = match scan.sign(i) {
            Some('(') => ')',
            Some('[') => ']',
            _ => continue,
        };
        let Some(end) = (i + 1..range.end).find(|&j| scan.sign(j) == Some(close)) else { continue };
        let has = |words: &[&str]| (i..end).any(|j| scan.is_word(j, words));
        let second = scan.quadrant(i + 1).is_some() || has(&["record", "rec", "measured", "meas", "basis"]);
        if second && !has(&["chord", "radial", "radius"]) {
            found.push(i..end + 1);
        }
    }
    found
}

/// Step 9: the items of a curve in their order of search; each is taken out when it is found.
fn curve_items(scan: &Scan<'_>, range: &Range<usize>) -> CurveCall {
    let mut all: Vec<Token> = scan.all.to_vec();
    let mut call = CurveCall::default();
    let reckoned = |(angle, Digit(last_digit)): (Angle, Digit<Angle>)| Reckoned { angle, last_digit };
    // Looks for a label and an item after it, and takes both out.
    fn labelled<T>(
        scan: &Scan<'_>,
        all: &mut [Token],
        range: &Range<usize>,
        label: impl Fn(&Scan<'_>, usize) -> Option<usize>,
        item: impl Fn(&Scan<'_>, usize) -> Item<T>,
    ) -> Option<Found<T>> {
        let (value, at) = {
            let scan = Scan { all, ..scan.clone() };
            range.clone().find_map(|i| {
                let from = label(&scan, i)?;
                let (value, end) = scan.after(from, |j| item(&scan, j))?;
                Some((Found { value: value.ok()?, place: scan.place(i) }, i..end))
            })?
        };
        for token in all.get_mut(at).into_iter().flatten() {
            token.kind = Kind::Sign('\u{0}');
        }
        Some(value)
    }
    let word = |words: &'static [&'static str]| {
        move |scan: &Scan<'_>, i: usize| scan.is_word(i, words).then_some(i + 1)
    };
    let chord_data = labelled(scan, &mut all, range, word(&["chord"]), |scan, j| {
        let (bearing, end) = scan.quadrant(j)?;
        // Directly after its bearing stands the chord and not the arc.
        let comma = usize::from(scan.sign(end) == Some(',')) + usize::from(scan.is_word(end, &["for"]));
        let long = scan.distance(end + comma).or_else(|| {
            let from = scan
                .phrase(end, &["a", "distance", "of"])
                .or_else(|| scan.phrase(end + 1, &["a", "distance", "of"]))?;
            scan.distance(from)
        });
        let after = long.as_ref().map_or(end, |(_, end)| *end);
        let long = long.map(|(value, last)| (value, end + comma..last));
        Some((bearing.map(|bearing| (bearing, j..end, long)), after))
    });
    if let Some(Found { value: (bearing, at, long), .. }) = chord_data {
        call.chord_bearing = Some(found(scan, reckoned(bearing), at));
        call.chord = long.and_then(|(value, at)| Some(found(scan, value.ok()?, at)));
    }
    let bearing = |scan: &Scan<'_>, j: usize| -> Item<Reckoned> {
        let (value, end) = scan.quadrant(j)?;
        Some((value.map(|(angle, Digit(last_digit))| Reckoned { angle, last_digit }), end))
    };
    call.tangent_bearing = labelled(scan, &mut all, range, word(&["tangent"]), bearing);
    // The centre may be given by a bearing and a distance, which is the radius.
    call.radial_bearing =
        labelled(scan, &mut all, range, word(&["radial", "radius", "center", "centre", "central"]), bearing);
    call.central_angle = labelled(
        scan,
        &mut all,
        range,
        |scan, i| {
            scan.phrase(i, &["central", "angle"])
                .or_else(|| (scan.word(i) == "delta").then_some(i + 1))
                .or_else(|| scan.phrase(i, &["through", "an", "angle"]))
        },
        |scan, j| {
            let (value, end) = scan.dms(j)?;
            Some((value.map(|(angle, Digit(last_digit))| Reckoned { angle, last_digit }), end))
        },
    );
    let distance = |scan: &Scan<'_>, j: usize| scan.distance(j);
    call.chord = call.chord.or_else(|| labelled(scan, &mut all, range, word(&["chord"]), distance));
    // "230.00 foot radius", then "radius of 230.00 feet".
    let before = range.clone().find_map(|i| {
        let scan = Scan { all: &all, ..scan.clone() };
        let (Ok(value), end) = scan.distance(i)? else { return None };
        (scan.word(end) == "radius").then(|| (found(&scan, value, i..end + 1), i..end + 1))
    });
    if let Some((radius, at)) = before {
        call.radius = Some(radius);
        for token in all.get_mut(at).into_iter().flatten() {
            token.kind = Kind::Sign('\u{0}');
        }
    } else {
        call.radius = labelled(scan, &mut all, range, word(&["radius"]), distance);
    }
    call.arc = labelled(
        scan,
        &mut all,
        range,
        |scan, i| {
            scan.phrase(i, &["arc", "length"])
                .or_else(|| scan.phrase(i, &["arc", "distance"]))
                .or_else(|| (scan.word(i) == "length").then_some(i + 1))
        },
        distance,
    );
    let rest = Scan { all: &all, ..scan.clone() };
    if call.arc.is_none() {
        call.arc = first(range.clone(), |i| {
            let (value, end) = rest.distance(i)?;
            let is_offset = rest.compass(end).is_some_and(|(_, after)| rest.word(after) == "of");
            (!is_offset).then_some((value, end))
        })
        .and_then(|(value, at)| Some(found(scan, value.ok()?, at)));
    }
    for i in range.clone() {
        let back = |k: usize| i.checked_sub(k).map_or("", |at| scan.word(at));
        let turn = match scan.word(i) {
            "right" => Some(Turn::Right),
            "left" => Some(Turn::Left),
            _ => None,
        };
        let is_side = (back(1) == "the" && back(2) == "to") || ["curving", "curve"].contains(&back(1));
        let other = scan.is_word(i + 1, &["of", "angle", "angles"]) || scan.sign(i + 1) == Some('-');
        if let Some(turn) = turn.filter(|_| is_side && !other && call.side.is_none()) {
            call.side = Some(found(scan, turn, i..i + 1));
        }
        if scan.is_word(i, &["concave", "concaved"]) && call.concave.is_none() {
            let from = scan.phrase(i + 1, &["to", "the"]).unwrap_or(i + 1);
            call.concave = scan.compass(from).map(|(angle, end)| found(scan, angle, i..end));
        }
        let is_general = scan.word(i).ends_with("erly") && !["concave", "concaved", "the"].contains(&back(1));
        if call.general.is_none() && is_general && names_no_side_or_goes_on(scan, i + 1) {
            call.general = scan.compass(i).map(|(angle, end)| found(scan, angle, i..end));
        }
        let kind = match scan.word(i) {
            "nontangent" => Some(CurveKind::NonTangent),
            "tangent" if back(1) == "not" => Some(CurveKind::NonTangent),
            "tangent" if back(1) == "non" => Some(CurveKind::NonTangent),
            "tangent" if i.checked_sub(2).is_some_and(|_| back(2) == "non") => Some(CurveKind::NonTangent),
            "tangent" if call.tangent_bearing.is_none() => Some(CurveKind::Tangent),
            "curvature" => Some(CurveKind::Tangent),
            "reverse" => Some(CurveKind::Reverse),
            "compound" => Some(CurveKind::Compound),
            _ => None,
        };
        // "Point of reverse curvature" stays reverse.
        if let Some(kind) = kind.filter(|_| call.kind.is_none()) {
            call.kind = Some(found(scan, kind, i..i + 1));
        }
    }
    call
}

fn names_no_side_or_goes_on(scan: &Scan<'_>, i: usize) -> bool {
    scan.is_word(i, &["and", "along"]) || names_no_side(scan, i)
}
