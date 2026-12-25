//! What a record says of its frame against what the geodesy crate knows (DATA-LAYER.md, 1.2 and 10;
//! math/01-geodesy.md, D.5).

use serde_json::Value;

use landsurvey_geodesy::frames::{FrameState, KnownFrame, find};

use crate::call::Remark;
use crate::error::{Error, Result};

/// The frame behind a name. A map grid is written behind its frame and a slash, as in
/// `NAD83(2011) / California zone 5`; marks move in it as in the frame.
fn known(name: &str) -> Result<Option<KnownFrame>> {
    let frame = name.split_once(" / ").map_or(name, |(frame, _)| frame);
    match find(frame) {
        Ok(known) => Ok(Some(known)),
        Err(landsurvey_geodesy::Error::UnknownFrame { .. }) => Ok(None),
        Err(other) => Err(other.into()),
    }
}

/// Compares `frame` and `frame_moves` of a record with the frames of the geodesy crate. Nothing is
/// filled in: what is unknown or empty comes back as a remark.
///
/// Holds for every text; blanks, brackets and upper or lower case do not matter.
///
/// # Errors
/// [`Error::FrameContradiction`].
pub fn compare(frame: &str, moves: Option<bool>) -> Result<Option<Remark>> {
    let Some(known) = known(frame)? else {
        let message = format!("the geodesy crate does not know the frame \"{frame}\"");
        return Ok(Some(Remark::new(
            "unknown-frame",
            message,
            "Check the name. Whether marks move in it is only what you stated.",
        )));
    };
    let word = if known.moving { "move" } else { "do not move" };
    match moves {
        Some(moves) if moves != known.moving => {
            Err(Error::FrameContradiction { frame: known.name, moves: known.moving })
        }
        None => Ok(Some(Remark::new(
            "frame-moves-empty",
            format!("\"frame_moves\" is empty; marks {word} in {}", known.name),
            "State `frame_moves`: nothing is computed with this position without it.",
        ))),
        Some(_) if known.state == FrameState::NoRealisation => Ok(Some(Remark::new(
            "frame-without-realisation",
            format!("{} is the name of a datum without its realisation", known.name),
            "Find out the realisation, such as NAD 83(2011): they differ by up to a metre.",
        ))),
        Some(_) => Ok(None),
    }
}

/// The same for the fields of a record of any kind.
pub(crate) fn compare_fields(kind: &str, fields: &Value) -> Result<Option<Remark>> {
    let Some(frame) = fields.get("frame").and_then(Value::as_str) else { return Ok(None) };
    let empty = |name: &str| fields.get(name).is_none_or(Value::is_null);
    // An elevation alone: its frame is a vertical one, which the table of frames does not hold.
    if kind == "coordinate" && ["easting", "latitude", "x"].into_iter().all(empty) {
        return Ok(None);
    }
    compare(frame, fields.get("frame_moves").and_then(Value::as_bool))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_unknown_and_contradicting_frames() {
        let name = |frame: &str, moves| compare(frame, moves).unwrap().map(|remark| remark.name);
        assert_eq!(name("NAD83(2011) / California zone 5", Some(false)), None);
        assert_eq!(name("ITRF2020", Some(true)), None);
        assert_eq!(name("ITRF2020", None), Some("frame-moves-empty"));
        assert_eq!(name("NAD 83", Some(false)), Some("frame-without-realisation"));
        assert_eq!(name("Lot 7 local", Some(false)), Some("unknown-frame"));
        assert_eq!(name("Lot 7 local", None), Some("unknown-frame"));
        for (frame, moves) in [("ITRF2020", false), ("WGS 84 / UTM zone 11N", false), ("NAD 83(2011)", true)]
        {
            let error = compare(frame, Some(moves)).unwrap_err();
            assert_eq!(error.name(), "frame-contradiction", "{frame}");
        }
    }
}
