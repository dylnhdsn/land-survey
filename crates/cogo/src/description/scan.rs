//! Tokens of a description and the items of the grammar: angles, bearings, lengths, labels.
//!
//! Reference: `docs/research/formats/06-legal-and-records.md`, "Grammar". The text is never
//! changed; the ways to write a sign are settled when tokens are made.

use super::{Digit, Measure, Units};
use landsurvey_core::direction::Bearing;
use landsurvey_core::reading::Place;
use landsurvey_core::{Angle, Foot, Length, LengthUnit};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    /// Letters, in lower case.
    Word(String),
    /// Digits, without commas, and how many of them follow the point.
    Number(String, u8),
    Sign(char),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Token {
    pub kind: Kind,
    /// Bytes of the text.
    pub at: Range<usize>,
}

/// Divides a text into tokens. White space is left out.
pub(super) fn tokens(text: &str) -> Vec<Token> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(rest) = text.get(at..).filter(|rest| !rest.is_empty()) {
        let (kind, length) = next(rest);
        if let Some(kind) = kind {
            found.push(Token { kind, at: at..at + length });
        }
        at += length.max(1);
    }
    let vulgar = |token: &Token| match token.kind {
        Kind::Sign('½') => Some(["1", "2"]),
        Kind::Sign('¼') => Some(["1", "4"]),
        Kind::Sign('¾') => Some(["3", "4"]),
        _ => None,
    };
    let mut all = Vec::with_capacity(found.len());
    for token in found {
        if let Some([above, below]) = vulgar(&token) {
            for kind in
                [Kind::Number(above.to_owned(), 0), Kind::Sign('/'), Kind::Number(below.to_owned(), 0)]
            {
                all.push(Token { kind, at: token.at.clone() });
            }
        } else {
            all.push(token);
        }
    }
    joined_numbers(all)
}

/// Joins `917. 70 feet`, a number that was split after its point: only two digits and a unit.
fn joined_numbers(all: Vec<Token>) -> Vec<Token> {
    let mut made: Vec<Token> = Vec::with_capacity(all.len());
    let mut skip = 0;
    for (i, token) in all.iter().enumerate() {
        if skip > 0 {
            skip -= 1;
            continue;
        }
        let split = match (all.get(i), all.get(i + 1), all.get(i + 2), all.get(i + 3)) {
            (
                Some(Token { kind: Kind::Number(whole, 0), at: from }),
                Some(Token { kind: Kind::Sign('.'), .. }),
                Some(Token { kind: Kind::Number(part, 0), at: to }),
                Some(Token { kind: Kind::Word(unit), .. }),
            ) if whole.len() > 1 && part.len() == 2 && is_unit(unit) => {
                Some(Token { kind: Kind::Number(format!("{whole}.{part}"), 2), at: from.start..to.end })
            }
            _ => None,
        };
        if let Some(joined) = split {
            made.push(joined);
            skip = 2;
        } else {
            made.push(token.clone());
        }
    }
    made
}

/// The token at the start of the text, and its length in bytes. `None` for white space.
fn next(rest: &str) -> (Option<Kind>, usize) {
    const SIGNS: [(&str, char); 10] = [
        ("[deg]", '°'),
        ("[ordm]", '°'),
        ("º", '°'),
        ("''", '"'),
        ("’’", '"'),
        ("″", '"'),
        ("”", '"'),
        ("“", '"'),
        ("’", '\''),
        ("′", '\''),
    ];
    if let Some((text, sign)) = SIGNS.iter().find(|(text, _)| rest.starts_with(text)) {
        return (Some(Kind::Sign(*sign)), text.len());
    }
    let Some(first) = rest.chars().next() else { return (None, 0) };
    if first.is_whitespace() || first == '\\' {
        return (None, first.len_utf8());
    }
    if first.is_alphabetic() && first != 'º' {
        let end = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
        let word = rest.get(..end).unwrap_or_default().to_lowercase();
        return (Some(Kind::Word(word)), end);
    }
    let digit_at = |i: usize| rest.as_bytes().get(i).is_some_and(u8::is_ascii_digit);
    if first.is_ascii_digit() || (first == '.' && digit_at(1)) {
        let (mut end, mut digits, mut decimals) = (0, String::new(), None::<u8>);
        while let Some(byte) = rest.as_bytes().get(end) {
            match byte {
                b'0'..=b'9' => {
                    digits.push(char::from(*byte));
                    decimals = decimals.map(|n| n.saturating_add(1));
                }
                b'.' if decimals.is_none() && digit_at(end + 1) => {
                    digits.push('.');
                    decimals = Some(0);
                }
                // 1,325.26: three digits follow, and no fourth one.
                b',' if decimals.is_none()
                    && (1..=3).all(|k| digit_at(end + k))
                    && !digit_at(end + 4)
                    && end > 0 => {}
                _ => break,
            }
            end += 1;
        }
        return (Some(Kind::Number(digits, decimals.unwrap_or(0))), end);
    }
    (Some(Kind::Sign(first)), first.len_utf8())
}

const FEET: [&str; 3] = ["feet", "foot", "ft"];

fn is_unit(word: &str) -> bool {
    FEET.contains(&word) || OTHER_UNITS.iter().any(|(name, _)| *name == word)
}

type OnFoot = fn(Foot) -> LengthUnit;
const OTHER_UNITS: [(&str, OnFoot); 22] = [
    ("chains", LengthUnit::Chain),
    ("chain", LengthUnit::Chain),
    ("chs", LengthUnit::Chain),
    ("ch", LengthUnit::Chain),
    ("links", LengthUnit::Link),
    ("link", LengthUnit::Link),
    ("lks", LengthUnit::Link),
    ("lk", LengthUnit::Link),
    ("rods", LengthUnit::Rod),
    ("rod", LengthUnit::Rod),
    ("poles", LengthUnit::Rod),
    ("pole", LengthUnit::Rod),
    ("perches", LengthUnit::Rod),
    ("perch", LengthUnit::Rod),
    ("miles", LengthUnit::Mile),
    ("mile", LengthUnit::Mile),
    ("yards", LengthUnit::Yard),
    ("yard", LengthUnit::Yard),
    ("meters", |_| LengthUnit::Metre),
    ("metres", |_| LengthUnit::Metre),
    ("meter", |_| LengthUnit::Metre),
    ("metre", |_| LengthUnit::Metre),
];

/// What an item gave: its value and the token after it, or why it is no value.
pub(super) type Item<T> = Option<(Result<T, &'static str>, usize)>;

/// The tokens of one text, some of them taken out.
#[derive(Debug, Clone)]
pub(super) struct Scan<'a> {
    pub text: &'a str,
    pub all: &'a [Token],
    pub units: Units,
}

impl Scan<'_> {
    pub fn word(&self, i: usize) -> &str {
        match self.all.get(i) {
            Some(Token { kind: Kind::Word(word), .. }) => word,
            _ => "",
        }
    }

    pub fn is_word(&self, i: usize, words: &[&str]) -> bool {
        words.contains(&self.word(i))
    }

    /// Whether these words stand from `i` on, hyphens or none between them.
    pub fn phrase(&self, i: usize, words: &[&str]) -> Option<usize> {
        let mut at = i;
        for (k, word) in words.iter().enumerate() {
            if k > 0 && self.sign(at) == Some('-') {
                at += 1;
            }
            if self.word(at) != *word {
                return None;
            }
            at += 1;
        }
        Some(at)
    }

    pub fn sign(&self, i: usize) -> Option<char> {
        match self.all.get(i) {
            Some(Token { kind: Kind::Sign(sign), .. }) => Some(*sign),
            _ => None,
        }
    }

    fn number(&self, i: usize) -> Option<(f64, u8)> {
        match self.all.get(i) {
            Some(Token { kind: Kind::Number(digits, decimals), .. }) => {
                Some((digits.parse().ok()?, *decimals))
            }
            _ => None,
        }
    }

    pub fn whole(&self, i: usize) -> Option<u32> {
        match self.all.get(i) {
            Some(Token { kind: Kind::Number(digits, 0), .. }) => digits.parse().ok(),
            _ => None,
        }
    }

    /// `24 1/2`, `1/2` or a plain number, with one unit of its last digit.
    pub fn mixed(&self, i: usize) -> Option<(f64, f64, usize)> {
        let (first, decimals) = self.number(i)?;
        let fraction = |i: usize| -> Option<(f64, f64)> {
            let (above, below) = (self.whole(i)?, self.whole(i + 2)?);
            (self.sign(i + 1) == Some('/') && below > above)
                .then(|| (f64::from(above) / f64::from(below), 1.0 / f64::from(below)))
        };
        if let Some((part, step)) = fraction(i) {
            return Some((part, step, i + 3));
        }
        if decimals == 0
            && let Some((part, step)) = fraction(i + 1)
        {
            return Some((first + part, step, i + 4));
        }
        Some((first, 10_f64.powi(-i32::from(decimals)), i + 1))
    }

    /// Characters between the start of token `from` and the start of token `to`.
    pub fn gap(&self, from: usize, to: usize) -> usize {
        let start = self.all.get(from).map_or(self.text.len(), |token| token.at.start);
        let end = self.all.get(to).map_or(self.text.len(), |token| token.at.start);
        end.saturating_sub(start)
    }

    /// Line and column, in characters, of a token.
    pub fn place(&self, i: usize) -> Place {
        let first = self.all.get(i).map_or(self.text.len(), |token| token.at.start);
        let before = self.text.get(..first).unwrap_or_default();
        let count = |n: usize| u32::try_from(n + 1).unwrap_or(u32::MAX);
        let start = before.rfind('\n').map_or(0, |at| at + 1);
        let column = before.get(start..).unwrap_or_default().chars().count();
        Place::new(count(before.matches('\n').count()), count(column))
    }

    pub fn words(&self, range: Range<usize>) -> String {
        let last = range.end.checked_sub(1).filter(|last| *last >= range.start);
        let ends = self.all.get(range.start).zip(last.and_then(|last| self.all.get(last)));
        let words = ends.and_then(|(first, last)| self.text.get(first.at.start..last.at.end));
        words.unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Degrees, minutes, seconds. Only degrees need their mark.
    pub fn dms(&self, i: usize) -> Item<(Angle, Digit<Angle>)> {
        let (degrees, step, mut at) = self.mixed(i)?;
        let dashes = self.sign(at) == Some('-') && self.number(at + 1).is_some();
        let marked = self.sign(at) == Some('°') || self.is_word(at, &["degrees", "degree", "deg"]);
        if !dashes && !marked {
            return None;
        }
        at += 1;
        if self.sign(at) == Some('.') && self.number(at + 1).is_some() {
            at += 1; // "deg."
        }
        let mut parts = [None; 2];
        for (k, part) in parts.iter_mut().enumerate() {
            let (signs, words): (&[char], &[&str]) = if k == 0 {
                (&['\'', '-'], &["minutes", "minute", "min"])
            } else {
                (&['"', '\''], &["seconds", "second", "sec"])
            };
            let from = if self.sign(at) == Some(',') { at + 1 } else { at };
            let Some((value, decimals)) = self.number(from) else { break };
            let marked = self.sign(from + 1).is_some_and(|sign| signs.contains(&sign))
                || self.is_word(from + 1, words);
            // The mark of the seconds is often lost, and between dashes there is none.
            // "30' 50 feet": the number after the minutes is a distance.
            if !marked && !dashes && (k == 0 || is_unit(self.word(from + 1))) {
                break;
            }
            *part = Some((value, decimals));
            at = from + 1 + usize::from(marked);
        }
        let [minutes, seconds] = parts;
        let value = match (minutes, seconds) {
            (None, _) => Ok(Angle::from_degrees(degrees)),
            (Some((minutes, _)), _) if degrees.fract() != 0.0 || minutes >= 60.0 => {
                Err("minutes are 60 or more, or follow degrees with a fraction")
            }
            (_, Some((seconds, _))) if seconds >= 60.0 => Err("seconds are 60 or more"),
            (Some((minutes, _)), seconds) => Ok(Angle::from_degrees(
                degrees + (minutes + seconds.map_or(0.0, |(seconds, _)| seconds) / 60.0) / 60.0,
            )),
        };
        let digit = match (minutes, seconds) {
            (_, Some((_, decimals))) => 10_f64.powi(-i32::from(decimals)) / 3600.0,
            (Some((_, decimals)), None) => 10_f64.powi(-i32::from(decimals)) / 60.0,
            (None, None) => step,
        };
        Some((value.map(|value| (value, Digit(Angle::from_degrees(digit)))), at))
    }

    /// A quadrant bearing, such as `N 82°51'58" E`.
    pub fn quadrant(&self, i: usize) -> Item<(Angle, Digit<Angle>)> {
        if !self.is_word(i, &["n", "north", "s", "south"]) {
            return None;
        }
        let north = self.word(i).starts_with('n');
        let from = i + 1 + usize::from(self.sign(i + 1) == Some('.'));
        let (read, mut at) = self.dms(from)?;
        while matches!(self.sign(at), Some(',' | '.')) {
            at += 1;
        }
        if !self.is_word(at, &["e", "east", "w", "west"]) {
            return None;
        }
        let east = self.word(at).starts_with('e');
        let end = at + 1 + usize::from(self.word(at).len() == 1 && self.sign(at + 1) == Some('.'));
        let azimuth = read.and_then(|(acute, digit)| {
            if acute.degrees() > 90.0 {
                return Err("a bearing of more than 90 degrees");
            }
            Ok((
                match (north, east) {
                    (true, true) => acute,
                    (false, true) => Angle::HALF_CIRCLE - acute,
                    (false, false) => Angle::HALF_CIRCLE + acute,
                    (true, false) => -acute,
                },
                digit,
            ))
        });
        Some((azimuth, end))
    }

    /// `N`, `due West`, `southerly` and the like, exactly along an axis.
    pub fn cardinal(&self, i: usize) -> Option<(Angle, usize)> {
        let from = i + usize::from(self.word(i) == "due");
        let word = self.word(from);
        let word = word.strip_suffix("erly").unwrap_or(word);
        let azimuth =
            Bearing::parse(["north", "south", "east", "west"].into_iter().find(|name| *name == word)?);
        Some((
            azimuth.ok()?.to_azimuth::<landsurvey_core::direction::GridNorth>().north_clockwise(),
            from + 1,
        ))
    }

    /// A general direction: one of the eight, also with `-erly`.
    pub fn compass(&self, i: usize) -> Option<(Angle, usize)> {
        const NAMES: [&str; 8] =
            ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];
        let word = self.word(i);
        let word = word.strip_suffix("erly").unwrap_or(word);
        let which = NAMES.iter().position(|name| *name == word)?;
        Some((Angle::from_degrees(45.0 * f64::from(u8::try_from(which).ok()?)), i + 1))
    }

    /// One or more lengths, such as `4 chs. 20 lks.`, added.
    pub fn distance(&self, i: usize) -> Item<Measure> {
        let (first, mut at) = self.length(i)?;
        let mut sum = first;
        while let (Ok(so_far), Some((next, end))) = (sum, self.length(at)) {
            // Only a smaller unit goes on: "100 feet, 20 feet" are two distances.
            match next {
                Ok(next) if next.unit_m < so_far.unit_m => {
                    sum = Ok(Measure {
                        length_m: so_far.length_m + next.length_m,
                        last_digit_m: next.last_digit_m,
                        unit_m: next.unit_m,
                    });
                }
                _ => break,
            }
            at = end;
        }
        Some((sum, at))
    }

    fn length(&self, i: usize) -> Item<Measure> {
        let bracket = self.sign(i) == Some('(');
        let (value, step, mut at) = self.mixed(i + usize::from(bracket))?;
        if bracket {
            if self.sign(at) != Some(')') {
                return None;
            }
            at += 1;
        } else if self.sign(at) == Some('(') && self.number(at + 1).is_some() {
            // The second value in brackets: "100.25 (100.30 record) feet".
            let known = self.is_word(at + 2, &["meas", "measured", "record", "rec"]);
            if known && self.sign(at + 3) == Some(')') {
                at += 4;
            }
        }
        at += usize::from(self.sign(at) == Some('-'));
        let word = self.word(at);
        let unit = if FEET.contains(&word) || self.sign(at) == Some('\'') {
            Ok(LengthUnit::Foot(self.units.foot))
        } else if ["varas", "vara"].contains(&word) {
            let named = self.units.vara.map(|kind| LengthUnit::Vara(kind, self.units.foot));
            named.ok_or("a length in varas, and no kind of vara was given")
        } else {
            Ok(OTHER_UNITS.iter().find(|(name, _)| *name == word)?.1(self.units.foot))
        };
        at += 1;
        at += usize::from(word.len() < 4 && self.sign(at) == Some('.'));
        let measure = unit.map(|unit| {
            let unit_m = Length::new(1.0, unit).metres();
            Measure { length_m: value * unit_m, last_digit_m: step * unit_m, unit_m }
        });
        Some((measure, at))
    }

    /// The first item after a label, with at most 40 characters and no digit between.
    pub fn after<T>(&self, label: usize, item: impl Fn(usize) -> Item<T>) -> Item<T> {
        for at in label..self.all.len() {
            if self.gap(label, at) > 45 {
                return None;
            }
            if let Some(found) = item(at) {
                return Some(found);
            }
            if self.number(at).is_some() {
                return None;
            }
        }
        None
    }
}
